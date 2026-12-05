# Game 1560 (monkey island 2 - le chuck's revenge (1992)(lucasarts)(fr)): code recovery summary

## Functions (part 2 of 2)

### Monkey Island 2 - Le Chuck's Revenge (1992)(LucasArts)(Fr)(Disk 01 of 11).adf:monkey2
(continued)

- `absolutize_signed_integer`: The routine receives a signed integer in a register, negates it when it is negative, and returns the absolute value.
- `manage_memory_blocks`: The routine manages a linked list of memory blocks by inserting a new block into a sorted position based on its address and size.
- `iterate_callback_list_2`: Traverses a linked list of pointers, checking specific bits in a byte at an offset within each entry and comparing two values, then conditionally calls another routine.
- `execute_callback_and_return`: Checks a global flag to execute a callback routine, then calls a function via a pointer from a table and updates a global variable with the result or a constant value.
- `seek_and_adjust_offset`: Executes a callback routine, calls a function via a pointer from a table, and performs arithmetic on a parameter based on the returned value and a third parameter.
- `execute_conditional_dos_close`: Checks a value at an offset from a pointer, calls another routine if non-zero, and then calls a function from a library structure.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `calculate_fixed_point_division`: Performs signed 32-bit fixed-point division by normalizing the divisor and calculating the quotient and remainder through bit shifts and multiplications.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `validate_index_and_offset`: Checks if a provided index is within a specific range and if a value at a calculated table offset is non-zero.
- `execute_callback_list`: Checks a bitmask and a function pointer in a global structure, then executes that function and clears the pointer if it was non-zero.
- `call_execute_callback_list`: Call stub: calls execute_callback_list, then returns to its own caller.
- `handle_recursive_undefined`: Returns a zero word when its integer parameter is zero, otherwise calls another routine with the parameter, passes the result to a second routine along with a stack slot, and returns the word stored in that slot.
- `execute_indirect_function`: Loads a function pointer from a global variable with a specific offset and executes it.
- `execute_indirect_function_offset`: Loads a function pointer from a global variable using a different offset and executes it.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.

### Monkey Island 2 - Le Chuck's Revenge (1992)(LucasArts)(Fr)(Disk 01 of 11).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
