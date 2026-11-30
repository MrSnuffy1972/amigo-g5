# Game 1563 (monster business (1992)(eclipse)[cr vf][a2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01563). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 28 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 322 raw-word lines |
| Functions named and described | pass, 247 of 247 named (0 author symbols), 247 of 247 described (19 by rule, 225 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 165 of 165 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 130268 bytes, 237 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10777 of 11475 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 146680 |
| code | 5144 |
| data | 204707 |
| padding | 5453 |
| unused | 539136 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 434 | 3 |
| Monster Business (1992)(Eclipse)[cr VF][a2].adf:monster | 1 | 178 | 6 |
| Monster Business (1992)(Eclipse)[cr VF][a2].adf:bootblock | 1 | 10 | 1 |
| Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-5 (raw code file, load address unknown) | 1 | 886 | 10 |
| Monster Business (1992)(Eclipse)[cr VF][a2].adf:mons#unpacked (raw code file, load address unknown) | 1 | 9967 | 227 |

## Cases handled

- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-0: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (26624 -> 60044 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-1: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (31744 -> 78918 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-2: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (31232 -> 62802 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:mons: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (55808 -> 123612 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-3: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (7168 -> 32000 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-4: LOB's FILE-COMPRESSOR v3.70 (xfd)-packed, unpacked with ancient (12800 -> 32000 bytes)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:monster: DefJam Cruncher 3.2 Pro (xfd) stream found by ancient scan (2952 -> 7168 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-5: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf:mons#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- monster business (1992)(eclipse)[cr vf][a2]/Monster Business (1992)(Eclipse)[cr VF][a2].adf: blocks 187-187 (bytes 95744-96256) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.77)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `update_game_state` (mons#unpacked (raw code file, load address unknown)): Shifts register d0 left by two bits, loads an address from a constant table using that shifted value, and copies words from that address to memory locations at offsets c4c4, c4c6, c4c8, and c4ca. Kind: disk hardware check. Pass path: CIAB_PRB read value indicates valid disk hardware or track integrity.
- `initialize_game_variables` (mons#unpacked (raw code file, load address unknown)): Sets memory locations c4be and c4bc to values 79 and 0 respectively. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.
- `interact_with_hardware` (mons#unpacked (raw code file, load address unknown)): Performs forty-two instructions while accessing the interrupt request, disk length, and serial port interrupt clear registers. Kind: disk hardware/track validation check. Pass path: bpl.b an address.
- `interact_with_cia_hardware` (mons#unpacked (raw code file, load address unknown)): This forty-three instruction routine accesses CIAA, CIAB, and custom hardware registers while calling multiple small subroutines. Kind: disk hardware/track check. Pass path: the branch following the call to sub_B340 that does not lead to a failure state (likely the path where d1 is loaded with specific status codes like an address or an address and then passed to a verification routine).
- `dispatch_hardware_logic` (mons#unpacked (raw code file, load address unknown)): This forty-nine instruction routine accesses CIAA, CIAB, and custom hardware registers and executes several distinct subroutines. Kind: disk hardware/track check. Pass path: bmi.b an address.

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_and_branch`: Moves the contents of register d1 to register d0 and then performs a short branch.
- `update_entity_state_and_process_data`: Increments an index in a structure, clears several fields in that structure and another structure, and performs a sequence of conditional data lookups and updates using a subroutine.

### Monster Business (1992)(Eclipse)[cr VF][a2].adf:monster

- `initialize_hardware_registers`: Sets a pointer to the custom hardware registers in a6, writes 32767 to several offsets of a6, writes 135 to a specific hardware register, and stores a pointer to a local address into a memory location.
- `copy_and_jump`: Sets the status register, initializes several pointers, copies a byte from one location to another in a loop, pushes a value onto the stack, and performs a jump using a pointer from a table.
- `decompress_bytes_to_buffer`: Loops over an input byte stream with run-length style decoding into a buffer of 1024 bytes.
- `process_data_blocks_3`: Copies a block of bytes, performs a series of conditional calls to other routines, and uses a loop to move bytes into a structure.
- `move_and_branch_2`: Moves a longword from the address in a0 to d0, copies a byte from d0 to a location pointed to by a5, modifies the status register, and then performs a branch to another routine.
- `process_data_blocks_2`: Performs a series of conditional branches and calls to other routines, including a loop that moves bytes from one location to another using a decrementing counter.

### Monster Business (1992)(Eclipse)[cr VF][a2].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Monster Business (1992)(Eclipse)[cr VF][a2].adf:BD60-5 (raw code file, load address unknown)

- `execute_branches`: Performs four relative branches to different locations.
- `clears_data_register_zero`: Performs five consecutive logical OR operations with zero on data register zero.
- `tiny_nop`: Small routine of 1 instruction that does nothing for one instruction.
- `copy_bytes_to_structure`: Calls a subroutine four times with different PC-relative addresses in a0, then stores four bytes from PC-relative locations into a structure at offsets -1772, -1771, -1770, and -1769 relative to a0.
- `update_sprite_and_audio_data`: Decrements several counters within a structure, updates sprite coordinate lists by reading from a table, and performs fixed-point multiplication to calculate new values.
- `contains_zeroed_data_bytes`: This routine consists of a sequence of bytes that represent the value zero when interpreted as data.
- `contains_null_byte_sequence`: This routine consists of a sequence of instructions that perform a logical OR operation with zero on a data register, effectively acting as a data table of zero bytes.
- `contains_zeroed_data_table`: This routine consists of a sequence of instructions that perform logical OR operations with zero on a data register, effectively acting as a table of zeroed bytes.
- `update_hardware_and_memory`: Modifies data at memory locations via pointers and updates audio volume, CIAA, and DMA control registers.
- `update_graphics_state`: Loads a word from memory location 28(a0) and stores it at offset 26 of the same address, then copies words from a1 to offsets 30 and 32 of the same address.

### Monster Business (1992)(Eclipse)[cr VF][a2].adf:mons#unpacked (raw code file, load address unknown)

- `initialize_system_and_counters`: Clears several global words and longwords, performs a loop to write zeros to a hardware register area, calls several subroutines, and conditionally calls another routine to update a global word based on a calculation involving a byte and a multiplication.
- `dispatch_event_and_update_state`: Loops until a byte from a source is greater than ten, then performs several subroutine calls, updates a global word by dividing a value from a global word by fifteen, and branches back to the start of the routine.
- `initialize_memory_block`: Writes three longwords to specific memory locations and then copies a block of data from a source to a destination in a loop before jumping to the destination.
- `initialize_hardware_state`: Writes a word to 1066, clears a value at 1062, and enters a loop that clears a byte at 33344 for 15 iterations before branching to another routine.
- `setup_system_state`: Disables interrupts, initializes several custom hardware registers via a6, calls another routine, and performs a long sequence of bitwise OR operations on d0.
- `update_system_state`: Sets several pointers, clears a register, and checks hardware bits to decide whether to call a subroutine, update several longwords, and perform multiple calls to other routines before returning via an interrupt return.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `compare_byte_to_self`: Compares a byte loaded from an offset to itself and returns if they are equal, otherwise it returns.
- `write_incrementing_values`: Writes a series of words to a destination pointed to by a0, including a constant and values derived from a1, using a loop that runs 15 times before returning.
- `execute_longer_routine`: A routine consisting of fourteen instructions.
- `manage_hardware_inputs`: A large routine that interacts with CIAA ports for joystick and mouse data, DMA controllers, and various custom hardware registers and interrupt settings.
- `manage_hardware_and_interrupts`: Interacts with custom hardware registers, DMA, and CIAA ports while calling a mid-length routine.
- `execute_mid_length_routine`: A routine consisting of twenty-nine instructions.
- `provide_relative_address`: A routine consisting of twenty-two instructions that is accessed via a relative address.
- `process_global_state_and_counters`: Performs several subroutine calls, updates a longword at a global address, and enters a loop that increments a global word and a counter while comparing a value from a table to a global word.
- `call_subroutines`: Calls two different subroutines and then returns.
- `run_loop_with_call`: Sets a counter to five, pushes it onto the stack, calls a subroutine, pops the counter, and loops using the dbra instruction until the counter reaches zero.
- `execute_standard_routine`: A routine consisting of sixteen instructions.
- `execute_short_routine_alt`: A routine consisting of twelve instructions.
- `initialize_and_copy_tables`: Clears a memory location in a loop, performs two calls to other routines, copies a word from one location to another, and copies a longword from one location to another.
- `perform_complex_tasks`: Executes a large number of subroutines, including hardware register modifications and pointer-based memory storage.
- `execute_standard_routine_alt`: A routine consisting of seventeen instructions.
- `advance_state_machine_step`: Checks a global byte and, if it matches a specific value, updates several other global words with new values based on conditional checks.
- `update_global_counters`: Calls a subroutine, writes a longword and two words to global variables, and then decrements a word in a global variable, potentially clearing a longword if the result is not positive.
- `perform_data_operations`: Provides a relative address, loads a value into a register, and executes a nineteen-instruction routine.
- `clear_or_copy_memory`: Either clears a word at the address in a0 or copies a longword from a0 to a1, looping based on the value in d0.
- `tiny_moveq`: Small routine of 1 instruction that loads 15 into d2.
- `normalize_value_bit_steps`: Iterates through a table, subtracting a value from each entry and then adding specific increments to each entry until certain bits are cleared before storing the result in a new table.
- `manage_complex_data_structures`: Performs complex operations involving table lookups, loops to clear memory, and conditional data copying into global structures, eventually returning via an exception.
- `execute_nested_routine`: This routine executes six instructions before calling another routine.
- `load_words_from_fixed_table`: Iterates through a table of structures, checks if specific words within the structure fall within a range defined by other values, and if so, calls a routine and clears a word in the structure.
- `execute_small_routine`: Executes a sequence of ninety-four instructions including a ten-instruction routine.
- `branch_if_not_negative`: Calls a subroutine, performs a bitwise AND on d0 with three, moves the result to d7, decrements d7 by one, and branches if d7 is positive.
- `combine_helper_results_with_table`: Scans a table for a zero entry, and if found, populates a structure with values derived from several helper calls and table lookups.
- `decrement_and_check_zero`: Checks if the byte at offset 0 of a0 is zero, otherwise it enters a loop that decrements d0 and moves a pointer to a0 until d0 is no longer positive, finally setting a0 to all ones and returning.
- `call_multiple_subroutines`: Calls five different subroutines in sequence and then returns.
- `advance_state_when_threshold_met`: Compares two table constants and, when the first is at least the second, adds twenty thousand and one to the state and calls helpers.
- `execute_subroutine_sequence`: Executes a sequence of subroutines including one accessed via a relative address calculation.
- `update_multiple_values`: Checks a word against a constant, and if it matches, performs a series of operations including calling subroutines, using a loop to update values with an incrementing offset, and performing bitwise tests.
- `execute_subroutine_sequence_2`: Performs a series of subroutine calls including one accessed via a relative address.
- `execute_sequential_subroutines`: This routine executes a sequence of three distinct subroutines.
- `subtract_and_store_loop`: Subtracts a longword from register d0, then enters a loop that adds values from a table to d0 and stores a byte in a destination for a set number of iterations.
- `apply_bitwise_or`: Performs a series of bitwise OR operations on registers d0 and d1 using various immediate byte values.
- `apply_shifted_bitmask_to_word`: Computes a shifted mask from an input register and writes a masked word into a table.
- `execute_subroutine_sequence_3`: This routine consists of forty instructions and calls another routine.
- `branch_negated_value`: Negates the byte in d0 and branches to another routine.
- `fetch_table_value`: Adds d0 to itself and uses the result as an offset to load a word from a table into d0 before returning.
- `manage_complex_data_flow`: Executes multiple library calls, performs nested loops to copy data, updates various global pointers and words, and manages hardware-related parameters through several subroutines.
- `apply_zero_or`: Performs eight consecutive bitwise OR operations on register d0 using the immediate byte value zero.
- `write_structured_data`: Performs bitwise operations and writes a series of words to a destination pointed to by a0 using a loop.
- `mask_and_adjust_memory_bytes`: Clears bits of the byte just before the pointer in a2 using a mask of 68, subtracts 785 from the 16-bit word two bytes before the pointer in a0, subtracts 50 from the byte before the pointer in a1, and then XORs the byte two bytes before a0 with a bit selected from the low three bits of d0.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `update_pointer_value`: Writes a word to a longword at a specific address, calls another routine three times, and then subtracts a value from that same address before returning.
- `reset_pointer_value`: Clears a longword at a specific address, calls another routine three times, adds a value to that address, and then compares it to a constant before returning.
- `load_pointers_and_word`: Loads two PC-relative longwords into a0 and a1, loads a word from a PC-relative location into d0, and moves the value 31 into d2 before branching to another routine.
- `setup_word_processing_decrement`: Writes a word to a global variable, calls a subroutine three times, and decrements a global word, returning if the result is not positive.
- `setup_word_processing_increment`: Clears a global word, calls a subroutine three times, and increments a global word, returning if the result is less than a specific value.
- `setup_word_processing`: Loads two pointers into a0 and a1, moves a word from a PC-relative address into d0, sets d2 to 15, and branches to another routine that performs bitwise masking and arithmetic on words.
- `call_subroutines_and_modify_word`: Writes 1911 to a longword at a PC-relative offset, calls three subroutines, subtracts 273 from the same longword, and branches if the result is positive.
- `clear_and_compare_word`: Clears a longword at a PC-relative offset, calls three subroutines, adds 273 to that longword, compares it to 2184, and branches if it is less than that value.
- `prepare_data_processing`: Loads two PC-relative pointers into a0 and a1, moves a word from a PC-relative location into d0, and branches to another routine.
- `setup_word_processing_subtraction`: Writes a word to a global variable, calls a subroutine three times, and subtracts a value from a global word, returning if the result is not positive.
- `update_counter_and_branch`: Clears a 16-bit word at a global address, calls three separate routines, adds 273 to that same global address, and then branches to an earlier instruction if the value is less than 2152.
- `execute_dual_word_processing`: Loads two different sets of pointers and word values into registers, then calls another routine twice to perform bitwise masking and arithmetic on words using different loop counts in d2.
- `advance_table_pointer_on_match`: Compares the input byte with a table byte and, when they match and the next entry is not the end marker, advances the table pointer.
- `modify_memory_via_pointer`: The routine performs a sequence of operations involving a pointer to write data to a memory location.
- `update_global_pointers`: Copies a longword from a global address into d0, stores it into two other global addresses, writes a constant to a global address, writes a word to another global address, and performs three sign-flag updates to global bytes.
- `update_blt_parameters`: Performs complex calculations involving bitwise operations and hardware registers to update Blitter and Copper settings, including a loop that iterates through data structures.
- `modify_memory_and_execute`: Writes a value to a memory location via a pointer and then calls two other routines.
- `copy_data_to_structure`: Copies four 16-bit words from a source pointer to specific offsets within a structure in a1, then decrements the pointer and loops sixteen times.
- `format_string_data`: Subtracts a value from a pointer, then enters a loop that adds a constant to a value and stores the result into a destination buffer.
- `execute_relative_routine`: Performs one hundred and one instructions and calls another routine via a relative address.
- `copy_and_clear_tables`: Performs many bitwise OR operations on d0, copies 35 words from a table to another location using a loop, and then clears 91 longwords using a second loop.
- `copy_table_data_2`: Calls a subroutine, then runs a loop 35 times to copy words from a source at a0 to a destination at a1.
- `execute_nested_subroutines`: This routine calls four different subroutines of varying lengths.
- `execute_nested_logic`: Performs multiple nested subroutine calls and writes a value to memory via a pointer.
- `update_memory_value`: Writes a byte from a register into a memory location pointed to by another register and performs several subroutine calls.
- `find_char_in_string`: Iterates through a null-terminated string to find a specific character and returns a value based on its position.
- `load_address_and_jump`: Loads a pointer from a global address into a0, loads a constant into a2, and branches to another routine.
- `call_multiple_subroutines_2`: Executes a sequence of instructions including a relative address call and multiple subroutines of varying lengths.
- `load_address_and_jump_alt`: Loads a pointer from a global address into a0, loads a different constant into a2, and branches to another routine.
- `calculate_pointer_offset`: Loads a pointer from a global address into a0, loads a word from a relative offset into d0, doubles d0 twice, and uses the result to load a pointer into a2 before branching to another routine.
- `update_system_state_2`: Checks a byte at a global address, clears a memory area using a loop, copies a table of words into a structure using nested loops, and updates a global pointer before calling several subroutines.
- `call_subroutine_and_update_byte`: Calls a subroutine, loads a pointer from a global variable and adds 32000 to it, checks a byte at a global address, and if certain conditions are met, calls another subroutine or writes a modified byte to a location relative to a0.
- `load_data_and_call_subroutines`: Loads a longword into d0, loads a pointer into a0, calls a routine, adjusts a0, loads a pointer into a1, calls another routine, loads a new longword into d0, and repeats the pointer loading and routine calls.
- `copy_six_digits_as_text`: Converts six digit values from a source buffer into ASCII characters, replacing leading zeros with spaces, and writes them through a destination pointer.
- `store_registers_and_clear_memory`: Calls two subroutines, writes 10 to a global word, clears a global word, and if a global word is non-zero, saves d0-d7 to a global location, calls another subroutine, and clears a block of memory using a loop.
- `perform_relative_calls`: This routine consists of thirty-six instructions and performs a relative address calculation, a six-instruction routine call, and calls two different subroutines.
- `execute_complex_sequence`: This routine consists of forty-two instructions and calls a four-instruction routine, a six-instruction routine via a relative address calculation, and two different subroutines.
- `modify_hardware_register`: Provides a relative address and modifies a custom hardware register.
- `execute_complex_subroutine_sequence`: This routine invokes several short subroutines, including one that executes thirteen instructions and another that calls multiple subroutines.
- `clear_memory_block`: Clears a block of memory starting at an offset from a pointer in a0 using a loop that runs 7999 times.
- `copy_interleaved_bitplane_block`: Copies 16-bit words from a source buffer into four destination planes spaced twenty words apart, over eight groups of twenty steps.
- `modify_hardware_register_2`: This routine consists of thirty-five instructions and modifies a custom hardware register while calling a six-instruction routine, a single instruction, and two different subroutines.
- `load_word_from_table`: Loads a 16-bit word from a table using an index calculated from the sum of a0 and a7 multiplied by eight.
- `call_multiple_subroutines_3`: Executes twenty instructions and calls two different subroutines.
- `copy_structured_data_2`: Calculates a source address using a byte from a table and a bit shift, then copies several 16-bit words from that source to a destination structure in a loop.
- `perform_obfuscated_data_manipulation`: Performs a series of bitwise OR operations, moves bytes between several pointers, and executes various bit tests and moves without any loops or calls.
- `update_global_pointers_2`: Loads a word from a table using a value at a constant offset, performs an exclusive OR on a byte at a global address, and stores the resulting word into two different global locations.
- `execute_large_sequences`: This routine consists of ninety-four instructions and calls several sequences of varying lengths.
- `process_conditional_data`: Tests bit 3 of a byte from a memory location, then either calls two subroutines and updates a word at offset 6b9c, or performs arithmetic on d0, compares it to 298, and updates a word at offset 6b8c before potentially calling two other subroutines.
- `test_bit_and_branch`: Tests bit 0 of d7 and branches if it is set, otherwise it returns.
- `check_global_flag`: Tests a word in a global variable and returns either 4 or 2 in d0 depending on whether the value is zero.
- `store_status_flags`: Stores two bytes at specific memory locations, moves a word into a third location, moves a longword into a fourth, and then calls another routine.
- `process_complex_conditional_logic`: Performs extensive conditional logic involving multiple subroutines, bitwise operations on d0-d7, and updates various global words and longwords based on comparisons and bit tests.
- `evaluate_and_update_scaled_values`: Performs multiple comparisons and arithmetic operations on values loaded from memory, calls several routines to fetch data, and updates various global variables based on bit tests and conditional branches.
- `compare_scaled_values`: Compares two values derived from constants and d0 by adding offsets and shifting right by 4, or compares two values derived from d0 and constants by adding d0 to them and shifting right by 4, then updates a global word and two global pointers based on the results.
- `execute_small_routine_2`: This routine consists of twenty-one instructions and calls a ten-instruction routine.
- `check_and_jump_condition`: Tests a byte at a global address, branches if zero, calls another routine, compares a word at a global address to 11, and calls a third routine if the comparison matches.
- `calculate_jump_address`: Calculates an address by multiplying a word from a table by a value at an offset of a structure in a5, adds this to a pointer from the same structure, and jumps to the resulting address.
- `calculate_offset_and_jump`: Calculates a value using d0 and constants, checks a bit in a local variable, and if set, calculates an address by multiplying a value from a table by a word in a structure and adding it to a pointer, potentially adding an additional offset before jumping to a target address.
- `advance_entry_clear_when_low`: When a global flag is set, reads the current table entry and reloads the pointer when its marker is 1000.
- `execute_complex_sequence_2`: Performs one hundred and sixty instructions and calls three different routines.
- `clear_status_and_flags`: Clears a word at a global address, clears bit 1 of a byte at an offset of a structure in a6, and either clears a global word or performs a conditional branch based on a global byte.
- `decrement_and_search_pointer`: Loops through a list by checking if a word at the pointer in a0 is negative, incrementing the pointer by 4 and decrementing d0 until the word is non-negative or d0 reaches zero, then sets a0 to a constant value.
- `initialize_global_structure`: Checks a word in a global structure and, if zero, writes 9 to that location, updates a second field in the structure with a pointer, and copies a value from a table into a third field.
- `step_active_sequence_entry`: While a state word is nonzero, advances a 16-bit entry pointer by one word and clears the state on a marker of 1000.
- `run_slot_callbacks_when_active`: When a counter exceeds one, invokes a stored routine for each of several indexed slots.
- `compute_scaled_offset_from_reference`: Sets a global to a quarter of the distance by which a position lies outside a band from sixty to eighty.
- `set_jump_target`: Loads a longword into a6 and sets d7 to 99 before branching to another routine.
- `execute_hardware_routine`: This routine consists of forty-five instructions and modifies a custom hardware register while calling another routine.
- `execute_hardware_routine_2`: This routine consists of one hundred and forty-five instructions and modifies a custom hardware register while calling a six-instruction routine and a twenty-nine-instruction routine.
- `initialize_data_structure`: Calls another routine and populates a memory structure with specific offsets using values derived from a pointer, constants, and global variables.
- `call_three_subroutines`: Calls three different subroutines and then returns.
- `call_four_subroutines`: Calls four different subroutines and then returns.
- `modify_hardware_registers`: Performs multiple hardware register modifications and various subroutine calls.
- `update_complex_values`: Performs extensive arithmetic on structure members in a6, including additions, subtractions, and bitwise operations, while calling several subroutines and using conditional branches to update various words and longwords in the structure.
- `process_structure_data`: Performs conditional logic on a structure, calls a subroutine via a jump table, updates a global longword based on a word value, and uses a loop to call another subroutine.
- `copy_table_data`: Loads a longword from a specific address into a0, calls another routine, and then copies 16 words from the address in a1 to the address in a0 using a loop.
- `execute_various_subroutines`: This routine consists of one hundred and sixty-two instructions and calls a seven-instruction routine and a ten-instruction routine.
- `select_structure_value`: Performs arithmetic on values from a structure in a5 and a6, calls another routine, and then conditionally stores one of three longwords into offset 46 of the structure in a6 based on the results.
- `calculate_conditional_values`: Performs arithmetic on values from a structure, calls a subroutine, and uses bit testing to branch based on the result.
- `execute_multiple_calls_sequence`: Performs a series of subroutine calls including a forty-two instruction routine and two ten-instruction routines.
- `decrement_and_return_2`: Decrements a word at an offset of a6 and returns if the result is not negative, otherwise it returns.
- `process_structure_updates_2`: Loads a pointer from offset 36 of a structure, performs conditional logic involving table lookups and calls to another routine, and updates various structure members based on the results.
- `update_structure_pointer`: Decrements a value in a structure, calls another routine, and performs arithmetic on a longword in d0 before returning.
- `update_pointer_and_value`: Loads a pointer from a structure, increments a byte in a global variable, and writes one of two possible long values to a global variable based on a byte test.
- `initialize_structure_from_table`: Loads a word from a table into a structure, calculates a new pointer, and updates structure members based on a conditional check.
- `increment_and_check_pointer`: Increments a pointer in a register by two, checks if the word at that location is not one thousand, and if so, updates a global pointer with the value at the new address.
- `step_pointer_in_direction`: Moves a pointer at offset 24 of a structure forward or backward by two based on the sign of a value at offset 56, following a link if the 16-bit word at the new location is one thousand.
- `update_structure_with_table_data_2`: Checks a 16-bit value at offset 0 of a structure in a6 and returns if it equals 20; otherwise, it updates a pointer in the structure with a value from a table and conditionally modifies a 16-bit value at offset 44 based on a test.
- `initialize_directional_record`: Sets a record's type to five and its link to a fixed address, then sets its position from a table entry plus an offset from another record, and sets its state value to either four or negative four thousand nine thousanders based on a flag.
- `count_down_to_null`: Tests a byte at a pointer, and if non-zero, enters a loop that decrements a register and increments a pointer until the byte is zero, then returns a null pointer.
- `update_dynamic_asset_table`: Calculates memory offsets and updates a global state variable based on a recursive call.
- `perform_bitwise_operations`: Tests a byte at a specific address, and if not zero, sets the sign flag and calls another routine twice using different pointer values in a1 and a2.
- `merge_masked_plane_rows`: Merges sixteen rows of four 16-bit words into a destination by ORing each source word with a mask selected from a record, advancing the destination pointer by eighty words per step.
- `modify_value_with_mask`: Subtracts d1 from a constant in d0, and if the result is greater than 0 and less than 15, calls another routine after modifying a value at a specific address; otherwise it performs different arithmetic and calls another routine.
- `merge_counted_rows_into_planes`: Merges a specified number of rows of four 16-bit words under a mask, writing each resulting word to two separate destination blocks.
- `process_complex_table_data`: Performs multiple table lookups and arithmetic operations to update several global pointers and bytes, including a loop that writes bytes to a structure based on calculated offsets.
- `initialize_sprite_data`: Loads a word from a fixed location, shifts it left by two bits, uses the result as an offset to load another address, then reads bytes from that address and stores them in memory locations at offsets 89f4 and 89f5.
- `fetch_table_value_2`: Calculates an index by shifting and multiplying registers, then fetches a byte from a table at a fixed address using that index.
- `fetch_table_byte`: Adds a constant to d1, calls another routine, and then fetches a byte from a table at an address in a0 using d7 as an offset.
- `execute_large_routine`: Modifies a custom hardware register and executes a sequence of one hundred and four instructions.
- `update_structure_data`: Writes values to a structure at a2, then enters a loop that performs multiple memory-to-memory transfers and swaps of register contents into a table at a1.
- `modify_register_values`: Performs multiple bitwise OR operations on d0, modifies d4 and d7, and uses a conditional branch to perform arithmetic on a0.
- `update_blitter_attributes`: Configures blitter registers based on input parameters and triggers multiple blitter operations with varying control settings, then performs a final synchronization loop.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `calculate_address_offset`: Performs arithmetic on d1 and d3 to calculate an offset, modifies a0, and then conditionally writes values to offset 68 and 70 of a structure at address a fixed address.
- `write_to_structure`: Loads an address into a3, adds d0 to d1, and writes a word from a table at offset d1 from a3 into offset 68 of a structure in a4, then writes 65535 to offset 70 of a4 before branching.
- `write_table_to_structure`: Writes a constant to a structure member, performs arithmetic on d0 and d1, and loads a value from a table into a structure member before branching.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 254 into d2, then merges 0 into (a4)+.
- `set_register_and_memory`: Sets bit 0 of d1 and writes a long value to the address pointed to by a6.
- `update_hardware_registers`: Manipulates bits in a6, performs arithmetic to calculate offsets, and calls several routines to move data from a table into a structure at a2 and update hardware registers at offset 104 and 112 of a4.
- `tiny_ori_ori_2`: Small routine of 2 instructions that merges 254 into d3, then merges 0 into (a2)+.
- `set_register_and_memory_2`: Sets d3 to a specific value and writes zero to the address pointed to by a2.
- `set_register_and_memory_3`: Sets d1 to a specific value and writes a long value to the address pointed to by a6.
- `tiny_ori_ori_3`: Small routine of 2 instructions that merges 0 into d2, then merges 0 into (a4)+.
- `update_hardware_registers_2`: Calculates a value based on d1 and d2, performs a loop to copy data from a source to a destination structure at a4, and updates hardware registers at a fixed address based on a value in d1.
- `tiny_ori_ori_4`: Small routine of 2 instructions that merges 254 into d4, then merges 0 into (a0)+.
- `set_register_and_memory_4`: Sets d4 to a specific value and writes zero to the address pointed to by a0.
- `set_register_and_memory_5`: Sets d3 to a specific value and writes a long value to the address pointed to by a2.
- `set_bit_and_update_pointer`: Sets bit 2 of a byte in a register and then stores a 32-bit constant into a memory location pointed to by a register, incrementing that pointer by 4.
- `tiny_ori_ori_5`: Small routine of 2 instructions that merges 0 into d3, then merges 0 into (a2)+.
- `tiny_ori_ori_6`: Small routine of 2 instructions that merges 2 into d2, then merges 0 into (a4)+.
- `write_blitter_entry_run`: Writes a run of blitter entries, advancing an address by forty bytes per entry and waiting for the busy flag before each one.
- `update_position_values`: Updates position-related values in memory by calling another routine with coordinate data, then modifies a global variable and stores computed results to specific memory locations using indexed addressing.
- `process_coordinate_data_2`: Processes coordinate values from memory locations and performs arithmetic operations on them before storing results to specific addresses.
- `process_coordinate_data`: Loads address values into registers, performs bit manipulation on coordinates, compares values with memory contents, and calls other routines for further processing.
- `update_sprite_data`: Updates sprite data by processing word values from source locations to three destination locations, performing bitwise operations on the data.
- `copy_word_data_blocks`: Copies word data from a source location to three different destination locations, using a loop that processes four registers and repeats 16 times.
- `frag_cmpi_beq_movea`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies d0 to a5.
- `process_multiple_data_blocks`: Processes multiple data blocks by copying word values from source locations to three destination locations, performing bitwise operations on registers.
- `handle_sprite_coordinates`: Processes sprite coordinate data by loading values from tables, performing arithmetic operations, and calling routines to handle collision detection.
- `copy_vertex_data`: Copies four 16-bit values from a source structure to three destination structures, writing to offsets 0, 40, 80 and 120 relative to each destination pointer.
- `frag_cmpi_beq_movea_2`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies d0 to a5.
- `process_collision_data`: Copies words from memory location a0 to registers d0-d3, then copies words from the same location to registers d4-d7/a6.
- `initialize_sprite_data_2`: Loads a word value from memory, shifts it left by two bits, uses the result as an offset to load another address, then reads bytes from that location.
- `frag_move_lsl_lea_adda_movem_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 left by 5, then loads the address of a location in the code into a0, then adds d0 to a0, then copies several registers to or from memory (2 times in a row), then returns.
- `initialize_memory_and_call`: Initializes a register with a value from memory, performs arithmetic operations, stores the result in a fixed memory location, then calls several routines.
- `manage_memory_pool`: Initializes register d0 to -1, calls a routine at fixed address, clears memory location 20ac, then calls another routine.
- `process_frame_data`: Loads a fixed memory location into a0, copies a1 to another address, adds specific offsets to both addresses, initializes register d7 to 255, and performs multiple word transfers from memory location -8(a0) to a1.
- `frag_move_bsr_rts`: Short code fragment that copies a location in the code to d0, then calls another routine (3 times in a row), then returns.
- `update_game_state`: Shifts register d0 left by two bits, loads an address from a constant table using that shifted value, and copies words from that address to memory locations at offsets c4c4, c4c6, c4c8, and c4ca.
- `initialize_game_variables`: Sets memory locations c4be and c4bc to values 79 and 0 respectively.
- `dispatch_subroutine_tasks`: Executes a sequence of three distinct subroutines in succession.
- `search_list_for_value`: Iterates through a list of long words pointed to by a0, comparing them to a constant and performing arithmetic on d7 to track progress until a match or the end of the list at a1 is reached.
- `shift_memory_bits`: Performs a series of left bitwise shifts on a block of memory, propagating carry bits through the data.
- `execute_short_sequence`: A twenty-three instruction routine invoked by a single caller.
- `perform_short_calculation`: Executes sixteen instructions to process data.
- `set_memory_constants`: Calls another routine and then writes two different 16-bit constants to offsets 36 and 158 of a structure in a6.
- `update_status_byte`: Writes the value 127 to the address in a4, compares a word from a memory location to zero, and if not zero, clears bits 2 and 3 of d1 before writing the result to a4.
- `write_multiple_bytes`: Writes the bytes 255, 247, and 255 sequentially to the address pointed to by a4.
- `get_constant_value`: Checks a bit in the address in a5 and returns either 254 or 0 in d0 based on the result of a comparison with a constant.
- `check_and_modify_status`: Checks a bit in a byte at a5, calls another routine in a loop, and then writes a word and a byte to global memory locations.
- `modify_status_word`: Checks a longword at a specific address, calls another routine, and then performs arithmetic on values from PC-relative locations to update a longword at a specific address, potentially entering a loop.
- `modify_status_bits`: Sets and clears specific bits in a byte at the address in a4, sets d0 to 2968, and calls another routine before returning.
- `clear_and_set_bits`: Clears bits 0 and 1 of a byte at the address in a4, sets bit 0 of that same byte, loads 44070 into d0, and calls another routine before returning.
- `decrement_and_return`: Decrements d0 and, if the result is not negative, branches back to the start of the routine before returning.
- `branch_with_value`: Loads 40960 into d1 and branches to another routine.
- `interact_with_hardware`: Performs forty-two instructions while accessing the interrupt request, disk length, and serial port interrupt clear registers.
- `interleave_byte_bits_into_word`: Builds a 16-bit word from the bits of one input byte, interleaving each bit with a bit taken from the previous value, and stores it in the buffer.
- `call_with_stack_save`: Pushes the contents of d7 onto the stack, calls another routine twice using d1, and returns.
- `interact_with_cia_hardware`: This forty-three instruction routine accesses CIAA, CIAB, and custom hardware registers while calling multiple small subroutines.
- `execute_sequence_of_calls`: Calls several routines with different values in d1, and uses a loop to call another routine based on a byte from a table.
- `loop_with_stack_save`: Loads 78 into d1, pushes d7 onto the stack, calls another routine, restores d7 from the stack, and loops using d7 until it reaches zero.
- `dispatch_hardware_logic`: This forty-nine instruction routine accesses CIAA, CIAB, and custom hardware registers and executes several distinct subroutines.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 1000 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `execute_indirect_code`: Loads an address from a constant table, stores register a0 at offset 2 of that address, stores register d0 at offset 14 of that address, loads a0 into a1, and calls the routine pointed to by that address.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `process_data_with_counter`: Loads data from memory locations, performs conditional operations based on comparison results, and decrements a counter at a specific address.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_data_block`: Loads an address from a constant table, reads a long word from a1, performs bitwise AND with a fixed address, and stores it at memory location pointed by a0.
- `clear_game_objects`: Loads an address from a constant table, uses a word from memory location A8C6 as an offset, and loads another address from that table.
- `compute_scaled_offset`: Computes scaled offsets from reference points by loading data from tables, performing bit shifts on coordinate values, and storing the results to memory addresses.
- `initialize_graphics_data`: Initializes various graphics-related memory locations with predefined values, sets up pointers to data tables, and configures coordinate values for rendering operations.
- `clear_memory_range`: Calculates a length based on a constant and a pointer, then enters a loop that clears bytes at the pointer address until the length reaches zero.
- `rotate_right_accumulate`: Performs a series of 16 bit right rotates on register d1 with carry, accumulating results in register d0 through 16 iterations.
