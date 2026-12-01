# Game 777 (bard's tale ii, the - the destiny knight (1988)(electronic arts)[cr tkt](disk 1 of 2)): code recovery summary

## Functions (part 2 of 2)

### diskfont.library
(continued)

- `increment_string_pointer`: This library routine checks if the byte at the address in a0 is zero, and if not, increments a0 and branches back to the start of the routine.
- `copy_string_stub`: This library routine acts as a wrapper that calls another routine to copy a null-terminated string from a source to a destination pointer.
- `calculate_string_length`: Iterates through a null-terminated string to count the number of characters before the terminator.
- `compare_string_bytes`: This library routine compares a byte from a pointer in a0 with a byte from a pointer in a1, and if they are not equal, it checks if the byte at a0 is zero before returning zero or branching.
- `compare_byte_and_branch`: Loads a byte from a pointer in a0 into d0, decrements a1, and then compares the byte at the new address in a0 with d0, branching or setting d0 to a constant based on the result.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `compare_and_branch_font_data`: This library routine loads a pointer from offset 4 of the stack into a0, a byte from offset 11 of the stack into d0, and a byte from the address in a0 into d1.
- `increment_and_branch_9`: This library routine increments the value in a0 and branches to another location.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `find_char_backward`: This library routine calculates the length of a string and then scans it backwards from the end to locate the first occurrence of a specified character, returning a pointer to the character or null if not found.
- `validate_font_handle`: This library routine calls another routine with the value 47; if the result is zero, it calls another routine with the value 58.
- `unpack_font_and_string_data`: Iterates through a linked list of string descriptors to calculate lengths and copy null-terminated strings into a destination buffer, then optionally parses a font metadata stream by identifying specific markers and copying associated data into a structured array.
- `parse_string_table_entries`: Iterates through a linked list of string descriptors, calculating the length of each null-terminated string and copying the string data into a destination buffer while populating a metadata structure with the string's pointer, length, and other attributes.
- `process_string_table_entries`: Iterates through a buffer to extract null-terminated strings and populates a structure with metadata including length and pointer values.
- `parse_font_metadata_stream`: Checks a bit flag in a register and, if set, opens a file and iterates through a data stream to identify specific font markers.
- `parse_font_glyph_metadata_2`: Iterates through a data stream to identify specific font markers and populates a character information structure with a type identifier, a pointer to the glyph data, and associated metadata.
- `parse_font_glyph_metadata`: Iterates through a data stream to identify specific font markers and populates a character information structure with a type identifier, a pointer, and several byte values.
- `read_and_parse_font_data`: Reads data from a disk source into a buffer and parses it to populate a structure with character information, including length and byte sequences, while updating a counter and a remaining byte count.
- `validate_and_abs_value_d2`: Calls a routine using a pointer from a structure offset, calls two other routines, and returns the absolute value of a value in register d2.
- `return_zero_constant`: The library routine immediately returns a zero value without performing any other operations or accessing memory.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.

### Bard's Tale II, The - The Destiny Knight (1988)(Electronic Arts)[cr TKT](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_and_jump`: Checks a 16-bit value at an offset of 25614 from a4 against d1 and then jumps to a long address.
- `compare_stack_and_jump`: Compares a7 to a long value from a global variable, branches if the carry flag is set, otherwise it jumps to a long address or returns.
- `frag_cmpa_bcc_jmp_6`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpa_bcc_jmp_7`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_and_call_routines`: Sets a7 from a long value at a global offset, calls another routine, pushes the constant 20 onto the stack, calls another routine, and performs bitwise OR operations on d0 and d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_and_process_disk_data`: Sets up a stack frame, validates the stack pointer against a global variable, initializes several global variables, calls multiple routines with various parameters, processes disk data using pointer arithmetic, and manages state variables for data handling.
- `setup_and_execute_operations`: Sets up a stack frame, compares the stack pointer with a global variable, jumps to another routine if the comparison fails, calls multiple routines with various parameters, updates global variables with results from those calls, performs arithmetic operations on word values, and manages memory pointers for data processing.
- `validate_disk_pointer`: Compares a7 with a pointer from a global variable, otherwise it jumps to another routine; if the comparison does not branch, it pushes the constant 19 onto the stack, calls another routine, pushes a pointer from a global variable, calls another routine, and returns.
