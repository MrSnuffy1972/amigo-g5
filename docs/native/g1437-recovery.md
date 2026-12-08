# Game 1437 (super huey (1987)(cosmi)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01437). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 718 of 718 named (120 author symbols), 718 of 718 described (183 by rule, 514 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1507 of 1507 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14361 of 14489 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 340407 |
| code | 54250 |
| data | 85975 |
| padding | 3208 |
| unused | 417280 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 188 | 2 |
| setfont | 23 | 877 | 39 |
| cls | 3 | 19 | 1 |
| border | 3 | 1800 | 114 |
| Super Huey (1987)(Cosmi).adf:title | 45 | 2716 | 64 |
| 8 | 1 | 2 | 1 |
| Super Huey (1987)(Cosmi).adf:superhuey | 69 | 7885 | 414 |
| diskfont.library | 15 | 1040 | 76 |
| Super Huey (1987)(Cosmi).adf:sh | 8 | 58 | 6 |
| Super Huey (1987)(Cosmi).adf:bootblock | 1 | 10 | 1 |

## Cases handled

- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 49 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 47 immediate, 1 displacement, 1 operand

## Cracktros (kept, not protection)

- none

## Copy protection found

- `reset_global_and_render` (superhuey): Sets a global variable to zero and calls a routine that performs a bitmap blit or similar operation using a pointer to that global variable. Kind: loader-only protection/sabotage path. Pass path: the routine executes without triggering a crash or jump to a failure routine, allowing the subsequent code to proceed.

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_and_branch`: Moves a longword from one register to another and then performs a relative branch.

### setfont

- `startup`: Initializes the DOS environment and parses command-line arguments into a buffer to identify font-related flags.
- `_exit`: Updates a stack pointer, calls a function pointer from a global offset, and conditionally calls two other function pointers from a global library structure.
- `waitmsg`: Calls two library function pointers located at fixed negative offsets from a base register.
- `openDOS`: Clears a longword in memory, loads a pointer, and calls a library function with a constant, then stores the result and branches or returns.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `_Output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `_Exit`: Library stub: loads its arguments and the dos library base, calls Exit and returns its result to the caller.
- `initialize_system_resources`: Opens three libraries and a device, allocates a signal, and finds a task to check for a specific character.
- `release_system_resources`: Closes a device, frees a signal, and closes three previously opened libraries if they are not null.
- `allocate_string_structure`: Allocates a block of memory, determines a string length, and copies a string or a buffer into a new memory block containing a pointer and a size.
- `free_string_structure`: Recursively frees a pointer or a pointer to a pointer, and then frees a fixed-size block of memory.
- `allocate_memory_blocks`: Allocates two blocks of memory and initializes certain fields in the first block with pointers and a constant.
- `process_port_message`: Retrieves a value from a structure, allocates memory, performs a message operation, waits for a port, and then frees two memory blocks before returning a value.
- `open_font_resources`: Attempts to open a disk font and, if that fails, attempts to open a standard font.
- `parse_font_command_arguments`: Parses command-line arguments to detect font type flags (T, S, or W) and executes corresponding font loading or setting logic.
- `_L3`: Calls another routine with a global value, a parameter, and the address of an eight-byte stack slot.
- `_SetFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `_OpenFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_CloseFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `compare_memory_buffers`: Compares two buffers byte by byte, returning a specific value if a mismatch or an empty buffer is detected.
- `_AllocMem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `_FreeMem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `_FindTask`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `_AllocSignal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `_FreeSignal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `_PutMsg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `_WaitPort`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `_CloseLibrary`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `_OpenDevice`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `_CloseDevice`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `_OpenLibrary`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `find_string_length`: Iterates through a null-terminated string to calculate its length.
- `_OpenDiskFont`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `copy_string_buffer`: Copies a null-terminated string from a source buffer to a destination buffer.
- `copy_string_to_end`: Finds the end of a string and then copies a second string to that location.
- `parse_integer_string`: Parses a string containing a signed integer, skipping any leading spaces and handling a minus sign.
- `__doprnt`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `stuffChar`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### cls

- `initialize_library_resources`: Accesses a global variable and calls several library functions using offsets from a library base pointer.

### border

- `initialize_memory_and_dispatch_logic`: Clears a block of memory, updates a global variable, and conditionally calls a routine or a function pointer based on a bitmask check and a return value.
- `initialise_border_state`: Clears eight longwords of state and calls library vectors or other routines depending on certain flags or return values.
- `check_intuition_library_and_report`: Checks for the presence of a version string and the intuition library name, then performs seven routine calls.
- `call_present_resource_routines`: Calls routines only for resources that are present, checking a stored pointer and a status byte first.
- `setup_console_device_request`: Calls library vector functions and routines in sequence, referencing the console device text.
- `configure_border_structure_fields`: This routine sets pointers and flag bits in a structure using a library vector call and a text reference to Border, finishing with routine calls.
- `move_stack_and_register_data`: Restores a value from the stack to a register and moves a value from a register-offset-indexed address to a new destination.
- `call_border_routines_with_coordinates`: Computes four offsets from stored structure fields and calls routines with those coordinates.
- `store_and_parse_string`: This routine stores a parameter into a memory location and calls a routine that parses a format string using a stack-based argument.
- `store_parameter_and_call_routine`: Stores its first parameter in a stored field, then calls a routine with a second parameter and a stack address.
- `do_nothing`: the routine is empty and performs no operations before returning.
- `initialize_window_structure_2`: Initializes a window structure by calling library functions, updating pointers, and performing string parsing or hardware-related updates.
- `tiny_move`: Small routine of 1 instruction that copies d0 to d5.
- `parse_string_tokens`: Parses a string to extract or skip whitespace and handle quoted or unquoted text segments.
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to d0.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `initialize_register_value`: Loads a specific constant into a register and branches to another address.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `compare_two_byte_strings`: Compares two byte strings byte by byte and returns a value indicating their lexicographical order.
- `copy_string_to_buffer`: Copies bytes from a source pointer to a destination pointer until a zero byte is encountered, including the terminator.
- `initialize_window_structure`: Calls several library functions to open or close resources, updates a global variable, and populates a structure with pointers or values from a library or a window.
- `move_register_to_register`: Copies the contents of one register to another register.
- `call_and_terminate_buffer`: This routine stores a parameter as a pointer, calls a routine with a second parameter and a stack address, and then writes a zero byte to the stored pointer.
- `call_terminate_buffer_return_word`: Stores a pointer from a register, increments a global counter, writes a zero byte to the pointer, and returns a value.
- `parse_format_string_and_copy`: Parses a format string and copies a byte from a table into a destination pointed to by a global pointer.
- `call_with_stack_argument_list`: Calls a routine with its format argument and the address of its stack argument list, then returns a 64-bit value formed by concatenating the original d1 contents with the value left in d1 by the called routine.
- `parse_printf_string`: Parses a format string to process or substitute printf-style format specifiers with arguments from a stack.
- `perform_signed_division`: The routine reads two signed inputs, flips the sign flag based on their signs, calls another routine and optionally negates its result, then combines that result with the second input into a 32-bit value.
- `normalize_coordinates`: Processes two signed 32-bit values by taking their absolute values and incrementing a counter when the first value is negative, then returns the absolute value of the second value.
- `call_and_return_concatenated`: The routine calls another routine and returns a 64-bit value formed by concatenating the original D1 contents with the value left in D1 by the call.
- `recursive_call`: The routine calls another routine and then returns.
- `perform_32bit_division`: Calculates the quotient and remainder of a 32-bit integer division using registers.
- `compute_string_length`: Walks forward through a zero-terminated byte string and returns the number of bytes before the terminator.
- `compute_string_length_2`: Walks forward through a zero-terminated byte string and returns its length, excluding the terminator, without modifying memory.
- `unnamed_routine_r5`: This routine contains 21 instructions and performs a relative branch to a specific address.
- `branch_to_target`: Performs a relative branch to a specific address.
- `unnamed_routine_r3`: This routine contains 15 instructions and calls another routine that increments a value through a pointer and copies a byte from a table.
- `increment_and_copy_byte`: Increments a value through a pointer, copies a byte from a table, and then clears the lower byte of a register.
- `apply_routine_to_record_table`: Steps through a fixed table of 22-byte records from its first entry up to its end, calling another routine once for each record's address.
- `check_pointer_and_set_zero`: Checks if a pointer or a value at a pointer is zero, and if so, sets a register to a certain value; otherwise, it sets a register to a different constant.
- `traverse_and_clear_list`: This routine recursively traverses a list or tree, performing bitwise checks on a flag, and clears certain fields in a structure upon completion.
- `check_border_bit`: Checks a bit in a structure and, if certain conditions are met, clears a memory area and updates a pointer.
- `update_border_structure`: This routine checks a bit in a structure and, if certain conditions or values are met, clears a memory area, updates a pointer, and writes a byte from a global variable to a memory location.
- `check_pointer_and_clear_memory`: Checks if a word in a structure is certain value, then clears a longword in a memory area and clears a bit in a global variable if a certain condition is met.
- `update_pointer_and_flags`: Checks a value in a structure and either calls another routine or updates a pointer, modifies a bit in a global variable, and copies a byte from a table to a new location.
- `update_pointer_and_set_bit`: Updates a pointer, increments it, modifies a bit in a byte at an offset, and copies a byte from a table to a new location.
- `search_and_clear_memory`: Iterates through memory checking if a byte at an offset is zero, and if so, clears three consecutive longwords and returns a pointer.
- `branch_to_target_2`: Performs a relative branch to a different address.
- `clear_memory_range`: Clears three consecutive longwords in memory and then branches to another address.
- `update_structure_flags`: This routine updates a structure or table with a status or pointer, setting specific bit flags depending on the result of a previous routine.
- `validate_and_set_flag`: This routine writes a value to a table, sets a bit in a table, loads a value from a pointer, extends it, pushes it to the stack, calls another routine, and then conditionally sets a bit in a table based on the result.
- `setup_stack_and_load_pointer`: Pushes registers onto the stack and loads a pointer from a global variable into a register.
- `free_list_nodes_from_pointer`: Releases each node of a singly linked list starting at the node in the address register and stopping after the node whose link is empty, using each node's stored size plus eight, then clears the global head pointer.
- `update_linked_list_node`: Writes a routine address to a memory location, calls a library function, and if the result is non-null, updates a pointer and a value in a list structure.
- `copy_and_increment_pointer`: Copies a longword from a pointer, updates a pointer, and increments a register before branching.
- `forward_parameter_field`: The routine forwards the second field of its parameter structure to another routine and then returns.
- `prepare_stack_and_load_pointer`: This routine creates a stack frame, saves registers to the stack, clears a register, loads a pointer from a memory offset, and then branches to a new location.
- `check_pointer_range`: Compares a pointer or address against a value and, if not equal, loads a new pointer from memory and checks if it is non-zero before restoring registers and returning.
- `move_and_branch_register`: Moves the contents of a register to another register and performs a conditional branch or a direct move from a pointer-based address.
- `push_registers_and_call_function`: Pushes a pointer and a register onto the stack, calls a library function, and then cleans up the stack.
- `validate_table_index`: Checks if a provided index is within the bounds of a table and if the corresponding table entry is non-zero, otherwise sets a global variable to a specific value and returns a failure code.
- `multiply_and_branch_on_table_entry`: multiplies a word from a global variable by a constant, uses the result as an offset into a table of pointers to push a pointer onto the stack, and calls another routine before branching or setting a register based on the multiplied value.
- `zero_d0_and_branch`: Clears register d0 and performs a short branch to another routine.
- `execute_and_store_error`: Sets up a stack frame, calls a routine, and if the result is not certain, calls another routine and stores a value in a global variable before returning.
- `clear_register_and_branch`: Sets a register to zero and performs a relative branch.
- `update_status_with_library_check`: Calls a library function and checks a value in a structure, potentially calling another routine and writing a constant to a global variable if certain bits are not set.
- `update_global_status`: Checks a bitmask or certain bits of a value from a pointer, and if certain bits are not set, writes a constant to a global variable.
- `call_library_and_store_result`: Calls a routine with certain arguments and, if the return value is certain, calls another routine and stores its result in a global variable.
- `copy_register_and_branch`: Copies the contents of one register to another and performs a relative branch.
- `check_library_request`: This routine calls a library vector function and checks a short value in a structure, potentially calling another routine if a condition is met.
- `call_text_and_branch`: Calls a routine that writes a text fragment and then executes a hook, clears a register, and branches to another routine.
- `write_fixed_text_then_callback`: Obtains an output handle, writes a four-byte text fragment from a fixed address via DOS calls, and then executes a conditional function.
- `run_optional_hook_then_finish`: Checks if a global hook pointer is non-zero, calls that hook if present, and then calls another routine.
- `release_all_resource_tables`: Iterates through a table of pointers to free or process resource entries, executes an optional global hook, and subsequently frees or processes additional buffers or pointer-linked structures.
- `tiny_move_unlk_rts`: Small routine of 3 instructions that copies (a7)+ to d4, then removes the stack frame held in a5, then returns.
- `validate_and_traverse_list_node`: Checks if a provided index or pointer or a table or a range or a null pointer or a certain bit, and if valid, recursively calls itself with a pointer-based value and clears the entry or sets a global error status.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `call_delete_file`: Wrapper that calls the dos library function DeleteFile and returns its result to the caller.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_io_err`: Wrapper that calls the dos library function IoErr and returns its result to the caller.
- `call_is_interactive`: Wrapper that calls the dos library function IsInteractive and returns its result to the caller.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_function_414`: Calls a library function using an offset from a global library base pointer.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `execute_indirect_library_function`: loads a function pointer from a table or structure and executes it via an indirect call.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `execute_indirect_library_function_2`: loads a function pointer from a table located at an offset from a global variable and executes it.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_function`: Loads a library base from a global variable and calls a function at a specific offset.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `execute_indirect_library_function_3`: loads a function pointer from a table or structure offset and executes it via an indirect call.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `execute_indirect_library_function_4`: loads a function pointer from a table or structure offset and executes it.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_288`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.

### Super Huey (1987)(Cosmi).adf:title

- `initialize_program_globals`: This routine initializes a global variable with a value and sets another global variable to a constant before calling another routine.
- `return_input_parameter`: Returns the value passed in a register.
- `initialize_graphics_subsystem_3`: Opens two libraries, opens a window, sets a pointer, and then closes the window and libraries while setting a global variable to a constant value.
- `_SetIntVector`: Library stub: loads its arguments and the exec library base, calls SetIntVector and returns its result to the caller.
- `_AllocMem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `_FreeMem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `_CloseLibrary`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `_OpenLibrary`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `_CloseWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_OpenWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_SetPointer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `initialize_graphics_structures`: Initializes views, bitmapped graphics, and copper lists, allocates memory for various structures, and clears raster areas using a loop.
- `free_graphics_resources`: Iterates through a table to free raster data and then frees several lists and memory blocks.
- `allocate_raster_buffers`: Iterates through a table to allocate multiple raster-based memory buffers or or any associated structures, calculating buffer sizes based on existing table entries.
- `reset_struct_members`: If a certain value in a structure is below a threshold, it clears two members and writes a constant to a location pointed to by a third member.
- `decrement_and_initialize_globals`: Decrements a value from a structure and, if the result is zero, clears a structure field and updates three global variables.
- `reset_structure_and_global`: Decrements a value from a structure and, if the result is zero, clears a global variable and a structure member.
- `allocate_raster_buffers_3`: Iterates through a table to allocate multiple raster-based memory buffers of varying sizes, including buffers scaled by a factor of five and or a bit-shift, and subsequently initializes a secondary structure with pointers to these buffers and associated metadata.
- `reset_structure_with_globals`: If a value in a structure is less than one hundred, it clears several fields, updates two global variables, and writes a specific byte to a location pointed to by another field.
- `initialize_structure_data`: Checks a value in a structure and, if it exceeds a threshold, populates the structure with several constant words and a function pointer.
- `set_function_pointer_2`: Checks if a global variable is below a certain threshold, and if so, stores a routine address into a structure and sets a global flag.
- `set_function_pointer`: If a certain global variable is below a certain threshold, stores a routine address into a structure and sets a global flag to one.
- `clear_struct_and_set_flag`: Checks a global variable against a threshold and, if met, clears several consecutive fields within a structure and updates another global variable before calling another routine.
- `clear_global_on_condition`: Checks if a value in a structure is less than two and, if so, clears a global variable.
- `reset_struct_and_set_globals_alt`: Decrements a value from a structure and, if the result is zero, clears a structure member and sets several global variables.
- `initialize_structure_fields`: Checks a value in a structure and, if it meets a certain condition, initializes several fields in that structure, sets a global variable, and assigns a routine pointer to a field.
- `initialize_sprite_objects`: Allocates raster memory for a set of nine objects and populates a table with their properties, including dimensions, coordinates, and pointers.
- `_AddBob`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `_DrawGList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `_InitGels`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `_InitMasks`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `_SortGList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 150 of that base, returning its result to the caller.
- `_AddAnimOb`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.
- `_Animate`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `_LoadRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `_InitRastPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_InitVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_MrgCop`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_MakeVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_LoadView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `_WaitTOF`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `_SetRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `_BltClear`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_ReadPixel`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `_WritePixel`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `_SetAPen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `_SetDrMd`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_InitView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `_AllocRaster`: Library stub: loads a library base from a global variable and calls the library function at offset minus 492 of that base, returning its result to the caller.
- `_FreeRaster`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `_FreeVPortCopLists`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `_FreeCprList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `configure_audio_hardware`: Sets specific values in several audio hardware registers and enables DMA and interrupts via the DMA and interrupt control registers.
- `update_memory_from_table`: Reads a value from a table, uses it as an offset, and copies data from that table to a destination memory location while incrementing a counter.
- `store_values_to_memory`: Stores certain constant values into a memory location relative to a pointer.
- `draw_pixel_data`: Sets a drawing mode and iterates through a list to set colors and write pixels based on coordinates.
- `wait_for_frames`: Executes a nested loop that waits for the top of frame a specific number of times.
- `set_rgb_colors`: Iterates through a buffer and uses the high nibbles of consecutive bytes to set RGB4 colors at a destination.
- `populate_buffer_via_nested_loops`: Executes nested loops to perform repeated calls to a string copying routine and a game event handler.
- `copy_string_with_lengths`: Copies data from a source to a destination, handling variable length segments based on signed byte values.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in the return register.
- `handle_game_event_2`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `set_register_to_zero`: Sets a register to zero using a series of or instructions.

### 8

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### Super Huey (1987)(Cosmi).adf:superhuey

- `initialize_string_copy`: Sets a global pointer to a specific address and copies a string to that location.
- `frag_move_movea_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies a fixed memory address to a7, then returns.
- `initialize_system_libraries`: Opens graphics and intuition libraries, creates a window, and calls several initialization routines for state, graphics, and interrupts.
- `initialize_device_interrupts`: Opens a device, performs I/O operations, and allocates memory to set up interrupt vectors for specific hardware lines.
- `send_io_request`: Updates a global variable with a value, stores a parameter into a global variable, and performs an I/O request using a port and a message.
- `initialize_graphics_subsystem_2`: Initializes a set of viewports, bitmapped areas, and raster ports, configures a color map, and sets up sprite pointers and bob (blitter object) structures.
- `_BltBitMap`: Calls a library routine located at an offset from a global base pointer and then returns.
- `_AddBob`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `_DrawGList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `_InitGels`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `_InitMasks`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `_SortGList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 150 of that base, returning its result to the caller.
- `_InitRastPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_InitVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_MrgCop`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_MakeVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_LoadView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `_SetRast`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `_AreaMove`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `_AreaDraw`: Library stub: loads a library base from a global variable and calls the library function at offset minus 258 of that base, returning its result to the caller.
- `_AreaEnd`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `_WaitTOF`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `_QBlit`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `_InitArea`: Library stub: loads a library base from a global variable and calls the library function at offset minus 282 of that base, returning its result to the caller.
- `_SetRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `_BltClear`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_ReadPixel`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `_WritePixel`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `_SetAPen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `_InitView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_VBeamPos`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `_GetSprite`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `_ChangeSprite`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `_OwnBlitter`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `_DisownBlitter`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `_InitTmpRas`: Library stub: loads a library base from a global variable and calls the library function at offset minus 468 of that base, returning its result to the caller.
- `_AllocRaster`: Library stub: loads a library base from a global variable and calls the library function at offset minus 492 of that base, returning its result to the caller.
- `_GetColorMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `blit_bitmaps_conditionally`: Checks specific bit flags and, if set, performs a series of bitmap blit operations using values derived from a global variable.
- `render_string_characters_2`: Checks a global variable and performs a bitmap blit if the value does not match itself, then recursively calls itself with modified parameters.
- `reset_global_and_render`: Sets a global variable to zero and calls a routine that performs a bitmap blit or similar operation using a pointer to that global variable.
- `render_single_pointer_target`: Sets a global variable to one and calls a routine that processes a pointer to that global variable.
- `render_dual_pointer_target`: Sets a global variable to two and calls a routine that processes a pointer to that global variable.
- `set_string_pointer_to_self`: Sets a global variable to a constant value and passes its address as both arguments to a routine that renders string characters.
- `render_string_text`: Calls a routine to render a string or bitmap if a global variable matches a certain value.
- `set_string_render_parameter`: sets a global variable to a constant value and calls a routine to render a string using that variable as a pointer or parameter.
- `initialize_string_render_state`: Sets a global variable to a constant value and invokes a routine to begin a recursive bitmap-blitting process or string rendering operation.
- `compare_string_pointers`: compares the contents of two memory locations or pointers.
- `initialize_string_render_parameter`: Sets a global variable to a constant value and passes its address and a zeroed register to a routine that performs recursive bitmap blitting or string rendering.
- `update_string_render_state`: Sets a global variable to a constant value and passes its address and a zeroed parameter to a routine that handles string rendering.
- `print_string_characters`: Iterates through a string or a table of pointers to render characters.
- `initialize_string_render_parameter_2`: Sets a global variable to a constant value and calls a routine to render a string using that variable as a pointer or parameter.
- `set_global_and_call_render`: Sets a global variable to a constant value and calls a routine using that variable's address as both a pointer and a data source.
- `render_string_char`: Passes a pointer to a global variable and itself to a routine that performs bitmap blitting.
- `initialize_string_parameter`: sets a global variable to a constant value and passes its address as both the source and destination pointer to a string rendering routine.
- `update_string_pointer`: updates a global variable or a memory location via a pointer using a constant value.
- `set_and_pass_pointer`: sets a global variable to a constant value and passes its address as both arguments to a routine that performs a recursive bitmap blit.
- `update_string_pointer_2`: updates a pointer or a global variable using a value passed via a register.
- `compare_pointer_values`: compares the contents of two memory locations and returns a result used to determine if a value has changed.
- `compare_pointer_values_2`: compares the contents of two memory locations and checks if they are equal.
- `update_global_pointer_2`: sets a global variable to a constant value and passes its address as both a source and destination pointer to a routine that performs a recursive bitmap blit.
- `set_string_render_parameter_2`: sets a global variable to a constant value and passes its address as both the source string pointer and the target buffer pointer to a character rendering routine.
- `set_string_pointer_and_render`: Sets a global variable to a specific value and calls a routine to render a string using that variable as both a pointer and a data source.
- `render_string_text_2`: Passes a pointer to a global variable and itself to a routine that renders string characters.
- `write_string_to_buffer`: Writes a specific byte value to a memory location and then passes that address as both a source and destination pointer to a string rendering routine.
- `update_string_parameter`: updates a global variable and passes its address as a pointer to a routine that processes string-related data or text-rendering parameters.
- `update_string_pointer_3`: updates a pointer or a value in memory using a provided address.
- `render_string_text_3`: Passes a null pointer and a pointer to a global variable to a routine that renders string characters.
- `initialize_string_render_state_2`: Sets a global variable to a fixed value and passes its address as both a source and destination pointer to a string rendering routine.
- `initialize_string_render_parameters`: sets a global variable to a fixed value and passes its address as both the source and destination pointer to a routine that renders string characters.the routine prepares a pointer-based rendering or comparison operation using a constant value.
- `reset_string_render_state`: Sets a global variable to a fixed value and passes its address as both source and destination pointers to a string rendering routine.
- `initialize_string_render_parameter_3`: Sets a global variable to a fixed value and passes its address as both the source string pointer and the length parameter to a string rendering routine.
- `initialize_string_rendering_state`: sets a global variable to a fixed value and calls a routine to render a string using that variable as a pointer or or comparison value.
- `execute_bitmap_and_table_updates`: Iterates through tables to call a routine with certain parameters, clears or updates memory locations, and calls a bitmap-blitting routine.
- `update_bitmap_tables`: This routine iterates through a table to perform bitmap blits and clears or updates certain memory locations or flags in a table.
- `update_tables_and_blit`: Clears a range of memory in a table, updates certain memory locations, and performs a series of bitmap blits using parameters fetched from a table.
- `update_sprite_and_background_tables`: Clears a range of memory in a table and performs a series of bitmap blits using parameters fetched from a table.
- `update_graphics_table`: Performs several bitmap blits and clears a range of memory in a table, while also updating a global pointer via a function call.
- `blit_sequence_from_table`: iterates through a table to retrieve source and destination coordinates and then performs a series of bitmap blits.
- `return_empty_routine`: the routine performs no operations and immediately returns.
- `render_string_characters`: iterates through a string, modifies certain characters to different values, and performs bitmap blits to draw these characters.
- `map_character_attributes`: Modifies a byte value based on a series of specific character code comparisons and then performs a bitmap blit using the modified value and a calculated stack constant.
- `get_table_entry`: Returns a byte from a table at a specified index if the index is within a certain range.
- `parse_character_string`: Iterates through a data buffer to interpret character codes, mapping them to specific attribute values and triggering bitmap blits.
- `process_pixel_and_update_index`: reads a pixel from a calculated address and updates a global index or pointer, potentially resetting a pointer if a certain limit is reached.
- `update_bitmapped_elements`: Iterates through a loop to update memory locations and perform bitmap blits based on values retrieved from a table.
- `set_rgb_colors_2`: Iterates through a buffer and uses the high nibbles of consecutive bytes to set RGB4 colors at a destination.
- `copy_segmented_data`: Performs a nested loop to copy data segments by retrieving pointers and lengths from a table and calling a copy routine.
- `copy_string_with_decoding_3`: iterates through a loop to copy or decode a string or data stream into a destination buffer using a decoding routine.
- `copy_string_with_decoding_2`: Copies a certain number of bytes from a source pointer to a destination pointer, or decodes a custom string format where certain byte values determine the number of bytes to skip or copy.
- `_SetIntVector`: Library stub: loads its arguments and the exec library base, calls SetIntVector and returns its result to the caller.
- `_AllocMem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `_FreeMem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `_FindTask`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `_AllocSignal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `_FreeSignal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `_AddPort`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `_RemPort`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `_GetMsg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `_ReplyMsg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `_WaitPort`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `_OpenDevice`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `_SendIO`: Library stub: loads its arguments and the exec library base, calls SendIO and returns its result to the caller.
- `_OpenLibrary`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `update_memory_offset`: Checks a word at an offset from a pointer, and if zero, updates that pointer and stores a constant value at a new offset.
- `store_to_memory`: Stores a constant value into a memory location relative to a pointer in a register.
- `update_memory_offset_alt`: Checks a word at a different offset from a pointer, and if zero, updates that pointer and stores a constant value at a new offset.
- `store_to_memory_2`: Stores a different constant value into a memory location relative to a pointer in a register.
- `update_memory_offset_third`: Checks a word at a third offset from a pointer, and if zero, updates that pointer and stores a constant value at a new offset.
- `store_to_memory_3`: Stores a third constant value into a memory location relative to a pointer in a register.
- `configure_audio_channels`: Iterates through a table to set audio volume, frequency, and DMA parameters for multiple channels.
- `configure_audio_hardware_2`: Calculates values based on a global variable and writes to several audio registers and DMA control registers.
- `execute_conditional_callbacks`: Checks bits in a global variable and calls various function pointers stored in a table based on those bits.
- `compare_distance_values`: Calculates absolute differences between several global short values and updates a global variable based on a comparison.
- `iterate_structure_list`: Iterates through a list of structures and calls another routine if certain conditions are met for each entry.
- `update_lfsr_and_counter_2`: Updates a linear-feedback shift register and a counter-based state machine.
- `increment_table_values`: Increments a value in a table by a calculated amount based on a register and a bit-manipulated value from the table.
- `decrement_table_values`: Decrements a value in a table by a calculated amount based on a register and a bit-manipulated value from the table.
- `decrement_table_values_2`: Iterates through a table of structures, checking a flag and then subtracting a calculated value from a longword field.
- `increment_table_offset`: Increments a value at a specific offset within a table using a calculated multiplier.
- `update_structure_data`: Checks a value from a pseudo-random routine and, if certain conditions are met, copies several bytes from a table into a structure pointed to by a register.
- `update_fixed_point_values`: Splits a 32-bit value into high and low parts and adds them to existing values in a table.
- `execute_conditional_callbacks_2`: Checks a global flag and executes function pointers stored in a table based on the flag's state.
- `accumulate_table_values_2`: Iterates a fixed number of times, reading a value from a table and adding its absolute value to a global integer, while also adding a secondary value to another global integer.
- `update_entity_state_table`: Updates a table of structures by copying data from a source and recalculating specific field values.
- `generate_modified_value`: Performs bitwise operations on a global variable and returns a value composed of a constant and a calculated offset.
- `load_address_and_branch_5`: Loads a long value into a register and branches to a new location.
- `update_global_table`: Iterates through a table of longwords and shorts, performing arithmetic operations on the values and storing the results back into the table.
- `load_address_and_branch`: Loads an address into a register and branches to another location.
- `accumulate_conditional_values`: Adds values from a selection of global variables to a table based on comparison checks.
- `copy_and_modify_data`: Copies a block of data from one location to another and then updates several global variables based on a loop that checks for a threshold.
- `load_branch_target_address`: Loads a relative address into a register and branches to a new location.
- `accumulate_table_values`: Iterates a fixed number of times, adding a value from a table (indexed by an offset stored in a previous table entry) to an existing value in a third table entry.
- `clamp_upper_limit`: Checks if a table value exceeds a certain threshold and clamps it, while flipping the sign of a related value.
- `clamp_lower_limit`: Checks if a table value falls below a certain threshold and clamps it, while flipping thesign of a related value.
- `clamp_table_elements`: Iterates through a table and, if a value exceeds a threshold, resets specific elements within that table entry.
- `add_to_table_elements`: Adds a large constant to a value stored in a table via a pointer, repeating for a fixed number of iterations.
- `update_fixed_point_table`: Iterates through a table to add split 32-bit values to existing entries and conditionally calls another routine based on a global variable.
- `execute_repeated_calls`: Executes a routine a fixed number of times using a descending counter.
- `call_indirect_function`: Calls a function pointer stored at an offset from a global pointer.
- `process_state_logic`: Evaluates a state variable and performs conditional logic involving table lookups and indirect function calls.
- `compare_byte_and_branch`: Compares a byte at a certain memory location to a constant and branches to another routine if it matches.
- `test_bit_and_execute`: Tests a bit in a memory location, branches if not set, sets a global variable, clears a register, calls a routine, and jumps to another routine.
- `update_string_render_state_2`: Updates global pointers and state flags used during string rendering, specifically managing string buffer offsets and a recursive rendering counter.
- `manage_state_machine`: Tests a bit in a global variable and executes a state machine that updates a status byte and calls various routines based on character comparisons.
- `update_state_variable`: Decrements a byte-sized state variable and performs conditional branching based on its value.
- `decrement_and_wrap_variable`: Decrements a global variable and resets it to a fixed value if it falls below one, while also incrementing another global variable with a wrap-around check.
- `increment_and_wrap_variable`: Increments a global variable and resets it to zero if it exceeds a certain value, while also decrementing another global variable with a wrap-around check.
- `execute_recursive_calls`: The routine performs two consecutive calls to itself before returning.
- `store_returned_values`: Stores a returned value and an extra output value into a provided pointer and a memory location.
- `calculate_scaled_values`: Performs complex arithmetic using two input values and two values from a table to store several calculated results into global variables.
- `update_table_with_interpolated_values`: Iterates through a table, updating certain entries with a calculated value and others with an incremented value, or performing a more complex interpolation-like calculation if a certain condition is met.
- `update_lookup_table`: Calculates and stores a new set of interpolated or scaled values into a table, using a secondary table or a constant-based scaling factor.
- `update_table_values`: Updates a table with a new pointer and certain calculated values or increments existing table entries by a constant.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `clear_register_low_byte`: Performs a logical OR operation on the low byte of a register with zero.
- `interpolate_table_data`: Iterates through a table to perform linear interpolation or assign constant values to a destination table.
- `clear_d0_low_byte_3`: clears the lowest byte of a data register using a logical or operation with zero.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `update_bitmapped_data`: Uses several function pointers to iterate through a loop, performing bitwise shifts and updating memory locations based on a table lookup.
- `perform_division_algorithm`: Executes a loop that performs repeated division and modulo operations to calculate a result based on an input value.
- `update_pointer_and_load_table_values`: Updates a global pointer and a global variable with a new address, then calculates an offset into a table to load a word and a longword from that table into global variables.
- `dispatch_function_pointers`: Stores four parameters into global variables and executes five function calls using pointers retrieved from a global table.
- `copy_registers_to_globals`: Copies the contents of several registers into a set of global variables and branches to another routine.
- `process_string_with_offsets`: Stores four parameters into global variables and executes two function calls before iterating through a null-terminated string, calling a function and incrementing a global value for each character.
- `process_conditional_logic`: Evaluates a global value and performs several function calls and arithmetic operations to update two global byte variables.
- `initialize_string_parameters`: Sets a global variable to a provided parameter and initializes a sequence of global variables with a specific constant value.
- `update_pseudo_random_state`: Performs bitwise operations and shifts on global variables to update a state value, including a conditional XOR with a constant and a reset mechanism based on a counter.
- `initialize_device_parameters`: Sets a series of global variables to specific constant values and predefined memory addresses.
- `update_hardware_registers`: Copies values from a memory structure into global variables and calls another routine.
- `set_global_and_call`: Stores a parameter into a global variable and calls another routine.
- `update_blt_registers`: Calls a function and then copies several values from a memory pointer into specific hardware registers.
- `update_graphics_parameters`: Decrements a value in a table, calculates an offset, and copies several values from a table into a structure while clearing specific bits in a byte.
- `traverse_function_table`: Sequentially retrieves and executes function pointers from a table using values or indices derived from a previous routine's return.
- `push_and_adjust_stack`: Moves a long-word from a pointer-based address to the stack, pushes a pointer, and increments the stack pointer.
- `manipulate_stack_and_memory`: Performs a series of stack and register manipulations, including moving data from a pointer-based address to the stack and using a table-based lookup.
- `initialize_string_buffer`: Clears a register, sets a global variable and a memory location to a constant, and calls a routine that iterates through a table of pointers to render characters.
- `call_subroutine`: Performs a single subroutine call to a fixed address.
- `convert_to_ascii_digits`: Converts a single byte into two ASCII-compatible digit characters and stores them in a memory buffer.
- `set_string_render_offset`: Sets a global variable to a constant and calls a routine that renders string characters using a null pointer and the address of that global variable.
- `format_string_buffer`: Checks a global variable and, if a specific condition is met, fills a buffer with spaces and appends a sign character before calling another routine.
- `calculate_absolute_difference`: Calculates the absolute difference between two values, updates a global variable and a memory location, and calls a routine to initialize a string rendering state.
- `calculate_complex_value`: Performs bitwise shifts and arithmetic operations using global variables and returns a calculated value.
- `clear_conditional_variable`: Sets a global variable to zero if it matches specific constant values or if another global variable is non-zero.
- `update_state_flags`: Checks a global variable against specific constants and updates other global values or flags accordingly.
- `update_conditional_state`: Checks multiple global variables and conditional flags before updating a global variable and clearing another.
- `adjust_global_and_branch`: Increments or decrements a global variable and calls another routine, potentially updating a global variable with a bitmask if a specific value is reached.
- `process_conditional_logic_2`: Evaluates a bitmask on a global variable and, if a counter reaches zero, performs a series of increments and calls to other routines.
- `update_counters_and_logic`: Decrements a global variable, performs bitwise XOR and arithmetic on a pointer, and updates several unrelated global variables based on certain conditional checks.
- `load_and_branch`: Loads a word from a global variable into a data register and branches to a fixed location.
- `load_and_branch_to_offset`: loads a word from a global variable into a register and performs an unconditional branch to a nearby instruction.
- `load_and_branch_to_offset_2`: loads a word from a global pointer into a data register and performs an unconditional short branch to a fixed offset.
- `load_and_branch_to_offset_3`: loads a word from a global variable into a data register and performs a short branch to another routine.
- `update_routine_pointer`: Checks if a routine pointer or a global variable has changed, and if so, updates a global variable and sets another global variable to a constant.
- `load_and_branch_to_offset_4`: loads a word from a global variable into a register and performs a short branch to a fixed offset.
- `update_global_pointers`: Compares two sets of global values and updates them if they differ from existing stored values.
- `update_divided_values`: Updates a global pointer and a flag if a value changes, and also stores the result of a division by six into a global variable if it differs from a previous value.
- `update_calculated_state_variables`: Compares a global value against several thresholds to perform integer division and updates multiple global variables with the resulting values or status flags.
- `update_scaled_values`: compares a scaled version of a routine's address against a global variable and updates a secondary global or a table entry if they do not match.
- `update_global_state_2`: Calculates a value based on a global variable and performs several conditional updates to other global variables and flags.
- `load_byte_and_branch`: Loads a byte from a global variable into a register and branches to another routine.
- `load_and_branch_to_address`: loads a constant into a data register and loads a byte from a memory address into another data register before branching to a new location.
- `load_and_branch_with_constant`: Loads a byte from a global variable into a register and branches to another routine.
- `load_and_branch_on_byte`: loads a byte from a global memory location into a register and performs an unconditional branch to another routine.
- `prepare_table_index_and_branch`: Loads a constant into a data register, loads a byte from a memory location into another data register, and branches to another routine.
- `update_table_value`: Checks if a value at a table index or a global variable has changed, and if so, updates a global variable and sets another global variable to a constant.
- `load_address_and_branch_2`: Clears a data register, loads a byte from a global variable into a register, loads a new address into a pointer register, and branches to another routine.
- `load_address_and_branch_3`: Loads a constant into a register, loads a byte from a global variable into a register, loads a new address into a pointer register, and branches to another routine.
- `load_address_and_branch_4`: Clears the least significant byte of a data register, loads a byte from a global variable into a register, loads a new address into a pointer register, and branches to another routine.
- `execute_handler_from_table`: Increments a value, then uses that value as an index into a table of function pointers to call another routine.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 4 to a7, then returns.
- `increment_render_value`: Increments a global variable and calls a routine that processes a pointer to that global variable.
- `branch_on_bit_test`: Tests a bit in a global variable and, if not set, calls a routine and then jumps to a fixed address.
- `branch_on_bit_clear`: Tests a bit in a global variable and, if not cleared, jumps to a fixed address; otherwise, it jumps to another routine.
- `test_bit_and_branch`: tests a specific bit in a longword and branches or jumps to another routine depending on the result.
- `branch_on_bit_set_render`: Tests a bit in a global variable and, if set, jumps to another routine; otherwise, it jumps to a fixed address.
- `conditional_render_call`: Compares a register to a constant and, if certain conditions regarding a global variable are met, calls a routine using a global variable's address as a pointer.
- `test_and_branch_pointer`: Tests a byte at a memory location and branches or jumps to a new pointer.
- `test_and_branch_on_value`: Compares a data register against a constant and branches or jumps to a new address or a different routine.
- `compare_register_and_jump`: Compares a register with a constant value and branches to another routine or jumps to a pointer-based address.
- `compare_and_adjust_stack`: Compares a register against a constant and either branches or adjusts the stack pointer before jumping to a new pointer.
- `branch_on_register_value`: Calls another routine, compares a register against a constant, and if not equal, writes a byte to a memory location before jumping to another address.
- `increment_pointer_address`: Increments a pointer stored in memory by a constant value.
- `branch_on_register_comparison`: Compares a register against a constant and branches if equal, or adjusts the stack pointer and jumps to another routine if the register is certain value.
- `set_global_and_call_2`: Sets a global variable to a constant and calls another routine using the address of that variable.
- `set_global_and_call_routine`: Sets a global variable to a constant and calls another routine using the address of that global variable as a parameter.
- `branch_and_set_global`: Calls two routines, checks a byte, and if it is not zero, sets a global variable to a constant before jumping to another routine.
- `compare_pointer_equality`: checks if two memory locations contain the same pointer value.
- `execute_sequence_with_branching`: Calls two routines, checks a byte, and if not zero, calls a third routine, followed by a fourth routine and a jump to another routine.
- `branch_on_memory_value_2`: Calls another routine, compares a register against a constant, and if not equal, compares a memory location against a constant before branching or calling another routine.
- `set_variables_and_call`: Sets a local or global variable and a global variable to constant values, then calls another routine using the address of a global variable.
- `compare_and_adjust_stack_pointer`: Compares a data register with a constant and branches to another routine if equal.
- `set_string_pointer_value`: sets a global variable to a constant value using a pointer-based update routine.
- `branch_on_value_and_call`: Calls two routines, compares a byte at a certain location to a constant, and if not equal, calls a third routine before jumping to another routine.
- `increment_address_register_and_return`: adds a constant value to an address register and returns.
- `execute_conditional_string_render`: This routine calls two subroutines, checks if a global pointer contains a specific byte, and either calls a third routine or branches to another routine.
- `check_register_range`: Compares a register against two constant values and branches to another routine if the value is outside a specific range.
- `execute_conditional_string_render_limit`: This routine calls two subroutines, checks if a global pointer contains a specific byte, and either calls a routine that renders string characters or branches to another routine.
- `check_register_limit`: Compares a register against a constant and branches to another routine if the value is greater than or equal to that constant.
- `branch_on_byte_value`: Calls another routine, compares a memory location against a constant, and if not equal, calls another routine before branching to another routine.
- `check_register_equality`: Compares a register against a constant and branches to another routine if the value is not equal to that constant.
- `validate_and_dispatch_pointer`: Checks if a value in a global variable matches a constant, then validates a pointer before calling another routine and branching to a target address.
- `test_pointer_validity`: Tests if a longword at a certain address is non-zero and branches to another routine if it is not zero.
- `branch_on_register_zero`: Calls another routine, calls another routine, checks if a register is non-zero, and if so, stores a byte to a memory location before returning.
- `decrement_routine_pointer`: Decrements the value held in a routine pointer or a global variable by one.
- `evaluate_function_pointer_and_dispatch`: Evaluates a function pointer and certain flags or counters to determine a new function pointer, then updates a table-based dispatch or executes a new routine.
- `update_palette_values`: Clears a data register and increments five integer fields in a table before updating palette entries using a calculated offset.
- `update_random_variable`: Updates a global byte by performing bitwise operations and conditional logic based on a pseudo-random state.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `reset_stack_pointer`: Sets a pointer or a global variable to the start of the stack.
- `store_stack_value`: Stores a value from the stack into a pointer or a global variable.
- `initialize_global_table`: Zeros out a block of memory and populates several global variables and a table with specific constant values.
- `process_string_parsing`: Decrements a global variable and, if it reaches zero, performs a series of register clears, constant assignments, and calls other routines or bitmap blitting.
- `process_complex_logic`: Performs multiple conditional checks on global variables, modifies values through arithmetic and bitwise operations, and executes an indirect jump from a table.
- `update_scaled_timer`: Checks bits in a register and updates a global variable by a certain amount, potentially calling other routines or resetting a global if a certain value is reached.
- `check_complex_condition`: Performs multiple checks on global variables and a value, and if all conditions are met, sets several global variables to specific constants.
- `update_scaled_values_2`: Decrements a global variable and updates other global variables or table entries based on certain conditions.
- `check_bit_and_branch`: Tests a bit in a memory location and branches if not set, otherwise decrements a register and potentially branches or moves a constant to a global variable.
- `update_index_and_pixel`: Decrements a global variable and, if a certain condition is met, increments a pointer, resets it if a limit is reached, and calls another routine with a calculated pixel-based value.
- `modify_global_pointer_2`: Increments or decrements a global variable and calculates a new value based on bitwise masking, then branches to another routine.
- `clear_bits_and_branch`: Clears specific bits in a register and branches if a condition is met, or increments a global variable if a certain value is found.
- `decrement_and_branch_loop`: Decrements a register using a byte from a global variable and branches back to the start of the routine if a certain condition is met, otherwise calls another routine.
- `decrement_and_compare_global`: Decrements a value and performs conditional calls and comparisons against a global variable.
- `calculate_offset_value`: Calculates a new value for a global variable based on a comparison or subtraction involving a fixed constant.
- `select_jump_table_entry`: Checks a global flag and a byte-sized value, then uses a scaled value to load a new address from a table into a register.
- `execute_indirect_jump`: Performs an indirect jump or call to an address stored in a jump table.
- `set_global_constant`: Sets a global variable to a constant value.
- `update_routine_state`: Checks a bit in a global variable and updates it, then conditionally clears the variable and calls several other routines.
- `set_initial_values`: Sets a global variable and a specific memory location to certain constant values.
- `compare_and_update_table`: Checks if a value at a table index, determined by a global variable, differs from a constant, and if so, updates a global variable with that value and a constant.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_pointer_and_branch`: Stores a byte via a pointer, copies a word to a new pointer location, and performs an unconditional branch to another routine.
- `reset_and_set_global`: Sets a global variable to zero, calls another routine, and if the global variable does not match a certain value, updates another global variable and a constant.
- `initialize_register_and_branch`: Stores a byte to a memory location, sets a register to a constant, and writes a constant to a memory location before branching.
- `initialize_and_iterate_table`: Initializes a set of global variables with constant values and calls a routine that copies registers to globals.
- `execute_trap_and_increment`: Executes a trap instruction and then increments a register by a constant amount.
- `clear_register_and_branch_2`: Clears a register and branches to another routine.
- `set_register_and_branch`: Loads a small constant into a register and branches to another routine.
- `set_and_branch_to_target`: loads a small constant into a data register and performs a short branch to a location within another routine.
- `check_global_pointer_value`: This routine loads a constant into a register and compares a byte from a global pointer against a constant, branching if they are equal before returning.
- `set_buffer_and_branch`: Checks a global variable and a memory location, and if certain conditions are met, writes a constant to a memory location, calls another routine, and sets a global variable to a constant before calling another routine.
- `set_buffer_value`: Writes a constant value to a memory location and then resets a global variable to a constant value before calling a routine with a pointer to that variable.
- `update_pseudo_random_state_2`: Checks a bit in a global variable and, if a counter reaches zero, updates a global state using values from two other routines.
- `handle_conditional_state_update`: Checks multiple conditions involving global variables and counters to perform state updates and table lookups.
- `update_global_and_branch`: Checks a global variable, decrements it, and if it reaches zero, sets it to a constant; then loads values into registers and branches to another routine.
- `lookup_table_value`: Calculates two indices based on register values, clamps them, and returns a value from a table using those indices.
- `update_dispatch_table_and_counters`: Decrements a global counter and updates a function pointer or table-based dispatch or execu based on certain conditions.
- `clear_global_state`: Checks if a global variable equals a certain value and, if not, calls another routine and clears a different global variable if a certain condition is met.
- `decrement_and_branch`: Decrements a global variable and branches if it is not zero, otherwise copies a value from a global variable and increments that variable.
- `branch_if_not_zero`: Checks if a global variable is non-zero and if a certain value is not present, then calls another routine.
- `frag_cmpi_beq`: Short code fragment that compares a fixed memory address with 24, then branches if the last result was zero.
- `test_and_branch_to_routine`: Tests a global variable and branches to another routine if the value is non-zero.
- `update_lfsr_state`: Updates a global variable or a table entry using a value retrieved from a pointer or a bitwise mask.
- `update_global_counters_2`: Increments a global variable and updates several other global variables or pointers based on the new value or certain thresholds.
- `update_global_state`: Checks if a global variable is zero and, if a second global variable is non-zero, decrements that variable and executes a sequence of other routines.
- `update_global_counters`: Decrements a routine address, checks if it reaches zero, and updates a global variable or a table entry based on a calculated value.
- `process_indirect_pointer`: Checks bits in a register and, if a condition is met, loads a value from a table and performs a bitwise OR on it.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, btst.l, btst.l) and then falls through into the code that follows, with no return of its own.
- `test_register_bits_modified`: Modifies a register with a bitwise or instruction and tests the status of certain bits in other registers.
- `tiny_ori_ori_2`: Small routine of 2 instructions that merges 4 into d2, then merges 6 into d4.
- `modify_global_state`: Performs a series of checks on a global variable and branches to other routines or modifies the value based on specific bit patterns or equality checks.
- `nop_routine`: This routine is empty and performs no operations.
- `calculate_complex_value_2`: Calculates a new value for a global variable using a complex arithmetic expression involving a global variable and a constant.
- `update_global_pointer`: Checks if a global pointer equals a specific value, then increments it and applies a bitwise OR mask to the least significant byte.
- `modify_global_pointer`: Tests a global pointer, decrements it if it is not zero, and applies a bitwise mask to a byte in a global variable.
- `calculate_scaled_index`: Calculates a value based on a global variable, updates a byte in a table, and stores a value from a table into a global variable if a condition is met.
- `process_lfsr_and_counter`: Checks a global variable and a pointer, then performs bitwise operations and increments or decrements a global variable.
- `decrement_global_byte`: Decrements a byte in a global variable and branches or modifies another value based on the result.
- `execute_subroutine_sequence_2`: This routine calls a subroutine, decrements a byte in a global variable, and uses a conditional branch to either continue or modify another global variable before calling further subroutines.
- `execute_subroutine_sequence`: Calls a subroutine, sets a bit in a register, and then calls another subroutine before branching to a third location.
- `call_subroutine_and_branch`: Calls a subroutine and then branches to another routine.
- `decrement_and_update_global_counters`: Decrements a global variable and resets it to a specific constant if it reaches zero.
- `update_global_counter_with_wrap`: Increments a global variable and resets it to zero if it reaches a fixed threshold.
- `process_string_data`: Iterates through a null-terminated string, performing operations on non-zero bytes and updating global variables accordingly.
- `traverse_and_call_functions`: Iterates through a list of pointers, calling a routine for each non-null pointer and incrementing a global pointer offset.
- `store_scaled_value`: Calculates an offset based on a register and stores a byte and a constant into a memory location.
- `update_table_pointer_and_load_data`: Sets a global pointer to a global variable, calculates an offset, and loads a word and a longword from a table into global variables.
- `initialize_global_parameters`: Tests a byte and a word in a global variable, and if certain conditions are met, stores a byte to a global variable, sets a byte in another global variable, and copies a word from one global variable to another.
- `frag_sf_moveq_lea_jsr_jmp`: Short code fragment that clears a fixed memory address, then loads 11 into d0, then loads the address of a fixed memory address into a0, then loads 105 into d1, then loads 5 into d2, then calls compare_string_pointers, then jumps to another point in the code.
- `initialize_render_parameter`: Sets a global variable to a constant value and passes its address and a zeroed register to another routine.
- `set_render_state`: Sets a global variable to a constant value and calls another routine.
- `set_conditional_global`: Tests a byte in a global variable and, if it is zero, stores a zero byte into another global variable before branching to a different part of the code.
- `update_render_state_one`: Tests a byte in a global variable and, if non-zero, stores a constant value into a global variable before branching to another routine.
- `update_render_state_two`: Tests a byte in a global variable and, if non-zero, stores a different constant value into a global variable before branching to another routine.
- `update_render_state_three`: Tests a byte in a global variable and, if non-zero, stores a third constant value into a global variable before branching to another routine.
- `_CreateStdIO`: Calls another routine to create an extended I/O structure for a supplied pointer using a constant size argument.
- `_DeleteStdIO`: Receives a pointer argument and forwards it unchanged to another routine that deletes an extended I/O.
- `_CreatePort`: The routine allocates a signal bit and a memory block, initializes fields in the block with parameters and the current task pointer, and either initializes a message list or adds the port to a global list.
- `_DeletePort`: Removes a port from a global list if a certain field is non-zero, sets status fields to a certain value, frees a signal, and releases a memory block.
- `blit_bitmap_area`: Calls a bitmapped graphics routine to transfer a specific area of a bitmap to another location.
- `blit_bitmap_offset`: Calls a bitmapped graphics routine to transfer a specific area of a bitmap to a non-zero vertical offset.
- `blit_bitmap_variant`: Calls a bitmapped graphics routine to transfer a specific area of a bitmap using different parameters than other blit routines.
- `blit_bitmap_horizontal_offset`: Calls a bitmapped graphics routine to transfer a specific area of a bitmap starting from a horizontal offset.
- `copy_byte_to_multiple_locations`: copies a byte from a source address to a destination address and a secondary location, while also setting a byte in a third location to one.
- `draw_line_segments`: Iterates through a table of line or path definitions to draw or overwrite pixels.
- `process_io_message`: Retrieves a message and, if valid, iterates through a loop to potentially call another routine or write a value to a global variable before sending an I/O request.
- `update_game_state`: Calculates a logarithmic ratio using a global variable and a constant, multiplies it by three, adds a value from the stack, handles a game event, updates a table entry, and calls rendering functions.
- `update_table_entry`: Fetches a byte from a table and either loads a view if the byte is a specific value or stores the byte into a table at an incrementing index.
- `handle_message_reply`: Fetches a message from a pointer, replies to it, and either calls another routine or increments a global counter based on a value in the message.
- `process_io_loop`: Repeatedly retrieves messages and checks a global variable, potentially clearing a global flag or continuing a loop based on the status of a message or a counter.
- `execute_function_list_2`: Iterates through a range of values, calls a routine to retrieve a pointer, and writes certain values to memory, followed by several calls to a routine with specific arguments.
- `allocate_raster_buffers_2`: This routine allocates several raster buffers, initializes a bitmap, and enters a loop that waits for a certain interrupt or signal before updating display or audio registers.
- `update_palette_colors`: Calculates an offset into a table and calls a routine to set certain palette registers with or without a loop that repeats a specific color value.
- `execute_blit_sequence`: Clears a block of memory, populates a structure with values from a table, and performs a queued blit operation followed by a loop that updates a table.
- `reset_global_state`: Copies a block of data to itself, conditionally writes values to a table, and resets several global variables to zero or specific constants.
- `update_data_tables`: Iterates through a loop to extract data from a table using calculated offsets and stores the results into several destination tables.
- `initialize_data_tables`: Sets multiple global variables and performs loops to clear or initialize various memory locations and tables with specific byte values.
- `process_command_bytecode`: Interprets a sequence of commands from a data buffer to update a list of structures.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 128 to a fixed memory address, then jumps to another point in the code.
- `frag_movea_move_addq_bra`: Short code fragment that copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then adds 2 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `update_graphics_data`: Reads word values from memory, performs arithmetic operations including multiplication and bit shifting, writes data to graphics-related structures, and calls sorting and drawing functions.
- `process_command_data`: Reads command data from a global pointer, writes values to multiple memory locations based on offsets, updates global variables, and handles different command types through a switch statement.
- `_ModifyIDCMP`: Library stub: loads a library base from a global variable and calls the library function at offset minus 150 of that base, returning its result to the caller.
- `_OpenWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_SetPointer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `configure_io_state`: Checks a value in a structure and either sets a pointer to a global variable and a status flag or sets a different flag, then writes a constant to a global variable.
- `clear_data_register`: Clears the low byte of a data register.
- `clear_d0_byte`: clears the lower byte of a data register to zero.
- `clear_d0_register`: performs a logical or operation on the d0 register with zero.
- `clear_d0_register_2`: performs a logical OR operation on the d0 register with a zero value, effectively clearing any existing bits in that register.
- `clear_d0_register_3`: clears the lower byte of a data register.
- `clear_d0_register_4`: clears the least significant byte of data register d0.
- `clear_d0_register_5`: sets the least significant byte of data register d0 to zero.
- `clear_d0_register_6`: performs a logical or operation to clear the low byte of d0.
- `clear_d0_register_7`: sets the low byte of d0 to zero.
- `clear_d0_register_8`: clears the low byte of d0 using a logical or instruction.
- `clear_d0_low_byte`: Clears the lower byte of a data register.
- `clear_d0_register_9`: clears the least significant byte of a data register.
- `clear_d0_byte_2`: clears the lowest byte of a data register to zero.
- `clear_data_register_byte`: Clears the lowest byte of a data register using a zero-fill instruction.
- `clear_d0_register_twice`: performs a logical or operation to clear the low byte of d0 twice.
- `clear_d0_register_10`: clears the least significant byte of the d0 register.
- `clear_data_register_2`: sets the lower byte of a data register to zero.
- `clear_data_register_3`: performs a logical or operation to zero a data register byte.
- `clear_data_register_4`: applies a zero mask to a data register byte.
- `clear_data_register_5`: zeroes the lower byte of a data register.
- `clear_data_register_6`: executes an or instruction to clear a data register byte.
- `clear_data_register_7`: sets a data register byte to zero using a logical or instruction.
- `clear_data_register_8`: clears a byte in a data register.
- `clear_data_register_9`: uses a logical or instruction to clear a data register byte.
- `clear_d0_low_byte_2`: clears the lower byte of a data register using a zero-word instruction.
- `nop_padding_instruction`: This routine is empty and consists of a single instruction that performs a logical OR operation on a data register with zero.
- `clear_null_instruction_padding`: This routine consists of a single instruction that performs a logical OR on a data register with zero.
- `zero_data_register`: performs a logical or operation with zero on a data register.
- `clear_data_register_twice`: executes two consecutive instructions that clear the lower byte of a data register.
- `clear_lower_byte_d0`: clears the lower byte of a data register using a logical or instruction with zero.
- `zero_lower_byte`: clears the lower byte of a data register using a logical or instruction.
- `clear_register_byte_with_no_effect`: performs a logical or operation on the lower byte of a data register using a zero immediate value.
- `nullify_data_byte`: uses a logical or instruction to clear a byte in a data register.
- `zero_register_byte`: performs a zeroing operation on the lower byte of a data register.
- `clear_data_register_final`: executes an instruction that clears the lower byte of a data register.
- `clear_d0_register_11`: Performs a logical OR operation on register d0 with zero.
- `clear_d0_byte_3`: performs a logical OR operation on the lower byte of a data register with zero, effectively leaving the register unchanged.
- `clear_d0_register_12`: clears the lowest byte of a data register.
- `clear_d0_register_14`: This routine performs a single logical operation to clear the contents of a data register.
- `clear_d0_register_13`: Performs a logical OR operation on register d0 with zero twice.
- `render_complex_graphics_list`: This routine performs complex graphical operations by manipulating blitter areas and drawing lists.
- `set_and_execute_function_pointer`: Sets a global variable to a specific value and then executes that variable as a function pointer three times.
- `flash_palette_entries`: Sets a range of palette entries to white, waits for several vertical blanking intervals, then sets the same entries to black after further waiting and intermediate routine calls.
- `process_graphics_list`: Initializes masks, updates several global variables, and enters a loop that sorts and draws a list while waiting for vertical retrace.
- `multiply_signed_integers_2`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in the return register.
- `execute_complex_logic_sequence`: Executes a long sequence of subroutines that manage hardware registers, string rendering, and table-based function calls.
- `call_six_routines_sequentially`: Calls six routines one after another in a fixed order and does no other work.
- `handle_game_event`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `calculate_logarithmic_ratio`: Performs a loop-based calculation involving absolute values and bit-shifting to return a value derived from two input registers.
- `return_zero`: The routine is empty and simply returns a zero value to the caller.
- `_NewList`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
- `_CreateExtIO`: Allocates memory for an I/O request structure if the first argument is non-zero, initializes certain fields with constants or arguments, and returns the pointer or zero.
- `_DeleteExtIO`: Clears specific fields in an I/O request structure and frees the memory block using the size stored within the structure if the pointer is not zero.

### diskfont.library

- `execute_font_handler`: As library code, it calls a routine via a table entry and, if the return value is non-zero, stores a value in a structure and calls another routine via a table entry.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `initialize_library_structure`: As library code, it checks if certain memory blocks exist and, if so, updates a pointer-based list or frees memory using library routines.
- `free_library_resources`: As library code, it calls two different routines to close a library and free a block of memory.
- `traverse_and_free_list`: As library code, it traverses a linked list, potentially freeing memory or updating a library state counter and bitmask.
- `modify_library_state`: As library code, it checks certain memory conditions to either call routines for closing a library and freeing memory or sets a bit in a memory location.
- `set_bit_and_clear_register`: Sets a specific bit in a memory location and clears a register.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `decrement_and_branch_on_condition`: As library code, it decrements a value, loops if a condition is not met, checks a bit in a memory location, and jumps to another routine if the bit is not set.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `parse_font_metadata_and_load_2_2_2`: Iterates through a linked list of font resource descriptors to locate string patterns and extract character metadata or string content into a destination buffer.
- `setup_string_copy`: As library code, it loads a pointer from a table into a register and sets a constant value in a data register.
- `copy_string_to_buffer_2`: This library routine copies a string or a sequence of bytes from a source pointer to a destination buffer, while updating a tracking structure with the new string length and metadata.
- `parse_font_metadata_and_load_2_2`: Iterates through a font resource to locate specific string patterns and extract character metadata or string content into a destination buffer.
- `parse_font_metadata_and_load_strings`: Iterates through a font resource to locate specific string patterns and extract character metadata or string content into a destination buffer.
- `extract_font_metadata_header`: Validates a custom font header and extracts metadata, including character count and pointer offsets, into a destination structure.
- `parse_font_metadata_and_load`: Parses a custom font or character metadata structure from a disk buffer, validating specific header or magic-number patterns, and populates a destination structure with character or glyph-related metadata and pointers.
- `parse_font_metadata_and_load_2`: Iterates through a font resource to locate specific string patterns and extract character metadata or string content into a destination buffer.
- `return_zero_stub`: As part of library code, this routine returns zero and performs no operations on registers, memory, or hardware.
- `calculate_font_offset`: As library code, this routine calculates a weighted offset or value based on a bitwise search through a table and a comparison of certain bytes.
- `search_font_table`: As library code, this routine performs a bitwise search through a table, updating a counter and checking certain bytes against a global variable.
- `search_table_index`: This library routine performs a bitwise search through a table or array, updating a counter and checking a byte at an offset.
- `update_font_index_and_offset`: Increments a counter and updates a pointer or offset using a table-based lookup.
- `return_constant_value`: This library routine returns a constant value without using any arguments or registers.
- `update_font_glyph_attributes`: Iterates through a table of font or glyph structures to find the entry with the largest size or attribute, then updates a tracking pointer and modifies a bitmask or counter in the glyph structure.
- `call_library_function_and_store_result`: This library routine calls a function and stores the return value in a local stack-based variable.
- `initialize_font_glyph_table`: This library routine parses a font resource to locate and initialize a table of glyph offsets.
- `clear_registers_and_branch`: Clears two registers and performs a short branch to another location.
- `update_font_glyph_table`: Iterates through a font or glyph structure table to find and update certain font or glyph attributes.
- `calculate_font_address`: This library routine calls a routine to unload a segment, then calculates a new address by multiplying a value and adding an offset, finally clearing a byte at that address.
- `find_max_font_size`: Iterates through a list of font or glyph-related structures to find the entry with the largest size or attribute, updating a tracking pointer and a counter if a specific condition or magic value is met.
- `parse_disk_font_table`: This routine parses a font table from a buffer, allocating memory for a new font structure and copying character or attribute data if certain size or type criteria are met.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `dispatch_font_request`: As part of library code, this routine reads a pointer and an argument from the stack and passes them to another routine.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir_2`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err_2`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `load_pointer_and_branch`: As library code, it loads a pointer from a stack location into a register and branches to another location.
- `skip_to_string_terminator_and_call`: The routine increments a pointer until it reaches the terminating zero byte of a zero-terminated string and then calls another routine with the pointer to that terminator.
- `initialize_pointer_and_branch`: As library code, it loads a pointer from a stack location into a register, clears a register, and branches to another location.
- `count_null_terminated_bytes`: As part of library code, this routine increments a counter while advancing a pointer and reading bytes until a zero byte is encountered, returning the final count.
- `compare_strings`: As library code, this routine compares two strings and returns a value indicating if one string is less than or equal to another or if a null terminator is reached.
- `test_and_increment_pointer`: This library routine tests a byte at the pointer location and increments the pointer.
- `compare_and_branch_byte`: This library routine compares a byte from a pointer with another byte, potentially moving a byte from a decrementing pointer and performing conditional branches.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `load_and_branch_register`: This library routine loads a longword from a stack offset into a register, loads a byte from a stack offset into a register, and then branches to a new location.
- `compare_and_assign_pointer`: This library routine compares two bytes and, if they are not equal, copies a pointer into a register before branching to another routine.
- `increment_and_test_byte`: This library routine increments a pointer, reads a byte, and branches or clears a register based on whether that byte is non-zero.
- `setup_and_call_routine`: As library code, this routine saves registers to the stack, loads a pointer and a byte from the stack, pushes the pointer onto the stack, and calls another routine before adjusting the stack pointer and branching.
- `compare_byte_with_register`: This library routine compares a byte at a pointer location with a register and, if not equal, copies the pointer into a register before branching to another routine.
- `check_pointer_bounds`: This library routine decrements a pointer and compares it against a register, clearing a register and restoring registers if the pointer is below a certain threshold.
- `search_font_pattern`: As library code, this routine checks if a specific pattern exists by calling another routine and incrementing a returned value if a match is found.
- `increment_returned_value`: This library routine returns the value passed in D0 incremented by one.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.
- `call_other_routine`: This library code calls another routine and then returns.
- `call_another_routine`: This library routine is library code that acts as a thin wrapper which immediately invokes another routine and then returns without performing any additional operations.

### Super Huey (1987)(Cosmi).adf:sh

- `store_register_to_global`: This routine copies a global variable and a register value into a global byte array before calling another routine.
- `frag_move_movea_rts_2`: Short code fragment that copies the memory at an offset from a7 to d0, then copies a fixed memory address to a7, then returns.
- `load_and_execute_segments`: The routine opens a library, loads a segment, executes code at a calculated offset, unloads the segment, and then repeats the load and execution process for a second segment.
- `_OpenLibrary`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `_LoadSeg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 150 of that base, returning its result to the caller.
- `_UnLoadSeg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.

### Super Huey (1987)(Cosmi).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
