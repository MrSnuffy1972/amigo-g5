# Game 2316 (king's quest i - quest for the crown (1990)(sierra)(disk 1 of 4)[cr skr][a]): code recovery summary

## Functions (part 3 of 3)

### King's Quest I - Quest for the Crown (1990)(Sierra)(Disk 1 of 4)[cr SKR][a].adf:kq1
(continued)

- `increment_and_compare_value_2`: Increments a 16-bit value at offset -6 of a structure in a5, moves a value from offset -14 of the structure into d0, decrements the value at offset -14, compares d0 to a value at offset -16, and branches based on the result or otherwise branches to another location.
- `execute_parameter_parsing_with_d4`: Pushes the word in d4 onto the stack, calls a routine at the address in a2, and compares the result in d0 to 65535.
- `increment_and_branch_2`: Increments a 16-bit value at a negative offset from a5 and branches to another location.
- `branch_with_offset_value`: Loads a 16-bit word from an offset of negative 6 from a5 into d0 and branches to another routine.
- `perform_signed_division_2`: The routine reads two signed inputs, flips the sign flag based on their signs, calls another routine and optionally negates its result, then combines that result with the second input into a 32-bit value.
- `prepare_signed_division_2`: Clears d4, checks the sign of d0 and d1, negates them if they are negative, increments d4 if d0 was negative, and then calls another routine before moving d1 into d0 and branching.
- `call_and_return_concatenated_2`: The routine calls another routine and returns a 64-bit value formed by concatenating the original D1 contents with the value left in D1 by the call.
- `recursive_call_4`: The routine calls another routine and then returns.
- `swap_and_rotate_words_2_2`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtract.
- `swap_and_rotate_words_2`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `execute_handler_routine`: A routine with 19 instructions that calls check_and_set_constant and check_bit_and_call.
- `check_and_set_constant`: Checks if the 16-bit value at offset 4 of a2 masked with 3 is non-zero; otherwise it writes 5 to a global variable and sets d0 to 255 before branching.
- `perform_io_operation`: Calls another routine with three arguments and, if the result is negative one, calls a second routine to store a value into a global variable before returning negative one.
- `move_and_branch_3`: Moves the contents of d5 to d0 and branches to another location.
- `check_bit_and_call`: Calls another routine with two arguments and, if the 12th bit of the result is set, checks a global word and either returns the result or calls another routine before returning zero.
- `call_and_clear_d0`: Calls a routine and then sets d0 to zero before branching to another location.
- `chain_result_to_output`: Passes the result of a function call to a write wrapper followed by an output wrapper.
- `process_scripted_event_2`: Checks a pointer stored in a structure at an offset from a register and invokes the function it points to if non-null, then calls another routine.
- `process_scripted_event`: The routine checks a set of flags stored in a structure pointed to by a4 and conditionally calls other routines with values taken from that structure, updates a pointer field from the structure, and optionally invokes a supervisor-mode callback and a global function pointer.
- `process_scripted_event_3`: Tests two long values in a global structure, performs conditional operations based on word values, calls library functions with parameters from the structure, and manages stack space before returning.
- `restore_stack_and_return`: Moves the value at the top of the stack into register d4, unlinks a5, and returns.
- `process_file_handle`: Checks if an index is valid within a range and if a pointer in a table is non-zero, then either calls another routine with the value at that pointer or sets the pointer to zero, finally returning a status.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_current_dir_4`: Performs an indirect jump to a function address retrieved from a global variable and an offset.
- `call_current_dir_2`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_delete_file_2`: Wrapper that calls the dos library function DeleteFile and returns its result to the caller.
- `call_dup_lock`: Wrapper that calls the dos library function DupLock and returns its result to the caller.
- `call_examine_2`: Wrapper that calls the dos library function Examine and returns its result to the caller.
- `call_input_2`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_io_err`: Wrapper that calls the dos library function IoErr and returns its result to the caller.
- `call_load_seg_2`: Wrapper that calls the dos library function LoadSeg and returns its result to the caller.
- `execute_indirect_function_call`: Performs an indirect jump to a function address retrieved from a nested pointer structure located via an offset from a value in a register.
- `call_lock_2`: Wrapper that calls the dos library function Lock and returns its result to the caller.
- `call_open_2`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output_2`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_seek_2`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `execute_indirect_jump`: Performs an indirect jump to a location determined by an offset from a pointer stored in a global variable.
- `call_un_lock_2`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_write_2`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_108_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `jump_to_indirect_address`: Performs an indirect jump to an address stored at a location calculated from a global variable and a constant offset.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `jump_to_indirect_address_2`: Performs a jump to an address stored at a location calculated by adding a negative offset to a value in a register, then adding a negative offset to the resulting pointer.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_function`: Loads a library base from a global variable and calls the library function at offset minus 294 from that base.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_function_2`: Loads a library base from a global variable and calls the library function at offset minus 210 from that base.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_function_3`: Loads a library base from a global variable and calls the library function at offset minus 372 from that base.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_function_4`: Loads a library base from a global variable and calls the library function at offset minus 552 from that base.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_378_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_function_5`: Loads a library base from a global variable and calls the library function at offset minus 384 from that base.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_78_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.

### King's Quest I - Quest for the Crown (1990)(Sierra)(Disk 1 of 4)[cr SKR][a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_9`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `restore_registers_and_return_3`: Discards one stack longword, stores a fixed pointer in memory, restores d2 through d7 and a2 through a6, then returns.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_entry`: Invokes another routine and checks the zero flag.
- `open_dos_library`: Calls the exec library function OldOpenLibrary to load dos.library and stores the resulting library handle in a global variable.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### SkidRow#unpacked

- `call_library_entry_2`: Calls one routine and, if the zero flag is clear, calls a second routine and then jumps through a function pointer taken from a global table.
- `open_dos_library_2`: Calls the exec library function OldOpenLibrary to load dos.library and stores the resulting library handle in a global variable.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output_3`: Wrapper that calls the dos library function Output and returns its result to the caller.
