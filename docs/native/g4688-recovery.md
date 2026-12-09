# Game 4688 (Phantom Fighter): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04688). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (958224 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 485 of 485 named (0 author symbols), 485 of 485 described (99 by rule, 336 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5399 of 5399 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13312 bytes, 45 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14833 of 14833 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1520 |
| code | 57678 |
| data | 897455 |
| padding | 35 |
| unused | 1536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Phantom Fighter.adf:bootblock | 1 | 180 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2879 | 107 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5129 | 145 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5285 | 169 |
| Phantom Fighter.adf bytes 870912-884224 (code never loaded by a reference run) | 1 | 1744 | 45 |

## Cases handled

- Phantom Fighter/Phantom Fighter.adf: custom-format (non-DOS) disk, 1755 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 1175 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1833 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2391 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Phantom Fighter/Phantom Fighter.adf: bytes 870912-884224 look like code no run loaded: recovered position-independently (load address unknown)
- Phantom Fighter/Phantom Fighter.adf: 1 logged loads cover 13312 bytes of the image
- Phantom Fighter/Phantom Fighter.adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Phantom Fighter/Phantom Fighter.adf: blocks 2-481 (bytes 1024-246784) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.71)
- Phantom Fighter/Phantom Fighter.adf: blocks 485-1524 (bytes 248320-780800) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.24)
- Phantom Fighter/Phantom Fighter.adf: blocks 1526-1699 (bytes 781312-870400) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.96)
- Phantom Fighter/Phantom Fighter.adf: blocks 1728-1759 (bytes 884736-901120) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.73)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_move_clr_jsr_jmp` (bootblock): Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then clears the memory at an offset from a1, then copies 5632 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.

## Functions


### Phantom Fighter.adf:bootblock

- `frag_move_clr_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then clears the memory at an offset from a1, then copies 5632 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `conditional_shift_loop`: Checks if a word value is less than or equal to six, performs different operations based on comparison results, shifts a long word value left by one bit, and jumps to another routine with specific parameters.
- `frag_subq_bcc_moveq_lea_jmp`: Short code fragment that subtracts 1 from d1, then branches if the carry flag is clear, then loads 15 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_moveq_lea_jmp`: Short code fragment that loads 3 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `shift_and_store`: Shifts a long word value left by one bit and stores the result in a memory location pointed to by a0, then decrements a counter in d1 and continues looping until the counter reaches zero.
- `frag_move_lsl_roxl_addq_dbra_cmpa_bcc_j`: Short code fragment that copies the memory just below a2 (moving a2 down) to d3, then shifts d3 left by 1, then rotates d2 left through the extend flag by 1, then adds 1 to d3, then loops back while counting down d0, then copies d2 to the memory just below a0 (moving a0 down), then loops back while counting down d1, then compares a1 with a0, then branches if the carry flag is clear, then jumps to the address in a5.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_moveq_lea_jmp_2`: Short code fragment that loads 1 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `value_selection_loop`: Selects different values based on comparisons with input parameters, performs left shifts on a long word value, checks for carry flags after each shift, and branches to different addresses depending on the selection results.
- `frag_moveq_lea_jmp_3`: Short code fragment that loads 1 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_cmpi_bcc_addq_bra`: Short code fragment that compares d1 with 2, then branches if the carry flag is clear, then adds 4 to d1, then jumps to another point in the code.
- `frag_cmpi_beq_moveq_lea_jmp`: Short code fragment that compares d1 with 3, then branches if the last result was zero, then loads 1 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_addq_bra`: Short code fragment that adds 6 to d1, then jumps to another point in the code.
- `frag_moveq_lea_jmp_4`: Short code fragment that loads 7 into d0, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `rotate_and_compare`: Performs multiple left shifts on a long word value, checks for carry flags after each shift, and loads different values into a register based on comparison results before jumping to another routine.
- `initialize_audio_system`: Initializes audio hardware registers and sets up DMA channels for sound processing.
- `frag_moveq_lsl_beq_roxl_dbra_jmp`: Short code fragment that loads 0 into d1, then shifts d3 left by 1, then branches if the last result was zero, then rotates d1 left through the extend flag by 1, then loops back while counting down d0, then jumps to the address in a6.
- `frag_move_lsl_roxl_addq_dbra_jmp`: Short code fragment that copies the memory just below a2 (moving a2 down) to d3, then copies d3 to the memory at a3, then shifts d3 left by 1, then rotates d1 left through the extend flag by 1, then adds 1 to d3, then loops back while counting down d0, then jumps to the address in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_global_flag`: Clears a byte-sized global variable and returns immediately without performing any other operations.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_move_movea_lea_jsr_addq_rts`: Short code fragment that copies the memory at an offset from a7 to the stack, then copies a fixed memory address to the stack, then copies the top of the stack to a0, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a0, then calls another routine, then adds 8 to a7, then returns.
- `create_event_with_stack_arg`: Allocates an event queue entry, stores a pointer to a global table at offset 28 of the frame, copies four long arguments from the caller's stack into offsets 12, 16, 24, and 28, zeroes offset 20, then pushes the value at offset 24 and the frame pointer onto the stack and calls an initialization routine.
- `create_event_with_constant_one`: Allocates an event queue entry, stores a pointer to a table at offset 28 of the frame, copies four long arguments from the caller's stack into offsets 12, 16, 24, and 28, zeroes offset 20, then pushes the constant 1 and the frame pointer onto the stack and calls an initialization routine.
- `create_event_with_fifth_arg`: Allocates an event queue entry and stores a pointer to a global table at offset 28 of the frame.
- `frag_movea_andi_beq_move_jsr_eori_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then masks the memory at an offset from a0 with an address, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then exclusive-ors an address into the memory at an offset from a0, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `initialize_event_queue_entries`: Loops once, allocating an event queue entry each iteration.
- `process_linked_list_nodes`: Walks a linked list from a global pointer, setting a global flag to -1 and calling an initialization routine.
- `fill_struct_array_with_global`: Stores a global value into the first two longwords of the structure pointed to by that same global, then loops 150 times with a counter starting at 1.
- `allocate_event_queue_pool`: Calls a memory allocation routine requesting 4800 bytes and stores the returned pointer into a global variable.
- `frag_link_tst_beq_pea_move_jsr_addq_unl`: Short code fragment that creates a stack frame in a5, then tests a fixed memory address, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `setup_and_print`: Initializes a global variable to -1, then invokes a printing routine three times with specific string addresses, and finally calls two additional routines sequentially.
- `allocate_event_queue_entry`: Checks whether the head of a linked list pointed to by a global variable equals itself as a sentinel for an empty pool.
- `frag_link_jsr_lea_move_movea_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies a fixed memory address to a0, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a0, then removes the stack frame held in a5, then returns.
- `initialize_node_with_position`: Loads a pointer from offset 8 of the frame, adds a global value to the argument at offset 12 on the stack, and stores the result at offset 8 of that structure.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a0 to d0, then copies a1 to the memory at an offset from a0, then copies a0 to the memory at a1, then copies d0 to a0, then copies a1 to the memory at a0, then copies d0 to the memory at an offset from a1, then returns.
- `frag_move_movea_movem_rts`: Short code fragment that copies a1 to the stack, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies a1 to the memory at an offset from a0, then copies a0 to the memory at a1, then copies the top of the stack to a1, then copies the memory at an offset from a7 to d0, then returns.
- `frag_movea_lea_move_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a0 into a1, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0) (3 times in a row), then returns.
- `copy_and_shrink_rectangle`: Clears the first longword at the destination pointed to by the first stack argument, copies two words from offsets 4 and 6 of the source structure into offsets 2 and 4 of the destination, then decrements each of those two copied words by 1.
- `clear_and_copy_rectangle_bounds`: Clears the first two words (offsets 0 and 2) of the destination structure pointed to by the argument at offset 8 on the frame, then copies the word at offset 10 of the source (argument at offset 12) into offset 4 of the destination and the word at offset 12 of the source into offset 6 of the destination.
- `set_rectangle_with_inset_border`: Stores the value 2 into offsets 0 and 2 of the destination structure, then copies the words at offsets 4 and 6 of the source structure into offsets 4 and 6 of the destination after subtracting 2 from each.
- `clear_collision_flag_and_reset_pointer`: Tests bit 3 of the byte at offset 24 of the structure pointed to by the argument at offset 8 on the frame; if set, it calls another routine with that structure pointer, then clears bit 3 of the same byte and stores a fixed code address into offset 50 of the structure.
- `draw_conditional_rectangles`: Checks two flag bytes at offsets 32 and 42 of the structure pointed to by the argument at offset 8 on the frame.
- `draw_conditional_rectangle`: Compares the byte at offset 42 of the structure pointed to by the argument at offset 8 on the frame with decimal 3; if equal, it pushes sign-extended words from offsets 38, 40 and a longword from offset 44 onto the stack and calls a drawing routine.
- `frag_clr_pea_move_jsr_lea_movea_unlk_rt`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a2 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `call_handler_store_result`: Calls a function pointer from the caller's stack frame, stores the result in a local slot, and if zero prints an error message via a system call.
- `initialize_display_list_entries`: Clears a global word variable, calls two setup subroutines, then makes four pairs of calls passing string addresses and global addresses to a helper routine.
- `initialize_entry_table_loop`: Stores a global base address into offsets 0 and 4 of the block it points to, then loops 100 times calling another routine with that base address and an offset incremented by 54 bytes each iteration.
- `allocate_display_list_entry_pool`: Calls a memory allocation routine requesting 5400 bytes and stores the result in a local variable.
- `allocate_dle_entry`: Checks whether a global pointer equals itself as a sentinel for an empty list; if so, prints an error message about failing to allocate a DLE. Otherwise it calls an allocation routine with the global pointer, clears the longword at offset 24 of the returned block, and returns that block address.
- `free_dle_entry`: Calls a system routine with a global variable and a parameter from the stack frame, clears a longword at offset 24 of the structure in the stack frame, and stores a string address at offset 50 of that same structure.
- `initialize_col_table_loop`: Stores a global base address into offsets 0 and 4 of the block it points to, then loops 50 times calling another routine with that base address and an offset incremented by 20 bytes each iteration.
- `allocate_col_block_memory`: Calls a memory allocation function requesting 1000 zeroed bytes; if the result is null it prints an error message about insufficient memory for COL blocks.
- `allocate_col_entry`: Checks whether a global pointer equals itself as a sentinel for an empty list; if so, prints an error message about failing to allocate a COL entry.
- `process_bit_data_2`: Processes bit data by shifting and masking values from memory locations, updating a working value based on input bits, and storing results back to memory.
- `frag_clr_move_moveq_bra`: Short code fragment that clears the memory at an offset from a5, then copies 15 to the memory at an offset from a5, then loads 0 into d0, then loads 15 into d0, then jumps to another point in the code.
- `shift_and_store_bits`: Shifts and stores bit data by processing values from memory locations, updating a working value based on input bits, and storing results to specific offsets.
- `process_bit_data`: Processes bit data by shifting and masking values from memory locations, updating a working value based on input bits, and storing results back to memory locations in a nested loop structure that processes 16 iterations of each.
- `allocate_and_conditionally_call`: Checks if a global pointer equals itself as a sentinel for an empty list; if not, it calls an allocation routine with the global pointer and stores the result.
- `conditionally_free_node_and_call_routine`: If the long at offset 12 of the stack frame is nonzero, it loads the pointer from offset 8 of the frame into a0, pushes the long at offset 16 of that node onto the stack and calls an external routine via an absolute jump through a library vector, then cleans up four bytes.
- `update_collision_flags`: Sets specific bit flags in two structures based on their position and status values, then updates a global variable with a fixed increment.
- `check_and_update_collision`: Checks collision conditions between two structures based on position values and bit flags, updates a global variable with a fixed increment, and sets bit 3 of a status byte at offset 27 of a structure.
- `frag_movea_move_sub_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `update_position_and_set_flag`: Calls a system routine with several parameters including word values from a3 register, then updates a position value in a structure by subtracting another value, and sets bit 3 of a byte at offset 27 of the structure in a3.
- `frag_bset_bra`: Short code fragment that sets bit 3 of the memory at an offset from a3, then jumps to another point in the code.
- `update_collision_status_2`: Updates collision status flags based on position comparisons between two structures, modifies a global variable with a fixed value, and sets specific bits in status bytes of both structures.
- `frag_movea_move_sub_bra_2`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_movea_move_sub_bset_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then sets bit 3 of the memory at an offset from a3, then jumps to another point in the code.
- `process_collision_response`: Checks collision status flags and modifies position values based on comparisons, setting bits in status bytes and updating a global variable.
- `frag_movea_move_sub_bra_3`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `update_position_and_set_flag_short`: Updates a position value in a structure by subtracting another value, and sets bit 3 of a byte at offset 27 of the structure in a3.
- `handle_collision_detection_2`: Checks collision status flags and modifies position values based on comparisons, setting bits in status bytes and updating a global variable.
- `frag_movea_move_sub_bra_4`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `update_position_subtract`: Loads two word values from memory locations offset by -4 and -8 from a5, subtracts the second from the first, and stores the result at offset 70 of the first location.
- `handle_collision`: Checks collision status flags and modifies position values based on comparisons, setting bits in status bytes and updating a global variable.
- `frag_movea_move_sub_bra_5`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `update_position_subtract_2`: Loads two word values from memory locations offset by -4 and -8 from a5, subtracts the second from the first, and stores the result at offset 70 of the first location.
- `update_collision_status`: Tests collision flags and updates position values based on comparisons, setting bits in status bytes and modifying global variables.
- `frag_movea_move_sub_bra_6`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `update_collision`: Subtracts a word value from a global variable's offset 70, then sets bit 3 of a byte at offset 27 of another global variable before branching to an exit routine.
- `update_position_and_status_2`: Tests a bit in a structure and compares word values, updating position values based on comparison results.
- `frag_movea_move_sub_bset_bra_2`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then sets bit 3 of the memory at an offset from a3, then jumps to another point in the code.
- `compare_and_update_position`: Tests a bit in a structure, compares two word values, updates position values based on comparison results, and sets a status bit if the condition is met.
- `frag_movea_move_sub_bset_bra_3`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then sets bit 3 of the memory at an offset from a3, then jumps to another point in the code.
- `update_position_and_status`: Tests a bit in a structure and updates position values based on comparison results, then sets a status bit if the condition is met.
- `frag_movea_move_sub_bset_bra_4`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then subtracts d0 from the memory at an offset from a0, then sets bit 3 of the memory at an offset from a3, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_and_process_node`: Tests if a global variable points to itself, and if not, processes a structure pointed to by that variable by calling helper routines and extracting a value from the structure.
- `process_linked_node_with_check`: Reads a pointer from offset 8 of parameter structure, follows to offset 18 for second pointer, tests byte at offset 42 of that second pointer, and calls helper routines when both pointers are non-null and the byte is nonzero.
- `update_enemy_velocity`: Adjusts horizontal and vertical velocity components of an enemy object based on comparisons with target coordinates, then updates the object's position and calls a movement handler routine.
- `update_enemy_behavior`: Updates enemy movement behavior based on coordinate comparisons and state flags, modifying velocity components and calling related routines to handle position changes and actions.
- `load_coordinates`: Reads coordinate values from a structure, extends them to long integers, and stores the results in registers d4 and d5.
- `update_coordinates_2`: Reads coordinate values from a structure, extends them to long integers, and calls another routine to process these values.
- `update_coordinates`: Adjusts coordinate values based on comparisons between extended word values and performs arithmetic operations on them.
- `update_coordinates_and_call`: Performs arithmetic operations on coordinate values, calls a function with the updated coordinates, and returns a constant value.
- `update_and_validate_position`: Updates position coordinates based on parameter values, validates bounds, sets a status bit if out of bounds, and calls helper routines with position data when valid.
- `iterate_linked_nodes_update_offset`: Iterates a linked list starting from the node at offset 8 of the frame, calling a virtual function at offset 44 of each node; if the result is not -1, it recursively processes the node and then updates a value.
- `update_position_2`: Updates coordinate values by adding components from another structure, decrements a counter, and handles conditional logic based on the counter value.
- `validate_and_move`: Updates coordinate values by adding components from another structure, decrements a counter, and handles conditional logic based on the counter value.
- `check_and_update_coordinates`: Sets a status bit and performs boundary checks on coordinate values.
- `call_function_with_coordinates`: Loads coordinate values from a structure, extends them to longwords, pushes them onto the stack, calls a function with these coordinates, and returns a constant value.
- `process_animation_and_update_position`: Processes animation data by loading values from a structure, calling functions to handle rendering and updates, updating position coordinates, and setting status bits based on boundary conditions.
- `update_fighter_position`: Updates fighter position coordinates based on movement data from a table, handles animation frame changes, and manages collision detection flags.
- `call_functions_with_coordinates`: Loads coordinate values from a structure, extends them to longwords, pushes them onto the stack, calls functions with these coordinates, and updates a value in memory based on a global variable.
- `traverse_linked_list_and_update_position`: Walks a doubly-linked list starting from the head pointer at offset 8 of the frame, calling a test routine on each node and conditionally invoking two more routines when the test returns nonzero.
- `initialize_shape_tables_and_allocate`: Calls a transpose routine six times to convert source bitfield data into destination buffers.
- `allocate_node_and_dispatch_event`: Allocates a node by calling another routine with zero as an argument, stores the returned pointer into a structure, and initializes the node's forward and backward pointers to point to itself.
- `initialize_object_pool_and_copy_defaults`: Allocates 39 objects of 48 bytes each by linking them into a doubly-linked free list, sets each object's virtual method pointer and back-pointer, then copies default word-sized property values from multiple source tables into per-object destination buffers indexed through a table of pointers for all 8 pool slots.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `initialize_enemy_object`: Sets up an enemy object's initial state including position, velocity, and flags, then calls allocation and initialization routines to create the object.
- `update_enemy_position_2`: Updates an enemy object's position based on calculated velocity values, handles animation state transitions, and manages object lifecycle by decrementing a counter.
- `update_enemy_position`: Updates enemy position coordinates based on parameter values, validates bounds, sets a status bit if out of bounds, and calls helper routines with the updated data.
- `update_fighter_state`: Updates fighter state variables including position, animation frame, and status flags.
- `initialize_object`: Initializes a game object by allocating memory, setting up its properties, and calling a rendering routine with specific parameters.
- `frag_link_movem_movea_btst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies a fixed memory address to a0, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_clr_jsr_addq_movea_move_bne_bra`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then copies d0 to a2, then copies a2 to d0, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_missile_data`: Initializes various fields of a missile data structure including flags, coordinates, and timers.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `initialize_structure_fields`: Initializes various fields in a structure including counters, flags, coordinates, and pointers, then calls initialization helper routines based on parameter values.
- `frag_move_jsr_addq_bra`: Short code fragment that copies a2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `calculate_zone_index`: Calculates a two-bit zone index based on coordinate comparisons with boundary values from a global structure, then uses the index to look up values in a table and passes them as parameters to another routine.
- `calculate_zone_and_update_position`: Calculates a zone index based on coordinate comparisons, and if the index is less than 30, retrieves position data from a table and updates coordinates by adding values from another structure.
- `spawn_projectiles_around_player`: Reads player coordinates from a global structure and adds offsets from a sub-structure to compute a spawn position, then checks a game-state byte against 6 and a direction flag to select one of two firing patterns.
- `spawn_projectiles_based_on_facing`: Tests bit 7 of the byte at offset 7 of a global structure to determine facing direction.
- `update_enemy_state_2`: Reads a global variable and performs conditional operations based on bit tests and comparisons, updating enemy state and calling helper routines accordingly.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_joystick_input`: Checks for joystick input by testing a specific bit in a hardware register, enables DMA and interrupts if the bit is clear, then processes joystick data until valid input is received.
- `initialize_game_state_and_entities`: Checks a global byte value to determine whether to allocate memory via an external function or use a base address directly, storing the result as a global structure pointer, then calls multiple initialization routines and schedules a callback routine.
- `frag_link_move_pea_jsr_addq_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_pea_jsr_addq_bra_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `allocate_bitmap_planes`: Allocates memory for bitmap structures with specific size and type, initializes parameters, and loops through planes to allocate and initialize each one.
- `process_graphic_objects`: Processes graphic object data by iterating through a table, calling helper routines with calculated coordinates when entries are non-null, and then calls cleanup routine.
- `allocate_graphic_object_structure`: Loops through planes to check mask matches against global table, allocates memory for graphic object structure, and initializes various fields based on parameters.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_movea_tst_bne_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then tests the memory at a0, then branches if the last result was not zero, then jumps to another point in the code.
- `calculate_and_pass_parameters`: Calculates width and height values using bit manipulation, calls helper routines with calculated parameters, then passes additional parameters to another routine.
- `clamp_counter_and_scroll_display`: Saves a global pointer, calls an external routine, checks if a global byte exceeds 9 and clamps it to 9 if necessary, then performs arithmetic operations and passes results to another library routine.
- `process_input_and_update_state`: Creates a stack frame, loads a pointer from a global variable, tests bit 3 of a byte at offset 4 of the structure, and if set, decrements a global word value and updates several global variables before branching to another location.
- `start_big_guy_sequence`: Tests bit 7 of a flags byte at offset 20 of the structure pointed to by offset 12 of the frame; if set, it clears that bit, calls two external routines with the structure pointer and a global variable, clears a global byte, sets bit 3 of a byte at offset 4 of another global structure, and calls a final routine with four arguments including a string address and a code reference.
- `handle_bug_launcher_input`: Reads a global word value, extends it to long format, masks the lower 9 bits, compares with 511, and if equal, sets bit 3 of a byte at offset 4 of a structure, then schedules a callback routine with specific parameters.
- `process_big_guy_condition`: Checks if a specific bit in a global structure is clear, then performs coordinate calculations based on a global counter.
- `update_viewport_scroll_and_render`: Advances a cyclic index modulo 4 to select one of four viewport entries, loads an image file, frees old bitmap planes, and updates scroll offsets in word-sized steps using two loops that increment or decrement by 2 toward a target value.
- `run_frame_update_dispatch`: Calls two subroutines, clears bit 3 of the byte at offset 4 of a global structure, and if bit 6 or bit 7 of the byte at offset 7 is set, zeroes a global variable and schedules different callback routines with priority 3 before calling one more external routine.
- `initialize_graphics_table`: Copies a global longword value to another global location, sets a word at a specific address to 16384, and initializes several global words and a longword to zero before calling two external routines with specific parameters.
- `render_sprites_and_fill_color_table`: Calls three routines to set up and render sprite data from a source buffer.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 32767 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `convert_packed_bcd_to_integer`: Extracts three nibbles from a 16-bit input word by shifting and masking into local bytes.
- `render_sprite_strip_backward`: Copies data from a global table to a local buffer, iterates backwards through indices, converts BCD values using a helper routine, and calls an output routine with the processed data.
- `render_sprite_strip_forward`: Copies data from a global table to a local buffer, iterates forward through indices, converts BCD values using a helper routine, and calls an output routine with the processed data.
- `render_alternate_sprite_strip`: Iterates through a global table starting at a given index, converts BCD values using a helper routine, and calls an output routine with the processed data.
- `rotate_state_machine_table`: Checks a global variable value and rotates data in a table when the value equals six.
- `blit_next_frame`: Decrements a frame counter, uses the new value as an index to access a pointer table, and calls a blitter routine with specific parameters.
- `dispatch_state_machine_step`: Processes a state machine by checking a global variable value, rotating data in a table when the value equals six, and decrementing the counter otherwise.
- `frag_link_lea_move_clr_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 8 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `initialize_sprite_pointer_table`: Loops eight times, storing the address of a data table into consecutive longword entries of a global pointer array starting at an Amiga hardware register address.
- `frag_link_jsr_move_lea_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine, then copies 10 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `load_image_files`: Processes image data from a file, allocating memory for bitmap structures and initializing graphic object fields based on file headers.
- `frag_link_clr_bra`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `load_and_test_value`: Loads a byte from a location at offset -1 from a5, uses it as an index to access a table, adds a value from memory to the table address, and tests the resulting value for zero.
- `frag_moveq_move_asl_movea_adda_jsr_addq`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d0, then shifts d0 left by 2, then copies d0 to a0, then adds the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_movea_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_bra`: Short code fragment that pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_subq_beq_bra`: Short code fragment that subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `increment_and_compare`: Increments a byte value at a negative offset from a5, loads another byte from the same location, compares it with a value from memory, and branches if the first is less than or equal to the second.
- `copy_bytes_from_source_buffer`: Copies bytes from a source buffer into a destination table using a block-copy call, handling wrap-around when the source offset reaches 512 by splitting into two copies.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `validate_and_process_entry`: Saves a register on the stack, loads a pointer from the frame, dereferences it, compares the result with the original pointer, and if they're not equal, calls an external routine with data from the structure.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_object_list`: Walks through a linked list starting at a frame pointer, calling an external routine with specific data from each node.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_btst_beq_bra`: Short code fragment that creates a stack frame in a5, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `process_display_list`: Sets up a stack frame, calls several text output routines with different string arguments, processes a loop through a table of pointers, and handles conditional display list operations based on interrupt flags.
- `frag_link_jsr_bra`: Short code fragment that creates a stack frame in a5, then calls another routine, then jumps to another point in the code.
- `copy_word_array_to_local_buffer`: Loops from index 180 to 203, copying 16-bit words from a global source array indexed by the loop counter into a local destination buffer at an offset computed as the counter minus 180, doubled for word addressing.
- `restore_and_return_d4`: Restores the value of register d4 from the stack and returns.
- `copy_word_array_from_local_buffer`: Sets a global word to 1, then loops from index 180 to 203, copying 16-bit words from a local source buffer at an offset computed as the counter minus 180, doubled for word addressing into a global destination array indexed by the loop counter.
- `frag_link_movea_btst_beq_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to a0, then tests bit 4 of the memory at an offset from a0, then branches if the last result was zero, then copies 32800 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `initialize_interrupts`: Creates a stack frame, stores a memory address into a global pointer, calls an external routine, clears several global variables, writes specific values to custom interrupt registers, and then branches to another routine before returning.
- `frag_link_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies 32 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_jsr_bsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 16400 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 15 to a fixed memory address, then calls another routine (2 times in a row), then copies 32768 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_clr_unlk_rts`: Short code fragment that creates a stack frame in a5, then clears a fixed memory address (2 times in a row), then removes the stack frame held in a5, then returns.
- `configure_blitter_sprite`: Configures Amiga blitter registers for a sprite blit using parameters from a structure, then performs four identical blit passes by calling a blit-wait routine after each pass, advancing the source and destination pointers between passes.
- `update_object_state`: Updates an object's state by decrementing a counter at offset 12 of the structure, and if the counter reaches zero, it loads new data from a table and updates the object's position and status fields.
- `allocate_and_activate_node`: Calls an allocation routine with a global pointer as argument, sets byte at offset 13 of the returned object to 1, then calls another routine passing that object and a second global pointer as arguments.
- `deactivate_and_free_node`: Takes a parameter from the stack, sets byte at offset 13 of that object to 0, calls an allocation routine with it, then calls another routine passing the result and a global pointer.
- `deactivate_object`: Clears bit 3 of a status byte, zeros a flag, calls a deallocation routine on an object, processes conditional operations based on object flags, and updates counters and global variables.
- `expire_object_and_spawn_replacement`: Decrements a byte counter at offset 21 of the structure pointed to by field 26 of the parameter; when it reaches zero, adds 200 or 20 to a global score variable depending on whether a global flag is set, calls a drawing routine with coordinates from offsets 28 and 30 of a sub-structure, then spawns a new object at the computed position (parent offset plus child offset) via a creation routine.
- `frag_link_move_movea_cmpa_beq_bset_bra`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies a fixed memory address to a2, then copies the memory at a2 to a2, then compares a2 with a fixed memory address, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_movea_cmpa_beq_bset_bra`: Short code fragment that copies a fixed memory address to a2, then copies the memory at a2 to a2, then compares a2 with a fixed memory address, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `spawn_object`: Reads a type byte and two coordinate words from a waypoint entry, looks up a sprite or graphic index via a table, copies initial position and data pointers into a new sub-object, and calls an allocation routine to register it.
- `update_object_position_2`: Updates the position of an object by adding a global offset to its current coordinates, then performs conditional operations based on flags and boundary checks before returning.
- `update_and_loop`: Updates a global variable's linked list pointers and iterates 15 times, calling another routine with an incremented pointer each iteration.
- `allocate_memory_block_or_fail`: Calls a memory-allocation routine requesting 480 bytes of chip memory, stores the result into a global variable, and if the result is zero branches to an error-handling path that pushes a message address and calls another routine.
- `initialize_linked_node_list`: Reads a global pointer, stores it into the next-pointer field at offset 4 of itself, then loops fifteen times advancing by 32 bytes each iteration and calling another routine with the base pointer and the current address.
- `initialize_wave_alien_nodes`: Copies bytes from a global structure into global variables, calls two initialization subroutines, then walks a linked list of nodes starting from a global pointer.
- `read_joystick_input`: Reads joystick port movement data from hardware registers, processes the input based on bit tests and comparisons, and returns a computed value representing the joystick state.
- `update_position_and_state`: Updates position and animation state based on input flags and global variables, handling state transitions and calling routines to update position and animation frame.
- `process_input_flags_2`: Checks input flags and updates position and animation state based on global variables, handling state transitions and calling routines to update character data.
- `update_character_input`: Processes character input flags and updates position and animation state based on global variables, handling state transitions and calling rendering routines.
- `update_character_state`: Updates character position and animation state based on input flags and global variables, then handles state transitions and calls rendering routines.
- `update_animation_and_handle_state`: Tests bit 3 of a register and performs conditional operations based on that test.
- `update_animation_frame_3`: Decrements a counter in an object, calculates an index from that counter, loads a value from a table using the index, calls a drawing routine with the loaded value, and handles conditional animation updates.
- `process_input_flags`: Processes input flags to update position coordinates, clamps them within bounds, and manages animation state transitions based on flag values.
- `check_joystick_input`: Reads joystick input bits from a hardware register and modifies a status byte based on the input.
- `update_interrupt_flags_2`: Modifies interrupt enable flags, updates timing values based on joystick input, and sets up jump tables for interrupt handling while maintaining game state consistency.
- `frag_cmpi_bge_addq_bra`: Short code fragment that compares a fixed memory address with 20, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `update_animation_frame_4`: Increments a global variable and uses its value as an index to read two bytes from separate tables, storing the results into global variables.
- `frag_andi_cmpi_bge_addq_bra`: Short code fragment that masks a fixed memory address with an address, then compares a fixed memory address with 6, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `update_timer_value`: Adjusts a timer value based on a global counter, then updates interrupt flags and timing control registers.
- `update_interrupt_flags`: Modifies interrupt enable flags, updates timing values based on joystick input, and sets up jump tables for interrupt handling while maintaining game state variables.
- `reset_game_variables`: Clears several global variables to zero, initializes specific bytes with small constants, stores a pointer to another routine, and sets various game state parameters.
- `setup_player_entity`: Initializes player entity data including position, animation states, and movement parameters, then calls input processing routines to handle user controls.
- `advance_frame_with_init_call`: Calls an initialization routine on the entity in a2, decrements the countdown at offset 6 of the animation descriptor in a3, and when it expires increments the frame index at offset 4, resetting to the byte at offset 10 if it exceeds the byte at offset 11.
- `advance_frame_with_absolute_position`: Calls an initialization routine on the entity in a2, decrements the countdown at offset 6 of the animation descriptor in a3, and when it expires increments the frame index at offset 4, resetting to the byte at offset 10 if it exceeds the byte at offset 11.
- `advance_frame_without_init_call`: Decrements the countdown at offset 6 of the animation descriptor in a3 without calling any initialization routine first; when it expires, increments the frame index at offset 4, resetting to the byte at offset 10 if it exceeds the byte at offset 11.
- `advance_timer_spawn_object`: Decrements a 16-bit timer at offset 6 of the structure in a3; when it reaches zero, reloads it from offset 8, increments a counter at offset 4 (wrapping to the value at offset 10 if it exceeds the byte at offset 11), then uses that counter as an index into a pointer table at offset 0 to fetch an entry.
- `advance_frame_with_init_call_and`: Calls an initialization routine on the entity in a2, decrements the countdown at offset 6 of the animation descriptor in a3, and when it expires increments the frame index at offset 4, resetting to the byte at offset 10 if it exceeds the byte at offset 11.
- `update_animation_frame`: Decrements a countdown timer at offset 6 of an animation descriptor, and when it expires, increments a frame index at offset 4 while resetting it to a byte value at offset 10 if it exceeds another byte value at offset 11.
- `update_animation_frame_2`: Decrements a countdown value in a data structure, and when it reaches zero, advances an animation frame index while resetting it if needed.
- `update_spawn_timer`: Decrements a 16-bit timer field in a structure and reloads it when zero, while managing a counter that wraps at a specified limit and uses the counter as an index to fetch a pointer from a table.
- `process_animation_sequence`: Processes an animation sequence by reading from a data structure, updating position coordinates based on the current frame's data, and managing a counter that controls when to advance to the next frame in the sequence.
- `update_object_animation`: Updates object animation state by processing frame data and managing frame counters, then conditionally advances to the next animation segment or resets the counter.
- `animate_object_movement`: Updates object coordinates by adding movement values, calculates frame indices from animation data, handles frame counter decrements, and manages animation sequence progression.
- `draw_frames_and_clear_counter`: Sets d4 to zero, then conditionally calls a drawing routine for the previous frame using coordinates at offsets 28 and 30 with the pointer at offset 34 if the flag at offset 32 is set.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 7 to d0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d0, then copies 33792 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 1024 to a fixed memory address, then returns.
- `dispatch_interrupt_handler`: Saves all registers, reads interrupt registers, ANDs them to determine active interrupts, dispatches to different handler routines based on interrupt bits, and returns from exception handling.
- `frag_movem_move_and_btst_bne_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then copies d0 to a fixed memory address, then tests bit 5 of d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns from the exception.
- `frag_jsr_movem_rte`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns from the exception.
- `update_sprite_positions_with_delta`: Reads a global delta value and a direction index, stores a computed byte at offset 390 of the structure pointed to by a global pointer, then if the delta is non-negative and the direction index equals 1 or 15, adds the delta to three 32-bit position fields at offsets 410, 426, and 442 within that structure, each spaced 16 bytes apart.
- `advance_sprite_positions_by_constant`: Reads a direction index from a global variable, stores a computed byte at offset 222 of the structure pointed to by another global pointer, and if the direction index is zero adds a constant of 2 to three 32-bit position fields at offsets 242, 258, and 274 within that structure, each spaced 16 bytes apart.
- `subtract_scroll_offset_from_positions`: Loads a global scroll offset value and subtracts it from the low word of three 32-bit position fields at offsets 242, 258, and 274 within the structure pointed to by a global pointer, storing the result back into each field while advancing the pointer by 16 bytes between accesses.
- `pack_two_values_into_word_pair`: Combines two input words from d0 and d1 into a pair of 16-bit values stored at offsets 0 and 2 of the structure pointed to by a0, using bit masking, shifting, and addition to interleave specific bits from each input into the output fields.
- `frag_move_add_bsr_bset_rts`: Short code fragment that copies 358 to d0, then adds d1 to d0, then copies 118 to d1, then calls another routine, then sets bit 7 of the memory at an offset from a0, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 0 to d1, then returns.
- `push_return_address_and_dispatch`: Sets a global flag to 1, decrements another global counter, increments a pointer in a1, pushes a return address onto the stack, loads a value from a global variable used as an offset into a table, reads entries from that table until a zero is found, and conditionally clears the global offset variable before returning.
- `frag_tst_bne_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code, then returns.
- `wait_for_blit_and_load_display_data`: Polls the DMA control register at address a fixed address waiting for bit 14 to clear, then writes to Blt size and control registers, copies display data from a table indexed by a global counter into chip memory starting at offset 64 of the blit region, loading color and control words in repeated groups.
- `clear_interrupt_and_cycle_counters`: Clears bits 5 and 15 of the interrupt request register, increments a global counter modulo 6 to swap three words at offset 186 of a structure, and increments another global counter modulo 10 to swap two words at offset 326 of the same structure.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies 7 to d0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `initialize_linked_lists_via_subroutine`: Stores a pointer from one global variable into both fields of a node pointed to by another global, then loops 12 times calling an external routine with each successive node offset by 40 bytes; repeats the same store-and-loop pattern for a second global list with 5 iterations and a stride of 44 bytes.
- `process_sprite_data_and_call_functions`: Copies data from a structure pointed to by a5, calls an external routine with the copied data, clears a flag in the structure, and if another flag is set, calls additional routines with various parameters from the structure before calling more external functions.
- `frag_movea_clr_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then clears the memory at an offset from a0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `process_entity_data`: Copies data from a structure pointed to by a5, calls an external routine with the copied data, clears a flag in the structure, and if another condition is met, performs additional calculations and calls more routines.
- `validate_and_process_entity`: Checks entity coordinates against boundary limits and processes animation data, clearing a flag in the entity structure if certain conditions are met.
- `advance_animation_sequence`: Calls initialization routines on entities, processes animation frame counters, handles conditional frame updates based on timing values, and manages object positioning during animation sequences.
- `initialize_entity`: Sets up entity data by clearing a longword at offset 40 of a structure, then assigning values to offsets 28 and 24 based on conditions, and finally setting multiple fields in the entity structure.
- `frag_move_bchg_tst_beq_movea_clr_lea_br`: Short code fragment that copies the memory at an offset from a3 to d0, then flips bit 0 of d0, then tests d0, then branches if the last result was zero, then copies the memory at an offset from a5 to a0, then clears the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a3, then jumps to another point in the code.
- `initialize_spit_bug_entity`: Clears a longword at offset 36 of the entity pointed to by a5 plus 12, then sets up the Spit Bug entity in a3 by assigning data pointers at offsets 28 and 12, writing constants -1, 1, and 3 at word offsets 16, 18, and 20, storing the first byte from the data table as a word at offset 32, and calling another routine with the entity pointer and the second byte of the data table as arguments.
- `initialize_sprite_animation`: Initializes animation parameters for a sprite structure, setting frame counter to one, delay to -1, and loop count to three, then updates related data structures.
- `setup_sprite_animation`: Initializes animation parameters for a sprite structure, setting frame counter to one, delay to -1, and loop count to three, then updates related sprite fields.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_sprite_animation`: Handles sprite animation frame updates by decrementing a counter and calling animation functions when the counter reaches zero, updating position data based on animation state.
- `decrement_counter`: Decrements a word value at offset 18 of a structure and branches if the result is not zero.
- `compute_position_data`: Processes position coordinates from multiple structures, computes differences and sums, stores results at specific offsets in a target structure, and updates flags based on conditional logic.
- `compute_and_store_position_data`: Computes a value based on position data from two structures, stores the result at offset 38 of a third structure, and if flags in that structure are set, calls external routines with parameters extracted from the structure.
- `process_entity_animation`: Processes entity animation sequences by reading from data structures, updating position coordinates, handling animation states, and calling external routines with sprite data.
- `update_animation_position`: Updates animation position coordinates by adding a global offset to values from a structure, then stores the result at a specific memory location.
- `manage_sprite_sequence`: Manages sprite animation sequences by processing frame data, updating coordinates based on global values, and calling external routines for sprite handling.
- `process_animation_update`: Processes animation updates by adding a global offset to position values and storing the results in a target structure's memory location.
- `spawn_squeezy_enemy`: Allocates an entity descriptor, initializes sprite properties from a table, sets velocity and animation fields, then registers it with a spawn routine using a callback.
- `spawn_animate_squeezy_entity`: Allocates an entity descriptor, initializes its fields including animation table pointer and velocity values, then registers a callback routine with parameters derived from the input structure.
- `update_entity_position_2`: Creates a stack frame, loads a global byte value, compares it with a byte at offset 1 of a structure, and if equal, updates a global variable with a calculated value before branching to another location.
- `check_and_spawn_enemy`: Loads a pointer from a global variable, tests bit 7 of a byte at offset 7 of the structure, and if clear, calls an external routine to spawn an enemy entity before branching to another location.
- `spawn_enemy_with_fixed_identifier`: Loads an entity pointer from a global list using identifier 49114, calls a spawn routine to create a new entity of that type, then if bit 7 of the flags byte at offset 20 is set, clears it and frees associated resources through two external calls.
- `frag_link_jsr_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine, then copies 3 to a fixed memory address, then copies 10 to a fixed memory address, then removes the stack frame held in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `negate_negative_entries`: Iterates through a table of five pointers, and for each non-null entry walks the pointed-to structure in steps of eight words, negating any negative word value encountered.
- `update_sprite_animation`: Updates sprite animation state by checking bounds, updating counters, performing calculations with global variables, and calling rendering routines.
- `manage_sprite_animation`: Manages sprite animation state by checking bounds, updating counters, performing calculations with global variables, and calling rendering routines with computed parameters.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `load_encoded_data`: Loads a byte from a global variable, extends it to a word, uses it as an index to fetch a long value from a table, and stores that value in a local stack location.
- `xor_decode_bitmapped_data`: Reads pairs of 16-bit words from a source buffer pointed to by offset 4 of the parameter block, rotates each word right (or left if the shift amount is 8 or more) by a bit-shift value from offset 22, XORs the result into successive 32-bit locations in a destination buffer at offset 8, advancing the destination by a stride value from offset 12 after each word.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_link_cmpi_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then compares a fixed memory address with 65535, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_ext_asl_lea_tst_bne_bra`: Short code fragment that copies a fixed memory address to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_tst_beq_addq_move_jsr_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then tests the memory at a0, then branches if the last result was zero, then copies the memory at an offset from a5 to a0, then adds 8 to the memory at an offset from a5, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `call_two_subroutines_with_struct_fields`: Loads a pointer from offset 8 of the first argument, pushes the value at offset 8 of that structure and a pointer to its offset 24 on the stack, then calls another routine.
- `construct_sprite_entry`: Writes a 66-byte display list entry at a chip memory offset determined by a global index, populates tile indices and coordinates for three rows, and increments the global index.
- `write_display_list_entry`: Computes a tile count by rounding up a parameter divided by 8 and clearing bit 0, multiplies it by a stride value to get an offset, then writes a display-list entry into a circular buffer indexed by a global counter times 66.
- `update_sprite_data`: Calculates sprite coordinates and attributes based on input parameters, then stores the computed values into a global data structure.
- `frag_addq_movem_movea_rts`: Short code fragment that adds 1 to a fixed memory address, then restores saved registers from the stack, then copies the top of the stack to a5, then returns.
- `xor_decode_bitmapped_data_2`: Reads pairs of 16-bit words from a source buffer, rotates each word right or left based on a shift amount, XORs the result into successive 32-bit locations in a destination buffer, and advances the destination by a stride value after each pair.
- `handle_collision_coordinates`: Validates coordinate boundaries, performs arithmetic operations on position values, calculates multiplication results with global variables, and calls subroutines to process collision data.
- `load_and_call_two_subroutines`: Loads a pointer from offset 8 of the first argument, pushes the value at offset 8 of that structure and a pointer to its offset 24 on the stack, then calls a routine.
- `spawn_projectile`: Increments a global counter modulo 4, selects a slot in a table, allocates memory for a projectile structure, initializes its fields, and registers an animation callback with timing parameters.
- `update_enemy_state`: Processes enemy object state changes including collision detection and position updates based on boundary checks, then performs related visual and status modifications.
- `initialize_entity_2`: Initializes entity data by setting up pointers and values in multiple structures.
- `clear_flag_and_call`: Clears a flag bit in a structure, calls a routine with specific parameters, and sets another bit in a global structure before returning.
- `check_and_clear_flag`: Compares values from global variables with data at specific offsets in a structure, and if they match, clears a flag bit in that structure before calling other routines.
- `set_global_value_and_call`: Sets a global variable to ten, calls a routine with specific parameters, and then performs conditional flag clearing and another routine call based on a structure's flag bit.
- `initialize_and_call_routines`: Calls a routine twice with different parameters, sets a global variable to fifteen, and then performs conditional flag clearing and another routine call based on a structure's flag bit.
- `frag_pea_jsr_addq_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `update_hanger_flag`: Reads a flag bit from a structure, clears it if set, and calls a routine with data from the structure.
- `update_animation_counter`: Decrements a counter at offset 6 of a structure, and if it reaches zero, updates animation state and sprite data.
- `calculate_sprite_offset`: Calculates sprite offset values by reading from structure tables, performing arithmetic operations, and storing results in a target structure's position fields.
- `handle_sprite_animation`: Handles sprite animation by calling external routines with structure data, updating position coordinates based on global values, and managing animation flags.
- `update_position`: Updates position coordinates based on velocity values and adjusts related parameters.
- `frag_movea_subq_tst_bge_addq_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then subtracts 1 from the memory at an offset from a0, then tests d5, then branches if the comparison was greater or equal, then copies the memory at an offset from a5 to a0, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_sprite_velocity`: Updates sprite velocity by decrementing a counter, adding stored offset values to global coordinates, and calculating new position values for sprite rendering.
- `update_entity_coordinates`: Updates entity coordinates by adding global offset values to stored position data and writing the results back to memory locations.
- `update_animation_data`: Updates animation frame counter in a global variable, calculates offset into a table, and initializes multiple fields in a data structure at that offset including position, flags, and various parameters.
- `process_hanger_bit`: Increments a global animation frame counter, computes table index, initializes data structure fields with parameters from caller, and calls another routine to handle rendering or processing.
- `update_entity_velocity`: Calculates and updates entity velocity values based on position differences and collision detection results, then modifies movement parameters and stores updated coordinates.
- `update_entity_position`: Calculates and updates entity coordinates based on velocity values and collision detection results, then modifies movement parameters and status flags accordingly.
- `handle_entity_collision`: Performs collision detection calculations using coordinates from global variables and a parameter structure, updates velocity values based on collision results, and modifies flags in a structure pointed to by a5.
- `handle_collision_detection`: Performs collision detection calculations using coordinates from global variables and a parameter structure, updates velocity values based on comparison results, and sets flags in a data structure when conditions are met.
- `frag_move_ext_cmp_ble_cmpi_bge_addi_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0, then compares d5 with d0, then branches if the comparison was less or equal, then compares the memory at an offset from a2 with 1280, then branches if the comparison was greater or equal, then adds 96 to the memory at an offset from a2, then jumps to another point in the code.
- `adjust_velocity_bounds`: Adjusts a velocity value in a global variable by subtracting 96 if it exceeds -12800, then compares it with another value and adjusts a second velocity value based on threshold checks.
- `update_velocity_with_division`: Checks if a value exceeds a threshold, adjusts it by subtraction, performs signed division operations with fixed values, and adds the results to velocity fields in a structure.
- `update_hanger_data`: Updates hanger controller data by incrementing an animation frame counter, calculating table offsets, and initializing multiple structure fields with parameters from caller.
- `animate_hanger_controller`: Manages hanger controller animation by updating frame counters, calculating table offsets, and calling animation routines to update position and state data.
- `frag_movea_move_lsr_subi_clr_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then shifts d0 right by 1, then subtracts 1 from d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `wait_for_vertical_blank`: Reads vertical and horizontal beam position registers, combines them into a 16-bit value, and waits until the combined value is less than 2, effectively synchronizing with a specific vertical display position.
- `transform_sprite_vertices`: Processes sprite vertex data by reading offsets from linked structures, applying coordinate transformations with multipliers and shift factors, then writing transformed 32-bit coordinates as pairs of 16-bit words into an output buffer.
- `update_sprite_coordinates`: Iterates through sprite entries, calculates screen coordinates by combining a base value with entry offsets, and stores the results in a buffer.
- `compute_and_store_sprite_data`: Computes a row index from the second argument and combines the third through fifth arguments into a 16-bit word, then stores that word at different memory locations based on comparisons with specific addresses.
- `emit_sprite_rows`: Iterates through a table of 16-bit words, extracts three nibble fields from each word, and calls another routine with these extracted values plus the loop index.
- `initialize_and_process_sprite_entries`: Initializes eight word slots on the stack from a global variable, then processes sprite entries by multiplying values and calling a routine with the results, bounded by a count derived from a shift of a byte value.
- `conditionally_allocate_and_transform`: Tests bit 0 of a word at offset 11 in the caller's frame; if clear, returns immediately.
- `allocate_aligned_size_block`: Reads a word at offset 10 of the stack frame, adds 15, shifts right by 3, masks off the lowest bit to round up to an even multiple of 8, then calls a multiplication routine with that value and a constant of 2.
- `call_blitter_operation`: Reads a word from the stack frame, performs bit manipulation on it, passes the result along with another stack word as arguments to a routine at an absolute address, then pushes computed values and calls a local subroutine.
- `initialize_sprite_fields`: Stores a byte from the stack into offset 5 of a structure, computes a size word from another stack word with bit manipulation, stores it at offset 0, clears byte at offset 4, and stores another stack word at offset 2 before clearing eight longwords within successive slots.
- `frag_link_move_asr_subq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then shifts d0 right by 3, then copies d0 to a fixed memory address, then copies the memory at an offset from a5 to d0, then subtracts 7 from d0, then copies d0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `blit_character_glyphs`: Loops over a count from the third argument, reads characters from a buffer pointed to by the second argument, converts ASCII digits, uppercase letters, or lowercase letters into glyph indices, and performs character rendering operations.
- `frag_link_move_jsr_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `debug_call_with_fallback`: Saves registers d1 through d7 and a0 through a6, reads the return address from offset 4 of the stack into d0, restores the saved registers, then issues a supervisor call with function number zero in d1.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_two`: Saves all registers to the stack, executes a software interrupt with d1 set to 2, and restores all registers before returning.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_six`: Loads a value from the stack into d0, saves all registers, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `execute_trap_seven`: Loads a longword from offset 4 of the stack into a0, copies it to d0, saves registers d1 through d7 and a1 through a6, sets d1 to 7, executes a software trap, then restores all saved registers before returning.
- `process_memory_allocation`: Allocates memory using a routine, stores the result at a fixed offset in the stack frame, then processes a linked list of allocated structures by calling another routine with various parameters and updating pointers in the list.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies 4095 to a fixed memory address, then copies 333 to a fixed memory address, then jumps to another point in the code.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `execute_trap_zero`: Sets d1 to 8 and executes a software trap, then returns immediately.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `allocate_explosion_memory_pool`: Calls an allocation routine requesting 868 bytes with alignment attribute 65536 and stores the returned pointer into a global variable.
- `initialize_linked_list`: Reads a global pointer, stores the pointer's own value into offset 4 of the structure it points to (forming a self-referencing link), then loops 30 times calling a routine with incrementing addresses and the global pointer as arguments.
- `initialize_linked_list_backpointers`: Walks a circular linked list starting from a global pointer, calls an external function for each node, stores the returned value in the node's offset 8 field, and sets up back-pointers.
- `check_flag_and_call_trap`: Tests a global variable at offset 46270 for zero and returns immediately if it is zero.
- `check_and_call_linked_list`: Compares a pointer value with a global variable, returns zero if they match, otherwise pushes the pointer's value onto the stack, calls a routine at an absolute address, and cleans up four bytes of stack before returning.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `process_object_state`: Increments a counter in a structure, compares it with a limit from another structure, handles bit flag operations, calls multiple subroutines for animation and collision processing, and updates object position data.
- `copy_structure_fields`: Copies specific fields from a structure pointed to by a5 into another structure pointed to by a2, including pointers, flags, and coordinate differences.
- `perform_collision_check`: Processes two-dimensional collision boundaries by iterating through coordinate ranges, performing boundary checks on values from a structure, and calling routines to handle collision detection results.
- `frag_link_move_movea_add_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 1 to a fixed memory address, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to d0, then adds a fixed memory address to d0, then copies d0 to the memory at an offset from a0, then removes the stack frame held in a5, then returns.
- `update_object_state_2`: Updates object state flags and coordinates based on boundary checks and collision conditions, then calls related routines to handle position adjustments and status updates.
- `update_object_position`: Updates object position coordinates based on velocity, checks boundary conditions, and handles collision processing by calling related routines with structured data.
- `handle_object_collision_data`: Checks flags in a structure, performs calculations with coordinate values, calls subroutines to process collision data, and updates position fields in a target structure using global offset values.
- `spawn_animate_token_entity`: Increments a global counter masked with 5, uses it to select one of six slots in a table at a fixed address, copies two word parameters from the frame into offsets 38 and 40 of the slot, clears byte 32, sets self-pointer at offset 20, value 17 at offset 24, bytes 33 at offsets 55 and 56, and a global value at offset 44.
- `adjust_scroll_and_update_offset`: Reads a byte from a global variable, sign-extends it, multiplies by 80, adds 33 to get a target value, and updates scroll offset and related variables based on comparisons with another global value.
- `compute_centered_offset`: Computes a horizontal centering offset by calling another routine with a constant to get a digit count, subtracting it from 80, and right-shifting the result by 1.
- `render_text_lines`: Renders multiple text lines at centered positions by calling a rendering routine with different text pointers and numeric values, then performs bit manipulation and system calls on a global structure before returning.
- `frag_link_clr_bra_2`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `process_launch_satellite_2`: Increments a counter in a local variable, calculates an address using the counter value, and calls another routine with that address.
- `process_launch_satellite`: Increments a counter in a local variable, calculates an address using the counter value, and calls another routine with that address.
- `register_timed_callbacks`: Clears a byte in a global variable, then makes two calls through an external function pointer to register timed callbacks.
- `forward_arguments_and_format_string`: Pushes nine longword parameters from the caller's stack frame onto the stack, pushes a pointer to a data table at address a fixed address, calls a trap-seven execution routine with that pointer, discards the pushed arguments, then pushes the same table pointer again and calls a formatting routine before returning.
- `forward_arguments_and_format_string_2`: Pushes nine longword parameters from the caller's stack frame onto the stack, pushes a pointer to a data table at address a fixed address, calls a trap-seven execution routine with that pointer, discards the pushed arguments, then pushes the same table pointer again and calls a formatting routine before returning.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `toggle_dma_and_clear_slot`: Reads a longword from a structure, toggles bit 0, enables DMA if the result is non-zero, clears a byte in a table, and calls two other routines with a parameter.
- `clear_four_byte_table_entries`: Uses a local variable as an index to clear four successive bytes in a table starting at a fixed address, then clears a 16-bit word at another fixed address.
- `activate_slot_and_set_flag`: Reads a 16-bit index from a global variable, checks if the corresponding byte in a table is non-zero, and if so, uses the index to look up a pointer in another table and sets bit 0 of a specific offset in the structure that pointer references.
- `activate_audio_channel`: Finds a free audio channel index, stores that index in a table at a fixed address, enables DMA for that channel, and initializes various audio registers including volume, period, length, and left/right channel settings.
- `frag_link_pea_move_jsr_lea_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (3 times in a row), then copies a fixed memory address to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a5, then returns.
- `activate_audio_channel_with_params`: Pushes five arguments onto the stack: a global value from offset 53720, constants 400, 7126, 25, and 63, then calls a routine at offset 13956 to activate an audio channel with those parameters.
- `activate_audio_channel_with_defaults`: Pushes five arguments (decimal constants 29, 324, 5259, 328, and 63) along with a global variable value onto the stack and calls another routine to activate an audio channel with those parameters.
- `load_sound_effect_sample`: Allocates 65538 bytes via an allocation routine and stores the pointer through the output parameter at offset 12 of the frame; if allocation fails, prints a 'no memory' error message.
- `shift_and_store_values`: Initializes a local variable to 1, loops eight times shifting values right by one bit and storing them in a table, updating the index each iteration.
- `compute_scaled_table_offset`: Masks the low byte of an argument to three bits, doubles it, reads a 16-bit word from a table using that index, and if bit 3 is set, multiplies by 3 and arithmetic-shifts right by 1.
- `update_audio_parameters_2`: Updates audio channel parameters based on input data and writes values to hardware registers, including DMA control and audio output setting.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies a fixed memory address to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1000 to the memory at an offset from a0, then jumps to another point in the code.
- `set_audio_channel_parameters`: Loads a global value into a register, stores it at an offset in a structure, computes a pointer from another global variable, stores that pointer at an offset in the same structure, and sets a word value at another offset.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to a0, then copies a fixed memory address to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1000 to the memory at an offset from a0, then jumps to another point in the code.
- `set_audio_dma`: Writes a global variable's address to a structure field, then sets a DMA control word in another structure field, and finally branches to an audio update routine.
- `update_audio_parameters`: Updates audio channel parameters based on input data and writes values to hardware registers, including DMA control and audio output settings.
- `init_audio_channels`: Enables DMA audio, initializes three channel structures with sample data pointers and values of 50, then loops through them calling a playback routine for each active channel.
- `update_counter_and_divide`: Updates a global counter by incrementing it, performs signed division operations with fixed values, and stores intermediate results back to the counter.
- `register_panel_data_blocks`: Calls another routine four times with different combinations of source addresses and string pointers, passing no extra address argument in the first and last calls.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `copy_inverted_byte_columns`: Reads a 16-bit width from a global variable structure, computes a source row stride, then copies eight bytes from a source buffer to a destination buffer XORing each byte with 255.
- `render_repeated_sprite_columns`: Loops five times to compute sprite rendering parameters by performing signed division operations on table values, then calls a sprite drawing routine with computed source and destination pointers.
- `update_scroll_offset_with_timer`: Calls another routine with a pointer from a global variable and the constant 21, then updates a scroll offset based on timer values and global variables.
- `frag_link_jsr_pea_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `draw_status_panel_entry`: Looks up an entry index in a table of ten, then draws multiple text strings and values to the screen using a global graphics context.
- `draw_high_scores_today_panel`: Calls another routine to draw a single character at position 1, positions the cursor at column 140 row 58, prints a header string using a global graphics context pointer, then loops from index 0 to 8 calling another routine for each entry to draw one of nine high-score lines.
- `insert_into_sorted_priority_table`: Searches downward in a sorted table to find an insertion position for a value, shifts entries upward in both priority and data tables, calls another routine to process displaced entries, then stores the new value.
- `update_scroll_position_with_bounce`: Checks bit 7 of byte 7 in a global structure and compares word values from another global structure against scroll counters.
- `display_scrollable_high_score_entry`: Reads an entry index from the caller's argument via a table at a fixed address, subtracts 65 to get a character offset into a global text buffer, and displays three characters of that text on screen using drawing routines.
- `run_high_score_display_sequence`: Sets the DMACON register to disable DMA channels, then checks bit 7 of byte 7 in a global structure to choose between two scroll-position calculations stored into separate global words.
- `draw_sprite_with_relative_offset`: Reads an index from a parameter structure to look up a pointer in a table, computes relative screen coordinates by subtracting word values from the parameter's first two words, then calls a sprite placement routine with these computed values and additional parameters.
- `erase_bonus_score_display`: Looks up an entry in a table at a fixed address indexed by a word from offset 10 of the parameter frame, computes screen-coordinate differences by subtracting stored offsets, and calls another routine to erase the region.
- `initialize_linked_list_entries`: Walks a circular linked list starting from a global pointer for up to six iterations, calling another routine with each node and the global pointer as arguments, storing a counter at offset 18 of each node.
- `check_sprite_pool_availability`: Tests whether the head of a global linked list points back to itself, indicating an empty pool.
- `frag_link_move_jsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `store_word_pair_in_table`: Computes an offset into a global table from an index parameter, then stores the upper 16 bits of a value at one word position and the lower 16 bits at the adjacent word position, effectively splitting a 32-bit value across two consecutive words.
- `initialize_eight_linked_list_entries`: Stores an address into a global pointer, then loops eight times calling a helper routine with each index from 0 to 7 paired with a fixed data table address.
- `write_three_words_to_table_entry`: Masks an index parameter with 6, scales it, adds a base offset of 32 doubled, and uses the result as a byte offset into a global table.
- `compute_and_store_coordinates`: Processes coordinate values by extracting and combining components from a global table, performing arithmetic operations including shifts and additions, then stores the resulting word values at specific offsets in memory.
- `initialize_eight_entries_from_table`: Stores an address into a global pointer, then loops eight times calling a helper routine that stores word pairs into a global table.
- `frag_move_andi_rts`: Short code fragment that copies 8 to a fixed memory address, then masks a fixed memory address with 191, then returns.
- `frag_move_btst_beq_bsr_ror_eori_andi_rt`: Short code fragment that copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then copies a fixed memory address to d0, then calls another routine, then rotates d0 right by 1, then exclusive-ors 255 into d0, then masks d0 with 255, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_btst_beq_andi_rts`: Short code fragment that copies 65 to a fixed memory address, then copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then tests bit 3 of a fixed memory address, then branches if the last result was zero, then masks a fixed memory address with 191, then returns.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `process_collision_detection`: Iterates through a linked list structure to perform collision detection calculations between objects, using stored coordinates and dimensions to determine overlap conditions before calling a collision handler routine.
- `frag_movea_move_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_tst_bne_suba_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts d0 from a0, then copies a0 to d0, then subtracts 1 from d0, then returns.
- `initialize_global_buffer`: Clears a global buffer of 6009 bytes by writing zeros to each location, then initializes system pointers and calls supervisor functions for system configuration.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `frag_move_bra_2`: Short code fragment that copies 32767 to d0, then jumps to another point in the code.
- `append_string_with_length`: Advances a0 to the terminating zero of the string at the first argument, then copies bytes from the second string onto its end, limited by the count in d0.
- `format_string_to_global_buffer`: Stores a pointer from offset 8 of the parameter frame into a global variable, then calls a printf-style formatting routine with a callback and a value from offset 12 of the frame.
- `append_byte_to_buffer`: Stores a single byte argument into a global buffer at the current write position, then increments the global pointer by one to advance past the stored byte.
- `format_signed_integer_as_string`: Converts a signed 32-bit integer to its decimal string representation by repeatedly dividing and extracting digits from a lookup table, writing them back-to-front into a buffer.
- `parse_format_string`: Processes a format string to extract conversion specifiers and associated arguments, handling flags, width, and precision.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `perform_signed_division_2`: Performs signed 32-bit division by checking signs of inputs, negating values when necessary, calling another routine to calculate quotient and remainder, then combining results into a 32-bit value.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `perform_32bit_division`: Calculates the quotient and remainder of a 32-bit integer division using inputs in registers d0 and d1, returning the result in a concatenated 64-bit value.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.

### Phantom Fighter.adf bytes 870912-884224 (code never loaded by a reference run)

- `update_sprite_data_2`: Reads a word value from a memory location, subtracts 40 from it, and stores the result at an offset in another memory area.
- `check_and_call`: Checks if a parameter equals negative one and recursively calls itself with a value of one if the condition is true, otherwise it returns immediately.
- `call_function_1`: Executes a system trap with function code 1, preserving all general-purpose registers and the address register before and after the call.
- `call_function_2`: Executes a system trap with function code 2, preserving all general-purpose registers and the address register before and after the call.
- `call_function_3`: Executes a system trap with function code 3, preserving all general-purpose registers and the address register before and after the call.
- `call_function_4`: Executes a system trap with function code 4, preserving all general-purpose registers and the address register before and after the call.
- `call_function_5`: Executes a system trap with function code 5, preserving all general-purpose registers and the address register before and after the call.
- `call_function_6`: Executes a system trap with function code 6, preserving all general-purpose registers and the address register before and after the call.
- `call_function_7`: Executes a system trap with function code 7, preserving all general-purpose registers and the address register before and after the call.
- `manage_object_list_2`: Manages a linked list of objects by allocating memory, initializing object data, performing operations on object lists, and calling system routines.
- `manage_object_list`: Manages a linked list of objects by allocating memory, initializing object data, performing operations on object lists, and calling system routines for object management tasks.
- `check_pointer_equal`: Compares a pointer from a global variable with itself and returns zero if they are equal, otherwise calls a function with the pointer as argument.
- `call_function_with_params`: Pushes two parameters onto the stack and calls a function with those parameters.
- `update_animation_state`: Increments an animation counter and compares it with a frame limit, updating sprite positions and calling animation functions based on the comparison result.
- `initialize_explosion_data`: Copies animation and position data from a global structure to a target structure, sets flags and calls multiple graphics functions based on the data.
- `update_position_and_call_2`: Updates position coordinates based on animation state and boundary checks, handles frame counting, and calls graphics functions when certain conditions are met.
- `update_animation_and_position`: Updates animation state and position coordinates, handles frame counting and boundary checks, and calls graphics functions when certain conditions are met.
- `update_position_and_call`: Updates position data based on structure fields and calls another routine with specific parameters, then returns.
- `update_position_and_flags`: Calculates a position value, compares it with another value, updates a counter and flags based on the comparison result, then stores the updated value in a structure.
- `update_satellite_position`: Calculates a satellite position value based on input parameters, updates a counter and flags according to comparison results, then stores the updated value.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `set_dma_channel_and_call_functions`: Sets a DMA channel enable bit in a hardware register, clears a byte in a table, and calls two functions with a parameter.
- `toggle_flag_and_reset_counter`: Checks if a byte in a table is non-zero, sets a bit in another structure if so, then sets the table byte to one and clears a global counter.
- `initialize_audio_channel`: Initializes an audio channel by setting up DMA, clearing a counter, and configuring audio registers with values from a structure, then enables the DMA channel.
- `calculate_and_store_position`: Reads a value from a table based on a parameter, calls a function with that value, shifts the result, adds it to a global value, and stores the sum in a structure.
- `process_audio_command`: Reads audio commands from a buffer, updates audio hardware registers including volume, period, and length, and handles command-specific logic for sound playback.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a5 to a0, then copies a fixed memory address to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1000 to the memory at an offset from a0, then jumps to another point in the code.
- `audio_parameter_setup`: Sets up audio parameters by copying data from specific memory locations to addresses pointed to by a0 and a1, then stores a fixed value in a memory location and branches to another address.
- `frag_movea_move_bra_4`: Short code fragment that copies the memory at an offset from a5 to a0, then copies a fixed memory address to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1000 to the memory at an offset from a0, then jumps to another point in the code.
- `audio_dma_config`: Configures DMA channels for audio processing by copying data from specific memory locations to addresses pointed to by a0 and a1, then stores a fixed value in a memory location and branches to another address.
- `process_audio_command_2`: Handles audio command processing by managing DMA channels, updating sound parameters like volume and period, and controlling playback through multiple audio registers.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `copy_and_xor_bytes`: Copies bytes from one buffer to another with specific offsets, XORs each byte with 255 before storing it.
- `frag_link_jsr_pea_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then calls another routine, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `update_graphics_and_sound`: Updates graphics and sound parameters by calling functions with calculated addresses from tables, using a global variable and several constants.
- `update_score_counter`: Increments a global counter from zero up to nine, calling another routine with the counter value each time, and clears the counter before starting the loop.
- `sort_and_insert_value`: Sorts values in a table by comparing them with a given value and inserting the new value at the correct position while shifting other values.
- `update_and_call_functions`: Checks flags and compares values from global variables, updates counters and calls functions based on the comparison results.
- `manage_input_and_graphics`: Processes input flags to adjust a counter value, copies data between tables based on the counter, and manages DMA channel enabling during graphics updates.
- `update_event_queue`: Updates a linked list structure by incrementing a counter and calling a system routine with specific parameters.
- `update_sprite_coords`: Writes high and low words of a 32-bit value into specific offsets of a table based on an index, then returns.
- `frag_move_bra_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_movem_movea_sge_cmpa_bne_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a5, then sets the memory just below a6 (moving a6 down) if the comparison was greater or equal, then copies the memory at a5 to a5, then compares a5 with a fixed memory address, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `collision_detection`: Performs collision detection calculations using coordinates from multiple memory locations, compares results with thresholds, and calls another routine to handle the detected collisions before returning.
- `format_integer_string`: Formats integer values into string representations by converting numbers to character digits and handling negative values through subtraction operations.
