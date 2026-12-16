# Game 2329 (king's quest ii - romancing the throne (1987)(sierra)): code recovery summary

## Functions (part 4 of 4)

### Say
(continued)

- `process_string_and_invoke_handler`: Calls a routine with a pointer and a length, then enters a loop that calls another routine with a pointer, calls a routine with a pointer to a global variable, and calls another routine with a pointer to check a bit; if a bit is set, it calls a routine with a masked value and a certain constant, otherwise it calls a routine with a pointer and then clears a global variable.
- `execute_sequence_of_callbacks`: Checks several global variables and, if they are nonzero, calls the corresponding routine or calls a routine with a global variable and a constant.
- `handle_string_characters`: Checks a character in a string and, depending on its value, updates a global variable, calls another routine, or increments a global counter and loops through a string.
- `conditionally_invoke_string_handler`: Checks global flags and, if certain conditions are met, calls a routine with a string pointer or calls a routine with a pointer and a length-calculated value.
- `evaluate_string_condition`: Checks a series of global flags and, if certain conditions are met, calls a routine to calculate a string length, calls a library function to reschedule, and calls another library function using a base address from a global variable, otherwise it returns immediately.
- `traverse_string_with_recursion`: Recursively calls itself to traverse a string, and if a certain value is returned, it calls another routine to fetch a pointer and then loops through that string, skipping hyphens and calling another routine, before calling itself again.
- `pass_params_to_subroutine_3`: Calls another routine with a global value, its parameter and the address of an eight-byte stack slot.
- `call_library_vector_294_17`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_306_10`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_330_10`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_414_19`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444_11`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450_11`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456_9`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_552_20`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_210_23`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_396_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `update_pointer_chain_node_5`: Stores the address of a pointer argument into its own memory location, increments that stored address by four, clears the following word, and stores the original pointer address in the subsequent word before returning.
- `copy_string_until_null`: Copies bytes from a source pointer to a destination pointer in a loop until a null terminator is encountered, then returns the destination pointer.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `compare_two_strings_byte_by_byte`: Increments both pointers a0 and a1 by one, then enters a loop that reads a byte from each string, sign-extends it, and compares them.
- `frag_move_ext_cmp_ble_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then sign-extends d0 (2 times in a row), then compares d0 with d1, then branches if the comparison was less or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_24`: Returns the constant an address in d0 to the caller without any other effect.
- `copy_string_after_skip`: Skips any bytes in a source string until a null terminator is found, then copies bytes from a second source pointer to the end of that string until a null terminator is encountered.
- `calculate_string_length_3`: Calculates the length of a string by finding the distance between the start of the string and the null terminator.
- `setup_branch_target`: Pushes a 32-bit value from a register onto the stack, loads a 32-bit pointer from an offset of the stack pointer into a register, clears a register, and branches to another location.
- `validate_numeric_string_3`: Advances through a string, returning immediately if a null terminator is found, breaking out of the loop if a character is below '0', and returning if a character is above '9'.
- `call_library_vector_78_16`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90_14`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96_14`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `copy_string_with_bounds_check`: Loops to call another routine and copies the returned byte to a buffer pointed to by a global variable, continuing until a specific byte or a certain buffer length or a certain value is encountered, then null-terminates the buffer and returns.
- `get_next_byte_with_bounds_check`: Checks if a certain value is less than or equal to another, calls a library function, and if the result is at least one, increments a global counter and returns the byte from a pointer-offset or returns a certain value otherwise.
- `call_library_vector_30_9`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_9`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_to_pointer_3`: Stores the byte from register d0 into the memory location pointed to by a register and increments that pointer.

### King's Quest II - Romancing the Throne (1987)(Sierra).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_loop`: Sets certain registers to specific values, calls a library function, and then enters an infinite loop.
- `return_constant_20`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_movem_rts`: Short code fragment that adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
