# Game 1317 (bombuzal (1988)(imageworks)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01317). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (942368 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 592 of 592 named (46 author symbols), 592 of 592 described (93 by rule, 178 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3874 of 3874 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 41134 bytes, 251 functions |
| Independent decoder cross-check (Ghidra against capstone) | 18551 of 18551 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 387584 |
| code | 66564 |
| data | 54739 |
| padding | 4425 |
| unused | 429056 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 140 | 3 |
| endcli | 2 | 117 | 2 |
| execute | 1 | 35 | 1 |
| Bombuzal (1988)(ImageWorks).adf:ambios | 1 | 1105 | 47 |
| Bombuzal (1988)(ImageWorks).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8576 | 287 |
| Bombuzal (1988)(ImageWorks).adf:BOMBUZAL.PRG (raw code file, load address unknown) | 1 | 8568 | 251 |

## Cases handled

- prefix run f100 ignored: it logged 210824 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 171066 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-deep-ip66250245c): 3056 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- bombuzal (1988)(imageworks)/Bombuzal (1988)(ImageWorks).adf:BOMBUZAL.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `process_input_string` (BOMBUZAL.PRG (raw code file, load address unknown)): Iterates through a string and updates a table of values based on character input and specific bit patterns. Kind: user-input validation/key check. Pass path: the branch following the string comparison/validation logic (likely the instruction immediately following the `movea.l an address(a0), a0` sequence or the subsequent conditional branch).

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `free_paired_resources_conditionally`: Checks two longword fields at offsets 604 and 608 of the structure in a2, and for each nonzero value calls a function pointer through a5 with command 12 on two associated pointers from that structure.

### endcli

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of words into a buffer.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### execute

- `open_dos_library`: Copies a string from a source to a destination, opens the DOS library, and if successful, calls two library functions using the returned base address before returning.

### Bombuzal (1988)(ImageWorks).adf:ambios

- `jump_to_deleteextio`: Jump stub: passes control straight on to DeleteExtIo.
- `MUZAK_LOADER`: Short code fragment that copies the memory at an offset from a7 to a0, then loads the address of a location in the code into a1, then copies 15 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `REPLAY_INIT`: Populates a series of global variables with values from a table and then clears a block of memory using a loop.
- `REPLAY_ENABLE`: Short code fragment that copies 65535 to a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then clears a fixed memory address (3 times in a row), then copies 1920 to a fixed memory address, then returns.
- `REPLAY_DISABLE`: Short code fragment that clears a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then copies 34688 to a fixed memory address, then returns.
- `REPLAY_SONG`: Increments a 16-bit value in a global variable and, if it reaches 5, clears it and calls another routine; otherwise, it checks four different tables and calls another routine for each entry that does not have 0 at offset 3 of the table entry, passing a hardware register address in a5.
- `eff5`: Modifies hardware audio registers and memory values based on various conditional logic and table lookups.
- `soundhandler`: Updates a structure by fetching values from a table based on a byte index and performing arithmetic on a numeric field.
- `CreatePort`: Allocates a signal, allocates memory for a message port, populates the port structure with provided values, and adds it to the system.
- `DeletePort`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then copies a0 to a1, then copies a0 to the stack, then copies a6 to the stack, then copies a fixed memory address to a6, then calls dp0, then copies the top of the stack to a6, then copies the top of the stack to a0, then jumps to another point in the code.
- `dp0`: Removes a node from a linked list, frees a signal, and then frees the allocated memory.
- `CreateStdIo`: Allocates memory of size 48 and populates the structure with a provided value and a constant byte.
- `DeleteStdIo`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `CreateExtIo`: Allocates memory of a size specified in a register and populates the structure with a constant byte and a provided value.
- `ceierror`: Small routine of 3 instructions that copies (a7)+ to a0, then subtracts a0 from a0, then returns.
- `DeleteExtIo`: Frees memory, opens the DOS library, manages a process via a lock, and performs file operations before jumping to a table entry.
- `fopen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `fread`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `fwrite`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `fclose`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `rdkeys`: Short code fragment that copies the memory at an offset from a7 to a1, then loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (4 times in a row), then returns.
- `rdmouse`: Calculates the difference between a current value and a previous value, updates two global variables, and masks a bit in a global variable.
- `rdjoy`: Transforms a global variable using bitwise shifts and XOR operations to produce a new bitmask based on specific bit states.
- `blit`: Executes a function through a pointer stored at an offset from a global variable.
- `palette`: Performs bitwise manipulations on input parameters, updates a value in memory, and calls a function using the modified values.
- `setvsync`: Allocates memory for an interrupt structure and, if successful, populates it with a name and a function pointer before adding it as an interrupt server.
- `audints`: Allocates memory via a library call and, if successful, calls another routine four times with different parameters and updates the INTENA register.
- `audintsr`: Populates an interrupt structure with a name and a function pointer, then calls a routine to set the interrupt vector.
- `audhand0`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies 5144 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then copies 1 to a fixed memory address, then copies 128 to a fixed memory address, then returns.
- `audhand1`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies 5144 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then copies 2 to a fixed memory address, then copies 256 to a fixed memory address, then returns.
- `audhand2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies 5144 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then copies 4 to a fixed memory address, then copies 512 to a fixed memory address, then returns.
- `audhand3`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies 5144 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then copies 8 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `setsound`: Updates the first audio channel length and modifies the DMA control register to enable specific DMA channels.
- `setscreen`: Copies three consecutive words from a global variable into a destination buffer starting at that same global variable, then calls another routine.
- `startscreen`: Opens the graphics library, initializes structures, and calls routines to prepare the rastaport.
- `goforit`: Short code fragment that copies a location in the code to a1, then copies a fixed memory address to a6, then calls another routine, then clears d0, then returns.
- `structinit`: Allocates memory for a view structure, two viewports, a rasinfo structure, and two bitplanes, then populates these structures with dimensions and pointers.
- `grabmem`: Short code fragment that copies a6 to the stack, then copies the memory at an offset from a7 to d0, then copies 65539 to d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6 (2 times in a row), then returns.
- `killintu`: Creates a port and standard I/O device, then allocates memory to set up an interrupt handler for the device.
- `inphandler`: Short code fragment that compares the memory at an offset from a0 with 2, then branches if the comparison was less, then copies the memory at an offset from a0 to a0, then compares a0 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `keyhandle`: Calculates an index and a bit position from a value in memory to clear or set a specific bit within a table.
- `getrastport`: Allocates memory for a rastport, stores the pointer in a global variable, and calls two routines to initialize it.
- `setrastport`: Writes a parameter and three derived values into a structure located at a global variable address.
- `txtcha`: Updates a structure by storing two values from parameters and calculating a bitmask based on a second parameter.
- `littlefont`: Checks if a global variable is zero, and if so, sets another variable to eight and calls a function via a pointer in a global table.
- `bigfont`: Checks if a global variable is zero, and if so, sets another variable to nine and calls a function via a pointer in a global table.
- `wherewb`: Short code fragment that copies a location in the code to a0, then copies the memory at an offset from a0 to a0 (3 times in a row), then copies the memory at an offset from a0 to d0, then multiplies d0 by the memory at an offset from a0 (unsigned), then loads the address of the memory at an offset from a0 into a0, then returns.

### Bombuzal (1988)(ImageWorks).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code (2 times in a row).
- `execute_repeated_function_calls_2`: Executes a specific function call sixteen times in a loop.
- `process_nested_calls_2`: Reads a value from a table and enters a loop that calls a routine via a pointer.
- `update_data_table_2`: Copies multiple values from one memory location to another and performs arithmetic to calculate new offsets.
- `initialize_audio_parameters_2`: Uses a library to set multiple parameters and properties based on values stored in a table.
- `reset_status_and_call_functions_2`: Checks a status flag, sets it to a specific value, and then calls three consecutive functions via a table.
- `initialize_game_state_and_run_loop`: Stores a pointer into a global variable, copies coordinate data from a table into the structure in a6 at offsets 2480 through 2498, clears multiple fields, and writes the ASCII string 'BOMB' at offsets 2686 and 2690.
- `run_timed_update_loop_sequence`: Saves all registers, runs a loop of 50 iterations that calls several subroutines and checks return values including bit 7 of one result and equality from another; if the loop completes without early exit it runs a second delay loop of 24 iterations before restoring registers and returning.
- `process_status_flags_2`: Checks specific memory offsets and executes function pointers or writes a repeating pattern to memory based on those checks.
- `read_name_from_keyboard_input`: Calls a function via an indirect pointer from a global table, then draws a prompt by calling a sub-routine with coordinates.
- `process_null_terminated_string_table`: Reads bytes sequentially from a buffer in a0 until it encounters a zero byte, calling a subroutine for each nonzero byte with four word arguments pushed on the stack while preserving all registers.
- `copy_parsed_data_blocks_iteratively`: Loops 10 times calling a parsing subroutine that reads hex digits into a buffer, then copies four longwords and one word from the buffer to successive offsets starting at 18 within a destination table, advancing the pointer by 18 bytes each iteration.
- `convert_nibbles_to_ascii_2`: Converts a 16-bit value into four ASCII characters by extracting nibbles and adding an offset.
- `parse_five_hex_digits_into_longword`: Loops five times reading one byte from the buffer in a0, subtracts 30 to convert an ASCII character to a nibble, masks to four bits, shifts the accumulated result left by four, and ORs in the new nibble.
- `evaluate_entity_state_flags`: Checks that two words at offsets 2588 and 2590 are both zero, that bits 0 through 2 of offset 2612 are clear, and that offset 2608 is zero.
- `verify_coordinate_alignment_between`: Compares two coordinate pairs from separate global structures by adding 15 and shifting right by 5 for each word at offsets 0 and 2, checking bit 0 of a flag byte at offset 15 of the second structure.
- `process_table_and_update_counters_2`: Iterates through a table of words to increment a counter based on specific bit patterns and performs conditional arithmetic on a calculated value.
- `add_bcd_values_3`: Performs BCD addition on multiple bytes within a table and adjusts the results.
- `add_bcd_value_to_accumulator`: Selects between two destination pointers in the structure based on a flag at offset 2724, calls a BCD packing subroutine on the word at offset 2750, then performs four successive abcd additions of the packed bytes into consecutive byte positions of the selected accumulator.
- `check_flags_and_clear_counter`: Tests whether the word at offset 2638 of the structure in a6 is zero; if not, it returns.
- `frag_movea_move_clr_dbra_rts_3`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `allocate_memory_and_initialize_pointers`: Pushes decimal an address onto the stack and calls a function through a pointer chain from a global table at offset 2776.
- `swap_coordinate_pairs_and_call_handler`: Swaps two pairs of longwords within the structure in a6 by exchanging the values at offsets 2494 with 2498 and 2486 with 2490.
- `compute_screen_coordinate_word`: Reads two words from a global data area and optionally adjusts them based on a flag at offset 2554 of the structure in a6 by averaging or differencing.
- `run_conditional_subroutine_chain`: Loads the address of a data table into a0, then ORs the words at offsets 2588 and 2590 of the structure in a6.
- `validate_bit_field_2`: Extracts a bit field from a value in a table and checks if it falls within specific numeric ranges.
- `set_status_bits_2`: Checks specific bits in a word and sets a bit in a byte at a different location.
- `fill_tables_with_ones_2`: Fills two separate memory regions with the value zeroxffff using a loop.
- `check_range_and_call_subroutines`: Reads a word at offset 2612 of the structure in a6, tests bit 15 and shifts right by 3 to check if the result is between 3 and 9 inclusive.
- `initialize_structure_from_descriptor`: Calls a routine to obtain a descriptor pointer, then right-shifts two words from it by 5 and stores the results at offsets 0 and 2 of the structure in a1.
- `evaluate_conditional_recursion_2`: Checks if bits 8 and 9 of a word are clear, then tests if a bit-shifted value from a structure at offset 2612 of a6 is equal to 11 or 12.
- `sync_global_values_2`: Copies four longwords from one global table to another, then tests bits of a word at offset 2612 in the structure pointed to by a6 and sets bit 8 or bit 9 of a byte at offset 14 of the source table accordingly.
- `check_shifted_value_and_dispatch`: Reads the word at offset 2612 of the global structure, right-shifts it by 3, and compares the low 5 bits against 17; if not equal it returns.
- `search_and_update_table_2`: Loops through eight-byte entries in a table, comparing the first two bytes of each entry against grid dimensions computed by halving and subtracting one from values at offsets 2624 and 2626 in the structure.
- `frag_move_lea_tst_bmi_dbra_rts`: Short code fragment that copies d7 to the stack, then loads the address of the memory at an offset from a6 into a1, then copies 78 to d7, then tests the memory at a1, then branches if the last result was negative, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_lea_move_tst_bpl_dbra_ori_rts_andi`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then copies 79 to d7, then tests the memory at a1, then branches if the last result was not negative, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then merges 4 into the condition codes, then returns, then masks the condition codes with 251, then returns.
- `update_entity_list_2`: Iterates through a table to increment values and then populates a new structure with calculated data.
- `validate_entity_position_and_set_flags`: Compares two coordinate words at offsets 0 and 2 of the structure in a3, each adjusted by adding 15 then dividing by 32, against input values in d0 and d1.
- `clear_matching_flags_2`: Iterates through a table and clears a bit in a byte if certain bitwise conditions match another entry.
- `update_nested_data_tables_2`: Iterates through a table of short integers and performs conditional updates to a destination table based on specific value ranges and bitwise checks.
- `search_data_table_2`: Reads an index from offset 6 of the structure in a3 and iterates through a table at a global address, adding accumulated offsets from a second table indexed by that counter.
- `process_nested_tables_2`: Uses nested loops to iterate through tables and writes modified values to a destination table.
- `scan_table_entries_for_negative_word`: Loops 78 times starting from offset 800 in the structure in a6, advancing by six bytes each iteration.
- `frag_lea_move_clr_andi_rts`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a1 to the memory at an offset from a6, then copies 64 to the memory at an offset from a0, then clears the memory at an offset from a0, then masks the condition codes with 251, then returns.
- `advance_state_and_copy_coordinates`: Calls a subroutine and tests bit 7 of its result; if set, it reads a word at offset 20 of the structure in a0 and compares it against 64 and 67.
- `frag_clr_andi_rts`: Short code fragment that clears the memory at an offset from a0, then masks the condition codes with 251, then returns.
- `check_timer_and_update_lives`: Clears a word at offset 2470 of the structure in a6, calls another routine, and if it returns zero and a flag at offset 2638 is also zero, compares a timer value at offset 34 of a table with a stored countdown at offset 2722; when the difference reaches 50 or more, updates the stored value and decrements a lives counter at offset 2720.
- `copy_and_reset_values_2`: Copies a word from one location to another and resets a global variable based on a comparison.
- `update_entity_type_and_scroll_region_2`: Clears bit 2 at offset 15 of the entity structure in a0, reads a word at offset 38, adds 13, shifts left by 3, and ORs the result into the low byte of the word pointed to by a pointer from a global table, then calls a coordinate-offset routine.
- `update_entity_type_and_scroll_region`: Clears bit 2 at offset 15 of the entity in a0, reads a word at offset 38, adds 13, shifts left by 3, and ORs the result into the low byte of a word pointed to by a pointer at offset 2616 of the structure in a6.
- `calculate_position_offsets_from_tables`: Checks bit 2 at offset 15 of a global data area and exits early if clear.
- `update_entity_position_field`: Loads a structure pointer based on a masked global state value, increments a cycling counter at offset 10 of the structure and copies it to offset 4, then branches on a byte flag at offset 14 to apply different position adjustments using table lookups indexed by a global counter at offset 2762, with additional offsets added depending on whether certain input globals are zero or nonzero.
- `update_entity_position_2`: Checks specific state flags and bitmasks to update coordinate values in a structure, then applies a step-based movement increment to those coordinates based on their current direction.
- `search_table_for_byte_2`: Searches a table of words for a specific byte value and returns a corresponding byte from another table.
- `frag_lea_clr_bsr_move_2`: Short code fragment that loads the address of a location in the code into a0, then clears d7, then calls another routine, then loads the address of a location in the code into a0, then copies 1 to d7.
- `advance_sprite_frame_or_wrap`: Checks bit 0 of the flags byte at offset 15 in the structure pointed to by a0 and returns if clear; otherwise verifies that the low 5 bits of both coordinate words are zero, calls a validation routine on tile coordinates shifted right by 5, and either advances a frame counter at offset 10 (mod 4) with a timer at offset 12 or wraps coordinates using a delta table selected by the frame index when validation fails.
- `manage_counter_and_flags_2`: Reads a word counter at offset 2634 of the structure in a6, resets it to zero if greater than 4, then checks bits 4 and 5 of a global value masked with decimal 48; when nonzero and the counter is zero it calls several subroutines, increments the counter, and when the counter reaches 4 it conditionally clears bit 4 or bit 5 of the flags byte at offset 15 of a local structure before resetting the counter.
- `update_table_values_2`: Saves a value from a global variable, modifies a different global variable, calls another routine, restores the original value, and then copies data from a table into several global variables.
- `transform_bit_plane_data`: Iterates through two memory areas using nested loops to perform bitwise shifts and logical operations on 32-bit words.
- `clear_nested_memory_structure`: Clears a block of memory by using nested loops to zero out eight groups of eight longwords each, starting from an offset within a structure pointed to by a global variable.
- `search_table_for_match`: Iterates through a table to find an entry where bit-shifted values match a specific pattern, then updates two memory locations using values from that entry.
- `reset_structure_counters_2`: Tests whether bits 0 through 2 of the word at offset 2614 in the structure pointed to by a6 equal 4, returning otherwise; if matched it clears the word at the pointer stored at offset 2620 and zeroes the counter at offset 2614, then calls three subroutines with a delay of decimal 96 and a screen region defined by coordinates from offsets 2628 and 2630 minus fixed offsets.
- `process_coordinate_data_2`: Extracts a byte from a word, checks for specific values, and updates a pointer-based location with bit-shifted data.
- `rotate_global_values_2`: Swaps two five-word global blocks by cycling their contents through temporary storage, sets a word to 71 and clears a byte in the destination block, calls another routine, sets bit 4 of a flag byte, calls a second routine, then clears two 16-bit globals.
- `update_table_and_clear_2`: Calls another routine, saves the value at global offset 2498 onto the stack, replaces it with the value from global offset 2506, fills a temporary buffer with constants and a field from a structure, calls another routine to process it, restores the saved global value, copies four longwords from a table into global offsets using an index derived from a structure field, then clears the word at global offset 2742.
- `increment_counter_with_limit_2`: Increments a value stored in a table and resets a global variable if the value reaches a specific threshold.
- `copy_table_data_2`: Checks that the word at offset 2638 in the structure in a6 is zero and that bits 3 through 7 of the word at offset 2612 equal decimal 14; if both conditions hold it calls a routine to get an index, masks it to two bits scaled by 4, copies two consecutive words from a table into offsets 2588 and 2590, duplicates them into offsets 2592 and 2594, then calls another subroutine with decimal 10.
- `load_and_copy_picture_data`: Calls three successive function pointers retrieved through a global pointer table to load picture data referenced by a filename string and store the result handle in a global variable, then runs a loop of 4000 iterations that copies words from a source buffer into four interleaved columns of a destination buffer separated by strides of 4000 words each.
- `frag_movea_move_lea_dbra_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 3999 to d7, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `update_sprite_graphics_2`: Updates sprite pixel data by performing multiple block memory transfers to specific screen or sprite buffer offsets.
- `load_sequence_graphics_assets`: Allocates a memory buffer and performs a series of loads by calling a function with a command code, a source address, and a destination address, then calls a second function to release the buffer.
- `frag_movea_move_dbra_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to a1, then copies 7999 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `initialize_data_structures_2`: clears a series of entries in a table and populates several global variables with values from a source structure.
- `iterate_table_entries_2`: Runs a loop a fixed number of times, calling another routine on each iteration with pointers to a global variable.
- `sort_table_entries_2`: Implements a bubble sort over a table of 26 pairs of word indices, comparing the sum of two words at offset 0 and offset 2 of each 16-byte entry in a separate data array to determine ordering, swapping adjacent index pairs when out of order, and repeating passes until no swaps occur.
- `update_status_values_2`: Updates two global variables by selecting values from a table based on a bitmask and a condition involving a specific offset.
- `reset_structure_fields_2`: Clears the word at global offset 2638, then iterates 24 times through a table of 16-byte structures starting from a fixed address, checking bit 0 of byte 15 and whether the word at offset 8 equals 1; when both conditions are true it calls another routine to process that entry before advancing to the next.
- `update_entity_state_and_index_2`: Resets two specific word values in a structure and then either clears a value or updates a pointer and increments a counter based on a type check.
- `conditionally_update_entity_pointer`: Reads two 16-bit values from offsets 0 and 2 of the structure in a0, adds 8 to each, shifts both right by 5, and calls a lookup routine with the results.
- `frag_move_bsr_rts_3`: Short code fragment that copies the memory at an offset from a6 to the stack, then copies the memory at an offset from a6 to the memory at an offset from a6, then calls another routine (2 times in a row), then copies the top of the stack to the memory at an offset from a6, then calls another routine (2 times in a row), then returns.
- `write_display_values_from_counter`: Calls two subroutines, writes constants decimal 270, 2, and decimal 195 into a global structure at offsets 0, 2, and 14, swaps two words from offsets 2744 and 2746 in the structure in a6, then extracts four nibbles from the swapped values by shifting and masking with decimal 15, calling a digit-processing subroutine for each nibble.
- `frag_cmp_beq_move_bsr_addi_rts`: Short code fragment that compares d3 with d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a0, then calls another routine, then adds 12 to the memory at a0, then returns.
- `display_hex_value_four_digits`: Sets up a temporary buffer with command code 270, parameter 2, and control value 195, then extracts four nibbles from a 16-bit global value at offset 2744 by successive shifts and masks, calling another routine for each nibble to store it into the buffer, and finally adds 12 to the buffer's address field.
- `frag_move_bsr_addi_rts_3`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 12 to the memory at a0, then returns.
- `update_explosion_animation_frame`: Selects a source value based on a flag, decrements a countdown at offset 2740 of the structure in a6, writes a command word (55 or 174) and parameters into a global buffer, then extracts six nibbles from two long values via repeated calls to a helper routine and stores them sequentially through a pointer.
- `frag_move_bsr_addi_rts_4`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 11 to the memory at a0, then returns.
- `compare_and_decrement_counter`: Loads a word from global offset 2752 and compares it with the word at offset 2754; if they differ it stores 2 into offset 2756, copies the loaded value to offset 2754, then masks the counter at offset 2756 with 3 and if nonzero decrements it by 1.
- `write_structured_data_from_bcd`: Writes constants decimal 287, decimal 115, and decimal 707 into a global structure at offsets 0, 2, and 14, reads a word from offset 2752 in the structure in a6, calls a BCD conversion subroutine, then extracts four nibbles by shifting right by 8 plus 4, 8, 4, and 0 bits with masking to decimal 15, calling a digit-writing subroutine for each.
- `frag_move_bsr_addq_rts_2`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 6 to the memory at a0, then returns.
- `frag_move_bsr_2`: Short code fragment that copies the memory at an offset from a6 to the stack, then copies the memory at an offset from a6 to the memory at an offset from a6, then calls another routine, then copies the top of the stack to the memory at an offset from a6.
- `run_subroutines_with_flag_override`: Calls four subroutines in sequence, then saves the word at offset 2724 of the global structure onto the stack and overwrites it with 1.
- `set_global_parameters_2`: Writes constants into a temporary buffer: 79 at offset 4, 67 at offset 14, 1 at offset 2, and either 32 or 149 at offset 0 depending on whether the global flag at offset 2724 is zero, then calls another routine to process the buffer.
- `set_parameters_and_call_handler`: Loads a global data area into a0 and writes several word values to fixed offsets within it, then tests a flag at offset 2724 of the structure in a6; if that flag is nonzero it overwrites two of those words with different constants before calling another routine.
- `write_structured_data_2`: Calls another routine to obtain a value, then populates a series of memory locations with specific constants and bit-shifted components of the returned value.
- `write_structured_data_variant_2`: Loads a value from a global variable, optionally transforms it via a subroutine call, then writes constants 288 and 82 plus the high nibble of the value into a structure at offset 4, advances the pointer by 12 bytes, writes the low nibble at offset 4 of the next slot, and calls a processing routine twice.
- `adjust_bcd_counter_values`: Checks two word flags at offsets 2744 and 2752 of the structure in a6, returning early if either is zero; otherwise it performs BCD subtraction using sbcd on bytes at offsets 2745 and 2744 against a global byte value, clears both words to zero on underflow, zeroes the global byte, and calls another routine.
- `select_conditional_value_2`: Checks a condition based on two combined words and a short value, then returns a value from a memory location or sets a word to all ones.
- `set_conditional_flags_2`: Checks a value at an offset and sets two word-sized memory locations to zero or 65535 based on specific range comparisons and a bitmask check.
- `add_bcd_value_to_counter`: Selects one of two four-byte BCD counters at offsets 2728 or 2732 in the structure based on a flag at offset 2724, then adds the 16-bit value in d0 to that counter byte-by-byte using abcd across all four bytes from offset 3 down to offset 0.
- `frag_bsr_rts_5`: Short code fragment that calls another routine (5 times in a row), then returns.
- `frag_clr_move_addi_bsr_rts_2`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then adds 1 to d0, then calls another routine, then returns.
- `copy_strided_memory_block`: Loads two base pointers from offsets 2498 and 2494 of the structure in a6, adds an offset of 642 to each, then uses nested loops (175 outer iterations by 7 inner) to copy four longwords per row at byte strides of 8000, 16000, and 24000 from source to destination, advancing both pointers by 40 bytes per outer iteration.
- `fill_strided_block_with_ones`: Loads a base pointer from offset 2498 of the structure in a6, adds an offset of 642, then uses nested loops (175 outer iterations by 7 inner) to write the value -1 as four longwords per row at byte strides of 8000, 16000, and 24000, advancing the pointer by 40 bytes per outer iteration.
- `wait_for_dma_and_compare_counters`: Loops reading the DMACONR register at address a fixed address until bit 0 is clear, then calls a routine with d0 set to 3.
- `configure_display_entries_and_call`: Loads a table pointer, compares the word at offset 34 with itself twice (both comparisons always match), then writes four words of constants (277, 143, 85, 67) into a display entry and calls a drawing routine.
- `update_coordinate_table_2`: Swaps entries within a table and processes coordinate data by iterating through a pointer-based structure.
- `draw_text_lines_in_loop`: Initializes a counter in d7 to 321 and loops, decrementing it each iteration until it reaches 282.
- `increment_counter_and_dispatch_call`: Selects a constant based on whether d0 is zero, increments a word counter at offset 2550 of the structure in a6 and masks it to two bits, computes an index from d0 multiplied by 10 into a table, loads parameters from that table entry, and when the index equals 130 pushes seven arguments onto the stack and calls a function pointer retrieved through a global interface structure.
- `check_divisibility_and_dispatch`: Tests a flag at offset 2470 of the structure in a6 and reads a value from offset 2720; if that value equals 15, it extracts the low nibble of a word at offset 2744 instead.
- `frag_tst_beq_move_cmp_bne_bsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then compares d0 with 1, then branches if the last result was not zero, then copies 9 to d0, then calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (6 times in a row), then returns.
- `run_gameplay_update_cycle`: Calls a function through a pointer chain from a global table at offset 64, stores 2 into offset 2650 of the structure in a6, clears several status fields including offsets 2610, 2674, 2676, 2696, and 2656, then calls multiple subroutines to update game logic.
- `store_two_and_call_sequence`: Stores the value 2 into offset 2650 of the structure in a6, then calls three routines in sequence with d0 cleared.
- `write_multiple_parameter_sets`: Saves a longword from offset 2498 of the structure in a6, then writes groups of word values to a global data area and calls another routine after each group; two conditional branches test flags at offsets 2678 and 2680 to optionally alter constants before calling, and finally restores the saved longword.
- `update_status_flags_2`: Evaluates two short values against multiple ranges to set a word in a table to zero, all ones, or a specific constant.
- `advance_animation_frame_and_decompress`: Advances an animation frame pointer stored at offset 2642 of the structure in a6, reading a word from the current data block pointed to by offset 2646 to determine the next frame index or advance to the next block, then calls subroutines to decompress interleaved bitmap planes into chip memory using source and destination pointers derived from offsets 2594 and 2534 of the structure.
- `dispatch_via_jump_table`: Tests a word at offset 2676 of the structure in a6 and returns if non-zero.
- `check_flags_and_test_coordinates`: Tests two word flags at offsets 2664 and 2674 of the structure in a6, calling sub-routines and setting offset 2650 to 2 or clearing 2674 accordingly.
- `find_overlapping_rectangles_2`: Iterates through a table of four-word structures to find the first one that overlaps with a specific coordinate range.
- `manage_timer_state_2`: Updates a counter and manages a state machine by clearing or setting memory values based on a returned bitmask.
- `frag_move_bsr_rts_4`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine (2 times in a row), then copies the top of the stack to the memory at an offset from a6, then returns.
- `clear_strided_word_table`: Loads a base pointer from offset 2498 of the structure in a6, adds an offset of 5470, then uses nested loops (63 outer iterations by 4 inner) to clear four word-sized entries per row at byte strides of 8000, 16000, and 24000, advancing the pointer by 40 bytes per outer iteration.
- `copy_words_from_source_table`: Reads a pointer from offset 2646 of the structure in a6 and checks a word at offset 6; if nonzero and equal to 4, it computes a loop count from a value at offset 2610 using bit tests and masks, then iterates copying three words plus a constant of 3 from entries in a source table into a global data area, calling another routine after each copy.
- `update_display_registers_with_clamp`: Writes 32 to the DMACON register to disable DMA, clamps two word values at offsets 0 and 2 of a global pair between 0 and 319 or 199 respectively, computes display position words with bit-8 overflow flags into BPLCON0 and BPLCON1 hardware registers via a local table, calls two subroutines, then restores DMACON to re-enable DMA.
- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies an address to a0, then loads the address of a location in the code into a1, then copies 7 to d7, then copies a1 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_movea_clr_dbra_rts_2`: Short code fragment that copies 3 to d7, then copies an address to a0, then clears the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_movea_move_clr_dbra_rts_4`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 7999 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `copy_interleaved_block_data`: Copies 16-bit words from a source buffer to two destination regions in an interleaved pattern across offsets spaced 8000 bytes apart, using nested loops of 5 and 63 iterations for the first block and 15 and 2 iterations for the second block.
- `frag_tst_bne_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero.
- `copy_interleaved_words_to_buffer`: Loads a pointer from offset 2498 of the structure in a6 and checks flags at offsets 2696 and 2650.
- `process_complex_data_2`: Updates multiple global variables and structure members, performs conditional logic based on structure values, and executes loops to process data and call other routines.
- `set_values_and_call_handler`: Stores four words (values 92, 69, 3, and 3) into a local data structure at offsets 0, 2, 4, and 14, then calls another routine.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to a1, then copies 7999 to d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `process_input_byte_buffer`: Calls a keyboard scanning routine and processes the returned byte: if it matches the previously stored value at offset 2702, it returns; if it equals decimal 65 (backspace), it decrements the character count at offset 2700 and writes an underscore to erase the last character from the buffer pointed to by offset 2696.
- `increment_counter_and_set_display`: Calls a routine with the value from offset 2664 of the structure in a6, then compares the result to 2.
- `frag_move_beq_cmp_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then returns.
- `frag_bsr`: Short code fragment that calls another routine.
- `process_coordinates_with_save_restore`: Sets a global flag at offset 2676 of a6 to 1, saves a pointer from offset 2498 onto the stack, fills a local structure with coordinate values (64 and 4) and type codes (106 then 109), calls another routine twice, and restores the saved pointer.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `increment_second_counter_set_display`: Calls a routine with the value from offset 2664 of the structure in a6, then compares the result to 2.
- `frag_move_beq_cmp_rts_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then returns.
- `frag_bsr_2`: Short code fragment that calls another routine.
- `frag_move_lea_bra`: Short code fragment that copies 2 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a5, then copies 241 to d0, then copies 4 to d1, then jumps to another point in the code.
- `initialize_and_loop_four_times`: Loads a pointer into a5, clears a word at offset 2660 of the structure in a6, calls a sub-routine, then pushes the longword at offset 2494 and calls a function through a pointer chain from a global table.
- `fill_interleaved_planes_with_ones`: Calls another routine with a pointer from offset 2494 of a6, then fills four interleaved memory planes (at offsets 0, 8000, 16000, and 24000) with the value 65535 across 39 columns and 61 rows using nested loops.
- `frag_move_clr_dbra_rts`: Short code fragment that copies 59 to d7, then copies 0 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 65535 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `read_and_store_word_values`: Calls a setup routine, sets a state word at offset 2706 to 7, calls another routine, then loops reading keyboard input until a non-zero value is obtained.
- `search_stack_for_value`: Compares d0 against three constants (69, 64, and 80) and returns immediately if any match.
- `tiny_movea_move_rts`: Small routine of 3 instructions that copies (a7)+ to a5, then copies 1 to d1, then returns.
- `frag_bsr_rts_6`: Short code fragment that calls another routine, then returns.
- `search_null_terminator_2`: Loads a word from a pointer, calls a routine, and then searches for a null terminator in two different memory locations.
- `frag_move_subq_bsr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then calls another routine, then copies 1 to the memory at an offset from a6, then copies 2 to the memory at an offset from a6, then returns.
- `frag_move_subq_bsr_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then calls another routine, then copies 2 to the memory at an offset from a6, then returns.
- `increment_wrapping_counter_and_call`: Calls another routine, then increments a counter at offset 2682 of a6 and wraps it to zero when it reaches 3.
- `increment_third_counter_set_display`: Calls a routine, then increments the counter at offset 2684 of the structure in a6, wrapping it to zero when it exceeds 2.
- `frag_bsr_lea_move_clr_rts`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a6 into a0, then copies an address to the memory at a0, then copies a0 to the memory at an offset from a6, then clears the memory at an offset from a6 (3 times in a row), then returns.
- `frag_bsr_lea_move_clr_rts_2`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a6 into a0, then copies an address to the memory at a0, then copies a0 to the memory at an offset from a6, then copies 1 to the memory at an offset from a6, then clears the memory at an offset from a6 (2 times in a row), then returns.
- `frag_bsr_3`: Short code fragment that calls another routine.
- `frag_move_lea_bra_2`: Short code fragment that copies 65535 to the memory at an offset from a6, then loads the address of a location in the code into a0, then copies 112 to the memory at an offset from a0, then copies 3 to the memory at an offset from a0, then copies 62 to the memory at a0, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `clear_flags_and_run_init_sequence`: Clears the word at offset 2660 of the structure in a6, then after a register save/restore block clears offset 2658 and calls several routines in sequence.
- `append_to_table_2`: Stores two words into a table at a specific index and increments that index.
- `reset_table_and_call_function_2`: Calls a function pointer using values from a table and then resets a table index to zero.
- `spawn_entities_from_data_table`: Calls a function pointer at offset 56 of a structure reached through a global table, then loops 9 times reading bytes from a data table.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d7, then returns.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then copies 0 to the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then jumps to another point in the code.
- `clear_block_and_populate_from_data`: Calls a function pointer through a global table, then clears four interleaved memory planes (at offsets 0, 8000, 16000, and 24000) across 61 rows of 15 columns.
- `execute_bytecode_commands`: Loops reading bytes from a script pointed to by a5; printable character bytes are emitted as sprites via a drawing routine using cursor coordinates stored at offsets 2708 and 2710 of the data in a6, which advances by eight each emission.
- `populate_table_from_list_entries`: Reads two words from a data structure pointed to by a4 and stores them into global variables at offsets 2706, 2716, and 2718 of the structure in a6.
- `halve_and_convert_two_values`: Tests a flag at offset 2678 of the structure in a6; if set, it loads the longword at offset 2728, calls a conversion routine, shifts the result right by one bit, calls another conversion routine, and stores the result back.
- `convert_hex_nibbles_to_decimal`: Takes a 32-bit value in d0 and extracts five nibbles from it, accumulating a decimal result by repeatedly multiplying the running total by 10 and adding each extracted nibble.
- `decompose_integer_to_bcd_digits`: Subtracts an address repeatedly from a value in d0 to count how many times it fits, storing that count as the leading digit.
- `store_scaled_table_indices`: Tests a flag at offset 2678 of the structure in a6; if zero, it loads the longword at offset 2726 into d0, calls a search routine that returns a scaled index, and stores the result as a word at offset 22 of a global structure.
- `frag_move_bsr_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then calls another routine, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then calls another routine, then copies d0 to the memory at an offset from a6, then returns.
- `frag_beq_cmp_bne_tst_clr_rts_move`: Short code fragment that branches if the last result was zero, then compares d0 with 2, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then clears d0, then returns, then copies 65280 to d0, then returns.
- `compare_and_adjust_nibble_values`: Reads a word from offset 34 of a global structure and compares it against a table of values pointed to by a4, looping over 16 entries.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `increment_global_counters_2`: Increments two global variables based on a bitwise check and a comparison of two short values in a structure, then executes a loop a set number of times.
- `update_state_from_bits_2`: Checks if a word at offset 8 of a4 is non-negative; if so, it compares that word to a value derived from a word at offset 30 of a5 and, if they differ, updates the word at offset 8 of a4 and calls another routine.
- `update_pointer_table_entry`: Reads two coordinate values from a global pair at offset 106A, adds 15 to each, divides by 32 via arithmetic right shift, then computes a linear index using a stride loaded from another global variable.
- `validate_and_lookup_table_word`: Reads two global dimension values, halves each, subtracts 1 to get maximum valid indices.
- `frag_move_bsr_beq_rts_tst_seq`: Short code fragment that copies 80 to d0, then calls another routine, then branches if the last result was zero, then returns, then calls another routine, then tests the memory at an offset from a6, then sets the memory at an offset from a6 if the last result was zero.
- `compute_centered_offset_coordinates`: Reads two coordinate values from a global pair at offset 106A, divides each by 16 via arithmetic right shift, then conditionally computes a centered offset by averaging and differencing the two values.
- `frag_pea_lea_movea_adda_jsr_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to a0, then copies the memory at an offset from a0 to a0, then adds 36 to a0, then copies the memory at a0 to a0, then calls the routine whose address is in a0, then loads the address of the memory at an offset from a7 into a7, then returns.
- `disable_dma_and_run_frame`: Writes 32 to the DMACON register, saves all registers, calls six sub-routines in sequence, then invokes a function through a multi-level indirect pointer from a global table at offset 2776 plus 24.
- `adjust_global_counter_on_change`: Reads a word from offset 34 of a global structure and compares it with the previous value stored at offset 2768 of another structure, updating that stored value.
- `frag_move_bsr_beq_rts_2`: Short code fragment that copies 65535 to d7, then copies 64 to d0, then calls another routine, then branches if the last result was zero, then returns.
- `execute_nested_update_loops`: Saves a word from offset 2610 of the structure in a6 onto the stack, saves d7, clears a word at offset 2766, and calls several sub-routines with constants decimal 32 and 64.
- `update_complex_global_value`: Reads a word from offset 20 of a global structure and performs multiple rounds of bitwise left-shift-by-1 with rotate-through-carry on the high byte, adding intermediate results together.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ror.w) and then falls through into the code that follows, with no return of its own.
- `select_variable_by_state_flag`: Checks a flag at offset 42 of a global structure; if nonzero, loads d0 from one global variable, otherwise from another.
- `frag_move_lea_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a location in the code into a5, then copies the memory at an offset from a5 to d0, then copies the top of the stack to a5, then returns.
- `frag_move_lea_clr_or_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a location in the code into a5, then clears d0, then copies the memory at an offset from a5 to d0, then merges the memory at an offset from a5 into d0 (2 times in a row), then copies the top of the stack to a5, then returns.
- `update_counters_by_bits_2`: Calls another routine, then tests bits 3 through 0 of d0 and adds or subtracts 4 from two consecutive words in a global data area based on each bit being set.
- `frag_lea_move_andi_asr_btst_eori_rts_3`: Loads the address of a location in the code into a5, then copies d0 to d1, loads the address of the memory at an offset from a5 into a5, masks d1 with 7, shifts d0 right by 3, tests bit d1 of an indexed entry from a5, exclusive-ors 4 into the condition codes, then returns.
- `frag_lea_move_andi_asr_btst_eori_rts_4`: Loads the address of a location in the code into a5, then copies d0 to d1, loads the address of the memory at an offset from a5 into a5, masks d1 with 7, shifts d0 right by 3, tests bit d1 of an indexed entry from a5, exclusive-ors 4 into the condition codes, then returns.
- `update_delta_and_flags_2`: Calls a function via a pointer, updates several global variables by subtracting values, and sets bits in a byte based on the resulting differences.
- `build_bitmask_from_list_2`: Iterates through a list of shorts, checking for zero values to build a bitmask that is eventually stored in a global byte.
- `scan_byte_table_for_high_bit`: Scans a 16-by-8 byte table starting at offset 10 of a global structure, shifting each byte left by one and checking the carry flag.
- `search_null_terminator_in_table`: Computes an offset into a byte table by shifting d0 left by 3, adding d1, then iterates through the table reading bytes until it finds one equal to 255, repeating this scan for a count held in d2.
- `initialize_and_copy_data_2`: Clears several structure offsets, iterates through a pointer-based list, and performs nested loops to copy data and initialize memory blocks.
- `compute_scaled_coordinate_value`: Reads two global words, halves each, multiplies them together, then adds twice a word from offset 2752 of the structure in a6.
- `rearrange_digits_bcd_pack`: Extracts decimal digits from a value in d0 by repeated signed division by 1000, 100, and 10, then packs each digit into successive nibbles of a result word returned in d0.
- `update_offset_values_2`: Checks two global values against thresholds and stores calculated offsets into two different global variables.
- `increment_nested_counters_2`: Resets a global variable to zero and uses nested loops to iterate through values derived from global variables, returning an incremented value.
- `update_structure_from_index_2`: Calculates an index into a byte array and, if a specific value is found, updates a structure with a counter and several shifted values.
- `iterate_nested_loops`: Performs a nested loop based on values derived from global variables and returns a value incremented by one.
- `check_neighbor_bits_2`: Fetches a byte from a calculated index in a table and performs conditional logic based on its lower three bits.
- `frag_lsr_cmp_blt_ble_bne_addq_move_rts`: Short code fragment that shifts d3 right by 3, then compares d3 with 3, then branches if the comparison was less, then compares d3 with 10, then branches if the comparison was less or equal, then compares d3 with 18, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies an indexed entry from a0 to d3, then returns.
- `set_neighbor_flags_2`: Checks the contents of adjacent memory locations in a grid and sets specific bits in a target byte based on those contents.
- `clear_and_set_neighbor_bits_2`: Clears a byte at a grid position indexed by a0 and d2, then tests six neighboring bytes at offsets around that position and sets individual bits in the cleared byte for each non-zero neighbor; finally applies bitmask masks to clear edge bits when boundary coordinates match d0 or d1.
- `set_pointer_at_offset_two`: Clears a longword at offset 2 of the structure pointed to by a5, then if the byte at a0 is non-zero stores that pointer into the same offset and advances a0 past a length-prefixed entry scaled by 4.
- `set_pointer_at_offset_six`: Clears a longword at offset 6 of the structure pointed to by a5, then if the byte at a0 is non-zero stores that pointer into the same offset and advances a0 past a length-prefixed entry scaled by 8.
- `decompose_packed_value_2`: Extracts a value from a table using a pointer, applies a conditional override, and then decomposes the bits into two separate global variables using various offsets and clamps.
- `update_masked_byte_2`: Calculates a table index and updates a byte at a specific offset within a structure based on bitmask matches and global variable checks.
- `frag_movem_asl_move_rts`: Short code fragment that saves registers on the stack, then shifts d0 left by 5, then copies d0 to the memory at an offset from a6, then shifts d1 left by 5, then copies d1 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_movem_asl_move_rts_2`: Short code fragment that saves registers on the stack, then shifts d0 left by 5, then copies d0 to the memory at an offset from a6, then shifts d1 left by 5, then copies d1 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_movem_asl_move_rts_3`: Short code fragment that saves registers on the stack, then shifts d0 left by 5, then copies d0 to the memory at an offset from a6, then shifts d1 left by 5, then copies d1 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `initialize_memory_block_2`: Sets three global variables and then enters a loop to fill a series of memory blocks with the value 255.
- `resolve_sprite_data_pointer`: Iterates through a table of entries starting from a PC-relative address, comparing byte values at offset 1 of the structure in a0 against bytes at offset 4 of each entry using a counter loaded from offset 18 of a global table.
- `process_buffer_type_and_configure`: Checks whether bits 3 through 7 of a word pointed to by a0 equal 9 or 14, returning immediately otherwise.
- `save_flag_and_set_viewport`: Saves the word at offset 2554 of the structure in a6, overwrites it with 65535, writes 128 and 88 to offsets 2564 and 2566, calls a sub-routine, then clears offset 2554.
- `initialize_position_from_hardware`: Clears fields in a global structure, reads two words from offsets 2564 and 2566 of the data in a6, shifts each right by 4, then if a flag at offset 2554 is non-zero computes an average and difference stored at offsets 12 and 14 of the structure, otherwise substitutes values from two other global variables when they differ from a sentinel.
- `copy_conditional_values_2`: Checks if a word at a specific memory location is zero, and if so, copies two values from a table to global variables if they do not match specific constants.
- `calculate_coordinate_offset`: Computes a memory offset using arithmetic on input values and global variables, then enters a nested loop.
- `update_frame_buffer_parameters_2`: Calculates frame timing and buffer offsets based on a 16-bit accumulator, then populates a structure with memory addresses and bitwise parameters for a DMA transfer.
- `update_accumulated_differences_2`: Reads pairs of words at offsets 4/8 and 6/10 of the structure in a5, shifts each right by 4, subtracts the second from the first, adds each difference to accumulators at offsets 12 and 14, and stores the low bytes of those differences at offsets 28 and 29.
- `iterate_display_row_tiles`: Checks a signed byte at offset 28 of the structure in a5 and returns if zero, otherwise computes a base address by masking offset 0 with a fixed address, shifting right by 3, subtracting a value derived from the low nibble of offset 6 multiplied by 42, and adjusting by 672.
- `compute_tile_map_coordinates`: Reads two word coordinates from offsets 16 and 18 of the structure in a5, validates them against global boundary values, then converts them into a linear byte offset by halving each coordinate, multiplying the row index by a global width value, and doubling the result to index into a tile data buffer pointed to by offset 2530 of the structure in a6.
- `copy_masked_data_blocks_2`: Iterates through a source table to copy and mask 32-bit values into a destination buffer using different logic depending on a flag.
- `update_structure_indices_2`: Modifies two fields within a structure and performs a loop that increments a value.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clamp_coordinate_values`: Calculates differences between shifted values and updates a structure by adding these differences to accumulators and clamping the results within specific bounds.
- `process_coordinate_data_4`: Uses flags in a structure to select a pointer from a table and then iterates through a loop based on values found at that pointer.
- `update_coordinate_bounds_2`: Adjusts two sets of two-dimensional coordinates by adding or subtracting values based on input flags.
- `update_coordinate_offset_2`: Calculates a new signed byte value by subtracting the lower nibble of one word from the lower nibble of another and stores it in a memory location.
- `expand_bitmask_to_buffer_2`: This routine takes a source bitmask and performs bitwise shifts and logical operations to expand or replicate the bit pattern into a destination buffer.
- `rotate_bitfield_buffers`: Performs a circular bitwise rotation on multiple data buffers by shifting bits and wrapping the carry bit.
- `load_and_test_bit_pairs`: Computes a memory address from d0 and d1 using multiplication by 160 and bit-field extraction, loads two longwords from that address into d2 and d3, then tests four bit positions in each longword and sets corresponding bits 0 through 3 in d4 based on the results.
- `apply_bitmask_to_buffer_loop`: Computes a source address from coordinate registers, loads two mask tables indexed by nibbles of d0 and d2, builds four conditional word masks at offsets 40 through 46 of a global structure based on bits of d4, then loops over rows copying longwords from the source buffer while blending them with the computed masks using AND/OR operations.
- `apply_bitmask_to_buffer_2`: Uses a loop to perform bitwise AND and OR operations with a mask to update two longwords in a buffer from a source structure.
- `update_buffer_with_offset_2`: Saves a longword from a global offset, adds a constant to it, performs a nested loop of routine calls, and restores the original longword.
- `clear_block_and_fill_grid`: Clears a memory block of 8000 longwords pointed to by offset 2526 of the structure in a6 using a loop.
- `conditional_execute_routine_2`: Clears a global variable and, if a parameter matches a specific value, executes a routine, sets a global to all ones, calls a function via an indirect pointer, and executes another routine.
- `execute_sequential_calls_2`: Calls another routine five times in succession.
- `convert_to_char_2`: converts a short value to its ASCII character equivalent or a space and stores it at a pointer location.
- `call_indirect_function`: Calls a function via an indirect pointer using a value from a global offset and then executes another routine twice.
- `execute_multiple_calls_2`: Calls a function via an indirect pointer using a value from a global offset and then executes another routine four times.
- `load_table_data_2`: selects an index from a table based on a global variable and a conditional check, then loads three bytes from that table into global variables.
- `calculate_scaled_values_2`: performs arithmetic on two different values to calculate and store two resulting short integers into a structure.
- `frag_bsr_rts_7`: Short code fragment that calls another routine (2 times in a row), then returns.
- `resolve_sprite_pointer_by_type`: Reads a type byte from d2, shifts it right by 3, and branches on values 9, 14, or 17 to select different address sources; for other types it masks to the low byte, subtracts 2, and if non-negative indexes into a word table scaled by 2 then adds a base pointer from offset 2510 of the structure in a6, returning the resolved address in a3.
- `resolve_pointer_from_masked_type`: Masks d2 with a combined filter to select among three paths: if zero it returns null in a2, if 2 it indexes a table at offset 6e18 using the high byte of d2 masked to 4 bits, otherwise it uses the low 3 bits minus 1 scaled by 8 added to a base at 6400 plus a pointer from offset 2510 of the structure in a6.
- `frag_bsr_rts_8`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_block_data_2`: copies sixteen 64-bit blocks from a source table to a destination calculated from multiple offsets.
- `apply_bitmask_to_blocks_2`: performs a bitwise operation between a source table and a destination buffer to selectively update specific bits in sixteen 32-bit words.
- `frag_bsr_rts_9`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_long_words_2`: copies sixteen 32-bit words from a source table to a destination calculated from multiple offsets.
- `mask_destination_words_2`: uses a bitwise mask derived from a source table to update sixteen 32-bit words in a destination buffer.
- `update_structure_fields_temporarily`: Calls a sub-routine, increments a short counter at offset 2610, saves and replaces the longword at offset 2526 with the value at offset 2494 plus decimal 642, then calls several sub-routines.
- `enter_infinite_wait_loop`: Sets d7 to 3, saves registers, loads a pointer and reads a word from offset 34, then compares it with itself which always succeeds, causing an immediate branch that enters an infinite loop without performing any useful operations.
- `process_block_data_2`: Iterates through a table of shorts, performs arithmetic on the values, and calls another routine if the results fall within specific ranges.
- `rotate_table_elements_2`: Iterates through a table of data structures, performing a cyclic shift of values between specific offsets within each entry.
- `swap_structure_value_temporarily`: Saves the longword at offset 2498 of the structure in a6 onto the stack, replaces it with the value at offset 2494 plus 642, calls two subroutines that use the modified pointer, then restores the original saved value.
- `process_conditional_data_2`: Checks two specific bit flags within a structure and, if set, calls other routines to store data and specific constants into a destination.
- `update_conditional_values_2`: Checks a bitmask in a word from a structure to select between different constant values, then calls other routines to store data and constants into a destination.
- `compute_scaled_coordinate_offsets`: Reads a word from offset 48 of the structure in a5, shifts it left by 4 and right by 1 to scale it, subtracts the result from d0 and adds 16; repeats the same operation for d1 using the word at offset 50, producing two adjusted coordinate values.
- `update_sprite_frame_entry`: Reads the type byte at offset 1 of the structure in a0, masks it with 248, and branches on whether it equals 72/112 or 136 to select a loop count.
- `increment_counter_with_clamp`: Increments a word at offset 18 of the structure in a5, then compares it against decimal 40 and clamps it to 40 if it exceeds that value.
- `advance_packed_counter_with_wrap`: Increments a word at offset 18 of the structure in a5, clamping it to 40.
- `initialize_or_advance_counter_fields`: If entered at the start it clears the longword at offset 14 and sets the word at offset 20 to 6 within the structure in a5; otherwise it increments the counter at offset 20, checks if it exceeds 40, divides the longword at offset 14 by 5120, and applies conditional adjustments based on comparing intermediate values.
- `blend_bitmask_buffer_2`: Performs a bitwise logical combination of two data buffers using a mask, or copies a source buffer to a destination if a specific flag is not set.
- `apply_bitmask_to_buffer_3`: Performs a bitwise logical operation between a source data block and a destination buffer using a series of mask-based transformations.
- `frag_cmpa_beq_movea_rts_2`: Short code fragment that compares a4 with an address, then branches if the last result was zero, then copies 0 to a4, then returns.
- `dispatch_bitmask_frame_update`: Dispatches on a value in d4 against constants -3, -2, and -4, then selects a bitmask data table pointer in a4 and a type value in d5 based on a flag at offset 2554 of the structure in a6 and an index in d7.
- `find_index_and_scale_result`: Searches a null-terminated table of longwords starting from a PC-relative address for a match with d0, incrementing a counter each iteration; if no match is found the counter resets to zero, then the final index is multiplied by 8 minus 1, adjusted upward if negative.
- `frag_lea_movea_adda_jsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a0, then copies the memory at an offset from a0 to a0, then adds 92 to a0, then copies the memory at a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.

### Bombuzal (1988)(ImageWorks).adf:BOMBUZAL.PRG (raw code file, load address unknown)

- `frag_bra`: Short code fragment that jumps to another point in the code (2 times in a row).
- `execute_repeated_function_calls`: Executes a specific function call sixteen times in a loop.
- `process_nested_calls`: Uses a value from a table to perform a loop that calls a routine via a pointer, potentially decrementing a value and calling another routine based on bitwise checks.
- `update_data_table`: Copies multiple values from one memory location to another and performs arithmetic to calculate new offsets.
- `initialize_audio_parameters`: Uses a library to set multiple parameters and properties based on values stored in a table.
- `reset_status_and_call_functions`: Checks a status flag, sets it to a specific value, and then calls three consecutive functions via a table.
- `execute_complex_logic_sequence`: Performs a large sequence of function calls, memory clears, and table updates, including a loop that calls a routine via a pointer.
- `update_memory_and_execute_callbacks`: Performs a series of memory operations including copying blocks, filling memory with specific values, and combining bitwise data.
- `process_status_flags`: Checks specific memory offsets and executes function pointers or writes a repeating pattern to memory based on those checks.
- `process_input_string`: Iterates through a string and updates a table of values based on character input and specific bit patterns.
- `process_string_table`: Iterates through a null-terminated string, calling another routine for each character and incrementing an offset, then calls a final routine.
- `copy_data_via_recursion`: Copies a series of words and longwords from a source pointer to a destination offset within a loop that executes ten times.
- `convert_nibbles_to_ascii`: Converts a 16-bit value into four ASCII characters by extracting nibbles and adding an offset.
- `decrement_counter_loop`: Decrements a local counter from five to zero using a loop.
- `evaluate_entity_state`: Checks multiple conditions within a structure, including bitwise flags and coordinate ranges, to update status bits.
- `verify_coordinate_alignment`: Compares bit-shifted values from multiple sources and updates status flags if specific bit patterns are met.
- `process_table_and_update_counters`: Iterates through a table of words to increment a counter based on specific bit patterns and performs conditional arithmetic on a calculated value.
- `add_bcd_values`: Performs BCD addition on multiple bytes within a table and adjusts the results.
- `add_bcd_values_2`: Performs BCD addition on a four-byte value by adding bytes and adjusting for carries.
- `check_and_clear_flags`: Checks specific bits in a global variable and a table to conditionally clear a word in a table.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `populate_address_table`: Retrieves a value from a function call and populates a series of memory locations with that value plus various offsets.
- `swap_table_entries`: Swaps two pairs of longwords within a table and calls a function pointer with the new value.
- `calculate_coordinate_bounds`: Computes a packed word representing coordinate bounds based on global limits and input flags.
- `execute_recursive_calls_4`: Checks if two consecutive words at a specific offset are both zero.
- `validate_bit_field`: Extracts a bit field from a value in a table and checks if it falls within specific numeric ranges.
- `set_status_bits`: Checks specific bits in a word and sets a bit in a byte at a different location.
- `fill_tables_with_ones`: Fills two separate memory regions with the value zeroxffff using a loop.
- `check_range_and_flags`: Verifies if a value falls within a specific range and then conditionally calls other routines based on bit flags.
- `update_coordinate_and_flags`: Processes values through bit shifts, updates a structure with a bitwise OR, and modifies a word-sized entry based on a byte flag.
- `evaluate_conditional_recursion`: Checks a bit-shifted value from a structure against specific constants and performs recursive calls based on the result.
- `sync_global_values`: Copies several values between global variables and modifies a specific global variable based on a bitwise check of a value in a structure.
- `process_structured_data`: Tests a bit-shifted value from a structure for a specific equality and executes recursive calls.
- `search_and_update_table`: Iterates through a table to find a matching pattern, performs a bitwise XOR on a structure member, and executes multiple subsequent routines.
- `find_negative_short`: Iterates through a table of shorts and returns when it encounters a negative value.
- `find_positive_short`: Iterates through a table of shorts and returns when it encounters a non-negative value.
- `update_entity_list`: Iterates through a table to increment values and then populates a new structure with calculated data.
- `update_status_flags`: Checks bitwise conditions across two tables and a global variable to update specific bytes and words.
- `clear_matching_flags`: Iterates through a table and clears a bit in a byte if certain bitwise conditions match another entry.
- `update_nested_data_tables`: Iterates through a table of short integers and performs conditional updates to a destination table based on specific value ranges and bitwise checks.
- `search_data_table`: Iterates through a table of short integers to find a value matching a specific condition and updates a global variable with the result.
- `process_nested_tables`: Uses nested loops to iterate through tables and writes modified values to a destination table.
- `traverse_data_table`: Iterates through a table of short integers in increments of three, terminating if a negative value is encountered or a counter reaches zero.
- `initialize_data_structure_2`: Stores a value from a global variable into a table and sets two other words to zero and a constant.
- `update_state_counters`: Checks a bit flag and a value in a structure to conditionally increment a counter, update a pointer, or reset specific fields.
- `update_timer_and_state`: Decrements a counter and updates global state variables based on specific threshold comparisons.
- `copy_and_reset_values`: Copies a word from one location to another and resets a global variable based on a comparison.
- `update_state_and_recursively_process`: Updates a bitmask in a structure and performs arithmetic on a value stored in a pointer-based location.
- `apply_masked_update`: Clears a bit in a byte, calculates a new value, and updates a word in a structure using a combination of bitwise operations and arithmetic.
- `calculate_position_offsets_2`: Calculates and stores two new values based on global variables and values from a table.
- `update_table_index`: performs complex arithmetic on a value from a table and updates a global variable based on several conditional checks and table lookups.
- `update_entity_position`: Updates coordinate values by checking specific bitmask conditions and applying incremental movement.
- `search_table_for_byte`: Searches a table of words for a specific byte value and returns a corresponding byte from another table.
- `frag_lea_clr_bsr_move`: Short code fragment that loads the address of a location in the code into a0, then clears d7, then calls another routine, then loads the address of a location in the code into a0, then copies 1 to d7.
- `update_encoded_values`: Increments a BCD encoded value in a table and performs coordinate range validation.
- `manage_counter_and_flags`: Increments a counter in a structure and clears specific bits when the counter reaches a threshold.
- `update_table_values`: Saves a value from a global variable, modifies a different global variable, calls another routine, restores the original value, and then copies data from a table into several global variables.
- `process_bit_planes`: iterates through two memory areas to perform bitwise shifts and logical operations on 32-bit words.
- `clear_memory_block_2`: fills a large block of memory with zeros using nested loops.
- `search_table_for_match_2`: Iterates through a table to find an entry where bit-shifted values match a specific pattern, then updates two memory locations using values from that entry.
- `reset_structure_counters`: Checks a specific bit pattern in a structure and, if matched, clears a word and a counter before executing a series of routines.
- `process_coordinate_data_3`: Extracts a byte from a word, checks for specific values, and updates a pointer-based location with bit-shifted data.
- `rotate_global_values`: Shifts several global variables through a sequence of assignments and updates a memory location by setting a specific bit.
- `update_table_and_clear`: Saves a value from a global variable, modifies a different global variable, calls another routine, restores the original value, copies data from a table into several global variables, and clears a word in a global variable.
- `increment_counter_with_limit`: Increments a value stored in a table and resets a global variable if the value reaches a specific threshold.
- `copy_table_data`: Checks two conditions involving global variables, calls another routine, and if conditions are met, copies a word and its successor from a table into a global structure.
- `load_and_copy_image`: allocates a graphics buffer, initializes it, and copies data from a source table into the buffer using a loop.
- `copy_pixel_data`: copies data from a source pointer to a destination pointer in a loop of 4000 iterations.
- `update_sprite_graphics`: Updates sprite pixel data by performing multiple block memory transfers to specific screen or sprite buffer offsets.
- `sequence_graphics_loads`: performs a series of repeated operations that allocate a buffer and load data from different memory locations into it.
- `copy_long_block`: copies 8000 words from one memory location to another.
- `initialize_data_structures`: clears a series of entries in a table and populates several global variables with values from a source structure.
- `iterate_table_entries`: Runs a loop a fixed number of times, calling another routine on each iteration with pointers to a global variable.
- `sort_table_entries`: implements a bubble sort algorithm on a table of values, using a secondary table to calculate comparison weights.
- `update_status_values`: Updates two global variables by selecting values from a table based on a bitmask and a condition involving a specific offset.
- `reset_structure_fields`: Iterates through a list of structures to clear a specific word value in every entry that meets certain bitwise and value criteria.
- `update_entity_state_and_index`: Resets two specific word values in a structure and then either clears a value or updates a pointer and increments a counter based on a type check.
- `conditionally_update_pointer`: Calls a routine, performs a bitwise mask on a value, and if the result differs from the original, updates a pointer and calls other routines.
- `perform_recursive_swap`: Performs multiple recursive calls while swapping a word between two memory locations within a structure.
- `update_structure_values_2`: Sets several global variables, performs a recursive sequence, and conditionally updates a structure field and a counter based on bitwise comparisons.
- `increment_pointer_value`: Compares two values, and if they are not equal, stores one in a location pointed to by a register before calling another routine and incrementing a value at a pointer by twelve.
- `update_globals_and_pointer`: Sets three global variables, performs multiple recursive calls to another routine, and stores a masked word into a memory location before incrementing a pointer by twelve.
- `frag_move_bsr_addi_rts`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 12 to the memory at a0, then returns.
- `process_recursive_buffer`: Compares memory values, updates a status field, and performs recursive calls to store masked data and increment a pointer.
- `frag_move_bsr_addi_rts_2`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 11 to the memory at a0, then returns.
- `compare_and_decrement`: Compares a word from a structure against another value in that structure, then conditionally updates a value and decrements a counter.
- `update_structure_values`: Sets several global variables, performs a bitwise operation on a returned value to update a structure, and increments a value at a pointer.
- `frag_move_bsr_addq_rts`: Short code fragment that copies d1 to the memory at an offset from a0, then calls another routine, then adds 6 to the memory at a0, then returns.
- `frag_move_bsr`: Short code fragment that copies the memory at an offset from a6 to the stack, then copies the memory at an offset from a6 to the memory at an offset from a6, then calls another routine, then copies the top of the stack to the memory at an offset from a6.
- `toggle_structure_word`: Executes a series of recursive calls and then toggles a word in a structure between zero and its original value.
- `set_global_parameters`: Sets several global variables to specific values and calls another routine.
- `update_global_parameters`: Sets several global variables and then calls another routine.
- `write_structured_data`: Calls another routine to obtain a value, then populates a series of memory locations with specific constants and bit-shifted components of the returned value.
- `write_structured_data_variant`: Calls another routine to obtain a value, then populates a series of memory locations with specific constants and bit-shifted components of the returned value, using different constant values than the previous routine.
- `adjust_bcd_values`: Performs BCD arithmetic on bytes stored at specific offsets within a structure and updates those offsets based on the results.
- `select_conditional_value`: Checks a condition based on two combined words and a short value, then returns a value from a memory location or sets a word to all ones.
- `set_conditional_flags`: Checks a value at an offset and sets two word-sized memory locations to zero or 65535 based on specific range comparisons and a bitmask check.
- `increment_bcd_value`: Adds a value to a four-byte BCD encoded number stored in a table and adjusts the digits accordingly.
- `execute_nested_calls`: Repeatedly calls another routine multiple times.
- `frag_clr_move_addi_bsr_rts`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then adds 1 to d0, then calls another routine, then returns.
- `copy_memory_block`: Copies a large block of data from one memory location to another using a nested loop structure.
- `fill_memory_with_ones`: Fills a large block of memory with a fixed address using a nested loop structure.
- `wait_for_bit_and_compare`: Enters a loop waiting for a specific bit in a global variable to clear, then compares two words in a structure and calls another routine.
- `update_coordinate_table_entries`: Swaps two pairs of longwords within a table and executes a function pointer using the new values.
- `update_coordinate_table`: Swaps entries within a table and processes coordinate data by iterating through a pointer-based structure.
- `update_table_entries_iteratively`: Decrements or increments a counter in d7 and iterates through a loop, performing multiple writes to a memory structure via a pointer in a0 and calling swap_table_entries and process_coordinate_data during each iteration.
- `increment_and_call_function`: Increments a word at an offset and calls a function pointer with a specific constant.
- `calculate_modulo_result`: Performs modulo operations using values from a table and potentially calls other routines based on the results and specific memory flags.
- `check_conditional_call`: Calls another routine if two specific memory locations meet certain non-zero and equality criteria.
- `clear_short_values`: Sets six consecutive word-sized memory locations to zero.
- `execute_extended_logic_chain`: Calls a series of routines to clear memory and update status, then performs conditional logic and nested calls based on structure values.
- `write_constant_to_offset`: Stores the value two into a memory location at a fixed offset from a base pointer.
- `modify_memory_block`: Reads a longword from a structure, updates several global variables, calls another routine to write specific values to a memory block, and finally restores the original longword to the structure.
- `update_status_flags_3`: Evaluates two short values against multiple ranges to set a word in a table to zero, all ones, or a specific constant.
- `update_interleaved_buffer_data`: Performs complex bitwise manipulation on a control word before executing two distinct nested loops that copy data using an interleaved memory pattern.
- `frag_tst_bne_rts_move_subq_lsl_lea_jmp`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then returns, then copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `check_structure_flags`: Tests specific word values within a structure and writes a constant to a memory location if certain conditions are met.
- `find_overlapping_rectangles`: Iterates through a table of four-word structures to find the first one that overlaps with a specific coordinate range.
- `manage_timer_state`: Updates a counter and manages a state machine by clearing or setting memory values based on a returned bitmask.
- `frag_move_bsr_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine (2 times in a row), then copies the top of the stack to the memory at an offset from a6, then returns.
- `clear_memory_table`: Clears a large table of memory by setting multiple word-sized entries to zero using a nested loop.
- `copy_data_table`: Checks a value in a structure and, if certain conditions are met, enters a loop to copy words from a source table to a destination table based on a calculated count.
- `update_dma_and_table`: Enables DMA, clamps values from a table, calculates bitmasks to store in a table, and calls two routines before disabling DMA.
- `write_address_to_hardware`: Writes the address of a global variable into eight consecutive word-sized locations starting at a hardware register offset.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies 3 to d7, then copies an address to a0, then clears the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_movea_move_clr_dbra_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 7999 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `copy_interleaved_data`: Copies data between two memory locations using an interleaved pattern across multiple offsets.
- `frag_tst_bne`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero.
- `copy_structured_data`: Checks two conditions in a structure and, if met, enters a loop to copy data from one table to another using specific offsets for each word.
- `process_complex_data`: Updates multiple global variables and structure members, performs conditional logic based on structure values, and executes loops to process data and call other routines.
- `update_conditional_data`: Sets several global variables, calls another routine, and if a condition in a structure is met, calls another routine to write specific values to a memory block.
- `copy_memory_block_2`: Copies a block of data from one memory location to another using a loop.
- `update_index_buffer`: Updates a pointer-based buffer and associated counters based on the result of another routine.
- `initialize_parameter_structure`: Sets a word at offset 2676 of a structure in a6, then populates a local structure with values and calls another routine.
- `initialize_memory_and_call_routines`: Sets a word in a structure, calls a routine to clear memory, and then executes a loop that calls another routine via a pointer.
- `initialize_memory_blocks`: Fills large blocks of memory with specific patterns of all ones or zeros using nested loops.
- `initialize_data_structure`: Sets specific words to zero or all ones at regular intervals within a memory block.
- `search_and_store_value`: Executes a recursive call, updates a global word, and enters a loop to search for a non-zero value to store in a pointer location.
- `search_list_for_value_2`: Checks if a value exists within a list of elements, returning early if a match is found or if the value matches specific constants.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `update_index_and_values`: Decrements a word in a global variable, calls another routine, and conditionally updates various memory locations and a table based on a comparison loop.
- `process_configuration_data`: Sets a word at offset 2674 of a structure in a6, then clears a word at offset 2660 and calls several routines including one that uses a value from a local structure.
- `append_to_table`: Stores two words into a table at a specific index and increments that index.
- `reset_table_and_call_function`: Calls a function pointer using values from a table and then resets a table index to zero.
- `process_string_data_table`: Calls a routine via a pointer from a table, then iterates through a null-terminated string list to calculate a value and call another routine for each non-zero byte encountered.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then copies 0 to the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then jumps to another point in the code.
- `clear_and_populate_data`: Clears a large block of memory using nested loops and then populates a table by reading values from a data source and performing arithmetic on them.
- `parse_sprite_command_stream`: Parses a byte-stream of commands to extract sprite dimensions, positions, and attributes.
- `populate_table_from_list`: Iterates through a list of values, appending two words from each entry into a table and incrementing the table index.
- `update_numeric_fields`: Checks a global flag and, if set, converts values into numeric strings to store them in two specific memory locations.
- `convert_hex_to_decimal`: Extracts nibbles from a value to calculate a decimal representation through repeated multiplication.
- `format_numeric_string`: Decomposes a large integer into individual digits and packs them into a new format.
- `store_scaled_index`: Checks a global flag and, if zero, searches a list for a value to return a scaled index, storing the results in two global variables.
- `store_condition_results`: Evaluates two conditions and stores the resulting values into two consecutive memory locations at a specific offset.
- `check_condition_status`: Checks if a specific register is not zero and if a value at an offset from a pointer equals two, returning a constant or zero.
- `execute_nested_calls_2`: Enters a loop that calls a routine multiple times, adjusting a value in a register based on comparisons with a table and potentially repeating the process.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `increment_global_counters`: Increments two global variables based on a bitwise check and a comparison of two short values in a structure, then executes a loop a set number of times.
- `update_state_from_bits`: Checks a value in a structure against a bitwise-derived value and updates the structure if they do not match, then calls itself recursively.
- `update_pointer_table`: Calculates an index from two global values to locate a pointer in a table and updates several consecutive memory locations if the pointer has changed.
- `validate_coordinate_range`: Compares two input values against two global limits to determine if they fall within a specific positive range.
- `modify_memory_byte`: Loads a value into a register, calls another routine, and then performs a sequence operation on a byte at a specific memory offset.
- `calculate_offset_values_2`: Performs arithmetic on values derived from memory and bit-shifted registers, then conditionally updates two global variables from a table.
- `execute_indirect_function_2`: Calls a function through a pointer retrieved from a nested table structure.
- `execute_indirect_sequence`: Sets a global byte, executes a routine six times, calls a function via a multi-level indirect pointer, and increments a global variable.
- `adjust_global_counter`: Compares two values, potentially shifting them right, and updates a global variable using BCD adjustment if the values differ.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 65535 to d7, then copies 64 to d0, then calls another routine, then branches if the last result was zero, then returns.
- `execute_nested_loops`: Saves a word from a structure, clears a different structure field, and executes multiple loops containing various subroutines before restoring the original word.
- `update_complex_value`: Performs bitwise shifts and arithmetic operations on a global variable to update its value based on its current state.
- `select_variable_by_state`: Checks a global flag to choose between two constant values, then uses that selection to determine whether to return a specific global variable or a different global variable based on a secondary conditional check.
- `combine_memory_values`: Returns a bitwise OR combination of a word from memory and two bytes from memory.
- `update_counters_by_bits`: Checks specific bits of a combined value and increments or decrements two different global variables by four based on those bits.
- `frag_lea_move_andi_asr_btst_eori_rts`: Short code fragment that loads the address of a location in the code into a5, then copies d0 to d1, then loads the address of the memory at an offset from a5 into a5, then masks d1 with 7, then shifts d0 right by 3, then tests bit d1 of an indexed entry from a5, then exclusive-ors 4 into the condition codes, then returns.
- `frag_lea_move_andi_asr_btst_eori_rts_2`: Short code fragment that loads the address of a location in the code into a5, then copies d0 to d1, then loads the address of the memory at an offset from a5 into a5, then masks d1 with 7, then shifts d0 right by 3, then tests bit d1 of an indexed entry from a5, then exclusive-ors 4 into the condition codes, then returns.
- `update_delta_and_flags`: Calls a function via a pointer, updates several global variables by subtracting values, and sets bits in a byte based on the resulting differences.
- `build_bitmask_from_list`: Iterates through a list of shorts, checking for zero values to build a bitmask that is eventually stored in a global byte.
- `search_bit_pattern_offset`: Iterates through a table of values to find a specific bit pattern.
- `search_null_terminator`: Iterates through a list of pointers until it finds a null terminator.
- `initialize_and_copy_data`: Clears several structure offsets, iterates through a pointer-based list, and performs nested loops to copy data and initialize memory blocks.
- `calculate_rearranged_value`: Performs arithmetic on two values from a table, multiplies them, divides the result, and stores a clamped value in a global variable.
- `rearrange_digits`: Performs arithmetic on an input value to rearrange its digits and bit-packed components into a new word.
- `update_offset_values`: Checks two global values against thresholds and stores calculated offsets into two different global variables.
- `increment_nested_counters`: Resets a global variable to zero and uses nested loops to iterate through values derived from global variables, returning an incremented value.
- `update_structure_from_index`: Calculates an index into a byte array and, if a specific value is found, updates a structure with a counter and several shifted values.
- `iterate_nested_loops_2`: Performs a nested loop based on values derived from global variables and returns a value incremented by one.
- `check_neighbor_bits`: Fetches a byte from a calculated index in a table and performs conditional logic based on its lower three bits.
- `increment_conditional_counter`: Checks if a byte value falls within a specific range and increments a value at a fixed offset from a pointer.
- `set_neighbor_flags`: Checks the contents of adjacent memory locations in a grid and sets specific bits in a target byte based on those contents.
- `clear_and_set_neighbor_bits`: Clears a byte and then sets various bits based on the non-zero status of neighboring bytes, while applying bitmasks based on boundary conditions.
- `set_pointer_at_offset`: Sets a word at a specific offset within a structure to zero and, if a pointer is non-null, stores that pointer there.
- `set_pointer_at_higher_offset`: Sets a word at a higher offset within a structure to zero and, if a pointer is non-null, stores that pointer there.
- `decompose_packed_value`: Extracts a value from a table using a pointer, applies a conditional override, and then decomposes the bits into two separate global variables using various offsets and clamps.
- `update_masked_byte`: Calculates a table index and updates a byte at a specific offset within a structure based on bitmask matches and global variable checks.
- `store_shifted_word_a`: Stores two 16-bit values, each shifted left by five bits, into a specific offset within a structure pointed to by a register.
- `store_shifted_word_b`: Stores two 16-bit values, each shifted left by five bits, into a different offset within a structure pointed to by a register.
- `store_shifted_word_c`: Stores two 16-bit values, each shifted left by five bits, into a third offset within a structure pointed to by a register.
- `initialize_memory_block`: Sets three global variables and then enters a loop to fill a series of memory blocks with the value 255.
- `resolve_entity_offset`: Compares bytes in a structure to determine an offset, then uses a series of conditional checks to select and calculate a pointer from a table or global list.
- `process_buffer_sequence`: Validates a value, performs a sequence of memory updates and global variable assignments, and executes several routines.
- `save_and_restore_value`: Saves a word from a memory location, writes several constant values to other memory locations, and then restores the original word after multiple calls to another routine.
- `calculate_position_offsets`: Calculates two values based on shifted 16-bit integers from a structure, performs conditional arithmetic, and stores the results in global variables.
- `copy_conditional_values`: Checks if a word at a specific memory location is zero, and if so, copies two values from a table to global variables if they do not match specific constants.
- `calculate_coordinate_offset_2`: Computes a memory offset using arithmetic on input values and global variables, then enters a nested loop.
- `update_frame_buffer_parameters`: Calculates frame timing and buffer offsets based on a 16-bit accumulator, then populates a structure with memory addresses and bitwise parameters for a DMA transfer.
- `update_accumulated_differences`: Calculates the difference between two pairs of shifted 16-bit values and adds these differences to corresponding accumulators in a structure.
- `modify_structure_fields`: Updates specific fields within a structure and executes a loop that increments a value.
- `calculate_offset_value_2`: Sets a longword to a constant, calls another routine, and returns a concatenated value derived from structure members and bitwise operations.
- `copy_masked_data_blocks`: Iterates through a source table to copy and mask 32-bit values into a destination buffer using different logic depending on a flag.
- `update_structure_indices`: Modifies two fields within a structure and performs a loop that increments a value.
- `update_frame_parameters`: Calculates differences between values in a structure and updates those values based on comparisons against constants and other structure members.
- `process_coordinate_data`: Uses flags in a structure to select a pointer from a table and then iterates through a loop based on values found at that pointer.
- `update_coordinate_bounds`: Adjusts two sets of two-dimensional coordinates by adding or subtracting values based on input flags.
- `update_coordinate_offset`: Calculates a new signed byte value by subtracting the lower nibble of one word from the lower nibble of another and stores it in a memory location.
- `expand_bitmask_to_buffer`: This routine takes a source bitmask and performs bitwise shifts and logical operations to expand or replicate the bit pattern into a destination buffer.
- `rotate_bitfield_data`: Performs a bitwise circular rotation on multiple segments of data within a selected memory block.
- `update_buffer_with_offset`: Saves a longword from a global offset, adds a constant to it, performs a nested loop of routine calls, and restores the original longword.
- `initialize_nested_loops`: Clears a memory block using a loop, then executes nested loops that perform various data updates and conditional structure manipulations.
- `conditional_execute_routine`: Clears a global variable and, if a parameter matches a specific value, executes a routine, sets a global to all ones, calls a function via an indirect pointer, and executes another routine.
- `execute_sequential_calls`: Calls another routine five times in succession.
- `convert_to_char`: converts a short value to its ASCII character equivalent or a space and stores it at a pointer location.
- `call_indirect_function_2`: Calls a function via an indirect pointer using a value from a global offset and then executes another routine twice.
- `execute_multiple_calls`: Calls a function via an indirect pointer using a value from a global offset and then executes another routine four times.
- `load_table_data`: selects an index from a table based on a global variable and a conditional check, then loads three bytes from that table into global variables.
- `calculate_scaled_values`: performs arithmetic on two different values to calculate and store two resulting short integers into a structure.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `validate_byte_value`: checks if a byte, after being shifted, matches specific constant values before returning.
- `calculate_address_from_index`: Uses a value in a register to calculate an address by performing bitwise operations and adding it to a global pointer.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_block_data`: copies sixteen 64-bit blocks from a source table to a destination calculated from multiple offsets.
- `apply_bitmask_to_blocks`: performs a bitwise operation between a source table and a destination buffer to selectively update specific bits in sixteen 32-bit words.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_long_words`: copies sixteen 32-bit words from a source table to a destination calculated from multiple offsets.
- `mask_destination_words`: uses a bitwise mask derived from a source table to update sixteen 32-bit words in a destination buffer.
- `update_structure_fields`: Increments a short value in a structure, performs arithmetic on longword values using a constant, swaps a longword with another, and resets a short value to zero.
- `enter_infinite_loop_2`: Enters an infinite loop without performing any operations.
- `process_block_data`: Iterates through a table of shorts, performs arithmetic on the values, and calls another routine if the results fall within specific ranges.
- `rotate_table_elements`: Iterates through a table of data structures, performing a cyclic shift of values between specific offsets within each entry.
- `swap_structure_value`: Saves a value from a structure, calculates a new value by adding a constant to another structure field, and then restores the original value.
- `process_conditional_data`: Checks two specific bit flags within a structure and, if set, calls other routines to store data and specific constants into a destination.
- `update_conditional_values`: Checks a bitmask in a word from a structure to select between different constant values, then calls other routines to store data and constants into a destination.
- `calculate_offset_value`: Computes a value by adding a bit-shifted input to a scaled value retrieved from a table.
- `swap_and_update_entity_table`: Compares two data structures and swaps their contents if a specific condition is met.
- `increment_and_clamp_counter`: Increments a word at an offset in a structure, clamps it to a maximum value if exceeded, and increments another value at a different offset before performing a conditional branch.
- `update_counters_and_offsets`: Increments two short values at specific offsets within a structure, applies bounds checking, and performs arithmetic to update a larger value based on division and modulo operations.
- `initialize_structure_fields`: Sets a four-byte field to zero and a two-byte field to six within a structure.
- `blend_bitmask_buffer`: Performs a bitwise logical combination of two data buffers using a mask, or copies a source buffer to a destination if a specific flag is not set.
- `apply_bitmask_to_buffer`: Performs a bitwise logical operation between a source data block and a destination buffer using a series of mask-based transformations.
- `frag_cmpa_beq_movea_rts`: Short code fragment that compares a4 with an address, then branches if the last result was zero, then copies 0 to a4, then returns.
- `modify_byte_flags`: Checks a value against specific constants and, if a condition is met, performs bitwise operations to clear or set bits in a byte.
- `find_index_and_scale`: Searches a null-terminated list for a matching value and returns a scaled index based on the position found.
- `execute_indirect_function`: Fetches a function pointer from a nested table structure and calls it.
