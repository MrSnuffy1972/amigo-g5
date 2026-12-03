# Game 1559 (monkey island 2 - le chuck's revenge (1992)(lucasarts)(disk 01 of 11)[cr dtc][a]): code recovery summary

## Functions (part 2 of 2)

### Monkey Island 2 - Le Chuck's Revenge (1992)(LucasArts)(Disk 01 of 11)[cr DTC][a].adf:monkey2
(continued)

- `parse_numeric_string`: Parses a string of characters into a signed integer and returns the number of characters processed.
- `increment_and_store_pointer`: Increments a 16-bit value at a specific offset in a global structure and stores a byte from a parameter into the location pointed to by another global offset.
- `format_and_store_string`: Parses a format string and stores a value into a location pointed to by a parameter while updating a global structure.
- `store_registers_to_pointer`: The routine copies the contents of D1, D2, D3, D4, D5, D6, D7, A1, A2, A3, A4, A5, A6 and the value from the stack into successive entries of the pointer passed in A0, and then returns.
- `set_first_element_and_return_concat`: The routine reads a field from the second argument, forces a zero value to one, stores the first word of the first argument into an element of the first argument, and returns a 32-bit value formed by concatenating the adjusted field with the read word.
- `insert_into_sorted_list`: The routine manages a linked list by inserting a new node with a specific size into a sorted memory structure, updating global tracking variables for memory usage.
- `copy_memory_block_4`: The routine copies a block of bytes from one memory area to another using a count argument, handling overlapping source and destination by copying backwards when the source address is at or before the destination address, otherwise copying forwards.
- `free_linked_list_elements`: The routine traverses a linked list and calls a function pointer for each element to free the memory before clearing the list head and tail pointers.
- `traverse_and_update_linked_list`: Checks a global pointer for a non-zero value, calls another routine with the pointer and its contents, and clears the global pointer.
- `traverse_resource_tree`: Recursively searches through a resource structure by checking a bitmask and calling a function through a pointer.
- `allocate_and_link_node`: The routine allocates memory for a new node, initializes its fields, and inserts it into several global linked lists.
- `absolutize_signed_integer`: The routine receives a signed integer in a register, negates it when it is negative, and returns the absolute value.
- `manage_sorted_memory_list`: Navigates a sorted linked list to find or insert a memory block of a specific size, potentially allocating new nodes if a match is not found.
- `traverse_resource_tree_recursive`: Recursively traverses a linked list of resource structures by checking specific bitmask flags and comparing two short integer values within each entry.
- `execute_resource_callback`: Recursively checks a bitmask and executes a function through a pointer stored in a global structure.
- `seek_resource_data`: Recursively checks a bitmask and executes a function through a pointer in a global structure.
- `close_resource_and_call_function`: Checks a global variable to decide whether to call another routine, then calls a function through a pointer located in a structure.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `calculate_fixed_point_division`: Performs a division of two values using a normalized fixed-point method, handling sign and scaling.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method and returns a 64-bit result.
- `validate_index_and_fetch_pointer`: Checks if a provided index is within specific bounds and if a corresponding value in a table is non-zero.
- `process_resource_list`: Checks a bitmask and calls a function through a pointer in a global structure, potentially clearing that pointer and recursing.
- `call_process_resource_list`: Call stub: calls process_resource_list, then returns to its own caller.
- `handle_recursive_undefined`: Returns a zero word when its integer parameter is zero, otherwise calls another routine with the parameter, passes the result to a second routine along with a stack slot, and returns the word stored in that slot.
- `execute_indirect_function`: Loads a function pointer from a global variable and jumps to it.
- `call_indirect_function_6`: Performs an indirect call to a function located at an offset from a global variable.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.

### Monkey Island 2 - Le Chuck's Revenge (1992)(LucasArts)(Disk 01 of 11)[cr DTC][a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
