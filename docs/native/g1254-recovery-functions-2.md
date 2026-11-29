# Game 1254 (plan 9 from outer space (1992)(gremlin)(m3)[cr tkk]): code recovery summary

## Functions (part 2 of 2)

### plan9
(continued)

- `copy_word_sequence`: Copies a sequence of four words from one memory location to another.
- `call_conditional_recursive_routine`: Loads a value from a structure and calls another routine using that value, then returns.
- `setup_blitter_transfer_area_2`: Pushes several values from a structure pointed to by a1 onto the stack and calls another routine.
- `load_global_address`: Checks whether the input register is zero and loads a global variable address into the return register, taking the same path in both cases before returning.

### Plan 9 From Outer Space (1992)(Gremlin)(M3)[cr TKK](Disk 1 of 4).adf:tkk

- `store_address_and_trap`: Saves registers d1-d7 and a0-a6, computes its own return address and stores it into a global variable, then executes trap zero to enter the operating system.
- `setup_interrupt_system`: Disables interrupts, configures a CIA port, disables coprocessors, sets up interrupt vectors in a table, clears a block of memory, stores handler addresses into a custom register block, waits for a flag to clear, copies a block of code, and re-enables interrupts and DMA before returning.
- `fill_memory_with_pattern`: Initializes two tables with the alternating bit patterns a fixed address and a fixed address, then repeatedly calls a series of helper routines in nested loops to fill a region of memory with the value a fixed address.
- `clear_register_zero`: Clears the low register to zero and returns.
- `shift_and_call_twice`: Copies the value in register d0 into register d3, shifts d0 right by one bit, calls a routine, restores the original value into d0, and calls the same routine again.
- `test_flags_and_set_bit`: Reads a byte from a memory location, tests a flag bit there and returns if it is set, tests bit six of the byte and sets bit seven if it is clear, then returns.
- `clear_bit_store_byte`: Clears bit seven of a register value and stores the result through a pointer, then returns.
- `apply_bit_manipulation_to_pointer`: Combines a value in d0 with a mask in d4 using shifts and bit operations, then stores the result through a pointer, clearing the sign bit only when the low bit of the preceding byte is set.
- `xor_accumulate_longword_table`: XORs each 32-bit word of a table into an accumulator a number of times taken from a size register shifted right by two, then returns the accumulator masked by a register value.
- `clear_struct_word`: Calls a helper routine, then writes zero to the signed word at offset 136 of the structure in a6, and returns.
- `store_vectors_and_words`: Calls a routine, then loads a pointer from a global vector and stores two longwords from it into consecutive memory locations while copying three word values from a table into a structure.
- `set_values_to_max`: Stores the maximum signed word value into three consecutive word-sized locations relative to a pointer.
- `initialize_memory_values`: Calls two routines, then stores three maximum signed word values from a table into consecutive locations relative to a structure, copies two longwords into global variables, and clears a word at a fixed offset.
- `set_sign_bit_and_store_word`: Sets bit 15 of a word in d0 and stores it through a pointer, advancing that pointer by one word.
- `wait_for_flag_to_clear`: Loops while a byte at offset 6 of a structure is nonzero, otherwise it returns.
- `store_byte_to_offset`: Stores the value 32 into a word at offset 92 of a structure, then restores the saved registers and returns.
- `find_string_null_terminator`: Searches through a string in memory until a null terminator or a specific condition is met, potentially calling another routine during the process.
- `copy_string_to_memory`: Compares a byte from a source against a global string and then copies eight bytes from a source string to a destination using a fixed offset increment.

### Plan 9 From Outer Space (1992)(Gremlin)(M3)[cr TKK](Disk 1 of 4).adf:bootblock

- `check_library_result`: Calls a system library routine and returns negative one if the result is zero, otherwise it follows a pointer stored at a fixed offset and returns zero.
- `configure_beam_control`: Writes a value to the beam control register, loads a pointer from a system vector, and then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `reset_global_flag`: Checks if a global variable is non-zero, then calls two routines using pointers from that variable before clearing the global variable and returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_movea_rts`: Short code fragment that restores saved registers from the stack, then calls another routine, then copies the top of the stack to a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_7`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_constant_to_global`: Stores a constant value into a global variable and restores registers from the stack before returning.
- `call_function_via_pointer`: Loads a pointer from an offset of a structure in a1, loads another pointer from an offset of a table at a0, and calls the second pointer.

### Plan 9 From Outer Space (1992)(Gremlin)(M3)[cr TKK](Disk 1 of 4).adf:DECT-A1#unpacked

- `decompress_data`: Waits for a specific bit in a hardware register to clear, then performs decompression operations on data located at a fixed address.
