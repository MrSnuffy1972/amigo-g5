# Game 5999 (Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05999). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901968 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 195 of 195 named (0 author symbols), 195 of 195 described (66 by rule, 104 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 246 of 246 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3050 of 3050 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1268 |
| code | 10300 |
| data | 431147 |
| padding | 2549 |
| unused | 456704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 363 | 12 |
| WaitReturn | 2 | 2119 | 159 |
| Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:echo | 2 | 117 | 2 |
| Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:0.tec | 1 | 304 | 7 |
| Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 136 | 13 |

## Cases handled

- Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI]/Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:1.TEC: high-entropy data file (8.00 bits/byte), classified as packed data
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 27 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_structures_2_2`: Initializes an object structure pointed to by a1 by clearing fields at offsets 208 and 212, then loads sprite or graphic resources through a dispatch function via a5 using handles from a pointer table indexed by the object index.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_indexed_offset_and_dispatch`: Computes an index by shifting a longword at offset 224 of the structure in a1 left by 2 bits and adding the value at offset 228, reads a byte from a table in a0 at that computed offset into d2, then loads a pointer from offset 928 of a4 into a3.
- `dispatch_indexed_event_code`: Computes an index by shifting a longword at offset 220 of the structure in a1 left by 2 bits and adding the value at offset 224, reads a byte from a table in a0 at that index, loads function code 240 into d0, loads a pointer from offset 300 of a2 into a4, and calls through a5.
- `initialize_object_structures_2`: Increments a counter at offset 224 of a structure in a1 and compares it against a byte value from a table indexed by offset 220.
- `initialize_object_structures`: Stores a value of 1 into a global variable at offset 616, then repeatedly calls a routine via a pointer in a5 with size 232 and source pointers from offsets in a2.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### WaitReturn

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `trigger_trap_seven`: Moves d0 to d1, sets d0 to 6, executes trap 7, and returns.
- `dispatch_trap_seven_handler`: Compares a value derived from d0 against constants 7, 8, 15, and 16 to select a parameter source from the stack or user stack pointer.
- `frag_move_cmpi_bne_jmp`: Short code fragment that copies the memory at an offset from a6 to d5, then compares d5 with 15, then branches if the last result was not zero, then copies the user stack pointer to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_cmpi_bne_clr_jmp`: Short code fragment that copies the memory at an offset from a6 to d5, then compares d5 with 16, then branches if the last result was not zero, then clears the memory at an offset from a6 (2 times in a row), then jumps to another point in the code.
- `frag_move_cmpi_bcs_jmp`: Short code fragment that copies the memory at an offset from a6 to d5, then compares d5 with 9, then branches if the carry flag is set, then copies the user stack pointer to a0, then copies the memory at a0 to the memory at an offset from a6, then jumps to another point in the code.
- `initialize_structure_and_return`: Copies a value from a stack offset to another stack offset, populates a structure at a pointer in a4 with several longwords and a byte, updates a pointer via d0, and returns from an exception.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_movea_move_ext_rts`: Short code fragment that copies a fixed memory address to a7, then copies a fixed memory address to d0, then copies d0 to the stack, then copies a fixed memory address to d0, then copies d0 to the stack, then copies a fixed memory address to d5, then sign-extends d5, then copies d5 to d0, then returns.
- `check_stack_and_trap`: Compares a calculated stack address against a value in a structure in a5, and if the condition is met, executes trap 7 before returning.
- `setup_complex_structure`: Executes trap 7, then conditionally executes it again based on a bit test and a comparison against 256.
- `execute_trap_six_return`: Executes trap number 6 and then returns immediately to the caller without performing any other operations.
- `restore_context_from_stack`: Pushes several registers onto the stack, switches the stack pointer to a new location, restores registers from that new stack, and returns from an exception.
- `execute_trap_five_return`: Executes trap number 5 and then returns immediately to the caller without performing any other operations.
- `restore_context_via_pointer`: Saves the current stack pointer and registers to the stack, loads a pointer from a1, restores registers from the location pointed to by a1, and executes an exception return.
- `restore_context_via_pointer_2`: Saves the current supervisor stack pointer, pushes several values onto the user stack, restores registers d0-d7 and a0-a5 from a location pointed to by an offset in a structure passed in a0.
- `dispatch_trap_exception_handler`: Raises the processor interrupt priority to level 7 by writing to the status register, pops a byte from the stack into d7, and dispatches to one of three sub-handlers by comparing d7 against values 39, 38, and 37 in sequence.
- `frag_tst_subq_bne_andi_or_rte`: Short code fragment that tests the top of the stack, then subtracts 2 from d0, then branches if the last result was not zero, then masks the top of the stack with 63743, then merges d1 into the top of the stack, then returns from the exception.
- `frag_subq_bne_move_rte`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then copies d1 to the top of the stack, then returns from the exception.
- `frag_subq_bne_move_rte_2`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then copies 8192 to the status register, then returns from the exception.
- `frag_subq_bne_nop_rte`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then pauses for one no-operation step, then returns from the exception.
- `frag_subq_bne_move_jsr_rte`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then copies d1 to d0, then calls another routine, then returns from the exception.
- `initialize_user_stack_frame`: Clears three longwords on the user stack, pushes a value from absolute address 80 and a zero, then sets a5 to the current stack position.
- `frag_movea_move_moveq_rts`: Short code fragment that copies a fixed memory address to a7, then copies a fixed memory address to d0, then copies d0 to the stack, then loads 0 into d0, then returns.
- `frag_move_suba_andi_rte`: Short code fragment that copies a0 to the user stack pointer, then subtracts a6 from a6, then masks the top of the stack with 55551, then returns from the exception.
- `validate_and_execute_trap_seven`: Compares d0 against 9 and branches if unsigned higher, otherwise moves a0 to d1, adds 2 to d0, executes trap 7, and returns.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `multiply_and_store_results`: Performs several 16-bit multiplications using values from offsets 8 and 12 of the structure in a6.
- `divide_32bit_unsigned_value`: Performs an unsigned 32-bit by 16-bit division using the divu instruction on values loaded from the stack frame at offsets 12 and 8.
- `loop_bit_shifts`: Performs a loop sixteen times that shifts d1 and d3 left by one bit each iteration.
- `multiply_and_subtract_results`: Performs multiple 16-bit unsigned multiplications of two 32-bit values loaded from offsets 8 and 12 of the structure in a6, combining partial products into a 32-bit result.
- `handle_signed_long_division`: Pops two signed long values from the stack, XORs their signs to determine the result sign, negates either operand if its sign bit is set, calls a division routine, then adjusts the sign of the quotient and remainder based on the original operand signs before pushing the result back onto the stack.
- `normalize_floating_point_difference`: Loads two values from the stack frame, rotates each left by one, subtracts them to find a difference, and extracts exponent bytes.
- `normalize_shifted_value`: Subtracts a value in d6 from d4, then normalizes the positive difference by left-shifting until the sign bit is set while decrementing an exponent counter in d5.
- `execute_trap_and_shift`: Compares a word in d5 with 255, and if it is not less than 255, calls another routine, performs several bitwise shifts and rotations on d4, stores the result in a structure at offset 12 of a6, and returns.
- `frag_movea_bchg_jmp`: Short code fragment that copies 1252 to a0, then flips bit 7 of the memory at an offset from a7, then jumps to the address in a0.
- `multiply_fixed_point_values`: Reads two 32-bit values from offsets 12 and 8 of the structure in a6, extracts their exponent fields by masking bits 7 through 14 and shifting right by 7, then sums the exponents and subtracts 126 to compute a combined shift count.
- `frag_lsl_move_ror_roxl_roxr_movem_unlk`: Short code fragment that shifts d4 left by 1, then copies d5 to d4, then rotates d4 right by 8, then rotates d7 left through the extend flag by 1, then rotates d4 right through the extend flag by 1, then copies d4 to the memory at an offset from a6, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `divide_and_normalize_result`: Reads two values from offsets 12 and 8 of the structure in a6, extracts byte fields after shifting and rotating each by 8 bits, then computes a difference plus 127 as an exponent.
- `frag_rol_move_ror_roxl_roxr_movem_unlk`: Short code fragment that rotates d4 left by 1, then copies d5 to d4, then rotates d4 right by 8, then rotates d7 left through the extend flag by 1, then rotates d4 right through the extend flag by 1, then copies d4 to the memory at an offset from a6, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `compare_normalized_significands`: Loads a 32-bit value from offset 12 of the structure in a6 into d0, negates it via XOR with a fixed address if negative, and clears it to zero if bits 7 through 14 are all clear.
- `check_and_clear_upper_bits`: Loads a 32-bit value from offset 8 of the structure in a6 into d0, masks it with a fixed address to test bits 7 through 14, and clears d0 to zero if any of those bits are set.
- `normalize_long_value_shift`: Loads a long value from offset 8 of the structure in a6 and returns immediately if it is zero.
- `frag_link_movem_move_bpl_and_beq_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to d0, then branches if the last result was not negative, then masks d0 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lsl_rol_clr_move_ror_sub_bge_bra`: Short code fragment that shifts d0 left by 1, then rotates d0 left by 8, then clears d1, then copies d0 to d1, then copies 1 to d0, then rotates d0 right by 1, then subtracts 127 from d1, then branches if the comparison was greater or equal, then clears d0, then jumps to another point in the code.
- `process_significand_bits`: Subtracts 31 from a word in d1 and negates the result; if non-negative it calls another routine with d0 set to 5, then right-shifts d0 by the shift count in d1.
- `frag_link_moveq_jsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 8 into d0, then calls another routine, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then loads 8 into d0, then calls another routine, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_jsr_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then loads 8 into d0, then calls another routine, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_jsr_unlk_rts_4`: Short code fragment that creates a stack frame in a6, then loads 8 into d0, then calls another routine, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_jsr_unlk_rts_5`: Short code fragment that creates a stack frame in a6, then loads 8 into d0, then calls another routine, then removes the stack frame held in a6, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `install_trap_handler_and_initialize`: Saves register values into global variables, computes a size from two stack pointers, calls FindTask to get the current task structure, stores a handler address at offset 80 of that task, allocates traps at priorities 7, 5, and 6 via AllocTrap, triggers trap vector 7, then makes several subroutine calls with string constants before jumping to another routine.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `call_add_library_function`: Loads a pointer from offset 8 of the structure in a6 into a1, replaces a6 with the exec library base from absolute location 4, and calls the AddLibrary function via a negative offset from that base.
- `frag_link_move_movea_jsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to a1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a6, then returns.
- `call_make_library_function`: Copies values from offsets 8 through 24 of the structure in a6 into registers d0, d1, a0, a1, and a2 as parameters, loads the exec library base from absolute location 4, and calls MakeLibrary via a negative offset.
- `frag_link_move_movea_jsr_unlk_rts_8`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a6 to d0, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `frag_link_move_movea_jsr_unlk_rts_9`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to a1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `call_sum_library_and_store_result`: Sets up parameters by copying values from the structure in a6 into registers a1, a2, and a3, then loads the exec library base from absolute address 4 and calls SumLibrary through it.
- `frag_link_move_movea_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to a1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a6, then returns.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `format_single_digit_into_buffer`: Reads a word at offset 18 of the frame in a6 as a value, pushes it along with a divisor from offset 22 onto the stack, calls a division routine, and stores the remainder.
- `format_integer_into_buffer`: Converts a 32-bit integer at offset -26 of the frame in a6 into its decimal digit characters, storing them into a buffer starting at offset -12 and tracking the count at offset -14.
- `store_character_in_input_buffer`: Tests a byte at offset -14 of the frame in a6; if zero it branches away, otherwise decrements that counter, stores the byte 45 (hyphen) into a buffer pointed to by a4 at the adjusted index, then compares the word at offset 20 of the frame against the counter and clears a word at offset -18 if the counter has not exceeded it, before jumping to another routine.
- `copy_bytes_with_bounds_check`: Computes a byte count by subtracting a word at offset -14 of the frame in a6 from a word at offset 20, stores that count and clears an output index, then compares the index against the count; if within bounds it loads a destination pointer from offset 8 of the frame and copies a byte from offset 16 into the buffer at that pointer indexed by the counter.
- `copy_bytes_decrementing_counter`: Copies a byte from a buffer indexed by a counter at offset -14 of the frame in a6 into a destination buffer indexed by an output counter at offset -16, then decrements the input counter and increments the output counter.
- `frag_move_cmp_bhi_movea_clr_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d5, then compares d5 with the memory at an offset from a6, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a6 to d5, then copies the memory at an offset from a6 to a4, then clears an indexed entry from a4, then removes the stack frame held in a6, then returns.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_link_move_movea_jsr_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to d1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a6, then returns.
- `call_library_fn_store_long_offset_e`: Loads a long from offset 8 of the structure in a6 into d1, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 120 from that base.
- `frag_link_move_movea_jsr_unlk_rts_4`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to d1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `frag_link_move_movea_jsr_unlk_rts_5`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to d1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `call_library_fn_store_long_offset_c`: Loads a long from offset 8 of the structure in a6 into d1, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 96 from that base.
- `frag_link_move_movea_jsr_unlk_rts_6`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to d1, then copies the memory at an offset from a6 to d2, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `call_library_fn_store_byte_offset_10`: Loads longs from offsets 12 and 8 of the structure in a6 into d1 and d2, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 108 from that base.
- `call_library_fn_store_byte_alt_offset`: Loads longs from offsets 12 and 8 of the structure in a6 into d1 and d2, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 114 from that base.
- `frag_link_move_movea_jsr_unlk_rts_10`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `frag_link_move_movea_jsr_unlk_rts_11`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `call_library_fn_store_byte_offset_c`: Loads a long from offset 8 of the structure in a6 into d1, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 216 from that base.
- `call_library_fn_store_long_offset_12`: Loads longs from offsets 12 and 8 of the structure in a6 into d1 and d2, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 84 from that base.
- `call_library_fn_store_long_via_base`: Loads longs from offsets 12 and 8 of the structure in a6 into d1 and d2, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 30 from that base.
- `frag_link_move_movea_jsr_unlk_rts_12`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to the memory at an offset from a6, then removes the stack frame held in a6, then returns.
- `call_library_fn_store_long_offset_c_2`: Loads a long from offset 8 of the structure in a6 into d1, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 210 from that base.
- `call_library_fn_with_three_args`: Loads longs from offsets 16, 12, and 8 of the structure in a6 into d1, d2, and d3, loads a library base pointer from absolute address 54 into a6, and calls a function at negative offset 42 from that base.
- `call_library_two_args_byte_result`: Loads two longwords from offsets 14 and 8 of the structure in a6 into d1 and d2, calls a routine at offset -78 through a pointer stored in a global variable at address 84, then stores the returned byte from d0 into offset 20 of the original structure.
- `call_library_three_args_longword_result`: Loads three longwords from offsets 16, 12, and 8 of the structure in a6 into d1, d2, and d3, calls a routine at offset -66 through a pointer stored in a global variable at address 84, then stores the returned longword from d0 into offset 20 of the original structure.
- `call_library_two_args_byte_result_alt`: Loads two longwords from offsets 14 and 8 of the structure in a6 into d1 and d2, calls a routine at offset -180 through a pointer stored in a global variable at address 84, then stores the returned byte from d0 into offset 20 of the original structure.
- `call_library_store_byte_offset_18`: Loads two longwords from offsets 12 and 8 of the structure in a6 into d1 and d2, calls a routine at offset -186 through a pointer stored in a global variable at address 84, then stores the returned byte from d0 into offset 18 of the original structure.
- `frag_link_move_movea_jsr_unlk_rts_7`: Short code fragment that creates a stack frame in a6, then copies a6 to the stack, then copies the memory at an offset from a6 to d1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a6, then returns.
- `call_library_store_byte_offset_16`: Loads two longwords from offsets 12 and 8 of the structure in a6 into d1 and d2, calls a routine at offset -204 through a pointer stored in a global variable at address 84, then stores the returned byte from d0 into offset 16 of the original structure.
- `call_library_three_args_longword_result_2`: Loads three longwords from offsets 16, 12, and 8 of the structure in a6 into d1, d2, and d3, calls a routine at offset -48 through a pointer stored in a global variable at address 84, then stores the returned longword from d0 into offset 20 of the original structure.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `frag_jmp_11`: Short code fragment that jumps to another point in the code.
- `process_structure_updates`: Checks a longword at offset 8 of the frame in a6; if non-negative it stores that value into a structure pointed to by offset 12, calls two different routines with the pointer and flags (one with zero, one with -1), then sets a byte at offset 4 and clears a word at offset 6 of the structure based on whether the second call returned zero.
- `frag_link_movea_clr_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a4, then clears the memory at a4, then copies the memory at an offset from a6 to a4, then clears the memory at an offset from a4, then removes the stack frame held in a6, then returns.
- `copy_bytes_and_allocate_resource`: Copies 12 bytes from a pointer at offset 10 of the frame into a local buffer, then if the first longword is positive calls a routine with that value and the constant 2.
- `frag_clr_move_unlk_rts`: Short code fragment that clears the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then removes the stack frame held in a6, then returns.
- `copy_bytes_and_set_status`: Copies 12 bytes from a pointer at offset 10 into a local buffer, then if the first longword is positive calls a routine with that value and the constant 1.
- `process_wait_condition`: Copies 12 bytes from a pointer at offset 14 into a local buffer, then enters a loop that increments a word at offset -18 of the frame while checking a byte in a table pointed to by offset 8 of a6 until the index exceeds a limit or a nonzero byte is found.
- `iterate_and_clear_bytes`: Copies 12 bytes from a pointer at offset 14 into a local buffer, then calls a routine with the value at offset 12 of the frame and a pointer from offset 8.
- `execute_conditional_cleanup`: Copies 12 bytes from a pointer at offset 12 into a local buffer, then if the first longword is positive calls a routine with that value and the constant 2.
- `copy_bytes_and_call_with_result`: Copies 12 bytes from the pointer at offset 12 of the frame into a local buffer on the stack, then if the first longword in the buffer is positive calls a routine with three arguments (the node pointer, zero, and that longword) plus a fourth argument of 1.
- `frag_clr_unlk_rts`: Short code fragment that clears the memory at an offset from a4, then removes the stack frame held in a6, then returns.
- `copy_bytes_and_call_routine`: Sets up a stack frame, copies 12 bytes one at a time from a pointer at offset 8 of the frame into a local buffer using a dbra loop, then pushes the buffer address and a zero onto the stack and calls another routine with those arguments before restoring the frame and returning.
- `allocate_and_check_result`: Copies 12 bytes from a pointer at offset 12 into a local buffer, then if the first longword is positive calls a routine with that value and -1 as arguments.
- `frag_moveq_move_unlk_rts_4`: Short code fragment that loads 0 into d5, then copies d5 to the memory at an offset from a4, then removes the stack frame held in a6, then returns.
- `update_structure_pointer`: Copies 12 bytes from a pointer at offset 12 into a local buffer, then if the first longword is positive calls a routine with that value and two zeroed longwords.
- `frag_jmp_12`: Short code fragment that jumps to another point in the code.
- `check_handle_then_jump_init`: Tests a global longword; if zero, pushes arguments onto the stack and calls another routine with a string pointer, storing the result back into that global.
- `skip_trailing_spaces_in_buffer`: Loops while a word counter at offset -2 of the structure in a6 is less than the value at offset 18, checking each byte in the buffer pointed to by offset 14; if the byte is a space character (decimal 32), it increments the counter and repeats, otherwise it exits.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `parse_sign_from_buffer_start`: Sets up a stack frame in a6, clears a word index at offset -2, calls another routine, then clears a byte at offset -5.
- `accumulate_digit_values_into_buffer_2`: Clears a byte at offset -5 of the frame in a6, increments a word index at offset -2, calls another routine, then clears a longword pointed to by a pointer at offset 8.
- `frag_jmp_13`: Short code fragment that jumps to another point in the code.
- `validate_character_and_compute_index`: Reads a byte from a buffer pointed to by the pointer at offset 14 of the frame in a6 using an index at offset -2; if the byte is between 97 and 122 (lowercase letters) it masks with 95 to uppercase it, stores the result at offset -6, then checks whether it falls between 48 and 57 (digits); if so it subtracts 48 and stores the resulting word at offset -4 of the frame before jumping onward.
- `validate_character_range_and_return`: Reads a byte at offset -6 of the frame in a6, checks whether it falls between 65 and 90 inclusive; if so it subtracts 65 from that byte and stores the result as a word at offset -4.
- `accumulate_digit_values_into_buffer`: Loops reading characters from the text buffer at offset 14 of the structure in a6, converting ASCII digits and letters to numeric values stored at offset -4, then adds each value to the word at the output pointer at offset 8.
- `negate_longword_set_flag_byte`: If a byte at offset -5 of the structure in a6 is non-zero, it negates the longword stored at the address held in offset 8 of the structure, then sets a byte at offset 20 to 1 and returns.
- `scan_buffer_for_non_null_byte`: Loops from index zero upward, reading bytes from the output buffer pointed to by offset 8 of the structure in a6 and comparing each against zero.
- `ensure_decimal_point_in_buffer`: Loops through bytes in the buffer pointed to by offset 14 of the structure in a6, checking for a period character (decimal 46) up to the length at offset 18; if no period is found, it inserts one into the buffer and then copies remaining characters from a source buffer pointed to by offset 8 to fill the destination, null-terminating the result.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_jmp_14`: Short code fragment that jumps to another point in the code.
- `pad_buffer_with_period_characters`: Checks whether a word at offset -4 of the frame in a6 is within bounds against offset 18; if so it stores the byte value 46 (period) into a buffer pointed to by offset 14 at that index.
- `copy_buffer_bytes_to_secondary_array`: Loops copying bytes from the output buffer at offset 8 of the structure in a6 into a secondary array at offset 14, using an index computed as the difference between offsets -8 and -4 minus one.
- `clear_byte_at_incremented_offset`: Reads a word from offset -6 of the structure in a6, increments it by one, compares against the value at offset 18; if not greater, it clears a byte to zero at that incremented index within the buffer pointed to by offset 14.
- `prompt_for_input_filename`: Sets up a stack frame, displays a prompt string by calling a routine with message number 21, reads user input into a local buffer via another call with message 31, passes that buffer along with a word from offset 12 of the frame and a pointer from offset 8 to a third routine, then opens file handle 1005 using a string constant and calls a final processing routine.
- `frag_moveq_move_unlk_rts`: Short code fragment that loads 0 into d5, then copies d5 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `open_file_by_handle_number`: Sets up a minimal stack frame, pushes a string constant address, a zero, a word from offset 12 of the frame in a6, and a pointer from offset 8 onto the stack along with the constant 1005, then calls a file-opening routine.
- `frag_moveq_move_unlk_rts_2`: Short code fragment that loads 0 into d5, then copies d5 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `prompt_for_output_filename`: Sets up a stack frame, displays a prompt string by calling a routine with message number 22, reads user input into a local buffer via another call with message 31, passes that buffer along with a word from offset 12 of the frame and a pointer from offset 8 to a third routine, then opens file handle 1006 using a string constant and calls a final processing routine.
- `frag_moveq_move_unlk_rts_3`: Short code fragment that loads 0 into d5, then copies d5 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `execute_handler_with_extra_arg_and_set`: Pushes a word from offset 12 of the structure in a6 and a pointer from offset 8 onto the stack along with an additional longword argument, calls another routine with these parameters, then tests a word at a fixed global memory location and stores 1 or 0 into a global byte based on the result.
- `zero_global_byte_flag`: Loads zero into d5 and stores that byte to a fixed global memory address, then removes the stack frame from a6 and returns.
- `process_first_structure_entry`: Tests a long at a global address; if positive, saves it locally, calls two subroutines passing its address, compares the saved value against a returned result, optionally calls another subroutine with the original value, then copies two longs from a source table to the destination structure in a loop of 2 iterations before returning.
- `process_second_structure_entry`: Tests a long at a different global address; if positive, saves it locally, calls two subroutines passing its address, compares the saved value against a returned result, optionally calls another subroutine with the original value, then copies two longs from a second source table to the destination structure in a loop of 2 iterations before returning.
- `execute_handler_and_set_status`: Pushes a pointer loaded from an absolute address and a pointer from offset 8 of the frame in a6 onto the stack, calls another routine with these two arguments, then tests a word at a fixed global memory location and stores 1 or 0 into d5 based on whether it is nonzero.
- `clear_global_byte_duplicate`: Loads zero into d5 and stores that byte to the same fixed global memory address as R1, then removes the stack frame from a6 and returns; identical code serving as a second entry point to the same operation.
- `execute_handler_and_set_status_via_1086`: Pushes a word from offset 12 of the structure in a6 onto the stack, calls another routine with that word and a pointer from offset 8 of the structure, then tests a word at a fixed global memory location and stores 1 or 0 into a global byte based on the result.
- `read_input_and_store_word_result`: Calls another routine with a buffer pointer from offset -20 of the frame.
- `read_input_and_store_word_result_2`: Identical logic to another routine: calls a setup routine with a buffer at offset -20, checks a global byte, calls a parsing routine with length 10 if the byte is non-zero, stores the status back, and writes the resulting word from offset -24 through a pointer at offset 8 of the structure in a6.
- `frag_link_pea_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 6 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies 10 to the stack, then calls another routine, then adds 2 to a7, then removes the stack frame held in a6, then returns.
- `execute_handler_and_set_status_2`: Pushes a word from offset 12 of the structure in a6 onto the stack, calls another routine with a pointer from offset 8 of the structure and the pushed word as arguments, then tests a global word: if it is zero stores 1 in a global byte, otherwise stores 0 in that same global byte.
- `format_signed_wait_message`: Reads a signed word at offset 10 of the structure in a6; if negative, negates it and sign-extends to long, then pushes that value along with the word at offset 8, decimal 10, decimal 32, and a zero byte onto the stack.
- `invoke_format_and_display_routines`: Pushes a zero byte and a buffer pointer from offset -20 of the frame onto the stack, calls a formatting routine with a length of 19, then pushes the same buffer and length onto the stack and calls another routine.
- `format_with_width_ten_parameter`: Reads two words from offsets 8 and 10 of the frame in a6 as parameters, pushes them along with constants (width 10, space character 32, zero byte) onto the stack, calls a formatting routine with a buffer at offset -20 and length 19, then calls another routine with the same buffer and length before returning.
- `format_with_width_eight_parameter`: Reads two words from offsets 8 and 10 of the frame in a6 as parameters, pushes them along with constants (width 8, space character 32, zero byte) onto the stack, calls a formatting routine with a buffer at offset -20 and length 19, then calls another routine with the same buffer and length before returning.
- `format_and_display_wait_message`: Reads a word at offset 8 and a word at offset 10 of the structure in a6, pushes them along with constants (decimal 16, decimal 32, zero, decimal 19) and a pointer to a local 20-byte buffer onto the stack, then calls a formatting routine.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code.
- `initialize_display_resources`: Checks a global longword at offset 84 in absolute memory; if zero, calls another routine with a string pointer and stores the returned handle.
- `frag_jmp_16`: Short code fragment that jumps to another point in the code.
- `display_ready_prompt_sequence`: Calls a setup routine with d0 cleared, creates a stack frame in a6, calls another routine, then pushes the value 41 onto the stack along with a pointer to a text string and calls a display routine, followed by pushing 9 with a second text pointer and calling another output routine.

### Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:echo

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer, comparing each entry's field at offset 4 (scaled by 4) against a running maximum initialized to 149.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:0.tec

- `initialize_and_decrypt_resources_2`: Allocates memory via Exec, opens a library, loads a file from disk, then decrypts the loaded data using a multi-step arithmetic transformation involving XOR, multiplication, and subtraction with rotating constants.
- `update_copper_list_color_registers`: Checks bit 5 of the interrupt request register to confirm a vertical blank, then calls a bitplane copy routine three times with different source pointers from global variables and plane indices 2, 1, and 0.
- `initialize_and_decrypt_resources`: Allocates memory, opens a library, and loads a file from disk.
- `open_library_and_call_repeatedly`: Opens a library by name and then calls a routine at offset -270 from the returned library pointer fifty times in a loop controlled by a counter in d7.
- `copy_nested_bitplane_data`: Uses nested loops to copy word data between two memory regions, computing source and destination addresses with bit manipulation and stride offsets.
- `double_word_table_and_store_globals`: Loops sixteen times reading consecutive words from a source table, doubling each value, and storing it into a destination table at four-byte intervals.
- `frag_movea_move_dbra_rts`: Short code fragment that copies 12106 to a0, then copies a fixed memory address to a1, then copies 7999 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.

### Total Eclipse v1.0 (1989)(Spotlight)(US)[h ESI].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block`: Clears a block of memory by writing zero to a series of words.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `filter_and_copy_conditional_bytes`: Iterates over 103 entries in a byte table, checking each for zero and testing bit 7 of the preceding byte.
- `clear_memory_range`: Fills a range of 111 words starting at a specific memory address with zeros.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a fixed memory address, then returns.
- `read_mouse_port_for_scroll_position`: Reads the joystick/mouse data register, compares it with a stored previous value, and if changed computes horizontal and vertical deltas from the low and high bytes.
- `clamp_and_adjust_scroll_values`: Clamps a global value at offset 300 to a maximum of 314, then computes a difference from two register values shifted right by eight bits and subtracts half that difference from a second global.
- `frag_cmpi_bls_move_movem_rts`: Short code fragment that compares a fixed memory address with 196, then branches if the comparison was lower or same (unsigned), then copies 196 to a fixed memory address, then restores saved registers from the stack, then returns.
- `process_joystick_input`: Reads the joystick data register, performs bitwise operations to determine direction, writes specific bytes to a buffer pointed to by a2, increments a global counter, and updates several other global variables based on the CIAA fire button status.
- `frag_addi_jmp`: Short code fragment that adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_addi_jmp_2`: Short code fragment that adds 1 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_task_and_free_old_memory`: Sets up a stack pointer, saves parameters into global variables, calls two initialization subroutines, then checks a flag at offset 90e9c.
