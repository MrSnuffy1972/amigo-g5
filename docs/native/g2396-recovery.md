# Game 2396 (SuperObliteration v1.1): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02396). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1099035 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 22 raw-word lines |
| Functions named and described | pass, 373 of 373 named (0 author symbols), 373 of 373 described (115 by rule, 229 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4580 of 4580 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 21248 bytes, 170 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8912 of 8912 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 274651 |
| code | 32946 |
| data | 791391 |
| padding | 47 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| SuperObliteration | 4 | 5673 | 161 |
| game.slave | 1 | 89 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 96 | 30 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 3114 | 170 |

## Cases handled

- SuperObliteration_v1.1/SuperObliteration_v1.1.hdf: hard-disk image (AmigaDOS OFS, 1184 blocks): its filesystem parses and all 6 files in it are byte-identical to the extracted tree SuperObliteration_v1.1_hdf, which is recovered file by file; no block outside the filesystem holds data
- 9 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- SuperObliteration_v1.1/SuperObliteration_v1.1_hdf/SuperObliteration/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `execute_event_dispatch` (SuperObliteration): Retrieves function pointers from a table and executes them after updating several global variables and memory locations. Kind: loader/sabotage path. Pass path: The routine performs a series of indirect calls to system/hardware pointers (likely Amiga Exec/Custom Chip vectors) and then proceeds to overwrite a series of function pointers (pcRam00000064 through pcRam00000078) with a specific routine (.
- `fill_memory_block` (runtime segment an address): Writes a 32-bit value to four consecutive memory locations and modifies a global variable using bitwise operations. Kind: memory integrity/checksum trap. Pass path: execution continues to the next instruction after the memory fill/check.

## Functions


### SuperObliteration

- `execute_event_dispatch_2`: This routine is identical to the first routine and performs the same sequence of pointer dereferencing, global variable updates, and hardware register modifications.
- `execute_event_dispatch`: Retrieves function pointers from a table and executes them after updating several global variables and memory locations.
- `mask_interrupt_register`: Reads a value from a hardware register and stores the result with the highest bit cleared into a global variable.
- `dispatch_entity_event_logic`: Processes input or state events by looking up function pointers in a table and executing them.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `initialize_memory_blocks`: Sets several bytes and words at specific offsets in a memory block and clears a series of consecutive memory locations using a loop.
- `initialize_entity_state_structure`: Initializes a large data structure by setting numerous fields to zero or specific constant values, including several calls to other routines and a loop that clears a global variable array.
- `initialize_data_tables`: Clears a series of memory locations and initializes a table with specific values using a loop.
- `update_palette_and_data`: Swaps data within a table based on a comparison and copies bytes from a source to a destination while potentially updating color values.
- `fill_pattern_table`: Populates a table with repeating sequences of bytes in a loop.
- `update_control_registers`: Writes specific values to a series of memory locations based on the range of a provided unsigned short value.
- `update_entity_state_and_timers`: Updates entity status flags, decrements various countdown timers, and manages state transitions by resetting specific structure fields and calling other routines.
- `update_masked_value_2`: Fetches a byte from a table using a masked value from a memory offset and updates a secondary memory location.
- `load_masked_value`: Loads a byte from a table into a memory location combined with another value, provided a specific condition is met.
- `modify_masked_value`: Increments or decrements a word in a memory location based on bits in a byte, then masks the result to four bits.
- `update_status_flags_2`: Checks bits in a byte to update a specific memory location and a word, then returns a masked value.
- `clear_byte`: Sets a single byte at a specific offset in a memory block to zero.
- `accumulate_masked_nibble_2_2`: Retrieves a byte from a table based on a masked nibble and stores it in a memory location.
- `accumulate_masked_nibble_2`: Writes a byte to a memory location and modifies a word at an offset using addition or conditional increments and decrements, then applies a four-bit mask to the result.
- `accumulate_masked_nibble`: Adds a byte from a pointer to a word in a memory location or increments it under specific conditions, then masks the result to four bits.
- `accumulate_and_mask_nibble`: Adds a byte from a memory location to a word stored at a pointer offset and then masks the result to keep only the lower four bits.
- `copy_structured_data`: Calculates an offset from two bytes and copies a block of data from that location into a destination structure.
- `process_joystick_input_logic`: Updates internal state flags and counters based on joystick button press patterns.
- `update_status_flags_3`: Modifies a byte at offset 1965 in a structure and sets another byte at offset 1cf4 to the value 9, then loads a memory address into a0 and performs a multiplication operation on a word value before branching.
- `frag_divu_move_bra`: Short code fragment that divides d0 by 2 (unsigned), then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_neg_tst_bne_mulu_bra`: Short code fragment that negates d0, then tests the memory at an offset from a5, then branches if the last result was not zero, then multiplies d0 by 2 (unsigned), then jumps to another point in the code.
- `process_joystick_input`: Reads joystick state from CIAA_PRA and updates global variables based on button states and previous values.
- `initialize_data_table`: Fills a table with three specific word values using a loop and sets a global byte to a constant value.
- `process_data_blocks`: Iterates through a table of structures, updating a counter in each and performing operations involving a global variable and other routines.
- `update_clamped_values`: Calculates a value based on the sum of two words, clamps it between two other stored values, and updates several offsets in a structure including an incremented value and a decremented version of the clamped result.
- `increment_byte_with_limit`: Increments a byte in a structure and resets it to zero if it exceeds a specified threshold.
- `update_structure_counters`: Increments a byte in a structure and updates two other word-sized fields based on the result and a threshold.
- `set_structure_value`: Sets a word in a structure to a specific value based on the state of a signed word and a flag.
- `accumulate_absolute_value`: Adds the absolute value of a word to a byte and wraps that byte by subtracting four if it exceeds three.
- `calculate_complex_offsets`: Computes two new values by adding elements from a global table and other memory locations to existing values, while also updating a byte and potentially setting a flag based on a character wrap-around.
- `dispatch_with_header`: Writes two words to a structure and calls another routine if two specific word fields are not negative one.
- `copy_structure_fields`: Writes two words to a structure and copies a pair of words to a different location within the structure based on a flag.
- `validate_and_update_state`: Checks if two short integer values at specific offsets within a structure are not negative one.
- `update_object_offset_coordinates`: Writes two constant values to a structure and then copies a pair of values from one memory location to another based on a conditional byte check.
- `initialize_structure_data`: Writes five words to a structure and stores a pointer to a global variable in it.
- `initialize_structure_data_alt`: Writes five words to a structure and stores a pointer to a global variable in it using different values.
- `increment_global_list_elements`: Iterates through a table of structures, checking flags and pointers, and increments a byte in each valid entry.
- `update_list_from_table`: Iterates through a table and copies word values into a structure based on a flag and the contents of the table entries.
- `update_sprite_list`: Iterates through a nested list of data structures and updates sprite-like attributes based on a flag.
- `process_object_list`: Iterates through a multi-level table of objects and calls another routine if specific coordinate and status conditions are met.
- `update_object_physics`: Iterates through a table to update sprite attributes and performs arithmetic on signed integer values within the data structures.
- `update_limited_objects`: Iterates through a list of five objects and calls another routine if their coordinate and status fields are valid.
- `update_entity_bounds`: Iterates through a list of five objects and updates their coordinate and bounding box data if they meet specific bitwise and value criteria.
- `update_parameters_alternate`: Checks if two short values are valid before writing specific constants to a structure and calling another routine.
- `update_object_parameters_2`: Writes constants to a structure and then updates one of two possible coordinate pairs based on a flag.
- `tiny_moveq_move`: Small routine of 2 instructions that loads 0 into d2, then copies 200 to d0.
- `update_entity_with_input`: Writes several constants to a structure and updates a coordinate pair using a value passed in a register.
- `validate_and_update_structure_fields`: Checks if two specific short integer values at an offset from a pointer are not equal to negative one.
- `update_parameter_with_offset`: Calculates a value by adding an offset to a global variable and writes it to one of two possible coordinate pairs along with a constant.
- `initialize_entity_data`: Stores a series of constant values into a data structure and sets a pointer to a global variable.
- `copy_memory_block`: Copies nine hundred bytes from a source pointer stored in a structure to a global destination buffer.
- `transform_and_copy_sprite_data`: Iterates through a source buffer to perform a mathematical transformation on each byte, then uses the resulting values as indices to copy multi-word data blocks from a lookup table into a destination buffer.
- `decrement_and_check_counter`: Decrements a byte at an offset from a pointer and performs conditional updates to several other offsets based on the result and global variables.
- `decrement_multi_byte_counter`: Decrements a three-tier counter consisting of a global variable and two local bytes.
- `update_data_from_table`: Iterates through a global variable and, if a byte differs from its successor, copies a block of data from a table based on a shifted index.
- `copy_nested_blocks`: Performs a nested loop to copy blocks of data from a source to a destination with a fixed stride.
- `expand_data_blocks`: Uses a nested loop to copy data from a table into a global variable, using an index derived from the values within the global variable.
- `process_and_update_attributes`: Calculates offsets based on an input, modifies a sequence of bytes, and then copies attribute data from a table for non-zero values.
- `load_attributes_from_index`: Loads a byte from an offset, uses it as an index into a table, and copies five consecutive bytes from that table into global memory.
- `load_attributes_by_digits`: Splits a byte into two digits and uses them to index into a table to copy multiple attribute blocks into a global variable.
- `batch_load_attributes`: Iterates through a null-terminated string and uses each byte to index into a table to copy attribute blocks into a destination buffer.
- `modify_status_byte`: Sets a byte to a specific value based on a comparison of a word, and may increment or decrement another byte before masking it to a single bit.
- `update_offset_tables_core`: Calculates a delta based on byte-level arithmetic and applies it to two separate tables of 16-bit words.
- `conditionally_update_global_byte`: Checks a byte at a specific offset within a structure; if it is zero, it updates a global variable by combining two bytes from the structure into a single value and then calls itself twice recursively.
- `calculate_pointer_offsets`: Calculates a value based on a table entry and several offsets, then stores a pointer and several bytes from a derived memory location into a structure.
- `compare_memory_blocks`: Compares three consecutive memory blocks of a specific size and, if they do not match and certain flags are zero, sets a flag and two integer values.
- `update_entity_state_and_attributes`: Checks if an entity's position is within a specific bounding box and then updates its internal state, attributes, or properties based on its current type.
- `adjust_position_values`: Adjusts two 16-bit values based on a comparison between a signed value and another 16-bit value, then clears several bytes and sets a specific byte to one.
- `check_table_conditions`: Checks a byte in a table and a secondary condition to set a byte to one or zero based on the results.
- `scan_collision_area`: Iterates through a 2D grid or bounding box defined by coordinate offsets to check for non-zero values in a data table.
- `modify_coordinate_values`: Adjusts a 16-bit value and a global variable based on the sign of an input, then clears two 16-bit values in a structure.
- `update_status_flags`: Modifies a 16-bit value in a structure and, if a specific flag is zero, resets several bytes and sets a flag to one.
- `check_character_match`: Checks if a character at a specific memory location is an exclamation mark or a double quote, and if so, sets a flag and two integer values.
- `copy_data_blocks`: Iterates through a list of pointers to copy blocks of data from one table to another, incrementing an index and clearing a pointer when a limit is reached.
- `validate_collision_mask_and_update_state`: Iterates through a list of object structures to verify their spatial offsets against a collision bitmask or table.
- `check_entity_collisions_2`: Iterates through nested lists of data structures to perform bounding box intersection tests and updates status flags accordingly.
- `update_entity_animation_state`: Calculates a new animation frame index based on a timer and spatial bounds, then updates the entity's state byte and animation metadata.
- `update_entity_attribute_table`: Iterates through a list of data structures to update spatial coordinates and status flags.
- `adjust_table_values`: Increments two short values based on a specific byte value and then updates a table of values using a loop.
- `process_data_loop`: Iterates through a loop to update a table of values using a random number generator and toggles a state flag.
- `update_entity_counters`: Iterates through a table of structures to update a byte field based on comparisons between a value in the structure and a global threshold.
- `iterate_entity_attributes`: Loops through a table of data structures and calls another routine if a specific byte in the structure is non-zero.
- `copy_memory_block_2`: Copies a block of data from a source address to a destination address using a loop.
- `clear_memory_block`: Fills a block of memory with zeros.
- `initialize_entity_table`: Populates a table with specific constant values and sets two word fields to all ones.
- `populate_entity_attribute_table`: Iterates through a source data structure to populate a table of entity attributes, copying specific fields such as coordinates, status, and type.
- `sync_entity_data`: Copies several fields from one set of structures to another, occasionally resetting pointers and a word value if a specific byte is non-zero.
- `reset_entity_fields`: Clears multiple specific byte offsets within a series of repeating data structures.
- `process_entity_logic`: Performs arithmetic on structure fields and updates a pointer table, potentially resetting specific bytes in a structure if a condition is met.
- `adjust_entity_positions`: Updates two different coordinate fields in a table of structures by adding a signed value and incrementing or decrementing a counter based on the result.
- `update_entity_position_and_collision`: Iterates through a list of entities to update their spatial coordinates using relative offsets and checks for collisions against a data structure.
- `decrement_coordinate_x`: Subtracts a value from a word at a specific offset in a structure, handling wrap-around for negative values and setting a flag.
- `decrement_coordinate_y`: Subtracts a value from a word at a different offset in a structure, handling wrap-around for negative values and setting a flag.
- `update_counters_in_table`: Iterates through a table of structures, decrementing a counter and incrementing two other values if certain conditions are met.
- `process_table_entries`: Processes a list of entries by performing calculations based on table values and updating a global structure or memory location.
- `clear_memory_block_2`: Fills a specified block of memory with zeros using a loop.
- `read_joystick_state`: Reads the CIAA_PRA register and combines it with a global variable to return a byte representing button states.
- `frag_eori_andi_movea_move_ror_rts`: Short code fragment that exclusive-ors 8 into d2, then masks d6 with 0, then copies an address to a0, then copies the memory at a0 to d0, then copies 0 to the memory at a0, then exclusive-ors 255 into d0, then rotates d0 right by 1, then copies d0 to the memory at an offset from a5, then returns.
- `update_random_seed`: Updates a global variable by multiplying it by two or performing an XOR operation with a constant.
- `update_game_state_and_parse_data`: Updates several state variables within a structure based on specific conditional checks and decrements a counter.
- `set_hardware_pointers`: Writes the address of a global variable and a constant into the hardware registers at a fixed address.
- `copy_data_from_string`: Uses a string as an index to copy bytes from a table into a destination buffer.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `populate_split_word_table`: Splits a 32-bit value into two 16-bit components and stores them in a table.
- `store_long_values_wide`: Splits a 32-bit value into two 16-bit parts and stores them in a table, advancing the pointer by eight words per iteration.
- `store_long_values_narrow`: Splits a 32-bit value into two 16-bit parts and stores them in a table, advancing the pointer by four words per iteration.
- `update_object_position_and_offset`: Calculates a new coordinate value using a combination of register data and table lookups, then writes this value along with a secondary offset into a structure.
- `update_entity_position_and_bounds`: Calculates new coordinate and bounding box values for an object using scaling factors and offsets from a data table.
- `update_sprite_attribute_list`: Calculates new coordinate and attribute values for a set of sprite-like objects and writes them to a data structure.
- `update_object_parameters`: Calculates a value based on a table and several inputs, then writes multiple fields to a structure pointed to by a register, including three sequential updates to a specific integer field.
- `update_object_parameters_alternate`: Calculates a value based on a table and several inputs, then writes multiple fields to a structure pointed to by a register, with different initial values for some fields compared to another routine.
- `decrement_value_loop`: Calls another routine and decrements a value through a pointer based on several byte checks.
- `increment_value_loop`: Calls another routine twice and increments a value through a pointer based on comparisons with global variables and table entries.
- `decrement_byte_at_offset`: Decrements a byte located at a specific offset from a pointer stored in a register.
- `extract_nibbles_from_pointer`: Extracts a low nibble from a byte at a pointer and stores it in a global variable, then splits the second byte of that pointer into two nibbles stored in separate global variables.
- `extract_nibbles_from_pointer_alt`: Extracts a low nibble from a byte at a pointer and stores it in a global variable, then splits the second byte of that pointer into two nibbles stored in separate global variables using a different pointer.
- `initialize_entity_data_entry`: Iterates through a list of entities to initialize their data structures, calculating specific attribute offsets and copying large blocks of state data from a source table into a destination table.
- `update_entity_collision_and_velocity`: Checks an entity's position against boundary constraints and sprite dimensions to set collision flags.
- `find_minimum_area`: Iterates through a table of structures to find the one with the smallest calculated area based on width and height fields, then sets a flag in that structure and returns a value from it.
- `encode_sprite_data`: Iterates through a table to calculate memory offsets and encode bitwise data into a series of destination buffers.
- `initialize_game_assets`: Initializes system components by calling initialization routines, clearing memory blocks, and copying data from a global table into specific memory locations.
- `call_initialize_twice`: Calls another routine two times in succession.
- `call_data_initialization`: This routine calls another routine that populates a series of eight-byte blocks with a repeating sequence of specific byte values.
- `execute_loop_and_add_constant`: Executes a routine within a loop three times and returns the result of the last call incremented by a constant.
- `initialize_data_blocks`: Fills a series of eight-byte blocks with a repeating sequence of specific byte values.
- `process_joystick_and_menu_input`: Reads joystick movement and button states from hardware registers to update input structures and manage menu navigation.
- `check_and_update_status`: Checks if a 16-bit value at a specific offset equals four, and if so, changes it to seven.
- `reset_status_value`: Checks if a value at a specific offset in a structure is 4, 5, or 6, and if so, sets it to 0.
- `set_global_on_interrupt`: Checks a bit in a hardware register and sets a global variable to a specific value if the bit is set.
- `frag_move_swap_add_adda_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at a0, then swaps the halves of d0, then adds d2 to d0, then adds 16 to a0, then loops back while counting down d1, then returns.
- `store_split_longword`: Splits a longword into two separate words and stores them into a table at increments.
- `copy_indexed_data`: Iterates through a string to calculate an index and copies blocks of data from a global table to a destination.
- `update_input_state`: Reads bits from a hardware register and a structure to construct a byte value, then updates a structure with new word values.
- `load_sprite_data`: Calculates an offset based on a character value and copies multiple words of data from a source table to a destination table.
- `copy_block_data`: Performs a nested loop to copy data from a source memory location to a destination memory location.
- `expand_directional_data`: Calls another routine to process data related to directional control.
- `expand_joystick_data`: Calls another routine to process data related to a joystick button.
- `expand_start_game_text`: Calls another routine to process text related to starting the game.
- `expand_generic_text`: Calls another routine to process text data.
- `expand_game_end_text`: Calls another routine three times to process text related to game completion or continuation.
- `populate_character_graphics`: Iterates through a string to index into a global table and copies sixteen words of data for each character encountered.
- `expand_character_data`: Reads a string and uses each character to index into a global table, copying 16 words of data for each character.
- `frag_tst_beq_bmi_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was negative, then jumps to another point in the code.
- `frag_move_tst_bpl`: Short code fragment that copies 1 to the memory at an offset from a5, then copies 2 to the memory at an offset from a5, then copies 14 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not negative, then copies 0 to the memory at an offset from a5.
- `decrement_value_based_on_data`: Iterates through a data structure to decrement a word value based on specific byte patterns found at offsets from a pointer.
- `increment_byte_with_wrap`: Increments a byte at a specific memory location and wraps it to 0 if it reaches 3.
- `increment_value_based_on_data`: Compares bytes from a data structure and global variables to increment a word value based on specific conditions.
- `decrement_byte_with_wrap`: Decrements a byte at a specific memory location and wraps it to 2 if it falls below 0, while also decrementing an adjacent byte.
- `extract_nibbles_from_pointer_2`: Extracts a nibble from the first byte of a memory location into a global variable and splits the second byte into two nibbles stored in separate global variables.
- `extract_nibbles_from_pointer_3`: Reads a byte from a pointer to store its lower nibble in a global variable and stores the upper and lower nibbles of the following byte into two other global variables.
- `initialize_music_system`: Walks a byte table to build a pointer table for music samples, clears several global variables, and resets various counters and values.
- `clear_audio_dma`: The routine writes to the four audio volume registers and to the DMA control register, setting the audio channels off and clearing DMA enables.
- `process_audio_parameters`: Updates audio hardware registers and memory locations by iterating through a loop and calling routines to set channel parameters.
- `update_audio_channel_parameters`: Updates audio hardware control structures by fetching sample data, pitch, and volume parameters from a lookup table based on a command byte.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_control_structure_state`: Updates a control structure by performing conditional arithmetic, bitwise masking, and pointer manipulation based on a command byte.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_hardware_registers`: Retrieves a pointer from a table and writes specific constant values to various offsets within a structure.
- `update_color_and_xor`: Sets a global variable to a specific value and performs a bitwise XOR operation on a memory location.
- `set_interrupt_handler`: The routine writes a pointer to another routine into a global variable.
- `update_interrupt_state`: Modifies a global variable and performs bitwise operations on a byte from memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `empty_routine`: This routine contains no executable instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_memory_block`: Writes a 32-bit value to four consecutive memory locations and modifies a global variable using bitwise operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_status_byte`: Decrements a counter at offset 86 of a global structure and updates a 32-bit value at offset 6198 of the same structure, then reads a 16-bit value from another global structure and stores it at offset 8 of the first structure before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_word_to_memory`: Copies a word from one memory location to another.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `open_library_and_patch_memory`: Opens the dos.library by name through the exec base in the system variable at offset 4 of the resident library list, stores the returned library pointer into a global variable, then patches four immediate word values at specific offsets within a structure pointed to by a field of the library's internal table.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (asr.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_pea_move_tst_andi_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies 136 to a fixed memory address, then tests a fixed memory address, then masks a fixed memory address with 191, then copies 8 to a fixed memory address, then copies 49160 to a fixed memory address, then returns.

### OSEmu.400 (raw code file, load address unknown)

- `generate_code_sequence`: Generates a sequence of code instructions in memory by writing specific opcodes and addresses, then updates pointers and continues writing until reaching a boundary condition.
- `frag_bsr_movea_move_sf_lea_bra`: Short code fragment that calls another routine, then copies d0 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a0 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `manage_linked_list_node`: Allocates memory for a linked list node, sets its type field to 9, clears its status byte, stores a pointer in the node's data field, and inserts the node into a linked list.
- `compare_strings`: Compares two null-terminated strings byte by byte and returns zero if they match, otherwise returns -1.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_interrupt_vectors`: Initializes interrupt vector table entries by writing jump instructions with specific subroutine addresses into memory locations, setting up handlers for various system interrupts.
- `initialize_device_structures`: Allocates and initializes multiple device structure entries with various fields including pointers, constants, and zero-filled regions, then sets up a final structure with a decrementing loop.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies an indexed entry from a1 to d1, then copies d0 to an indexed entry from a1, then copies d1 to d0, then restores saved registers from the stack, then returns.
- `set_global_variables`: Sets a global variable to a specific value and then calls a system trap function before returning.
- `frag_movea_move_andi_jmp`: Short code fragment that copies the top of the stack to a0, then copies a7 to the user stack pointer, then copies d0 to a7, then masks the status register with 57343, then jumps to the address in a0.
- `set_message_fields`: Calls a routine via a table and, if the call returns a non-zero pointer, writes a byte value, a pointer from a register, and a word from a register into fields of the structure pointed to by the returned pointer.
- `frag_move_beq_moveq_movea_jmp`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then loads 255 into d0, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a0 to a1, then jumps to another point in the code.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `setup_object_with_properties`: Allocates memory for an object, sets specific properties including a byte value, clears a field, writes a byte from a register, and initializes linked list fields of the allocated structure.
- `frag_moveq_movea_jsr_clr_bra`: Short code fragment that loads 34 into d0, then copies a0 to a1, then calls another routine, then clears the top of the stack, then jumps to another point in the code.
- `clear_object_flags`: The routine clears a flag field in a structure pointed to by a pointer.
- `set_interrupt_enable_bit`: Sets a single bit in the 32-bit interrupt-enable mask at offset 18 of the custom interrupts structure pointed to by offset 276 of the exec base, using the bit number supplied in d0.
- `frag_cmpi_beq_movea_move_bclr_rts`: Short code fragment that compares d0 with 255, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to d1, then clears bit d0 of d1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_movea_move_and_not_or_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the stack, then masks d0 with d1, then inverts d1, then masks d1 with the memory at an offset from a0, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then copies the top of the stack to d0, then returns.
- `frag_move_tst_bne_movea_rts`: Short code fragment that copies a1 to the stack, then tests the top of the stack, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `process_linked_list_elements`: Processes elements in a linked list by calling another routine for each element, storing results into the list, and returning a pointer to the processed structure or an error code.
- `frag_moveq_bset_bra`: Short code fragment that loads 0 into d0, then sets bit 31 of d0, then jumps to another point in the code.
- `iterate_through_structure_elements`: Iterates through elements of a structure using a counter, calling a system routine for each iteration until the counter reaches zero.
- `frag_cmpa_bls_lea_move_subq_bne_rts`: Short code fragment that compares a1 with a0, then branches if the comparison was lower or same (unsigned), then loads the address of an indexed entry from a0 into a0, then loads the address of an indexed entry from a1 into a1, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `process_memory_bits`: Processes a memory region by setting bits in a bitmap based on input parameters and calculates offsets within a fixed-size structure.
- `compare_addresses`: Compares addresses in registers and sets a counter based on comparison results, then branches to different locations depending on the outcomes.
- `frag_cmpa_bcs_moveq_movea_rts`: Short code fragment that compares a1 with 4096, then branches if the carry flag is set, then loads 2 into d0, then copies the top of the stack to a0, then returns.
- `frag_move_addq_bsr_tst_beq_movea_rts`: Short code fragment that copies d1 to the stack, then adds 4 to d0, then calls another routine, then copies the top of the stack to d1, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies d1 to the memory at a0 (advancing a0), then copies a0 to d0, then returns.
- `frag_move_bra`: Short code fragment that copies the memory just below a1 (moving a1 down) to d0, then jumps to another point in the code.
- `process_linked_list_node`: Processes a linked list node by checking conditions on a register value and performing memory operations based on those conditions, then calls another routine to manage the node.
- `iterate_and_clear`: Iterates through a data stream, skipping over specific markers, and clears a series of memory locations when a condition is met.
- `frag_movem_move_andi_bne_lea_movea_bsr`: Short code fragment that saves registers on the stack, then copies d1 to d2, then masks d2 with 4, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies a location in the code to a3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_cmpa_beq_bsr_bra`: Short code fragment that copies a location in the code to a0, then compares a0 with 0, then branches if the last result was zero, then copies a location in the code to a3, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bne_addi_bra`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was not zero, then adds 64 to d3, then jumps to another point in the code.
- `compute_and_update_values`: Computes values based on input parameters and updates a running total by comparing and adjusting against thresholds, returning a final computed value.
- `calculate_pointer_offset`: Checks if a global variable is non-zero and compares an input address against a reference value, then calls another routine with calculated offsets and returns a sum of values.
- `check_and_clear_bits_in_memory`: Checks bits in a memory region for specific patterns and clears them if conditions are met, returning a computed value based on input parameters.
- `frag_movem_movea_tst_beq_bra`: Short code fragment that saves registers on the stack, then copies a0 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `frag_tst_beq_movea_bsr_bra`: Short code fragment that tests the memory at a2, then branches if the last result was zero, then copies the memory at a2 to a2, then copies the memory at an offset from a2 to a0, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_tst_beq_movea_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `link_nodes_2`: Links nodes in a data structure by comparing addresses, updating pointers, and maintaining chain connections between elements through memory operations.
- `frag_move_rts_3`: Short code fragment that copies the memory at a2 to the memory at a1, then copies a2 to the memory at an offset from a1, then copies a1 to the memory at an offset from a0, then copies a1 to the memory at a2, then returns.
- `link_nodes`: Links nodes in a data structure by updating pointers and maintaining chain connections between elements.
- `frag_move_movea_rts`: Short code fragment that copies the memory at a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then copies a1 to the memory at a0, then copies a1 to the memory at an offset from a0, then copies the top of the stack to a2, then returns.
- `manage_linked_list_nodes`: Manages linked list node operations by copying data between nodes and updating pointers based on conditional checks, handling both empty and non-empty node conditions.
- `update_linked_list_pointers`: Updates linked list pointers by moving data between nodes and adjusting the head pointer of the list, performing conditional operations based on node values.
- `frag_movea_bsr_bra`: Short code fragment that copies a2 to a0, then calls another routine, then jumps to another point in the code.
- `frag_movea_bsr_bra_2`: Short code fragment that copies a2 to a0, then calls another routine, then jumps to another point in the code.
- `rearrange_linked_list_nodes`: Rearranges linked list nodes by copying data between them, updating pointers in the process, and returning a pointer to the updated structure.
- `frag_movea_move_rts`: Short code fragment that copies the memory at a0 to a2, then copies the memory at a2 to the memory at a0, then copies the memory at an offset from a2 to the memory at an offset from a0, then copies the top of the stack to a2, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `update_linked_list_node`: Updates a linked list node by moving data from one location to another and adjusting pointers, then returns a pointer to the moved data.
- `frag_move_movea_rts_2`: Short code fragment that copies a2 to d0, then copies the memory at a2 to the memory at a0, then copies the memory at an offset from a2 to the memory at an offset from a0, then copies the top of the stack to a2, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_andi_beq_pea_movea_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 8, then branches if the last result was zero, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then returns.
- `frag_move_movem_rte_beq_moveq_bsr`: Short code fragment that copies 8 to a fixed memory address, then restores saved registers from the stack, then returns from the exception, then copies a location in the code to d0, then branches if the last result was zero, then loads 108 into d0, then calls another routine, then copies 96 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `check_interrupt_status`: Checks interrupt status bits in hardware registers and returns specific interrupt codes based on which bits are set.
- `frag_btst_beq_move_pea_movea_rts`: Short code fragment that tests bit 8 of d6, then branches if the last result was zero, then copies 256 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then returns.
- `frag_btst_beq_move_pea_movea_rts_2`: Short code fragment that tests bit 9 of d6, then branches if the last result was zero, then copies 512 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then returns.
- `frag_btst_beq_move_pea_movea_rts_3`: Short code fragment that tests bit 10 of d6, then branches if the last result was zero, then copies 1024 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then returns.
- `frag_move_bclr_movem_rte`: Short code fragment that copies 1024 to a fixed memory address, then clears bit 10 of d6, then restores saved registers from the stack, then returns from the exception, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception, then copies the memory at an offset from a1 to the stack.
- `frag_movem_move_andi_beq_pea_movea_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 8192, then branches if the last result was zero, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then returns.
- `frag_move_movem_rte`: Short code fragment that copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception, then copies the memory at an offset from a1 to the stack.
- `process_callback_chain`: Processes a linked list of callback structures by dereferencing pointers and calling functions through function pointers stored in the structures until a null pointer is encountered.
- `frag_cmpi_bcs_bcc_mulu_movea_lea_move_r`: Short code fragment that compares d0 with 7, then branches if the carry flag is set, then compares d0 with 11, then branches if the carry flag is clear, then multiplies d0 by 12 (unsigned), then copies a fixed memory address to a0, then loads the address of an indexed entry from a0 into a0, then copies the memory at an offset from a0 to d0, then copies a1 to the memory at an offset from a0, then returns.
- `copy_and_compare`: Copies bytes from an input stream to a buffer, compares the result with a fixed string, and stores values in a structure.
- `initialize_interrupt`: Initializes interrupt handling by setting up registers and enabling specific interrupt bits in the hardware control register.
- `frag_move_bne_movea_beq_movem_rts`: Short code fragment that copies a3 to the memory at an offset from a1, then branches if the last result was not zero, then copies a2 to a3, then copies a1 to the memory at a3, then copies a4 to the memory at a1, then branches if the last result was zero, then copies a1 to the memory at an offset from a4, then copies 49152 to a fixed memory address, then restores saved registers from the stack, then returns.
- `update_interrupt_vector`: Updates an interrupt vector table entry by calculating an address offset, enabling interrupts, and performing conditional comparisons on pointers.
- `update_linked_list`: Updates a linked list node by modifying its contents and updating pointers, then enables interrupts before returning.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `manage_string_operations`: Processes string comparisons and handles different operations based on comparison results, with multiple branches for various conditions.
- `frag_movea_jsr_rts_2`: Short code fragment that copies the memory at a2 to a0, then calls the routine whose address is in a0, then copies the top of the stack to a2, then returns.
- `process_string_data`: Processes string data by copying bytes from one location to another, comparing strings using a comparison routine, and updating fields in a linked list node structure.
- `handle_input_events`: Handles input events from joystick, mouse, and potentiometer hardware by checking status bits, updating global variables, and setting up data structures for further processing.
- `clear_and_set_fields`: Clears a longword and several bytes at offsets 0, 4, 5, and 8 of a structure, sets byte at offset 1 to 1, copies a word from a global variable to offset 6, and returns a pointer loaded from another location in the same structure.
- `frag_move_pea_bra`: Short code fragment that copies d0 to d6, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_ori_btst_move_dbra_movea_clr_moveq`: Short code fragment that merges 105 into the memory just below a0 (moving a0 down), then merges 233 into the memory at a4, then tests bit d0 of an indexed entry from a6, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then copies the top of the stack to a1, then clears the memory at an offset from a1, then loads 0 into d0, then returns.
- `frag_ori_move_tst_bne_moveq_rts`: Short code fragment that merges 0 into the memory at a0, then merges 0 into the memory at an offset from a6, then copies a fixed memory address to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a1 to a fixed memory address, then loads 0 into d0, then returns.
- `update_and_process_entry`: Updates a data entry by copying values from one location to another, calls a function through a function pointer if certain conditions are met, and sets a flag to zero before returning.
- `frag_asl_clr_moveq_rts`: Short code fragment that shifts d0 left by 5, then clears the memory at an offset from a1, then loads 0 into d0, then returns.
- `frag_move_lea_movea_beq_bsr_addq_bra`: Short code fragment that copies a2 to the stack, then loads the address of a location in the code into a2, then copies the memory at a2 (advancing a2) to a0, then copies a0 to d0, then branches if the last result was zero, then calls another routine, then branches if the last result was zero, then adds 4 to a2, then jumps to another point in the code.
- `frag_movea_jsr_rts`: Short code fragment that copies the memory at a2 to a0, then calls the routine whose address is in a0, then copies the top of the stack to a2, then returns.
- `frag_pea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `write_code_pattern`: Writes a predefined 32-bit value at an offset calculated from a short integer read from a structure, then stores a pointer to a global variable at another location within the same structure.
- `setup_interrupt_handler`: Sets up an interrupt handler by allocating memory, writing specific opcodes and addresses, and configuring hardware registers for system interrupts.
- `update_circular_buffer`: Tests bits in a memory region, sets flags based on test results, updates circular buffer pointers and values, writes to hardware registers, and calls system functions based on conditional checks.
- `empty_routine_2`: the routine performs no observable work and ends without modifying registers or memory.
- `frag_moveq_not_bset_move_lsl_bne_rts`: Short code fragment that loads 127 into d1, then inverts d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then shifts d0 left by 2, then copies an indexed entry from a6 to d1, then branches if the last result was not zero, then copies a1 to an indexed entry from a6, then copies d1 to d0, then returns.
- `frag_moveq_bset_move_lsl_cmpa_bne_clr_r`: Short code fragment that loads 0 into d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then shifts d0 left by 2, then compares a1 with an indexed entry from a6, then branches if the last result was not zero, then clears an indexed entry from a6, then returns.
- `frag_ori_and_beq_move_rts`: Short code fragment that merges 4 into the memory at an offset from a3, then merges 46 into the memory at an offset from a1, then masks d0 with the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then copies 49152 to a fixed memory address, then copies d1 to d0, then returns.
- `setup_system_resources`: Initializes system resources by allocating memory for code sequences, writing opcodes and addresses, and configuring hardware registers for system interrupts.
- `clear_and_jump`: Clears a global variable, retrieves a value from another routine, and conditionally jumps to an address calculated from a table using a register value as index.
- `process_linked_list_item_2`: Processes items in a linked list by performing various checks and operations on data pointers, calling other routines to handle different conditions based on values in the list.
- `process_linked_list_item`: Processes items in a linked list by performing various checks and operations on data pointers, calling other routines to handle different conditions.
- `process_bit_conditions`: Checks specific bits in a register value and sets a destination register based on the results, then performs memory operations if the input is not zero.
- `clamp_and_accumulate_value`: Clamps a value based on comparison with another value, calls a function through a function pointer, and accumulates the clamped value into a data structure.
- `process_dma_transfer`: Handles DMA transfer operations by calculating addresses, performing memory operations, and updating counters before returning.
- `handle_memory_entry_2`: Processes a memory entry by checking flags, performing arithmetic operations, and copying data between memory locations with conditional branching.
- `handle_memory_entry`: Processes a memory entry by calling another routine, then performs conditional operations based on bit testing before returning.
- `validate_and_clear_memory`: Validates a specific memory location against a constant value and clears another memory location if certain conditions are met, returning early if validation fails.
- `frag_movea_move_beq_bsr`: Short code fragment that copies d1 to a1, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then calls another routine, then copies d1 to the stack, then copies d0 to d1, then copies the memory at an offset from a1 to d0, then copies d1 to a1, then calls another routine, then copies the top of the stack to d1.
- `frag_movea_move_bra`: Short code fragment that copies d1 to a1, then copies the memory at a1 to d0, then jumps to another point in the code.
- `update_memory_range`: Updates a memory range based on input parameters, performing comparisons and arithmetic operations to adjust pointers and values within a structure.
- `clear_and_process_entry`: Clears specific fields in a data entry structure and calls a function through a function pointer if certain conditions are met, then returns immediately.
- `setup_system_entry`: Initializes system resource entries by clearing memory locations and setting specific values, with additional string processing logic.
- `concatenate_paths_with_separator`: Stores a null terminator at the destination buffer, then copies characters from the first source pointer until the terminator, inserting a slash if the last copied character is not a slash, and finally copies characters from the second source pointer until its terminator.
- `initialize_dma_channels`: Initializes multiple DMA channels by writing jump vector instructions and data pointers to specific memory offsets relative to a base address, then configures hardware registers to enable DMA functionality.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then returns.
- `free_memory_block`: Frees a memory block by calling the Amiga OS FreeMem function with a pointer from a data structure and clears several longword fields in that structure.
- `frag_movem_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 9 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_data_structure`: Initializes a data structure by writing specific values to various offsets, including setting some fields to zero and others to predefined constants.
- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_4`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_5`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_6`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_andi_bne_lsr_subq_clr_dbra_rts`: Short code fragment that masks d1 with 2, then branches if the last result was not zero, then shifts d0 right by 1, then subtracts 1 from d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_addi_lsr_andi_mulu_moveq_bra`: Short code fragment that adds 15 to d0, then shifts d0 right by 3, then masks d0 with 65534, then multiplies d0 by d1 (unsigned), then loads 3 into d1, then jumps to another point in the code.
- `frag_addi_lsr_andi_mulu_movea_bra`: Short code fragment that adds 15 to d0, then shifts d0 right by 3, then masks d0 with 65534, then multiplies d0 by d1 (unsigned), then copies a0 to a1, then jumps to another point in the code.
- `process_node_data`: Processes linked list node data by calculating sizes, calling a handler routine, and copying data to specified memory locations.
- `handle_memory_bits`: Processes memory bit operations by calculating aligned addresses, calling a handler routine, then performing additional bit operations before returning.
- `frag_move_movea_lea_beq_bsr_addq_bra`: Short code fragment that copies a2 to the stack, then copies the memory at a0 to a1, then loads the address of a location in the code into a2, then copies the memory at a2 (advancing a2) to a0, then copies a0 to d0, then branches if the last result was zero, then calls another routine, then branches if the last result was zero, then adds 4 to a2, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_pea_bra_4`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `process_dma_data`: Processes DMA channel data by reading from memory locations, performing bit operations, and writing results to a destination address through a pointer.
- `frag_btst_bne_and_beq_or_bra`: Short code fragment that tests bit d6 of the memory at an offset from a1, then branches if the last result was not zero, then masks d1 with d3, then tests bit d6 of the memory at an offset from a1, then branches if the last result was zero, then merges d5 into d1, then jumps to another point in the code.
- `process_dma_data_2`: Processes data using bit manipulation and table lookups, updating values based on conditional flags and storing results to memory locations.
- `process_coordinates`: Performs bit manipulation on word values from registers d1 and d2, stores results to memory locations pointed by a0, and initializes multiple 16-bit fields with a constant value.
- `setup_render_data`: Initializes a data structure with various values including word-sized constants, performs bit shifts and additions on data from memory, and writes a sequence of words and longwords to the structure.
- `frag_pea_bra_5`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_bsr_lea_move_subq_bne_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `validate_dma_parameters`: Validates DMA parameters by comparing values against limits, performing multiplication and addition operations, then sets a flag based on bit testing results.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `update_bitfield`: Compares input values against limits in a table, multiplies and adds values, then performs bit testing and setting operations on memory locations based on a counter value.
- `frag_bclr_addq_cmp_bhi_move_movem_rts`: Short code fragment that clears bit d0 of an indexed entry from a1, then adds 1 to d2, then compares d4 with d2, then branches if the comparison was higher (unsigned), then copies d3 to d0, then restores saved registers from the stack, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_movem_bsr_moveq_move_not_rts`: Short code fragment that saves registers on the stack, then calls another routine, then loads 0 into d0, then loads 0 into d1, then copies 320 to d2, then loads 55 into d3, then inverts d3, then calls another routine, then restores saved registers from the stack, then returns.
- `increment_and_compare`: Increments two counters and compares them against limit values, looping until both counters reach their respective limits before returning.
- `frag_bclr_rts`: Short code fragment that clears bit d0 of the memory at an offset from a6, then returns.
- `frag_tst_bmi_bset_bne_move_ext_rts`: Short code fragment that tests d0, then branches if the last result was negative, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then sign-extends d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_cmp_beq_addq_bset_bne_bra`: Short code fragment that compares d0 with the memory at an offset from a6, then branches if the last result was zero, then adds 1 to d0, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_move_lsl_lea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies a2 to an indexed entry from a0, then copies 32800 to a fixed memory address, then returns.
- `encode_dma_coordinates`: Encodes coordinate data into memory by shifting and rotating values, storing bytes at calculated addresses while updating a counter.
- `frag_tst_btst_bne_rts`: Short code fragment that tests a fixed memory address (2 times in a row), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then returns.
- `configure_dma_blitter`: Configures DMA blitter registers with calculated values, performs bit manipulation on data, and updates multiple hardware control registers.
- `setup_dma_transfer`: Sets up DMA transfer parameters by calculating offsets, updating register values, and configuring blitter control registers for data transfer operations.
- `initialize_data_block`: Allocates memory for a data block, initializes various fields with specific values, and calls multiple processing routines to set up the structure.
- `install_interrupt_5`: Sets up an interrupt server with ID 5 by configuring interrupt structure fields, copying addresses to specific offsets, and calling the Amiga OS AddIntServer function.
- `install_interrupt_3`: Sets up an interrupt server with ID 3 by configuring interrupt structure fields, copying addresses to specific offsets, and calling the Amiga OS AddIntServer function.
- `frag_movem_movea_jsr_tst_beq_moveq_rts`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies a fixed memory address to a6, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `initialize_structure`: Initializes a data structure at an offset from a5, calls system routines to set up resources, and updates control register bits based on conditional checks.
- `frag_move_bne_moveq_rol_movea_bra`: Short code fragment that copies a6 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 65742 to d0, then copies an address to a1, then jumps to another point in the code.
- `modify_cia_register`: Reads a byte from the CIA B control register, clears bit 4 of that byte, and writes the result back to the same register.
- `check_two_flags`: Calls two routines sequentially using function pointers, storing flags on the stack based on their return values.
- `frag_movem_tst_bne_moveq_rol_movea_move`: Short code fragment that saves registers on the stack, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 14 into d2, then rotates d2 left by 8, then copies 1024 to a1, then copies 65734 to d3, then copies an address to a0, then jumps to another point in the code.
- `update_cia_timer`: Updates timer values in the CIA B registers based on division calculations and sets bits in the control register depending on conditions.
- `frag_move_bclr_cmp_bne_ori_subi_bpl_mov`: Short code fragment that copies d2 to d1, then clears bit 7 of d1, then compares d1 with the memory at an offset from a4, then branches if the last result was not zero, then merges 255 into the memory at an offset from a4, then copies d2 to d0, then subtracts 249 from d2, then branches if the last result was not negative, then copies the memory at an offset from a4 to a1, then jumps to another point in the code.
- `call_each_handler_in_list`: Library code that walks a linked list of handler nodes from the given pointer, calling the function at offset 18 of each node until the list ends.
- `frag_ori_moveq_not_lea_bsr_movea_move_r`: Short code fragment that merges 117 into d4, then loads 93 into d0, then inverts d0, then loads 80 into d1, then loads the address of a location in the code into a0, then calls another routine, then copies d0 to a0, then copies d0 to a fixed memory address, then returns.
- `frag_ori_moveq_not_lea_bsr_movea_move_r_2`: Short code fragment that merges 117 into d4, then loads 93 into d0, then inverts d0, then loads 80 into d1, then loads the address of a location in the code into a0, then calls another routine, then copies d0 to a0, then copies d0 to a fixed memory address, then returns.
- `frag_ori_moveq_not_lea_bsr_movea_move_r_3`: Short code fragment that merges 117 into d4, then loads 93 into d0, then inverts d0, then loads 80 into d1, then loads the address of a location in the code into a0, then calls another routine, then copies d0 to a0, then copies d0 to a fixed memory address, then returns.
