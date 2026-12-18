# Game 1616 (rick dangerous (1989)(micro style)[cr qtx][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01616). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1317918 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 185 raw-word lines |
| Functions named and described | pass, 326 of 326 named (0 author symbols), 326 of 326 described (28 by rule, 227 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2849 of 2849 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 393536 bytes, 97 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10042 of 10055 instructions identical in start and length, 4 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5129 |
| code | 40440 |
| data | 579423 |
| padding | 2238 |
| unused | 690688 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rickdangrous | 2 | 165 | 8 |
| Run | 2 | 687 | 14 |
| type | 2 | 156 | 3 |
| Wait | 2 | 395 | 13 |
| Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rick | 2 | 207 | 8 |
| Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 473 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3891 | 158 |
| logged disk load from Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| unit:u0#packproof-None#unpacked | 1 | 4371 | 97 |

## Cases handled

- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 385 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2424 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- rick dangerous (1989)(micro style)[cr qtx][a]/Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf: 5 executed PCs whose RAM was overwritten before any snapshot match its bytes 452272-452352: recovered as a unit run at an address
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 18 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- rick dangerous (1989)(micro style)[cr qtx][a]/Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rick: PowerPacker 2.3 (xfd) stream found by ancient scan (18912 -> 69672 bytes) but only 0 of 15 sampled windows are in reference RAM: not used
- u0#packproof-None: code lead from fmtread (393536 bytes, code), 150 of 150 windows confirmed in reference RAM at an address: recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 operand, 1 jump target
- rick dangerous (1989)(micro style)[cr qtx][a]/Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf: 1 logged loads cover 0 bytes of the image
- rick dangerous (1989)(micro style)[cr qtx][a]/Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rickdangrous: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 1 never-loaded region(s), 393536 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `enter_supervisor_and_set_hardware` (rickdangrous): Switches to supervisor state through the system library, then writes to the CIA port, DMA control and interrupt enable registers. Kind: loader/environment setup with potential sabotage/integrity check. Pass path: not determined.
- `set_clear_bits` (runtime segment an address): Sets bit 7 and bit 3 of a global variable at offset 53504, then clears bit 3 of the same variable, followed by setting bit 3 again, before jumping to another location. Kind: disk hardware check. Pass path: CIAB_PRB value read and compared against expected hardware signature.

## Functions


### Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rickdangrous

- `enter_supervisor_and_set_hardware`: Switches to supervisor state through the system library, then writes to the CIA port, DMA control and interrupt enable registers.
- `merge_constant_via_routine`: Calls a one-instruction other routine that merges a constant into the data register.
- `clear_bit_then_expand`: Clears the bit selected by the low three bits of the offset in a register from a byte at a0 plus that offset, then ORs a constant into a long at a5 offset 19450, stores a computed value at a5 offset 20, stores a handler address at a5 offset 24, and calls the backward packed-data expander and then the hardware-state trap routine before returning.
- `expand_backward_packed_data`: Reads a stream length from a header, then loops over flag bits.
- `expand_backward_packed_runs`: Decodes packed runs copied backwards from the end of the source, alternating literal copies with back-references whose lengths come from bit reads and tables.
- `decode_state_driven_packed_copies`: Keeps a state value that selects between a length decode and a distance decode, copying bytes backwards from the source for each back-reference.
- `copy_packed_runs_until_done`: Repeatedly reads length and distance codes from the packed bit stream and copies runs of bytes backwards from the source.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: If the argument pointer is non-null, copies sixteen longwords from a fixed offset in a table into that buffer.
- `fill_record_and_dispatch_calls_2`: Sets bit (D0 mod 8) in a byte through A1 and then fills a sequence of 32-bit fields of the record at A1 (offsets 0 to 64) from the registers and from the tables at A0, calling a routine through A5 between writes.
- `fill_record_and_dispatch_calls`: Copies a run of bytes from one table into another at an offset computed from a record field, writes the byte value 10 after the copied run, and stores the constant 4 and several fields into a second table indexed by a record value.
- `copy_table_and_init_record`: Copies a run of bytes from one table into another offset by a computed index, writes the byte value 10 into the table at the position given by the field at offset 20 plus the field at offset 16 of the structure in a1, and stores fixed values into a sprite-like record indexed by the field at offset 32.
- `initialise_sprite_record_and_branch`: Writes a byte value of 10 into a table indexed by the field at offset 16 and the field at offset 20 of the structure in a1, then stores the constant 4 and copies two longwords from the entries at index 56 into the entries at index 32 plus offsets 4 and 8, then clears the entry at offset 12 and copies the field at offset 64 into the entry at offset 16 of that indexed block.
- `add_offset_and_branch_inward`: Sets d1 to 1, adds the longword at offset 80 of the structure in a1 to d1, then branches to a point inside another routine.
- `dispatches_when_field_nonzero`: Tests the long at offset 44 of the structure in a1; when it is nonzero it branches to another routine, otherwise it branches to a later point in the program.
- `masks_and_clamps_status_long`: Ands the long at offset 52 of the structure in a1 with 128, and when the result is zero it branches to a routine that sets the upper 24 bits of that long to ones.
- `initialise_object_block_and_dispatch`: Copies a field of the structure in a1 into its offset 104 slot, makes an indirect call through a5, and stores the returned value at offset 28 of the structure.
- `initialise_game_object_state`: Writes an indexed block of zeroed and computed longwords into a table through the pointer in a0, using the index read from the structure in a1, and stores several fields of the structure at offsets 68 to 128, including a sentinel value of minus one.
- `dispatch_indirect_call_sequence`: Makes a series of indirect calls through the code pointer in a5 interleaved with stores of d1 and a value copied from a1 into the structure at a1 at longword offsets 31 and 32, conditionally tests a longword at a1 and a longword at offset 72 to skip calls, clears a longword in a table indexed by offset 44 plus offset 40, and ends with an indirect call through an unrecovered jump target.
- `test_flag_and_branch`: Tests bit 0 of a byte at offset 0 in the structure pointed to by a2, toggles bit 3 of a byte at offset 1766 in the structure pointed to by a1, then loads 46 into d2 and branches conditionally.
- `initialize_entity_from_template`: Reads source and destination indices from the structure in a1, copies byte data between two indexed tables via computed offsets, calls an allocation routine through a5 with function code 24 to create a new entry, then calls another routine through a5 with function code 28 to initialize it.

### type

- `display_named_file_contents`: Opens the dos library, takes the first word of the argument string as a file name, and allocates a buffer to read the file into.
- `call_indirect_through_pointer`: Calls the routine whose address is held at a fixed offset from the base register, then returns.
- `call_indirect_from_table`: Calls a routine whose address is taken from a table cell at a fixed offset, then returns; the library facts list the dos Write call.

### Wait

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_stack_and_jump`: Copies sixteen bytes from a memory location to the stack and then calls another routine.
- `parse_time_fields_and_branch`: Stores a long from the structure in a1 into a counter at offset 220, then walks a digit string from a table, converting each character to a number by subtracting 48 and accumulating it into a field at offset 216.
- `parse_digits_into_table`: Reads a long from the structure at a1 as an index into the table at a0 and stores the byte found there into the long at offset 220 of a1.
- `copy_field_then_branch`: Reads the long at a1, shifts it left by 2 to form a table index, and tests the long at offset 8 from a0 plus that index.
- `copies_fields_and_calls_handler`: Calls an indirect routine through the pointer at offset 18 from a5, stores d1 at offset 212 of the structure in a1 and copies the long at offset 216 into offset 220.
- `parse_time_fields_from_buffer`: Stores a 32-bit value read from a table indexed by a structure field into an offset of the structure in a1 and clears two adjacent fields, then scans the ASCII buffer in a0 for a digit-and-colon layout, converting two digit bytes into numeric fields by subtracting 48 and combining them into a time value.
- `parse_and_update_record_state`: Loops over a byte stream indexed through a table, testing each byte against the ':' delimiter and digit range, and on reaching the end of the buffer it parses a few bytes into a state structure, computes a wrapped value modulo 1440, and fills loop counters for nested iteration with indirect calls through a function-pointer table, then jumps through an unrecovered jump table to finish.
- `parse_two_digit_timing_fields`: Reads two ASCII digit bytes from the buffer in a0 at an index taken from the structure in a1, converting each by subtracting 48 and storing the first value at offset 224 and the second at offset 228 of that structure.
- `parses_digits_into_timing_fields`: Reads a byte from the buffer in a0 at an index taken from the structure in a1, subtracts 48 to convert it to a number, and stores it at offset 224.
- `loops_drawing_steps_with_adjusted_counter`: Stores the value 60 into a long at offset 228 of the structure in a1, then runs a nested counting loop over two long counters at offsets 232 and 224, calling an indirect routine through a5 on each pass and repeating outer iterations until the counter at offset 220 exceeds the limit at offset 220 minus one.
- `adds_offset_to_d1`: Sets d1 to 1, adds the 32-bit long at offset 224 of the structure in a1 to d1, then branches to a later point in the program.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:rick

- `load_amiga_hunk_executable`: Walks the hunk records of an AmigaDOS executable, allocating memory for each code and data hunk and copying its contents in.
- `return_empty_stub`: Contains only a return and performs no work.
- `spin_register_until_zero`: Decrements a 32-bit register in a loop until it reaches zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (chk.w) and then falls through into the code that follows, with no return of its own.
- `decode_run_length_backwards`: Reads two little-endian words from the stack, combines their bytes into a bit offset and a bit count, and sets d7 to a space character minus the offset.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_byte_with_wrap`: Decrements a byte counter for a given number of iterations and resets it to a space character whenever it reaches zero.
- `record_undecoded_routine`: The decompiler timed out on this three-instruction routine, so its behaviour cannot be recovered from the listed facts.

### Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_trap`: Loads a specific value into a global variable at offset 128, executes a trap instruction, and then branches to an address with a displacement of 22.
- `set_clear_bits`: Sets bit 7 and bit 3 of a global variable at offset 53504, then clears bit 3 of the same variable, followed by setting bit 3 again, before jumping to another location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_blocks`: copies a block of data from a source pointer to two different destination memory areas using a loop.
- `reset_hardware_and_globals`: Sets several global variables and hardware registers to zero or specific constant values.
- `evaluate_table_and_branch`: Checks a value in a table via an index and either calls another routine or updates a global variable and a status flag.
- `reset_and_evaluate_table`: Calls a routine to reset hardware and globals, then performs a series of conditional calls based on the values of global variables and a table.
- `install_global_handler_pointer`: Stores the address of a fixed handler routine into a global longword variable at the vector address 112 and then returns.
- `process_bitfield_flags`: iterates through bits of a value to check specific flags and updates a global structure with values from a table based on those flags.
- `initialize_memory_tables`: clears several memory ranges, populates a table with specific values derived from an index, and fills a sequence of bytes with a repeating pattern.
- `parse_compressed_data_stream`: Decodes a custom compressed byte stream by interpreting control codes to expand data, handle jumps, and populate a lookup table.
- `set_byte_at_pointer`: Stores a single byte into the memory location pointed to by a register.
- `parse_bytecode_stream`: Iterates through a data stream to decode custom instruction bytes, updating internal counters and state structures.
- `process_conditional_byte`: Compares a byte from a pointer against several values and updates a table or a global byte based on the result.
- `manage_indexed_data`: Uses a byte from a structure to index into a table, updates several counters, and returns a calculated offset.
- `configure_hardware_registers`: Writes values to a structure, modifies hardware registers for DMA and interrupts, and sets up a pointer to a routine.
- `update_display_parameters_2`: Checks a bit flag in a global variable and writes several values to a memory location pointed to by a global variable.
- `update_display_parameters`: Checks a bit flag in a structure, then writes four values to a memory location pointed to by a field within that structure.
- `step_and_clamp_counter`: Adds a signed byte value to a counter and clamps the result if it falls below zero or exceeds a specified limit.
- `update_min_value_and_pointer`: Compares two byte values, updates a byte in a structure with the minimum of the two, and stores a routine address in that structure.
- `assign_routine_pointer`: If a value at an offset in a structure is zero, it stores a routine address into another offset within that same structure.
- `increment_accumulated_value_2`: Adds two bytes together, stores the result in a global variable, and updates a structure if the result is negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_iterative_subroutine_calls`: Calls a routine twice, then enters a loop that calls the same routine seven times while incrementing a value in a register and adjusting a pointer in a0 by an offset of thirty.
- `update_string_table`: Iterates through a two-dimensional data structure to perform character-based replacements and pattern matching.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `update_status_byte`: Stores the address of the routine itself into a global variable and then overwrites that same variable with a constant byte value.
- `process_cia_input`: Checks bits in a global variable and performs bitwise operations and assignments to a global variable while interacting with CIA hardware registers.
- `process_input_state`: Evaluates bits within a global variable and hardware input registers to calculate and store new values into a routine address and a global byte.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `assign_routine_address`: Stores the address of the current routine into a global variable.
- `increment_and_reset_global`: Increments a global variable, calls two other routines, and then sets that same global variable to a fixed value.
- `execute_infinite_loop`: Enters an infinite loop that prevents further execution of the program flow.
- `wait_and_flip_bit`: Waits until a global variable is less than one, then performs a bitwise XOR on a register and a global variable.
- `setup_blt_registers`: Writes several constant values to a series of registers and memory locations, including hardware registers for DMA and bitplane operations.
- `shift_color_data`: Iterates through a source table and stores the left-shifted values into a global variable array.
- `modify_and_test`: Increments a data register by 51, toggles a bit in another data register, tests a bit in a memory location using the first register as an offset, modifies a memory location through a pointer with a constant offset, and performs additional bit operations on memory locations.
- `transform_color_table`: Zeros out a table and then performs a multi-pass transformation on sixteen words by applying conditional increments based on bitmasks and shifting values.
- `transform_and_copy_table`: Copies a block of memory to itself, then performs bitwise reductions on a sixteen-word table before shifting the results left and storing them in a global variable.
- `call_another_routine`: An empty wrapper that simply calls another routine and returns the concatenated results of two registers.
- `traverse_linked_list_structure`: Iterates through a linked list of data structures by following pointers until a null terminator is reached.
- `copy_structured_data_loop`: Reads a byte from a buffer, checks if it is the end marker, and if not, calculates an offset by shifting the value left by five, adds it to a base address, and calls another routine to copy data to the resulting destination before incrementing the source pointer and looping.
- `copy_structured_data`: Copies a series of bytes from a source buffer to a destination buffer using a non-contiguous pattern of offsets.
- `initialize_global_values`: Stores two specific longword values into two consecutive global variables.
- `update_obfuscated_values`: Performs bitwise shifts and arithmetic operations to update two global variables based on their current contents.
- `clear_high_bit_3`: Clears the high bit of bytes in a table using a loop.
- `execute_conditional_calls`: Checks specific bits in a byte and conditionally calls another routine multiple times or once based on those bits.
- `validate_sprite_data`: Scans memory ranges to validate sprite data structures and updates bitfield data based on specific conditions.
- `initialize_sprite_object`: Populates a data structure with attributes and coordinate information loaded from a lookup table based on an input index.
- `execute_complex_loop`: Executes a series of calls to another routine within a loop that performs conditional arithmetic and bitwise checks on a return value to update a global variable.
- `assign_global_values`: Calls other routines and assigns a value from one global variable to another.
- `call_initialization_subroutines`: Calls two routines that transform a color table and assign global pointers.
- `assign_global_pointers`: Sets several global variables to specific addresses and values, then calls another routine.
- `process_data_table`: Iterates through a table using a pointer to perform conditional updates and assignments to global variables.
- `call_other_routine`: Calls another routine and then performs a block data copy from a lookup table.
- `execute_sequence_of_calls`: Performs a sequence of calls to another routine using two different base addresses derived from a global pointer and bit-changed values.
- `execute_bytecode_loop`: Decrements a value, then enters a loop that executes a routine multiple times while checking a global variable and performing blitter operations.
- `execute_bytecode_loop_alt`: Increments a value, then enters a loop that executes a routine multiple times while checking a global variable and performing blitter operations.
- `reset_and_call_routine`: Sets a function pointer to zero, clears a global variable, and then performs several calls to another routine.
- `execute_nested_loop_calls`: Executes a routine within a nested loop structure, continuing to iterate as long as the return values of the called routines are non-zero.
- `configure_blt_hardware`: Updates hardware registers for bitplane transfers and waits for the DMA controller to complete operations.
- `load_lookup_table`: Copies large blocks of data from a lookup table into a destination memory area using nested loops.
- `copy_structured_data_2`: Copies a series of bytes from a source table to a destination table using specific non-contiguous offsets.
- `wait_for_bit_clear`: Polls a global variable until a specific bit is cleared, then writes several values to global variables and hardware registers.
- `clear_status_bits`: Clears the lowest bit of two bytes at offsets 22 and 28 from a pointer in a register.
- `reset_data_structures`: Iterates through a list of structures, setting specific word offsets within each structure to zero.
- `update_flag_byte`: Sets a bit in a byte at a specific offset from a pointer based on the state of a bit in a global variable.
- `zero_list_elements_2`: Iterates through a list of structures by following a pointer and sets two word-sized offsets to zero for each element until a terminator is reached.
- `zero_list_elements`: Iterates through a list of structures and sets two specific word offsets to zero until a terminator is found.
- `update_blitter_parameters`: Processes a list of descriptors to modify bitfield data and configure hardware registers for blitter operations.
- `process_virtual_machine_bytecode`: Iterates through a table of instruction descriptors to execute a custom bytecode interpreter.
- `reset_game_state_variables`: Clears several global variables and sets specific memory locations to zero, six, or two hundred fifty-five.
- `clear_and_call_routine`: Calls another routine and then sets a global pointer to zero.
- `process_bcd_value`: Performs BCD adjustments and arithmetic operations on a value passed in a register and stores the results in multiple global variables.
- `clear_and_call_routine_2`: Checks if a function pointer is non-zero, calls it, and then sets that pointer to zero.
- `execute_and_clear_function_pointer`: Checks if a global function pointer is non-zero, executes the routine it points to, and then clears the pointer to zero.
- `clear_and_execute_callback`: Checks if a global pointer is non-null, executes the routine at that address, and then clears the pointer to null.
- `fill_memory_pattern`: Fills a memory range starting at a pointer with a repeating pattern of bytes.
- `load_table_entry_to_globals`: Calculates an offset into a table using a multiplier and loads a series of words and a longword into global variables.
- `copy_and_initialize_data`: Copies a block of memory from one location to another using a loop and then initializes several global variables and pointers with values from a data structure.
- `clear_memory_segments`: Clears four non-contiguous blocks of memory by writing zeros to them in a loop.
- `initialize_global_bytes`: Calls a routine, writes the value 255 to four consecutive bytes starting at a global address, calls four other routines, and returns.
- `clear_memory_blocks`: Clears four large, non-contiguous blocks of memory by writing zeros to them in a loop.
- `update_table_index`: Updates a global index and pointer based on values read from a table, including conditional logic for resetting offsets and updating a secondary pointer.
- `clear_global_byte`: Sets a specific global byte to zero.
- `decrement_and_update_timer`: Decrements a global variable and, if it reaches zero, calculates a value using subtraction and stores it in a global word.
- `clear_offset_word`: Stores zero into a word at a specific offset from a pointer and then calls another routine.
- `initialize_specific_values`: Sets a global variable to two hundred fifty-five, assigns a constant to another global, and stores a specific value into a third global.
- `clear_memory_offset_value`: Writes a zero value to a memory location calculated by adding an offset to a pointer held in a register.
- `process_and_clear_bcd`: Checks if a global word is non-zero, calls a routine to process a BCD value, clears the global word, and then calls another routine with a value from a global word.
- `execute_conditional_callback`: Checks a global variable and a numeric range before conditionally calling another routine and potentially performing a bitwise check on a structure member.
- `clear_all_globals`: Resets a large number of global variables, pointers, and memory locations to zero or specific constant values.
- `set_global_byte_2`: Sets a global byte to one.
- `assign_function_pointers_3`: Stores several addresses and values into a set of global variables and memory locations.
- `assign_function_pointers_4`: Calls another routine and then assigns several values and addresses to various global variables and pointers.
- `reset_system_state_2`: Clears multiple global variables and resets various system state flags and routine pointers to zero or specific constant values.
- `reset_state_and_check_flag`: Clears several global variables and sets a specific memory location to a constant value before performing a conditional check on a global byte.
- `update_offset_variable`: Adjusts a global variable by adding or subtracting eight based on the value of a pointer and performs conditional checks on a numeric range.
- `manage_recursive_table`: Checks a global flag to decide whether to traverse a table of pointers recursively.
- `return_concatenated_registers`: Calls another routine and returns the concatenated values of two registers.
- `update_global_flags`: Calls another routine and, if a condition is met, updates a global variable and sets a specific bit in another global variable.
- `validate_multiple_ranges`: Checks if two separate values fall within their respective defined ranges stored in a structure.
- `check_range_bounds`: Compares two short integers against two separate ranges defined by values stored within a structure.
- `nop_placeholder`: This routine is empty and performs no operations.
- `validate_range_bounds`: Checks if a value derived from a global variable and a pointer falls within two specified ranges defined by other global variables.
- `check_bit_and_bounds`: Verifies if a specific bit is set in a memory location calculated from two registers and checks if other registers fall within specific global bounds.
- `update_tile_attribute_data`: Calculates a memory offset using bitwise operations on registers and updates a series of bytes within a data table.
- `stores_long_and_updates_index`: Stores the 32-bit constant an address at offset 34 of the structure in a0, then calls the routine that updates the structure index and returns.
- `store_long_value`: Stores a long value into a memory location at a fixed offset from a pointer.
- `set_two_global_bytes`: Writes the byte value 6 to one fixed global byte variable and the byte value 255 to another, then returns.
- `set_two_global_bytes_alt`: Writes the byte value 6 to one fixed global byte variable and the byte value 255 to a second global byte variable at a nearby address, then returns.
- `update_structure_index`: Checks a value in a structure, and if a condition is met, increments a field and retrieves a value from a table via a pointer.
- `execute_conditional_callback_2`: Calls a routine and then executes a series of other routines if a specific carry flag is set.
- `process_table_entry`: Retrieves a value from a table using an index stored in a structure, updates the index, and calls another routine.
- `call_stub`: Call stub: calls one other routine as a subroutine and returns to its own caller when that routine returns.
- `execute_empty_call`: The routine performs a single call to another routine and then returns.
- `update_structure_with_index_one`: Loads the constant 1 into d0 and calls another routine that updates structure data, then returns.
- `update_structure_with_index_three`: Loads the constant 3 into d0 and calls another routine that updates structure data, then returns.
- `update_structure_with_index_two`: Loads the constant 2 into d0 and calls another routine that updates structure data, then returns.
- `update_structure_data`: Updates values within a structure based on a counter, performing different arithmetic and calls depending on whether the counter is zero.
- `modify_memory_via_pointer`: Stores a constant value at an offset from a pointer and decrements a short value at another offset.
- `calculate_and_update_data`: Performs a calculation using a register value and a constant, stores the result in a structure, and calls other routines based on a boolean result.
- `update_entity_state_and_position`: Updates an entity's internal index and pointer based on a lookup table, while incrementing and checking coordinate bounds.
- `reset_entity_timer_on_flag`: Sets a four-byte value at an offset from a pointer to zero, then checks a specific bit in a byte at another offset; if that bit is set, it writes a constant value to the same four-byte location.
- `set_entity_timer_by_flag`: Clears the longword at offset 34 of the structure in a0 and, when bit 7 of the byte at offset 70 is set, stores 35616 there instead; it then calls another routine that updates position and timer with d0 set to 1.
- `reset_entity_timer_value`: Clears the longword at offset 34 of the structure in a0, loads the constant 2 into d0, and calls another routine that updates position and timer.
- `set_entity_frame_and_update`: Stores the constant 3360 into the longword at offset 34 of the structure in a0, replaces it with 38304 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_frame_alt_and_update`: Stores the constant 3360 into the longword at offset 34 of the structure in a0, replaces it with 38304 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `set_entity_frame_and_call_update`: Stores the constant 3360 into the longword at offset 34 of the structure in a0, then calls the position-and-timer update routine with d0 set to 2.
- `set_entity_range_frame_and_update`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_range_alt_and_update`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `set_entity_range_and_call_update`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, then calls the position-and-timer update routine with d0 set to 2.
- `set_entity_wide_frame_and_update`: Stores the constant 10080 into the longword at offset 34 of the structure in a0, replaces it with 43680 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_wide_alt_and_update`: Stores the constant 10080 into the longword at offset 34 of the structure in a0, replaces it with 43680 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `set_entity_wide_and_call_update`: Stores the constant 10080 into the longword at offset 34 of the structure in a0, then calls the position-and-timer update routine with d0 set to 2.
- `update_entity_position_and_timer`: Updates an entity's coordinate fields using 32-bit fixed-point arithmetic and modifies internal timer or counter values.
- `accumulate_structure_value_2`: Increments a field in a structure, performs a 32-bit arithmetic operation using a table, and adds a value to a long field in the structure.
- `update_entity_state_and_bounds`: Updates an entity's spatial coordinates and internal status flags based on conditional checks of its current velocity and movement bounds.
- `update_entity_movement_state`: Updates an entity's spatial coordinates and internal counters based on conditional checks of its current velocity and status flags.
- `update_entity_spatial_state`: Updates an entity's coordinate offsets and internal counters based on conditional checks.
- `recursively_calculate_offset_accumulation`: This routine uses recursion to traverse a structure based on comparison of two short integer fields, incrementing a counter at a specific offset during each step.
- `accumulate_structure_value_3`: Updates a long field in a structure by adding a value retrieved from a table based on conditional checks and byte values.
- `update_structure_field`: Modifies a structure by updating a counter and adding values from a table to a long field based on specific conditions.
- `update_and_accumulate_value`: Resets a short field, increments a counter, and adds a value from a table to a long field in a structure based on conditional checks.
- `update_entity_position_and_state`: Updates an entity's coordinate offsets and internal counters based on conditional checks.
- `update_entity_physics_and_counters`: Updates an entity's movement coordinates, direction flags, and internal counters based on conditional checks.
- `update_entity_state_and_accumulator`: Modifies an entity's status flags, direction, and internal counters based on conditional checks.
- `update_entity_velocity_and_state`: Modifies an entity's velocity and state values based on conditional checks of its current direction and internal counters.
- `update_entity_position_and_velocity`: Updates an entity's coordinate and velocity values by applying an offset retrieved from a table based on the entity's current state and direction.
- `update_entity_state_and_accumulate_offset`: Updates an entity's internal counters and state flags based on conditional checks and table lookups.
- `toggle_state_and_accumulate_offset`: Toggles a two-byte value between zero and a maximum value based on a comparison with a global variable.
- `toggle_and_accumulate`: Toggles a short value between zero and a constant and adds a value from a table to a long field in a structure.
- `decrement_and_accumulate`: Decrements a short field and updates a long field in a structure using values from a table.
- `update_structure_field_with_table_offset`: Copies a word from one offset to another within a structure and toggles a short value between zero and a specific constant.
- `accumulate_structure_value`: Updates a value in a structure by adding an offset derived from a table based on various conditional checks and byte values.
- `accumulate_offset_value`: Adds a value from a global table to a longword in a structure, using different source values based on the contents of specific bytes within that structure.
- `accumulate_value_with_offset`: Adds a value from a global variable to a longword in a structure, applying an additional offset if a specific byte in that structure is non-zero.
- `increment_accumulated_value`: Adds a value from a global variable to a longword in a structure, optionally adding an offset if a specific byte in that structure is non-zero.
- `initialize_structure_data`: Sets specific bytes and words within a structure and performs BCD arithmetic via multiple routine calls.
- `search_table_for_bounds_2`: Validates bounds against global variables or iterates through a table of descriptors to find an entry matching specific range criteria.
- `search_bounds_table`: Iterates through a table of values to find an entry that satisfies specific range comparisons against values stored in a structure.
- `search_table_for_bounds`: Iterates through a table of values to find an entry that satisfies multiple range comparisons against values stored in a structure.
- `return_empty_stack`: This routine is empty and performs no operations before returning.
- `return_stack_value`: returns the value currently stored at the top of the stack.
- `check_coordinate_bounds`: Compares two 16-bit values in d0 and d1 against four 16-bit values in a structure and sets or clears the carry flag based on the result.
- `verify_multiple_ranges`: Performs several range checks by comparing values derived from global variables and pointers against bounds stored in a structure.
- `set_high_bit`: Sets the most significant bit of a byte located at an offset within a structure pointed to by a pointer in a structure.
- `calculate_composite_collision_mask`: Computes a bitmask by performing bitwise OR operations on multiple bytes retrieved from a table using various offsets.
- `update_collision_mask`: Performs a bitwise OR of multiple bytes retrieved from a table using offsets, applies bitwise AND operations with specific masks, and updates a global variable with the result.
- `update_masked_global`: Calculates a bitmask using different table offsets based on a bit test and applies it to a global variable.
- `mask_global_variable`: Calculates a bitmask by performing bitwise OR operations on several bytes from a table and applies it to a global variable.
- `return_empty_stack_2`: The routine performs no operations and immediately returns a value from the stack.
- `execute_bytecode_interpreter_loop`: Iterates through a sequence of addresses stored in a table, executing them as a custom bytecode stream.
- `clear_memory_block`: Fills a specific block of memory with zeros using a loop.
- `clear_global_byte_2`: Calls two other routines and then sets a specific global byte to zero.
- `copy_memory_block`: Copies a block of sixteen words from one location to another and toggles a global byte.
- `modify_registers_and_memory`: Increments a register, modifies a byte in a register, performs a bit test on a memory location, and writes to a memory location using an indexed calculation.
- `mask_bytes`: Performs a bitwise AND operation on two consecutive bytes using a constant mask.
- `empty_routine_2`: This routine contains no executable instructions and performs no operations.
- `process_nested_loops`: Executes nested loops that check specific bits in registers and perform repeated routine calls.
- `copy_data_block`: Copies a block of data from a source table to four destination memory locations using a loop.

### logged disk load from Rick Dangerous (1989)(Micro Style)[cr QTX][a].adf

- `frag_lea_move_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then copies 40672 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_ori`: Short code fragment that loads the address of a fixed memory address into a0, then merges 0 into d0 (4 times in a row).
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### unit:u0#packproof-None#unpacked

- `copy_data_blocks_2`: Copies a block of data from a source pointer to two different destination memory areas using a loop.
- `reset_hardware_and_globals_2`: Sets several hardware registers and global variables to zero or specific constant values.
- `evaluate_table_and_branch_2`: Checks a value in a table via an index and either calls another routine or updates a global variable and a status flag.
- `process_interrupt_logic`: Checks several memory locations and, if specific conditions are met, modifies hardware registers and a table entry before returning via an exception.
- `initialize_memory_tables_2`: Clears several memory ranges, populates a table with specific values derived from an index, and fills a sequence of bytes with a repeating pattern.
- `update_status_flag_and_call_subroutines`: Checks a byte at a memory location and updates it by performing a bitwise OR on three specific bytes from a table; if the resulting byte is non-zero, it returns, otherwise it sets the byte to one and returns; if the initial byte is zero, it calls another routine three times with different table and pointer arguments.
- `parse_command_stream`: Parses a command stream from a buffer in a0, updating a structure in a4 by reading command bytes that can trigger table lookups, data fetches, or state updates.
- `parse_command_byte`: Reads a byte from a0 and updates a structure in a4 by storing a pointer from a table, a byte at offset 20, or a byte at offset 24 depending on the value.
- `update_state_and_fetch_data`: Updates various bytes in a structure at a4 based on a value at offset 32, and eventually loads a 16-bit word from a table into a location at offset 8 of a structure in a6.
- `update_structure_fields`: Writes several values from a structure into another structure, sets specific bits in a byte at offset 28, and optionally copies a word from a pointer located at offset 6 of a structure into offset 14 of the target structure.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6.
- `process_and_call_handler`: Updates several fields in a structure, modifies hardware registers for DMA and interrupts, and calls a routine through a pointer in the structure if a counter is non-zero and not negative one.
- `step_and_clamp_counter_2`: Adds a signed step to a byte counter.
- `clamp_value_with_branch`: Adds a byte from a structure to a value at an offset in a6, branches if the result is negative, otherwise compares a second byte from the structure to the result and potentially updates a value at an offset in a6 before storing a pointer in a6 plus 20.
- `frag_tst_bne_lea_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then returns.
- `update_and_set_pointer`: Adds a byte from a structure to a value at an offset in a6, branches if the result is positive, otherwise checks a bit in a6 plus 28 and if it is zero, clears a byte at offset 28 of a6 and writes a word to a memory location pointed to by a4.
- `execute_iterative_subroutine_calls_2`: Calls a routine twice, then enters a loop that calls the same routine seven times while incrementing a value in a register and adjusting a pointer in a0 by an offset of thirty.
- `update_string_table_2`: Updates a data structure by comparing values against a range, then enters a loop that modifies a string buffer based on bitwise flags in a global variable.
- `redraw_cursor_and_name_buffer_2`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `handle_cia_interrupt`: Writes values to a global variable and CIA registers, then checks a bit in a byte from a memory location to decide whether to write a value to a specific memory location before returning via an exception return.
- `read_joystick_inputs`: Reads bits from CIAA_PRA, JOY0DAT, and JOY1DAT to set various bits in two different global variables.
- `frag_move_rts_movem_addi_bsr_rte`: Short code fragment that copies an address to a fixed memory address, then returns, then saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_move_cmpi_blt_cmp_beq_clr_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares a fixed memory address with 1, then branches if the comparison was less, then compares d0 with a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then copies the top of the stack to d0, then returns.
- `frag_cmpi_blt_bchg_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the comparison was less, then flips bit 7 of a fixed memory address (5 times in a row), then returns.
- `setup_blt_registers_2`: Writes several constant values to a series of registers and memory locations, including hardware registers for DMA and bitplane operations.
- `shift_color_data_2`: Iterates through a source table and stores the left-shifted values into a global variable array, affecting a color register.
- `update_color_palette_via_bitmask`: Clears a sixteen-word table and then performs a multi-pass transformation on those words by applying conditional increments based on bitmasks from another routine, finally shifting each resulting word left by one bit and writing it to the hardware color registers.
- `initialize_and_transform_color_table`: Copies a sixteen-word block of data to a global table, then enters a nested loop that repeatedly performs bitwise reductions on the table entries and writes the left-shifted results to the hardware color registers.
- `calculate_offset_and_call`: Calculates a value based on shifts and additions using registers d0, d1, and d2, then calls another routine.
- `traverse_linked_list_structure_2`: Iterates through a list of bytes, where each non-negative byte is used to calculate offsets for two consecutive calls to another routine, and returns when a byte is negative one.
- `process_structured_data_stream`: Reads a byte from a buffer and, if it is not the end marker, calculates a destination address by adding a value shifted left by five to a base address, calls copy_structured_data_3 to copy data to that address, and increments the source pointer before looping.
- `copy_structured_data_3`: Copies a series of bytes from a source buffer to a destination buffer using a non-contiguous pattern of offsets.
- `initialize_global_values_2`: Stores two specific longword values into two consecutive global variables.
- `rotate_global_values`: Loads two longwords from fixed memory, performs a bitwise rotation and XOR operation between them, and stores the results back into the same locations.
- `frag_move_lea_andi_dbra_rts`: Short code fragment that copies 522 to d0, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d1, then masks d1 with 127, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `execute_conditional_calls_2`: Checks bit 0 of a global variable and calls another routine with 20 if set, then checks bit 1 and calls another routine three times with values 8, 16, and 24 if set, and finally checks bit 2 and calls another routine with 0 if set.
- `validate_and_update_sprite_collision`: Iterates through two memory ranges to verify sprite data structures, then checks if a specific object's position and flags match a target coordinate and bitmask.
- `populate_object_attribute_structure`: Loads sprite dimensions, bitmask offsets, and pointer data from a lookup table into a target structure based on an index provided in the input.
- `update_global_counter_via_conditional`: Clears a word in a global variable and, if two other global words are non-zero, executes a series of subroutine calls and a loop that performs conditional arithmetic on a counter based on bit tests of a global byte, finally storing the resulting counter back into the first global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `assign_global_pointers_2`: Sets several global variables to specific addresses and values, then calls two other routines.
- `process_data_table_2`: Iterates through a table using a pointer to perform conditional updates and assignments to global variables.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `execute_dual_pointer_call_sequence`: Derives two different base addresses from a global pointer by applying a bitmask and an offset, then executes two distinct sequences of subroutine calls using those addresses.
- `process_graphics_table_loop`: Decrements a value in a global variable and enters a loop that performs bitwise operations on a pointer, executes several routines, and updates a global counter until it reaches seven.
- `update_graphics_table_and_loop`: Increments a value in a global variable, performs a series of memory address calculations to locate a structure, and executes a sequence of routines while iterating through a loop controlled by a global counter.
- `execute_partial_sequence_of_calls`: Calls several routines, then calculates a base address from a global pointer and bit-changed value to perform a sequence of calls, and finally clears two memory locations.
- `execute_nested_loop_calls_2`: Executes a nested loop structure that calls another routine twice per outer iteration, using bytes read from a source table to calculate bit-shifted offsets into a destination table via a pointer from a global variable.
- `configure_blt_hardware_2`: Updates hardware registers for bitplane transfers and waits for the DMA controller to complete operations.
- `populate_structure_from_lookup_table`: Calculates a destination address based on a global variable and a table pointer, then uses nested loops to copy four 32-bit words from a lookup table into a series of structures.
- `copy_structured_data_4`: Copies a series of bytes from a source table to a destination table using specific non-contiguous offsets.
- `execute_blt_transfers`: Performs four Blitter transfers by setting the source, destination, and size registers, waiting for the DMA controller to signal completion via a loop.
- `clear_data_table`: Iterates through a table starting at a global variable, checking for a word value of negative one at each entry; if not found, it clears a word at the current pointer and two words at offsets 22 and 28 before moving to the next entry.
- `set_structure_flags`: Sets a word at the pointer in a0 to zero and then, depending on the state of bit 15 of a value at a global address, sets bit 2 of either offset 22 or offset 28 of the structure in a0.
- `update_blt_graphics_table`: Iterates through a table of structures, checking flags and bitmasks to perform a series of Blitter transfers.
- `update_structure_data_and_bitmask`: Checks a global variable for an end marker and, if not found, updates several fields in a structure by adding a value from a global address.
- `initialize_state_memory_blocks`: Sets three consecutive bytes to zero, three bytes to six, a longword and a word to zero, and four bytes to two hundred fifty-five.
- `frag_tst_beq_movem_lea_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 4 to d0, then calls another routine, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `unpack_bcd_nibbles`: Takes a 32-bit value from a register, performs BCD adjustments via multiple calls to process_bcd_value, and then extracts four nibbles from a source memory location to store them into four consecutive global variables.
- `clear_and_call_routine_3`: Checks if a function pointer is non-zero, calls it, and then sets that pointer to zero.
- `execute_and_clear_function_pointer_2`: Checks if a global function pointer is non-zero, executes the routine it points to, and then clears the pointer to zero.
- `clear_and_execute_callback_2`: Checks if a global pointer is non-null, executes the routine at that address, and then clears the pointer to null.
- `frag_move_tst_beq_subi_dbra_bsr_rts`: Short code fragment that copies an address to the memory at a0, then copies 24158 to the memory at an offset from a0, then tests d1, then branches if the last result was zero, then subtracts 1 from d1, then copies d2 to an indexed entry from a0, then loops back while counting down d1, then calls another routine, then returns.
- `load_table_entry_to_globals_2`: Calculates an offset into a table using a multiplier and loads a series of words and a longword into global variables.
- `copy_and_initialize_data_2`: Copies a block of memory from one location to another using a loop and then initializes several global variables and pointers with values from a data structure.
- `frag_movem_movea_bsr_move_bchg_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to d0, then flips bit 15 of d0, then copies d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_global_bytes_2`: Calls a routine, writes the value 255 to four consecutive bytes starting at a global address, calls four other routines, and returns.
- `clear_memory_blocks_2`: Clears four memory blocks of varying sizes using a loop based on a value in a register.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `decrement_and_adjust_bcd`: Decrements a byte in a global variable and, if it reaches zero, resets it to 25, performs a BCD adjustment using two values, and stores the result in a 32-bit global variable.
- `execute_conditional_callback_3`: Checks if a word at a global address is zero, then performs a range check on a value from a structure, calls a routine, executes a function pointer from a register, and conditionally calls another routine if a bit is set in a structure member.
- `reset_game_state_variables_2`: Clears several global memory locations to zero, sets one to two hundred fifty-six, sets two locations to six, and sets two locations to two hundred fifty-five before returning.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (6 times in a row), then returns.
- `update_collision_mask_logic`: Copies several bytes from one set of global memory locations to another, then performs complex range checks, bitwise manipulations, and pointer arithmetic to update collision-related data structures and global state flags.
- `process_complex_data_logic`: Sets several global bytes and words, clears a word in a global variable, and performs a series of range checks, table lookups, and pointer updates based on various global flags and arithmetic results.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_global_flags_2`: Calls another routine and, if the carry flag is set, clears a word in a global variable and sets bit 2 of two different global variables.
- `check_range_bounds_2`: Compares values from a structure pointed to by a register against two sets of bounds provided in other registers, setting the carry flag if the values are within range.
- `validate_range_bounds_2`: Checks if a value derived from a global variable and a pointer falls within two specified ranges defined by other global variables, otherwise it sets the least significant bit of the condition code register and returns.
- `verify_bit_and_range_bounds`: Calculates an index from two registers to check a specific bit in a table, then verifies if the values in those registers fall within two sets of inclusive ranges defined by global variables; it sets the carry flag if all conditions are met, otherwise it clears it.
- `merge_attribute_table_data`: Calculates a pointer to a specific data block using bitwise shifts and additions on registers, then performs a series of bitwise OR operations to merge multiple byte values from a table into two temporary registers.
- `dispatch_structure_updates`: Checks a 16-bit value at offset 58 of a structure and, if zero, calls three different routines and a library function; otherwise, it performs conditional logic involving a pointer at offset 42, updates a 32-bit value at offset 34 from a table, and concludes by calling another routine with d0 set to 0, 1, 2, or 3.
- `update_structure_counters_and_bounds`: Decrements a 16-bit value at offset 68 of the structure in a0 and, if it reaches zero, calls another routine; otherwise, it updates a 32-bit value at offset 52 and decrements a 16-bit value at offset 6 of the structure.
- `update_structure_bounds_and_counters`: Checks and updates various fields within a structure pointed to by a0, including incrementing or decrementing 16-bit values at offsets 4 or 6, performing 32-bit arithmetic using values at offsets 6, 8, and 10, and modifying bytes at offsets 7, 42, 44, 48, and 72 based on conditional checks and comparisons against global variables.
- `initialize_structure_data_2`: Sets specific bytes and words within a structure and performs BCD arithmetic via multiple routine calls.
- `check_list_bounds`: Checks if values derived from a structure in a0 fall within specific ranges defined by global variables, or iterates through a list of structures starting at a global address to perform the same range checks.
- `check_bounds_against_structure`: Compares two 16-bit values in d0 and d1 against four 16-bit values stored at offsets 60, 62, 64, and 66 of a structure pointed to by a0, setting the carry flag if all comparisons pass and clearing it otherwise.
- `validate_multiple_bounds`: Checks if values derived from two different global variables fall within specific ranges defined by offsets 4 and 6 of a structure pointed to by a0.
- `frag_move_movea_bset_rts`: Short code fragment that copies a1 to the stack, then copies the memory at an offset from a0 to a1, then sets bit 7 of the memory at an offset from a1, then copies the top of the stack to a1, then returns.
- `update_collision_mask_2`: Calculates a bitmask by performing bitwise OR operations on several bytes retrieved from a table using offsets stored in a data structure, then applies this mask to a global variable.
- `clear_memory_block_2`: Fills a specific block of memory with zeros using a loop, decrementing a counter and advancing a pointer until the counter reaches zero.
- `frag_bsr_lea_clr_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then clears a fixed memory address, then returns.
- `initialize_and_transform_color_table_2`: If a global byte matches a specific value, it copies a sixteen-word block of data to a global table and then calls a routine to transform that table.
- `execute_infinite_loop_of_subroutines`: Enters an infinite loop that repeatedly calls several other routines and performs conditional loops based on bit 7 of a global variable and a counter initialized to 175.
- `copy_memory_blocks`: Copies 1024 words from a source address to four different destination memory areas using a loop.
