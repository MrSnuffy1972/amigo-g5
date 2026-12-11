# Game 3917 (hex (1987)(mark of the unicorn)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03917). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 25 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 579 of 579 named (51 author symbols), 579 of 579 described (255 by rule, 291 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 8983 of 8983 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 50065 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 16840 of 16843 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 35365 |
| code | 56566 |
| data | 112408 |
| padding | 5581 |
| unused | 691200 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| stack | 2 | 117 | 2 |
| echo | 2 | 117 | 2 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:hex | 70 | 16267 | 573 |
| Disk-Validator | 1 | 332 | 1 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:bootblock | 1 | 10 | 1 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXB (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXC (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXE (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXI (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:pixj (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXK (raw code file, load address unknown) | 1 | 0 | 0 |
| Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXL (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXI: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:pixj: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXK: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF:PIXL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF: blocks 907-907 (bytes 464384-464896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.59)
- hex (1987)(mark of the unicorn)[cr]/Hex (1987)(Mark of the Unicorn)[cr].ADF: blocks 909-909 (bytes 465408-465920) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.49)
- 7 never-loaded region(s), 50065 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_input_buffer` (hex): Initializes a local buffer with multiple values including a byte from offset -5 of the frame pointer, then calls another routine to process the buffer contents and stores a byte from the frame pointer to a global variable. Kind: input validation. Pass path: The routine initializes an input buffer and waits for user input ("PLEASE ENTER YOUR NAME"), suggesting a name/checksum validation check. The call to u2__sub_56_0000() followed by u2__sub_26_05B8() with various parameters indicates a valida.
- `format_game_text` (hex): Formats and displays text strings based on game state conditions, using conditional logic to select different text templates and parameters. Kind: manual/code-wheel/colour-card lookup. Pass path: branch where *(char *)(unaff_A6 + 0xf) == '	' (ASCII 9), which calls u2__sub_26_0058 with u2__d12_071C.

## Functions


### stack

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### echo

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Hex (1987)(Mark of the Unicorn)[cr].ADF:hex

- `walk_linked_list`: Walks a linked list to find a maximum value and prepares a buffer with data from the list entries, then calls another routine to process the buffer.
- `free_linked_memory_blocks_2`: Walks a singly linked list whose head is held in a global variable, freeing each node with the size stored at its offset and following the next pointer until reaching a null pointer.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `decode_bit_pattern`: Decodes a bit pattern from input data, applying bitwise operations to set or clear bits in output buffer based on control bytes and lookup table values.
- `fill_with_bit_patterns`: Fills a memory area with bit patterns derived from input flags, using bitwise operations to set or clear specific bits in output words.
- `copy_four_word_blocks`: Copies four-word blocks from source to multiple destination pointers, advancing pointers by specified offsets after each block copy operation.
- `setup_and_store_values`: Initializes a structure with several byte values including zeros, 127, and a value loaded from memory, then stores a calculated result in a global variable.
- `update_hex_structure`: Processes a hexagonal structure by checking conditions, modifying bytes based on bit tests, and updating pointers while managing a counter.
- `update_hex_grid_2`: Updates hex grid values based on table lookups and conditional logic, storing results in global variables and returning a status code.
- `bitwise_or_with_table_value`: Loads a value from a table at an offset, performs a bitwise OR operation with another byte value, and stores the result back to the same table location.
- `check_and_validate_conditions`: Checks multiple conditions involving global variables and memory values, returning -1 or 0 based on whether specific comparisons are met.
- `frag_move_addq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_link_moveq_move_jsr_movea_adda_unl`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 7 into d1, then calls another routine, then copies d0 to a0, then adds 0 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `validate_and_update_hex_state`: Checks hex state conditions based on global flags and array values, updates game data structures with computed results, and handles state transitions through conditional branches and subroutine calls.
- `frag_link_moveq_move_jsr_movea_adda_unl_2`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 7 into d1, then calls another routine, then copies d0 to a0, then adds 0 to a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then removes the stack frame held in a6, then returns.
- `store_byte_at_offset`: Loads a value from a table at an offset, then stores it to a specific location in another table with an offset.
- `update_hexagonal_coordinates_2`: Processes hexagonal grid coordinates by decrementing a counter, updating state variables, and managing conditional logic based on boundary checks and global flags, then returns.
- `update_hex_coordinates_2`: Loads byte values from a table at specific offsets, stores them at negative stack offsets, and performs conditional operations based on comparison results with fixed values.
- `process_game_coordinates`: Loads word values from a table at specific offsets, multiplies them with another value, and processes the results through multiple routines while updating global state variables.
- `validate_hex_state`: Checks conditions based on a global variable and table data to determine a hex state, then updates game structures with computed results and handles state transitions.
- `process_input_byte_2`: Reads a byte from a buffer at an offset, validates it against specific conditions involving global variables and table lookups, updates game state based on comparisons, and dispatches control to other routines depending on the byte value and state checks.
- `render_text_based_on_conditions`: Processes coordinate values and renders different text messages based on comparisons between them, or calls a rendering routine for specific conditions.
- `update_hex_state_6`: Processes input bytes from a buffer, updates game state variables based on character codes, and handles specific control characters like carriage return and delete to modify hexagonal game structures.
- `update_hexagonal_state`: Processes hexagonal game data structures, performs arithmetic operations on values from memory, updates global state variables based on comparisons, and handles conditional state transitions for game elements.
- `process_hex_data_2`: Reads hexagonal game data structures, performs arithmetic operations on values from memory, updates global state variables based on comparisons, and modifies pointers within a game data table.
- `validate_hex_entry`: Checks if a hex entry value matches a global table entry and updates related state variables based on comparison results, then returns a computed result value.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `update_spell_probability_2`: Reads a value from a global table, compares it to 77, increments a counter in memory if the value is less than 77, and returns either the incremented counter or a modified version of it based on conditional checks.
- `frag_tst_bne_moveq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_move_bra`: Short code fragment that compares the memory at an offset from a6 with 20, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a6, then jumps to another point in the code.
- `validate_memory_access`: Checks if a byte value equals 127 and returns either zero or a specific value based on that comparison result.
- `validate_and_store_value`: Loads a byte value from memory, compares it to 127, and stores a specific value in the stack frame if the comparison fails.
- `frag_move_asr_cmpi_ble_clr_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 6, then copies d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 30, then branches if the comparison was less or equal, then clears the memory at an offset from a6, then jumps to another point in the code.
- `decrement_spell_counter`: Decrements a spell counter by two if a condition based on a global table value is met, then performs additional conditional operations on the counter using another global table and returns the final counter value.
- `update_spell_counter_3`: Increments a spell counter and performs conditional operations based on global table values, then decrements the counter again.
- `update_spell_counter`: Decrements a spell counter if a condition based on a global table value is met, then increments the counter again if another condition is satisfied, otherwise it returns.
- `validate_byte_value`: Loads a byte from a calculated address, compares it with a constant value from another global location, and returns a success flag if they match.
- `initialize_and_validate`: Initializes two data registers with specific values, calls another routine, loads a byte from a calculated address, compares it with a constant, and branches based on the result.
- `frag_cmpi_bhi_moveq_move_bra`: Short code fragment that compares the memory at an offset from a6 with 3, then branches if the comparison was higher (unsigned), then loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `validate_hex_position`: Checks if a hex position matches specific criteria by comparing byte values from global structures and returns a flag value.
- `update_spell_counter_2`: Reads a value from a global table, compares it to 77, increments a counter in memory if the value is less than 77, and returns either the incremented counter or the counter multiplied by two.
- `update_spell_probability`: Reads a value from a global table, compares it to 77, increments a counter in memory if the value is less than 77, and returns either the incremented value or its double based on the comparison result.
- `compute_and_validate_result`: Performs arithmetic operations on input values, calls division and multiplication routines, updates a global variable, and returns computed results with validation checks.
- `update_game_state`: Iterates through nested loops with counters from stack frame offsets, performs arithmetic operations on stored values, updates global variables with computed results, and returns after processing all iterations.
- `validate_and_return_value`: Checks if a global variable is zero or if a specific memory location equals 12, then returns either -1 or a value from another global variable depending on the condition.
- `initialize_game_state_2`: Initializes game state by setting up audio sequences, processing input, and managing screen regions.
- `initialize_global_variables`: Saves registers d2 to the stack, loads zero into d0, loads seven into d1, loads eight into d2, then stores these values to specific memory locations before restoring registers and returning.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_link_move_unlk_rts_4`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then removes the stack frame held in a6, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_link_pea_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `parse_format_string_3`: Processes a format string, handling conversion specifiers and asterisk flags, then dispatches based on parsed values.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 0 into the memory at an offset from a1, then merges 40 into d0, then jumps to another point in the code.
- `frag_movea_move_addq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at a0 to the memory at an offset from a6, then adds 4 to the memory at an offset from a6, then jumps to another point in the code.
- `process_format_specifier`: Processes a format specifier starting with '%' in a string, handling '*' for variable width and parsing numeric values, then calls a lookup table function based on the parsed value.
- `update_pointer`: Updates a pointer in a global variable by calculating an offset based on a value, then branches to a common exit point.
- `process_format_string`: Processes a format string by parsing format specifiers, handling asterisk values, and managing counter updates based on parsed data.
- `manage_frame_loop`: Processes a sequence of bytes from memory, handles format specifiers including '*', performs arithmetic operations on counter values, and dispatches to output handlers with computed parameters.
- `process_frame_counter`: Checks if a frame counter value is less than 10, and if so, decrements another counter and recursively calls itself with updated parameters.
- `handle_large_values_with_division`: Compares a value from the stack with nine, branches if greater than or equal, otherwise calls another routine to handle smaller values, then performs division operations on parameters before returning.
- `frag_move_subq_tst_ble_moveq_bsr_addq_b`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the comparison was less or equal, then loads 32 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_moveq_jsr_addi_bsr_addq_unlk`: Short code fragment that copies the memory at an offset from a6 to d0, then loads 10 into d1, then calls another routine, then adds 48 to d1, then copies d1 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `update_frame_counter`: Increments a global frame counter and calls a routine with the counter value and several global variables as parameters for coordinate processing.
- `reset_if_exceeds_limit`: Checks if a global variable exceeds a threshold, resets it to zero if so, and calls another routine with the variable's value.
- `frag_link_move_unlk_rts_5`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address (2 times in a row), then removes the stack frame held in a6, then returns.
- `frag_jsr_tst_bne_bsr_bra_andi_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code, then calls another routine, then masks d0 with 255, then returns.
- `fetch_and_store_byte_value`: Calls another routine to get a byte value, stores it at offset -1 from a6, then retrieves and returns that stored value after performing bitwise AND with 255 on the original result.
- `frag_moveq_move_clr_jsr_lea_rts`: Short code fragment that loads 203 into d0, then copies d0 to the stack, then loads 248 into d0, then copies d0 to the stack, then clears the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `process_game_input`: Processes game input commands by reading from a data buffer, dispatching execution based on command values, and handling nested command structures.
- `manage_game_state`: Manages game state by traversing structures, performing calculations, and updating memory locations while handling conditional branches based on comparison results.
- `process_game_commands`: Reads commands from a data buffer and dispatches execution based on command values, handling nested command structures and looping through repeated command sequences.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `process_game_state_2`: Processes game state by reading values from a structured data buffer, updating counters and coordinates, and calling drawing routines based on conditional logic.
- `frag_link_movea_move_subi_blt_cmpi_bge`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a6, then subtracts an address from d0, then branches if the comparison was less, then compares d0 with 8, then branches if the comparison was greater or equal, then shifts d0 left by 2, then jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `process_data_structure_2`: Reads values from a data structure starting at an offset from a6, processes them in a loop, and updates memory locations based on comparisons.
- `copy_and_process_data`: Copies data from a source location to multiple destination offsets in the stack frame, performs several arithmetic operations on the copied values, and calls two other routines with the processed data.
- `calculate_and_invoke_function`: Calculates a memory address by adding values from the stack to a pointer, pushes this calculated address and another value onto the stack, then calls a routine with these parameters before returning a value.
- `search_and_validate_structure`: Traverses a structure by comparing values against parameters, performs calculations using a called routine, and returns an index when certain conditions are met.
- `validate_and_continue`: Reads a value from memory, compares it to specific constants, and continues execution based on the comparison results.
- `traverse_and_count_structure_elements`: Moves through a data structure by adding offsets, clears a counter, checks for null values, and continues traversal until reaching a specific marker value or end of the structure while incrementing the counter.
- `frag_addq_bra`: Short code fragment that adds 4 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_movea_move_cmpi_beq_bne_moveq`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then compares d0 with an address, then branches if the last result was zero, then compares d0 with an address, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `compare_and_validate_structure_elements`: Traverses through a data structure, compares values with a stored reference, checks for a specific marker value during traversal, and returns a boolean result based on whether the comparison matches the expected condition.
- `frag_movea_cmpi_bne_addq_move_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then adds 4 to a0, then copies a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_addq_bra_2`: Short code fragment that adds 4 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `draw_multiple_lines`: Calculates coordinates for drawing vertical and horizontal lines using shift and add operations, then calls drawing routines with these coordinates.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `initialize_audio_system_4`: Sets up audio resources by allocating memory, configuring channels, and validating hardware states before enabling sound output.
- `compute_and_update_value`: Performs arithmetic operations on input values, calls division and multiplication routines, updates a global variable, and returns a computed result.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `validate_audio_state`: Checks audio channel status by calling routines and testing their return values, setting a return code based on whether both checks pass or fail.
- `frag_jsr_tst_beq_bsr_bra_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then calls another routine, then returns.
- `initialize_audio_system_3`: Initializes audio system memory by clearing specific locations in a data structure, using a loop that iterates up to five times based on a counter value.
- `frag_clr_jsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `process_input_and_update_state`: Processes input values through comparisons and arithmetic operations, updates state flags based on conditions, and manages a global array with calculated values.
- `manage_audio_channels`: Iterates through audio channel data, performs checks on stored values, calls drawing routines when conditions are met, and updates channel parameters.
- `initialize_audio_channels`: Initializes audio channel data by clearing memory locations in a loop, then calls another routine to complete the initialization process.
- `validate_and_return`: Iterates through a set of values, checks for non-zero entries, and returns a specific value when conditions are met or when the loop completes.
- `frag_link_move_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_tst_seq_neg_ext_move_rts`: Short code fragment that tests a fixed memory address, then sets d0 if the last result was zero, then negates d0, then sign-extends d0 (2 times in a row), then copies d0 to a fixed memory address, then returns.
- `check_memory_availability`: Checks if available memory is below a threshold and handles insufficient memory by calling another routine, otherwise enters an infinite loop calling routines repeatedly.
- `initialize_game_state`: Calls multiple initialization routines to set up game systems, clears a memory location, and stores a value from a global variable to the stack before returning.
- `initialize_and_call`: Sets up parameters and makes several library calls with specific values, then returns to the caller.
- `validate_input_sequence_2`: Validates an input sequence by checking specific byte values against predefined conditions and returns a boolean result based on the validation.
- `validate_input_sequence`: Validates an input sequence by checking specific byte values against predefined conditions and returns a boolean result based on the validation.
- `initialize_game_display`: Initializes game display by processing input parameters, calling rendering routines, and performing conditional operations based on global state values.
- `process_input_event_2`: Reads a global byte value, uses it as an index to access a table, and based on the table entry's value, either calls routines with specific parameters or returns immediately.
- `open_score_file`: Attempts to open a score file and handles errors by displaying messages, then opens a storage file and processes it, returning control to the caller.
- `initialize_audio_system_2`: Initializes audio channel data by clearing memory locations in a loop, then calls another routine to complete the initialization process.
- `update_hex_grid`: Processes grid coordinates and updates color values based on iteration counts, then performs multiple drawing operations using calculated parameters.
- `process_data_structure`: Processes data from a global table using indexed offsets, performs arithmetic operations on values, and updates structure fields based on conditional checks.
- `initialize_and_populate`: Initializes a data structure with default values, populates specific fields through a loop, and sets up string data for later use.
- `update_hex_value`: Updates a hexadecimal value based on computed arithmetic operations and conditional checks, storing intermediate results in global variables before returning.
- `check_byte_conditions`: Checks byte values at specific offsets in memory against predefined constants, returning 1 if conditions are met or 0 otherwise.
- `calculate_and_store`: Calculates a sum of two values from global data, performs comparisons using library functions, and stores the result back to a structure field.
- `update_and_compare`: Updates a value in a global structure by adding components from another structure, performs comparisons with library functions, and stores the result.
- `increment_and_update`: Increments a counter in a global variable, performs bit operations on the counter, and updates another field in the same structure.
- `update_hex_state_5`: Updates a global state variable based on input validation and increments a counter in a table.
- `initialize_game_grid`: Initializes a game grid by setting up coordinates and clearing cell states, then iterates through grid positions to configure adjacent cells and update counters based on conditions.
- `update_hex_value_2`: Updates a hex value based on bit flags and arithmetic operations, then performs table lookups and conditional adjustments before returning.
- `process_and_update_flags`: Iterates through a data structure, increments counters based on conditions, and updates flags in multiple locations while maintaining a global counter.
- `swap_memory_pointers`: Swaps memory pointers between two locations and updates a global counter when swapping occurs, performing pointer arithmetic to navigate through linked structures.
- `initialize_memory_blocks`: Initializes memory blocks by setting specific byte values to zero and updating a global counter when certain conditions are met during iteration.
- `process_hex_data`: Processes hex data structures by iterating through memory blocks, updating counters and flags based on conditions, and performing arithmetic operations on byte values before returning.
- `frag_link_moveq_move_movea_adda_unlk_rt`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to a0, then adds 515 to a0, then copies the memory at a0 to d0, then removes the stack frame held in a6, then returns.
- `traverse_and_count`: Traverses a linked list structure starting from a calculated memory address, counts nodes in the traversal, and returns the count as a byte value.
- `traverse_with_condition`: Traverses a linked list structure, checks a specific byte field at each node, increments a counter when the field is zero, and returns the final count.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to d0, then returns.
- `validate_and_compute_2`: Loads byte values from stack frame offsets, performs arithmetic operations with global table addresses, checks conditions at memory locations, and returns computed results.
- `validate_and_compute`: Reads byte values from a structure, performs conditional checks on bits within a table, and returns computed results based on those conditions.
- `check_and_return_value`: Checks a value in a global structure, performs conditional branches based on that value, and returns different constants depending on the comparison results.
- `update_hex_position`: Updates a hex position's state by modifying its byte value at offset 8 when certain conditions are met, then calls another routine with specific parameters.
- `process_tile_value`: Reads tile data from a global table based on input parameters, performs conditional checks on tile properties, and returns a modified byte value from the table.
- `modify_hex_value`: Modifies a hex value at offset 9 in a data structure based on bit testing conditions, then calls another routine with specific parameters.
- `update_game_state_4`: Reads a byte from a global structure, uses it as an index to access a table, clears a specific byte in the table entry, and updates multiple fields in the table entry with values from the calling parameters.
- `load_and_modify_byte`: Loads a byte from a structure, performs a lookup operation using that byte as an index, and stores the result back to a specific offset in the structure.
- `update_and_store_values`: Updates two values based on data from a table, stores them back to a structure, and modifies a byte at another location using a lookup operation.
- `frag_link_moveq_move_asl_movea_adda_unl`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 left by 1, then copies d0 to a0, then adds 1304 to a0, then copies the memory at a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_move_asl_movea_adda_unl_2`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 left by 1, then copies d0 to a0, then adds 1304 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `update_hex_flags`: Updates hex flags by performing bit operations on a byte value and storing the result back to a structure, then calls another routine with specific parameters.
- `modify_bit_field`: Reads two bytes from a table, performs a bitwise AND operation with a constant on one of them, and stores the result back to a structure.
- `bitwise_and_with_negation`: Checks a bit in a structure, modifies it if necessary, then performs a bitwise AND operation between a byte from another structure and a negated value.
- `read_structure_byte`: Loads a byte from a structure using an index, performs a lookup operation with that index, and returns the byte from the resulting location.
- `initialize_hex_structure`: Initializes a hex structure by setting specific byte values at multiple offsets in memory, then calls another routine with specific parameters.
- `increment_hex_value`: Increments a hex value at offset 8 in a data structure and calls another routine with specific parameters.
- `perform_division_and_store`: Performs division on values from two structures, stores the quotient in a local variable, then writes the result back to both structures.
- `calculate_and_store_values`: Calculates several intermediate values using mathematical operations and stores results in memory locations pointed to by parameters, performing bitwise and arithmetic operations.
- `handle_audio_event`: Dispatches audio event handling based on a parameter value by calling a routine with different string pointers and parameters, using conditional branches for each case.
- `process_audio_event`: Processes audio events through a dispatch mechanism that calls a routine with various string pointers and parameters, handling up to thirteen different event cases with distinct data.
- `initialize_audio_sequence`: Initializes an audio sequence by calling routines with specific string pointers and parameters, performing three separate initialization steps with increasing parameter values.
- `setup_audio_parameters`: Sets up audio parameters by calling routines with different string pointers and incrementing parameter values from one to three, performing three distinct initialization steps.
- `frag_jsr_pea_moveq_move_addq_rts`: Short code fragment that calls another routine, then pushes the address of a fixed memory address onto the stack, then loads 1 into d0, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `initialize_screen_and_update`: Calls a memory initialization routine, updates global variables with input parameters, and performs a final update to a screen buffer flag.
- `manage_memory_pool_with_linked_list`: Updates a global variable with input byte, clears memory locations, manages a linked list by updating pointers and decrementing counters, then calls another routine if a specific flag is set before returning.
- `frag_clr_jsr_rts_2`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `insert_node_and_update`: Allocates a new node from a global list, copies input parameters to the node's fields, updates coordinate values based on input data, then calls another routine with the node.
- `remove_node_and_process`: Calls a routine to remove a node from a list, updates the global head pointer to point to the removed node, then calls another routine with the node.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_movea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_movea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_tst_bne_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `update_node_coordinates`: Calls a routine to remove a node from a list, then updates the node's coordinate values by adding differences between input and stored values.
- `update_node_coordinates_2`: Updates node coordinates by adding delta values to existing position data, then adjusts related structure values based on comparison results, and finally calls another routine with modified coordinate data.
- `update_node_positions`: Updates position values in a structure by adding a delta to existing values, then updates coordinates in another structure based on these changes.
- `adjust_node_positions`: Updates position values in a structure by adding a delta to existing values, then updates coordinates in another structure based on these changes.
- `update_node_dimensions`: Updates dimensions of a node by adding byte values from input data to stored values, then calls another routine with these updated values.
- `process_node_movement`: Updates movement values in a structure by adding input parameters to stored values, then updates dimensions based on byte inputs and calls routines to remove and insert nodes.
- `frag_move_clr_bsr_lea_rts`: Short code fragment that copies 200 to the stack, then copies 320 to the stack, then clears the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `handle_collision_range`: Compares input values against stored limits, and if conditions are met, calls routines to process collision detection with different parameter combinations.
- `process_and_update_byte_values`: Processes byte values in a structure, performs bitwise operations to check conditions, compares values against bounds, and updates bytes with new calculated values based on input parameters.
- `insert_sorted_node`: Maintains a sorted linked list by inserting a node at the correct position based on a comparison value, updating pointers to preserve order.
- `remove_list_node`: Removes a specified node from a linked list by updating the previous node's pointer to skip over it, or updates the head pointer if the node is first.
- `process_collision_detection`: Performs collision detection calculations by comparing coordinate values with stored data, then calls routines to process and update collision information when conditions are met.
- `process_bit_pattern`: Processes a bit pattern from input data using bitwise operations to set or clear bits in an output buffer based on control bytes and lookup tables, then calls another routine with computed values.
- `initialize_memory_block`: Initializes a memory block by creating a stack frame, copying data from an offset, calling another routine, and handling memory allocation failures with error messages.
- `open_and_process_file`: Opens a file using parameters from the stack frame, handles file access errors by displaying messages, and calls routines to process file data and manage memory.
- `calculate_offset_sum`: Calculates an offset sum using indexed table lookups and arithmetic operations on byte and word values from memory locations.
- `iterate_and_calculate`: Iterates through a loop of 24 iterations, calling two different routines with parameters from the stack frame and updating a counter in the local storage.
- `initialize_timer_device`: Allocates memory for a timer device structure, initializes its fields, creates a communication port, opens the timer.device library, and performs an initial I/O operation.
- `process_io_result`: Executes I/O operations on a timer device, computes differences between values, applies mathematical transformations, and returns a combined result.
- `cleanup_timer_device`: Closes the timer.device library, deletes its communication port, and frees allocated memory for the timer device structure.
- `frag_link_clr_move_bra_addq_tst`: Short code fragment that creates a stack frame in a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the stack, then jumps to another point in the code, then adds 4 to a7, then tests d0, then jumps to another point in the code.
- `open_graphics_system`: Initializes graphics libraries, opens a screen and window, sets up color palettes, fonts, and display modes, then returns after configuring the system.
- `close_graphics_system`: Closes open graphics resources including fonts, windows, screens, and libraries, then sets a global flag to indicate system shutdown.
- `initialize_trackdisk_device`: Allocates memory for trackdisk device structures, opens the trackdisk.device library, performs I/O operations to initialize drive state, and returns a status flag after polling.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `setup_and_output_data`: Creates a stack frame, calls functions to output data, processes write operations with parameters from memory, and returns after cleaning up the stack.
- `clear_screen_regions`: Clears screen buffer regions by writing zeros to memory locations pointed to by global variables, using a loop that iterates 2000 times for each of four buffers.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_movem_movea_unlk_rts`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to a5, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `set_rgb_color`: Extracts red, green, and blue color components from a parameter value and passes them to a color setting function.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `calculate_and_copy_blocks`: Calculates offset sums using table lookups and arithmetic operations, then copies four-word blocks to multiple destination pointers with specified offsets using a complex calculation routine.
- `initialize_global_variables_2`: Sets several global variables to specific values, then calls routines to decrement a counter and process messages from a queue.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `decrement_pointer_counter`: Decrements a global counter and calls a pointer setting routine when the counter reaches zero.
- `frag_move_addq_subq_bne_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_cmpi_bls_subq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with 1, then branches if the comparison was lower or same (unsigned), then subtracts 2 from a fixed memory address, then copies a fixed memory address to d0, then compares d0 with 1, then branches if the comparison was lower or same (unsigned), then subtracts 2 from a fixed memory address, then returns.
- `update_render_state`: Calls routines to handle rendering operations, compares a global value against 1, and if the condition is met, copies stored values to memory locations pointed to by input parameters, then decrements the global counter.
- `update_global_counter`: Decrements a byte value in a global variable and stores a result of 1 in d0 if the decremented value is less than or equal to 1, otherwise it returns 0.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_bsr_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then copies the memory at an offset from a6 to a0, then copies a fixed memory address to the memory at a0, then copies the memory at an offset from a6 to a0, then copies a fixed memory address to the memory at a0, then removes the stack frame held in a6, then returns.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_bsr_tst_bne_move_andi_unlk_rt`: Short code fragment that creates a stack frame in a6, then calls another routine, then tests the memory at an offset from a6, then branches if the last result was not zero, then copies a fixed memory address to d0, then masks d0 with 1, then removes the stack frame held in a6, then returns.
- `frag_cmpi_bne_move_andi_unlk_rts`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies a fixed memory address to d0, then masks d0 with 1, then removes the stack frame held in a6, then returns.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `handle_message_processing`: Processes messages from a queue by retrieving them and handling different message types through conditional branches, calling routines to update global variables based on message content.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `setup_audio_parameters_2`: Sets up audio parameters by initializing a counter to three, then calls routines with specific string pointers and coordinate values for audio processing, decrementing the counter afterward.
- `update_message_fields`: Updates message fields in global variables with values from a structure's word offsets, calls another routine to process the data, and stores results back to global memory locations.
- `set_pen_and_draw_pixel`: Sets a pen color using a parameter and then draws a pixel at specified coordinates.
- `draw_filled_rectangle_with_border`: Fills a rectangle with one color and optionally draws a border around it using a second color.
- `draw_vertical_line`: Draws a vertical line by filling a rectangle with a single pixel width.
- `draw_horizontal_line`: Draws a horizontal line by filling a rectangle with a single pixel height.
- `format_and_print_string`: Sets up a stack frame, pushes the address of a global variable and a string constant, loads a pointer from offset 8 of the structure in a6, and calls a formatting routine.
- `frag_moveq_clr_move_rts`: Short code fragment that loads 255 into d0, then clears a fixed memory address, then copies 66 to a fixed memory address, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `compare_and_update_coordinates`: Compares coordinate values against global variables and updates them when differences are detected, then calls another routine to render text with style information.
- `render_text_with_style`: Renders text using different drawing styles and colors, or fills a rectangle based on input parameters.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `initialize_audio_system`: Initializes audio system memory blocks for different components including ports, devices, and buffers, sets up DMA configuration registers, and configures audio channel parameters.
- `cleanup_resources`: Cleans up various system resources by closing devices, deleting ports, and freeing memory blocks of different sizes.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_global_word_array`: Iterates four times to store zero into consecutive word-sized slots of a global variable array.
- `configure_audio_parameters`: Configures audio settings for a channel based on input parameters, including sample data, length, period, and volume.
- `check_time_threshold`: Compares two time values and executes a routine while the difference between them is less than or equal to 8, then calls another routine before returning.
- `initialize_io_subsystem`: Initializes input/output subsystem by creating port and standard I/O structures, setting up device parameters, opening the console device, and establishing communication channels for further I/O operations.
- `close_and_delete_io_ports`: Closes device connections and deletes standard I/O ports and their associated data structures.
- `process_message_queue`: Checks if a global flag is clear, retrieves a message from a queue when the flag is clear, sets the flag to 1 upon successful retrieval, and returns 1 or 0 accordingly.
- `handle_io_operations`: Calls routines to handle rendering operations, compares a global value against 1, and if the condition is met, copies stored values to memory.
- `frag_link_movea_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to a0, then copies 3 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0 (2 times in a row), then copies a0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_movea_move_moveq_clr_jsr_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies 2 to the memory at an offset from a0, then copies 216 to the memory at an offset from a0, then loads 1 into d0, then copies d0 to the memory at an offset from a0, then clears a fixed memory address, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_rts_6`: Short code fragment that copies a fixed memory address to d0, then returns.
- `handle_game_event`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `initialize_and_compare`: Initializes two bytes in a structure to specific values, compares a byte with another global value, and sets a third byte based on the comparison result.
- `validate_and_update_structure`: Validates a byte against a constant, performs comparisons between structure values, and updates bytes in a structure based on conditional logic.
- `frag_link_moveq_move_jsr_movea_adda_unl_3`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 3 into d1, then calls another routine, then copies d0 to a0, then adds 0 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_move_jsr_movea_adda_unl_4`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 3 into d1, then calls another routine, then copies d0 to a0, then adds 0 to a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then removes the stack frame held in a6, then returns.
- `update_tile_properties`: Reads coordinate values from a structure, performs multiplication and table lookups to update tile properties, then applies conditional modifications based on comparison results and returns a computed byte value.
- `update_tile_value`: Reads a tile value from a global table using an index, updates the tile value based on input parameters and conditional logic, then stores the result back to the global table.
- `update_hex_coordinates`: Processes coordinate values and updates hex grid positions based on validation checks and arithmetic operations, storing results in local memory slots and returning computed values.
- `calculate_tile_distances`: Reads tile data from a global table based on input parameters, performs conditional checks on tile properties, and returns a modified byte value.
- `update_tile_coordinates`: Updates tile coordinates by reading values from a stack frame, performing arithmetic operations with table addresses, and storing results back to the frame.
- `validate_coordinate_change`: Checks coordinate parameters against validation rules and returns specific values based on comparisons, with conditional logic determining the output value through arithmetic operations and table lookups.
- `process_coordinates`: Validates coordinate parameters through multiple validation routines, performs arithmetic operations on input values, and returns specific constants or computed values based on conditional checks.
- `validate_and_update_coordinates`: Validates coordinate values from a global structure, updates them based on conditional checks, and returns specific constants or computed values.
- `update_hex_grid_coordinates`: Reads grid coordinates from global memory locations, performs calculations based on bit shifts and additions, stores intermediate results in local stack space, then calls another routine with these values before incrementing a counter.
- `update_game_coordinates`: Updates game coordinates by calling multiple routines to process input parameters, then stores calculated results in a global memory location based on an index.
- `modify_node_coordinates`: Modifies node coordinates by processing input parameters through several routines and updating memory locations with calculated values.
- `update_hexagonal_grid`: Processes hexagonal grid coordinates by decrementing a counter, updating state variables, and managing conditional logic based on boundary conditions.
- `update_hex_counter`: Increments a counter stored at offset -8 in the stack frame, then performs conditional updates to another value at offset -4 based on the counter's value, and executes a loop that continues until a comparison condition is met.
- `update_hex_node`: Processes hexagonal node movement by calculating offsets, updating counters, and handling special conditions based on node properties and global state.
- `update_hex_grid_4`: Processes coordinate values to update hex grid positions, performs validation checks using table lookups, and stores computed results in a global variable.
- `check_byte_value_condition`: Checks if a byte value at a specific offset matches a predefined constant, returning -1 if matched or 0 if not matched, with additional conditional logic based on global state.
- `frag_link_move_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `lookup_and_return_byte`: Performs a lookup operation using an index, then returns a byte from a table at a specific offset.
- `frag_link_move_unlk_rts_6`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_move_rts_7`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_link_move_unlk_rts_7`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_move_rts_8`: Short code fragment that copies a fixed memory address to d0, then returns.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.
- `open_and_normalize_handle`: Calls an open routine with a device name and a unit value of 1006, then replaces the returned value with negative one when the result is zero before returning it.
- `process_input_events`: Handles input event processing by calling a routine with specific parameters, then enters an infinite loop comparing a value against entries in a table and jumping to corresponding addresses when matches occur.
- `frag_pea_bsr_addq_moveq_unlk_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `copy_memory_block`: Copies bytes from one memory location to another based on a length parameter, handling both forward and backward copying directions.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `format_string_from_pointer`: Sets up a stack frame, pushes the address of a global variable and a string constant, loads a pointer from offset 8 of the structure in a6, and calls the formatted-string parser.
- `frag_link_movea_move_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to a0, then copies the memory at an offset from a6 to the memory at a0, then adds 1 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `parse_and_clear`: Initializes a global pointer with a value from the stack, calls a parsing function with specific parameters, clears a byte at the target location, and returns to the caller.
- `setup_and_output_data_2`: Creates a stack frame, initializes a global pointer with a value from the stack, calls a parsing function with specific parameters, clears a byte at the target location, and performs output operations using data from memory.
- `frag_link_movem_move_cmpi_bcs_bhi_moveq`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to d7, then compares d7 with 97, then branches if the carry flag is set, then compares d7 with 122, then branches if the comparison was higher (unsigned), then loads 1 into d0, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `is_uppercase_letter`: Checks if a byte value falls within the ASCII range of uppercase letters A through Z, returning one if true or zero otherwise.
- `is_digit`: Checks if a byte value falls within the ASCII range of digits 0 through 9, returning one if true or zero otherwise.
- `convert_to_uppercase`: Converts a lowercase letter to its uppercase equivalent by adjusting the ASCII value, but only if the input is a lowercase letter.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `convert_uppercase_to_lowercase`: Checks if a byte value is an uppercase letter, converts it to lowercase if true, otherwise returns the original value unchanged through a series of bitwise operations.
- `frag_link_moveq_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_jsr_moveq_move_pea_lea_unlk_r`: Short code fragment that creates a stack frame in a6, then calls another routine, then loads 1 into d1, then copies d1 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies d0 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `frag_link_move_jsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `open_file`: Prepares file access parameters, calls an open function with those parameters, and returns either the file handle or -1 if the operation fails.
- `frag_link_move_jsr_lea_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `seek_with_shift`: Shifts a value left by seven bits, prepares parameters for a seek operation, and calls the seek function with those parameters.
- `copy_string`: Copies characters from one memory location to another until it encounters a null byte, then returns to the caller.
- `concatenate_strings`: Appends characters from a second string to a first string, continuing until the end of the second string is reached, then adds a null terminator.
- `calculate_string_length`: Counts the number of characters in a null-terminated string by iterating through each byte until it finds a zero value.
- `fill_memory_block`: Writes a specific byte value into a memory block for a given number of iterations, advancing the pointer after each write operation.
- `frag_link_clr_movea_move_cmpi_bne_addq`: Short code fragment that creates a stack frame in a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then compares d0 with 45, then branches if the last result was not zero, then copies 1 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `parse_and_convert_string`: Parses a string character by character, validates digit characters, performs multiplication and subtraction operations to build a numeric result, then returns the final computed value.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then jumps to another point in the code.
- `frag_move_neg_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then negates d0, then removes the stack frame held in a6, then returns.
- `process_input_buffer_2`: Processes input characters into a buffer while handling backspace and line ending conditions, updating buffer position and length counters.
- `frag_move_cmpi_beq_bne_movea_clr_unlk_r`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 13, then branches if the last result was zero, then compares d0 with 10, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then clears the memory at a0, then removes the stack frame held in a6, then returns.
- `process_input_buffer_3`: Reads input characters into a buffer while handling backspace and line ending conditions, updating buffer position and length counters.
- `compare_values`: Compares two long integer values and returns the smaller one, or the first value if they are equal.
- `compare_longs`: Compares two long values from offsets 8 and 12 of the stack frame, branches if the first is less than the second, otherwise copies the first value to the return register and returns.
- `absolute_value`: Loads a long value from offset 8 of the stack frame, tests if it's positive, branches if so, otherwise negates the value and returns it in the return register.
- `compare_bytes`: Compares bytes pointed to by offsets 8 and 12 of the stack frame, increments both pointers if bytes are equal and non-zero, otherwise returns a comparison result based on byte values.
- `frag_link_move_jsr_lea_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `frag_link_move_jsr_addq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `process_character`: Loads a character from a pointer in offset 8 of the stack frame, tests if it's zero, branches if so, otherwise calls another routine with the character value incremented by one and returns.
- `count_string_until_byte`: Walks the null-terminated string in a0, incrementing a counter for each byte, and stops when it reaches the byte in d1 or the end of the string.
- `recursive_compute`: Compares values at offsets 8 and 20 of the stack frame, branches if first is less than second, otherwise performs recursive calls with modified parameters and returns a computed result.
- `frag_move_subq_tst_ble_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the comparison was less or equal, then tests the memory at an offset from a6, then branches if the last result was zero, then loads 48 into d0, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_addq_bra`: Short code fragment that loads 32 into d0, then copies d0 to the stack, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_cmpi_bls_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d1 to the memory at an offset from a6, then compares d1 with 9, then branches if the comparison was lower or same (unsigned), then loads 55 into d0, then jumps to another point in the code.
- `call_indirect_with_offset`: Loads a pointer from offset 8 in the stack frame, adds 48 to it, calls the routine stored at offset 24 of the stack frame with that value, then restores registers and returns.
- `compute_with_loop_2`: Processes integer values from stack frame offsets, performs comparisons and arithmetic operations, then recursively calls itself with modified parameters before returning.
- `decrement_counter`: Decrements a long integer value at offset 12 of the stack frame and stores the result back there.
- `frag_moveq_move_movea_jsr_addq_bra_2`: Short code fragment that loads 32 into d0, then copies d0 to the stack, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then adds 4 to a7, then jumps to another point in the code.
- `compute_with_loop`: Loads values from offsets 8 and 20 of the stack frame, calls another routine with those values, stores a result at offset 20, compares it to 9, branches if less than or equal, otherwise loads 55 into the return register.
- `frag_moveq_move_add_movea_jsr_addq_move`: Short code fragment that loads 48 into d0, then copies the memory at an offset from a6 to d1, then adds d0 to d1, then copies d1 to the stack, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then adds 4 to a7, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `parse_format_string_2`: Parses a format string character by character, handles conversion specifiers including width and precision modifiers, and dispatches to different output handlers based on format codes.
- `frag_move_bra_3`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_sub_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts d0 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_eor_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then exclusive-ors d0 into the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_jsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_jsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then merges d0 into the memory at an offset from a6, then jumps to another point in the code.
- `frag_not_bra`: Short code fragment that inverts the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_jsr_bra_3`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `parse_format_string`: Processes a format string by parsing conversion specifiers and handling character output, with support for nested processing and conditional execution based on parsed values.
- `clear_string_buffer`: Initializes a local character buffer by filling it with spaces, then increments a global pointer offset and stores the updated pointer address in a local variable.
- `frag_pea_bsr_addq_move_jsr_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then adds 4 to a7, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `compute_binary_weighted_sum`: Takes two integer inputs and returns an integer result.
- `multiply_signed_integers`: Performs multiplication of two signed 16-bit integers using multiple 16-bit operations and additions to produce a 32-bit result, handles sign conversion and correction before returning.
- `validate_byte_sequence`: Checks if a byte value at a specific offset matches a predefined constant, returning -1 if matched or 0 if not matched, with additional conditional logic based on global state and array access.
- `update_hex_state_4`: Reads coordinates from a table, calculates a difference, and updates game state variables based on the result.
- `update_hex_state`: Reads coordinates from a table, calculates a difference, and updates game state variables based on the result.
- `print_formatted_strings`: Pushes addresses of string literals onto the stack and calls a routine to print each formatted string, effectively displaying unit attributes like company number, battalion number, and other game statistics.
- `update_hex_state_2`: Reads a byte value from a local stack offset, uses it as an index to access a table, and updates game state data structures based on the retrieved values.
- `compute_byte_sum`: Computes a sum of two byte values from different memory locations and returns the result, using a lookup table accessed through a global variable and an index parameter.
- `process_game_state`: Reads byte values from a structure and performs arithmetic operations on them, then calls multiple library routines to process the results and store intermediate values in local variables.
- `process_game_data`: Processes game data by checking conditions based on global state and array indices, then performs arithmetic operations on values from memory locations and returns a byte result.
- `compute_word_sum`: Processes game data by checking conditions based on global state and array indices, then performs arithmetic operations on 16-bit values from memory locations and returns a 32-bit result.
- `retrieve_pointer_data`: Retrieves a pointer value from a table based on conditions and array indices, returning a pointer to data in memory with conditional logic based on global state.
- `retrieve_long_data`: Retrieves a 32-bit value from a table based on conditions and array indices, returning the value with conditional logic based on global state.
- `return_table_pointer`: Returns a pointer to a memory location in a table based on conditions and array indices, with conditional logic based on global state and array access.
- `frag_link_move_unlk_rts_8`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_move_rts_9`: Short code fragment that copies a fixed memory address to d0, then returns.
- `sort_and_update_structure`: Compares values in a structure with data from another location, performs sorting operations, and updates multiple entries in the structure based on comparisons.
- `initialize_game_menus`: Sets up menu text display by calling routines with specific string pointers and coordinate values, then processes input commands through a loop that handles different menu options based on command values.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_jsr_tst_bne`: Short code fragment that jumps to another point in the code, then calls another routine (3 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_tst_beq_jsr_bne_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then calls another routine (2 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_move_bra`: Short code fragment that calls another routine (2 times in a row), then copies d0 to a fixed memory address, then jumps to another point in the code.
- `update_game_state_6`: Updates a global counter by decrementing it, stores the result to a memory location, and based on the counter's value, may call other routines or return.
- `validate_input_range`: Validates an input byte value against a range and updates a global variable, looping through values 1 to 10 before exiting if conditions are met.
- `validate_input_buffer`: Checks if a specific byte at offset -5 from the stack frame equals 11, and if not, calls multiple routines with various parameters before returning.
- `initialize_input_buffer`: Initializes a local buffer with multiple values including a byte from offset -5 of the frame pointer, then calls another routine to process the buffer contents and stores a byte from the frame pointer to a global variable.
- `initialize_game_data`: Initializes game data by loading coordinates and values from global memory locations, pushing them onto the stack with specific parameters, and calling a routine to process these values.
- `initialize_score_table`: Initializes a score table by clearing memory locations and setting up parameters for high score management, then performs conditional cleanup based on a global variable's value.
- `initialize_and_clear`: Initializes a counter to 9, then decrements it in a loop while clearing memory locations based on its value.
- `frag_jsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `process_input_buffer`: Reads input bytes from a buffer, processes character codes and updates state variables based on comparisons with predefined values, then returns the final state value.
- `validate_and_dispatch`: Validates input data against a global table, updates game state variables based on comparisons, and dispatches control to other routines based on the validation results.
- `load_and_dispatch`: Loads a byte from a global variable, performs a bounds check using a table, and dispatches to a routine based on the checked value.
- `frag_ori_bclr_bra`: Short code fragment that merges 0 into the memory at a3, then clears bit d0 of the memory just below a2 (moving a2 down), then merges 17 into d0, then jumps to another point in the code.
- `clear_memory_bytes`: Writes zero bytes to memory locations pointed to by a5, a4, a3, a2 and a1 with offset d0, then writes the value 27 to d0 and branches to another location.
- `frag_moveq_move_jsr_addq_tst_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bne_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a7, then compares the memory at an offset from a6 with 27, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `decode_hex_pair`: Reads two hexadecimal characters from offsets -1 and 11 relative to the stack frame pointer, converts them to binary values, and processes the resulting pair through a validation routine.
- `frag_clr_jsr_addq_bra`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then clears the memory at an offset from a6, then jumps to another point in the code.
- `frag_jsr_tst_beq_moveq_bra`: Short code fragment that calls another routine (2 times in a row), then tests d0, then branches if the last result was zero, then loads 1 into d0, then jumps to another point in the code.
- `clear_and_dispatch`: Clears a global variable and dispatches a routine with parameters derived from a structure offset, then returns.
- `frag_moveq_move_jsr_addq_unlk_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `validate_game_state`: Validates game state by comparing input values against thresholds, calling various validation routines, and returning specific integer values based on conditions.
- `calculate_direction`: Performs calculations on coordinate differences and determines a direction value based on comparison results, storing the result in a local variable.
- `render_game_text`: Processes game state data to render text elements on screen using formatted strings and table lookups, then performs conditional rendering based on a global variable's value.
- `load_and_multiply_coordinates`: Loads word values from a table at specific offsets and multiplies them with another value, then calls a routine to process the results.
- `update_game_state_2`: Updates a game state variable based on byte comparisons and increments a counter, then performs conditional operations depending on the state value.
- `handle_game_state`: Checks byte values at specific stack frame offsets for predefined constants, performs bit manipulation operations, and dispatches to different code paths based on comparison results.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `format_text_case_1`: Contains a jump table dispatch mechanism that branches to different text formatting handlers based on computed index values, with specific cases for different game states.
- `format_text_case_2`: Handles text formatting by checking byte values at stack frame offset 15, performs conditional jumps, and calls output routines with predefined constant values based on comparison results.
- `format_game_text`: Formats and displays text strings based on game state conditions, using conditional logic to select different text templates and parameters.
- `process_input_event`: Checks input event codes against a range of values and dispatches to different handlers based on the code, with special handling for values less than 20, and calls a routine to process audio or visual feedback when certain conditions are met.
- `validate_input_and_render`: Checks input validation conditions and renders text elements, updating a global counter and handling conditional rendering based on input values.
- `display_help_text`: Displays a series of text lines on screen by calling a drawing routine with specific coordinates and text pointers, then performs validation checks and exits.
- `frag_jsr_tst_beq_unlk_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then calls another routine (2 times in a row), then removes the stack frame held in a6, then returns.
- `process_node_coordinates`: Processes node coordinate values using table lookups and arithmetic operations, then updates or creates a node in a linked list based on comparison results.
- `update_game_state_3`: Processes game state updates based on input parameters and stores results in a global variable.
- `frag_moveq_move_rts`: Short code fragment that loads 1 into d0, then copies d0 to a fixed memory address (4 times in a row), then returns.
- `process_hex_state`: Reads a byte from offset 15 of the stack frame, uses it as an index to jump to another routine, and handles boundary conditions for the index value.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address, then jumps to another point in the code, then copies the memory at an offset from a6 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 50 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 31 to a fixed memory address, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 40 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `compare_and_store_byte`: Loads a byte from a6 offset 11 into d0 and d1, uses d1 as an address offset to read a byte, compares it with another global variable's byte value, stores d0 on the stack, and sets d1 to 1 if they match.
- `frag_moveq_move_bsr_addq_bra_2`: Short code fragment that loads 0 into d1, then copies d1 to the stack, then copies the memory at an offset from a7 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_clr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then clears a fixed memory address, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_bra_3`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_bra_4`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `update_hex_state_and_coordinates`: Reads bytes from offsets 11 and 15 relative to the stack frame pointer a6, passes them as parameters to two different routines, and updates hex grid state based on input parameters.
- `update_hex_state_3`: Updates hex grid state based on input parameters and conditional logic, storing results in global variables and returning a status code.
- `update_game_state_5`: Updates game state variables based on input parameters and performs conditional operations including memory allocation, arithmetic calculations, and table lookups before returning.
- `update_hex_grid_3`: Updates grid coordinates based on input values and table lookups, then validates the results against a threshold before performing arithmetic operations with global data.
- `process_hex_input`: Reads hex coordinates from global variables, processes them through multiple conditional branches based on input values, and updates hex position data structures accordingly.
- `process_input_byte`: Processes a byte from a register through a pointer, updates global variables based on conditional logic, and returns a modified value or exits with a specific code.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_moveq_movem_unlk_rts`: Short code fragment that jumps to another point in the code, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `update_position_values`: Reads from global structure offsets, performs arithmetic operations using table data, stores results back to memory locations, and calls a comparison routine before returning.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_addq_cmpi_bne_moveq_movem_unlk_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 7, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `iterate_and_store_coordinates`: Iterates through a counter value, performs arithmetic operations on table data, stores computed values to memory locations, and returns when the counter reaches seven.
- `compare_input_values`: Compares byte values from two memory locations against global structure values, calls a division routine with those values, and returns based on comparison results.
- `validate_coordinate_match`: Calls a division routine with two memory values, compares the results against global structure values, and returns zero when matches are found or continues iteration.
- `frag_move_addq_cmpi_bcc_moveq_movem_unl`: Short code fragment that copies a fixed memory address to d0, then adds 1 to a fixed memory address, then compares d0 with 19, then branches if the carry flag is clear, then loads 255 into d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `load_coordinates`: Loads x, y, and init coordinates from global variables, pushes them onto the stack, and calls a routine to process these values before returning.
- `increment_and_compare_coordinates`: Increments byte values at two memory locations, compares them against global structure values, calls a comparison routine with those values, and continues incrementing until reaching a limit.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_hex_coordinates`: Processes hex coordinates through multiple conditional checks and calls various routines to update hex positions and flags based on input parameters.
- `update_hex_grid_and_flag`: Reads a byte from a global variable at offset 11 of the structure in a6, uses it as an index to update hex grid values, and based on the result, calls another routine with parameters.
- `check_hex_flag_and_call`: Reads a byte from a global variable at offset 15 of the structure in a6, and based on its value, calls another routine with three parameters: the values at offsets -1 and -2 of the structure in a6, and a constant.
- `frag_clr_jsr_addq_bra_2`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `check_hex_flag_2`: Reads a byte from a global variable at offset 15 of the structure in a6, and if it equals 1, calls another routine with three parameters: the values at offsets -1 and -2 of the same structure, and the constant 8.
- `check_hex_flag`: Reads a byte from a global variable at offset 15 of the structure in a6, and if it equals 2, calls another routine with three parameters: a byte from offset -1, a byte from offset -2, and the constant 4.
- `modify_hex_value_2`: Modifies hex values based on conditional flags and performs arithmetic operations, then calls different routines depending on the flag value.
- `calculate_node_coordinates`: Calculates and updates node coordinates by processing input parameters through several routines and updating memory locations with calculated values.
- `process_byte_conditions`: Loads values from tables, performs bitwise operations, compares byte values against predefined constants, and stores results back to memory locations based on conditional logic.
- `frag_cmpi_bne_moveq_move_jsr_addq_bra`: Short code fragment that compares the memory at an offset from a6 with 2, then branches if the last result was not zero, then loads 6 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then adds 1 to d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `increment_and_process`: Checks a condition and increments a counter, then calls another routine with two values before continuing the loop.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_input_conditions`: Loads byte values from stack frame offsets, performs bitwise comparisons with global memory locations, and calls different routines based on conditional checks to update stored values.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies 9 to the memory at an offset from a6, then jumps to another point in the code.
- `increment_and_store_value`: Checks if a specific offset equals two, sets another offset to ten, performs arithmetic operations with stored values, increments a counter, and continues looping until completion.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_movem_move_subq_bne_unlk_rts`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies a fixed memory address to d0, then copies d0 to the memory at an offset from a6, then subtracts 6 from d0, then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `update_counter_and_compare`: Increments a byte value at offset -1 from a6, stores it to a memory location, clears another byte at offset -2 from a6, then compares bytes from two memory locations and updates the counter accordingly.
- `frag_cmpi_bne_moveq_move_bra_2`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then loads 13 into d0, then copies d0 to the memory at an offset from a6 (2 times in a row), then jumps to another point in the code.
- `validate_hex_grid`: Validates hex grid coordinates by comparing values from global tables and performs conditional operations based on the comparison results.
- `frag_moveq_move_jsr_addq_movem_unlk_rts`: Short code fragment that loads 2 into d1, then copies d1 to the stack, then copies the memory at an offset from a7 to the stack, then calls another routine, then adds 8 to a7, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `update_hexagonal_coordinates`: Reads three bytes from offsets 11, -1, and -2 relative to the stack frame pointer a6, passes them as parameters to two different routines, then stores the results of those operations back to offsets -1 and -2 relative to a6.
- `update_and_validate`: Updates a global counter and performs arithmetic operations using table lookups, then validates the result against a threshold value.
- `frag_move_rts_10`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_move_rts_11`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_move_rts_12`: Short code fragment that copies a fixed memory address to d0, then returns.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_AvailMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_AllocSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `_FreeSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `_AddPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_RemPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_GetMsg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `_ReplyMsg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `_WaitPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `_OpenLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `_CloseLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `_OpenDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `_CloseDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `_DoIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `_SendIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `_CreateStdIO`: Allocates a cleared 48-byte block, marks it with type code 5 and a zero flag, and stores the argument in it.
- `_DeleteStdIO`: Marks byte 8 of the passed structure as 255, sets the two longwords at offsets 20 and 24 to minus one, frees the 48-byte block and returns.
- `_CreatePort`: The routine allocates a signal bit and a memory block, initializes fields in the block with parameters and the current task pointer, and either initializes a message list or adds the port to a global list.
- `_DeletePort`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `_Text`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `_SetFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `_OpenFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_CloseFont`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_SetSoftStyle`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `_LoadRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `_Move`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `_SetRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `_RectFill`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `_WritePixel`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `_SetAPen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `_SetBPen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `_SetDrMd`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_ClearMenuStrip`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `_ClearPointer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `_CloseScreen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `_CloseWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_OpenScreen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_OpenWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_ScreenToBack`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `_ScreenToFront`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `_SetPointer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `_ShowTitle`: Library stub: loads a library base from a global variable and calls the library function at offset minus 282 of that base, returning its result to the caller.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `allocate_and_return`: Calls another routine with a value from offset 8 of the stack frame, stores the result at offset -4 of the stack frame, tests if it's zero, branches if so, otherwise returns the result.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_test`: Loads pointers from offsets 12 and 0 of the stack frame, copies data between them, loads a value from offset 4 of the second pointer, tests if it's zero, branches if so, otherwise copies data from offset 8 to the first pointer.
- `frag_movea_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `split_string_into_table`: It loops up to 31 times, skipping bytes with a specific bit set, storing pointers to elements into a table, replacing the terminator of each element with a null byte, and calls two other routines.
- `_Open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `_Close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `_Read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `_Seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `close_active_handles`: Loops over a table of six-byte entries up to a global count, closing each entry that is non-zero and does not have flag bit four set, then calls another routine with its original parameters.
- `_NewList`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.

### Disk-Validator

- `initialize_disk_validator`: Sets up disk validation parameters including buffer pointers and counters, initializes global state variables, and prepares for subsequent validation operations.

### Hex (1987)(Mark of the Unicorn)[cr].ADF:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
