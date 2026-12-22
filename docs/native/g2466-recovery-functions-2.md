# Game 2466 (austerlitz (1989)(mirrorsoft)[a2]): code recovery summary

## Functions (part 2 of 2)

### Austerlitz (1989)(MirrorSoft)[a2].adf:austerlitz
(continued)

- `dispatch_graphics_clear`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling a graphics-related task.
- `call_indirect_function_pointer_2`: Loads a function pointer from a global data structure and executes it.
- `initialize_object_structure`: Loads a function pointer from a global variable offset and executes the pointed-to routine, then writes parameters into a newly allocated structure.
- `free_request_block`: Frees a request block: when its link field is set it first frees the chained block, then writes a fill byte to a field, stores a fill word at another offset, and invokes two other routines on the block.
- `invoke_indirect_function`: Loads a function pointer from a global variable offset and executes the pointed-to routine.
- `call_global_function_pointer_2`: Loads a function pointer from a specific offset within a global variable and executes the referenced routine.
- `call_subroutine_with_offset`: Passes the input parameter and a fixed constant to another routine.
- `call_recursive_wrapper`: The routine invokes another routine using the parameter passed to it.
- `create_blit_request`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling a graphics blitting tas.
- `set_object_active_flags`: Checks if the input pointer is valid.
- `dispatch_graphics_blit`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling a graphics blitting task.
- `call_indirect_function_pointer_3`: Executes a function pointer retrieved from a global variable offset by a negative constant.
- `call_indirect_function_ptr`: Loads a function pointer from a specific offset within a global data structure and executes the referenced routine.
- `dispatch_graphics_scroll`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling a graphics scrolling task.
- `call_indirect_function_pointer_4`: Loads a function pointer from a global variable offset and executes the pointed-to routine.
- `invoke_handler_from_table`: Loads a function pointer from a specific offset within a global data structure and executes it.
- `dispatch_graphics_copper`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling copper list updates.
- `indirect_call_via_table`: Loads a function pointer from a global table using a negative offset and executes it.
- `call_offset_minus_150`: Loads a function pointer from a global variable at an offset of minus 150 and executes it.
- `invoke_global_function_pointer_2`: Loads a function pointer from a specific offset within a global data structure and executes the referenced routine.
- `self_referential_pointer_setup`: The routine writes the address of its pointer argument into the memory location pointed to by the argument, then adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
- `invoke_global_function_pointer_3`: Loads a function pointer from a global variable offset by a negative constant and executes it.
- `dispatch_graphics_init`: Loads a function pointer from a global data structure at a specific negative offset and executes it, likely handling graphics initialization.
- `call_indirect_function_13`: Calculates an address by adding an offset to a global pointer and executes the function located at that address.
- `call_exec_library`: The routine performs an indirect call through a function pointer located in the Exec library base.
- `call_indirect_function_14`: The routine performs an indirect call to a function pointer stored in a global data structure.
- `call_indirect_function_15`: Loads a function pointer from a global data structure and executes it.
- `call_exec_library_2`: The routine invokes a function pointer located within the Exec library base structure.
- `call_graphics_library`: Loads a function pointer from a global graphics library base structure and executes it.
- `call_graphics_library_2`: Retrieves a function pointer from a global graphics library base structure and invokes it.
- `call_graphics_library_3`: Fetches a function pointer from a global graphics library base structure and calls it.
- `call_graphics_library_4`: Loads a function pointer from a global graphics library base structure and executes it.
- `call_graphics_library_5`: Reads a function pointer from a global graphics library base structure and invokes it.
- `call_library_vector_348_2`: Executes an indirect jump through a function pointer located at a negative offset from a global base address.
- `call_library_vector_354_2`: Performs an indirect call using a function pointer derived from a global variable with a distinct negative offset.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_288_2`: Invokes a function via an indirect jump through a pointer calculated from a global base address.
- `call_library_vector_60_2`: Executes an indirect call through a function pointer located at a negative offset from a global variable.
- `call_library_vector_324_2`: Performs an indirect jump to a function address stored in a global variable at a specific negative offset.
- `call_library_vector_96_2`: Invokes a function via an indirect jump through a pointer calculated from a different global base address.
- `call_library_vector_90_2`: Executes an indirect call using a function pointer derived from a global variable with a distinct negative offset.
- `call_function_pointer_minus_78`: Loads a function pointer from a global variable at an offset of -78 and executes it.
- `invoke_function_pointer`: Loads a function pointer from a global table offset by a negative constant and executes it.
- `invoke_global_function_pointer_4`: Loads a function pointer from a specific offset within a global data structure and executes it.
- `dispatch_indirect_call_1`: Executes a function pointer retrieved from a global table at a specific negative offset.
- `dispatch_indirect_call_2`: Executes a function pointer retrieved from a global table at a different negative offset than the previous routine.
- `call_library_vector_282`: Library stub: loads a library base from a global variable and calls the library function at offset minus 282 of that base, returning its result to the caller.

### Austerlitz (1989)(MirrorSoft)[a2].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_error`: Returns a constant value of -1 (a fixed address) to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_rts`: Short code fragment that copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
