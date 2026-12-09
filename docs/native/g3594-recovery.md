# Game 3594 (Fallen Angel): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03594). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (954352 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 323 of 323 named (0 author symbols), 323 of 323 described (87 by rule, 218 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5085 of 5086 (99.98%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12457 of 12460 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 13037 |
| code | 46092 |
| data | 707811 |
| padding | 20 |
| unused | 187392 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Fallen Angel.adf:bootblock | 1 | 94 | 6 |
| logged disk load from Fallen Angel.adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel.adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel.adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel.adf boot-block load | 1 | 96 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2077 | 85 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9905 | 220 |

## Cases handled

- Fallen Angel/Fallen Angel.adf: custom-format (non-DOS) disk, 1385 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 1855 of the 3751 PCs the canonical run logged (3125510 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 190 64 KB pages each with >= 29491 distinct PCs executed, 3113112 of its 3125510 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Fallen Angel/Fallen Angel.adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- Fallen Angel/Fallen Angel.adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- Fallen Angel/Fallen Angel.adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- Fallen Angel/Fallen Angel.adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 432 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 4654 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 operand, 1 address
- Fallen Angel/Fallen Angel.adf: 4 logged loads cover 11264 bytes of the image
- Fallen Angel/Fallen Angel.adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- Fallen Angel/Fallen Angel.adf: blocks 2-1094 (bytes 1024-560640) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.77)
- Fallen Angel/Fallen Angel.adf: blocks 1097-1099 (bytes 561664-563200) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.88)
- Fallen Angel/Fallen Angel.adf: blocks 1101-1202 (bytes 563712-615936) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.82)
- Fallen Angel/Fallen Angel.adf: blocks 1204-1374 (bytes 616448-704000) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.11)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_device_fields` (bootblock): Initializes device structure fields with specific values and calls system functions to configure the device for I/O operations. Kind: trackdisk.device I/O check. Pass path: The routine calls exec_DoIO() with a trackdisk device request, likely checking for valid disk access or specific track/data patterns. If the check passes, it continues execution normally; if not, it may jump to a sabotage path or halt..
- `initialize_device` (bootblock): Sets up a device structure by allocating memory, initializing fields, and calling system functions to configure the device for I/O operations. Kind: trackdisk.device I/O check. Pass path: jsr -an address(a6) executes successfully, indicating valid trackdisk device access and proper initialization.

## Functions


### Fallen Angel.adf:bootblock

- `initialize_device_fields`: Initializes device structure fields with specific values and calls system functions to configure the device for I/O operations.
- `frag_move_beq_bsr_bra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `initialize_device`: Sets up a device structure by allocating memory, initializing fields, and calling system functions to configure the device for I/O operations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### logged disk load from Fallen Angel.adf boot-block load

- `rotate_and_store_bits`: Processes bit rotations in a register, stores resulting bytes through a pointer, and handles conditional operations based on bit values.
- `process_bit_shifts`: Processes bit shifts in a register, performs XOR operation with hardware color register, and returns the rotated value.
- `shift_and_process_bits`: Shifts bits in a register, processes a counter, and recursively calls another routine while handling conditional branches based on comparisons.

### logged disk load from Fallen Angel.adf boot-block load

- `rotate_and_store_bits`: Processes bit rotations in a register, stores resulting bytes through a pointer, and handles conditional operations based on bit values.
- `process_bit_shifts`: Processes bit shifts in a register, performs XOR operation with hardware color register, and returns the rotated value.
- `shift_and_process_bits`: Shifts bits in a register, processes a counter, and recursively calls another routine while handling conditional branches based on comparisons.

### logged disk load from Fallen Angel.adf boot-block load

- `rotate_and_store_bits`: Processes bit rotations in a register, stores resulting bytes through a pointer, and handles conditional operations based on bit values.
- `process_bit_shifts`: Processes bit shifts in a register, performs XOR operation with hardware color register, and returns the rotated value.
- `shift_and_process_bits`: Shifts bits in a register, processes a counter, and recursively calls another routine while handling conditional branches based on comparisons.

### logged disk load from Fallen Angel.adf boot-block load

- `rotate_and_store_bits`: Processes bit rotations in a register, stores resulting bytes through a pointer, and handles conditional operations based on bit values.
- `process_bit_shifts`: Processes bit shifts in a register, performs XOR operation with hardware color register, and returns the rotated value.
- `shift_and_process_bits`: Shifts bits in a register, processes a counter, and recursively calls another routine while handling conditional branches based on comparisons.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `calculate_aligned_size`: Calculates an aligned memory size by adding 15 to a value, shifting right by 3 bits, clearing the least significant bit, and passing the result to an indirect function call.
- `clear_array_elements`: Clears array elements by iterating through them with a loop that shifts a counter right by one bit and uses it as an index to clear words in memory.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `initialize_and_process`: Creates a stack frame, calls multiple routines with various parameters, processes array elements, and returns a calculated value.
- `process_linked_list_nodes`: Calls a routine with three arguments, then enters a loop that adds a value from a structure to a memory location pointed to by another structure member, incrementing a counter until it reaches a limit, and finally calls another routine.
- `process_queue_elements`: Processes queue elements by checking a condition, calling functions with parameters, and updating counters while maintaining a loop that continues until a comparison fails.
- `execute_trap_with_condition`: Executes a trap with specific parameters, checks a condition, and clears memory elements in a loop when the condition is met before returning.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_with_param`: Pushes a parameter from the stack, calls a trap, and returns.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt with d1 set to 4, and restores all registers before returning.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_six`: Loads a value from the stack into d0, saves all registers, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.
- `execute_trap_only`: Calls a trap with d1 set to 9.
- `load_halfword_and_trap`: Loads a 16-bit value from a local variable into d0 and calls a trap with d1 set to 10.
- `execute_trap_only_2`: Saves all registers to the stack, executes a software interrupt with d1 set to 11, and restores all registers before returning.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then removes the stack frame held in a5, then returns.
- `allocate_and_iterate`: Allocates memory, iterates through elements based on bit flags, calls routines with parameters, and updates data structure values.
- `iterate_and_call_with_alignment`: Sets up a stack frame, calculates an aligned memory size, and iterates through a data structure calling another routine with parameters while checking conditions.
- `initialize_entity_data`: Initializes entity data by calling a setup routine with specific parameters, storing the result in a global variable, and processing conditional logic based on the result before updating various structure fields.
- `process_linked_list_entries`: Loops over an array of pointers, processes each entry by calling routines with different parameters, and clears pointer references.
- `forward_nine_args_to_two_calls`: Sets up a stack frame, pushes nine longwords from offsets 8 through 40 of the frame onto the stack along with a pointer to global address 39446, then calls a routine at a fixed address.
- `allocate_and_call_with_string`: Sets up a stack frame, pushes the constant 2 onto the stack and calls an allocation routine, stores the returned pointer into a local variable, then pushes that pointer along with a parameter from the caller's frame and a string address, and calls another routine via bsr before restoring the stack.
- `update_counter_and_execute`: Updates a counter by adding one and calling functions with specific parameters, performs arithmetic operations on the counter, and executes a final function before returning.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `process_queue_elements_2`: Processes queue elements by checking a condition, calling functions with parameters, and updating counters while maintaining a loop that continues until a specific value is reached.
- `initialize_buffer_loop`: Initializes a character buffer at offset -5 from a5 with a space character, then enters a loop that continues until the buffer contains an asterisk character.
- `frag_move_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bsr_addq_ext_asl_movea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d1, then sign-extends d1, then shifts d1 left by 2, then copies the memory at an offset from a5 to a0, then copies an indexed entry from a0 to a1, then copies d0 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_sub_beq_bra`: Short code fragment that subtracts 35 from d0, then branches if the last result was zero, then subtracts 59 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_jsr_addq_moveq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then loads 1 into d0, then jumps to another point in the code.
- `parse_and_sum_characters`: Creates a local character array and initializes a counter at offset -12 from a5.
- `frag_subq_clr_bra`: Short code fragment that subtracts 2 from the memory at an offset from a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `accumulate_and_loop_3`: Accumulates character data values, performs conditional operations on bytes, and returns a calculated sum.
- `accumulate_and_loop_2`: Performs a loop that accumulates values from another routine into a word at offset -14 from a5, processing character data and updating counters based on comparisons.
- `accumulate_and_loop`: Performs a loop that accumulates values from another routine into a word at offset -14 from a5.
- `load_and_process_parq_files`: Loads and processes parq files by opening them, checking file headers for specific signatures, allocating memory, reading data structures, and calling routines to handle the loaded data while managing error conditions.
- `load_object_file`: Loads and validates object data from a file, processing different data types based on file headers and storing parsed information into a destination table.
- `validate_and_transfer`: Validates a plane identifier, calls error handling routine if invalid, and transfers buffered data with specific parameters.
- `handle_memory_operations`: Checks conditions on memory values pointed to by parameters, performs subtraction operations, and calls another routine with specific parameters.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `frag_link_jsr_tst_bne_moveq_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_jsr_tst_bne_moveq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra`: Short code fragment that calls another routine, then loads 1 into d0, then jumps to another point in the code.
- `setup_object_loading`: Sets up object file loading by preparing parameters and calling a validation routine, then handles error cases by displaying a message and returning zero if the operation fails.
- `frag_jsr_tst_bne_pea_addq_moveq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `allocate_and_initialize_entity`: Allocates memory for an entity structure, sets up initial values in the allocated structure, and calls setup routines with the structure address to initialize entity data.
- `initialize_entity_data_2`: Initializes entity data by setting specific values in a structure, calls a setup routine with the structure address, and processes results to determine return value based on success or failure of subsequent operations.
- `initialize_entity`: Initializes entity data by calling a setup routine with specific parameters, storing the result in a global variable, and processing conditions based on the result.
- `frag_movea_move_jsr_addq_pea_moveq_bra`: Short code fragment that copies a fixed memory address to a0, then copies the memory at a0 to the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then loads 1 into d0, then jumps to another point in the code.
- `frag_link_clr_bra`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `increment_animation_counter`: Increments a word value at a specific offset in a data structure, then performs a conditional branch based on comparing that value with a fixed constant.
- `update_animation_data_2`: Updates animation frame data by copying values from a source table into a global table based on indexed offsets, then increments counters and performs conditional jumps based on those counters.
- `update_animation_counter`: Increments an animation counter and updates a global table entry, then checks if the counter has reached a limit before continuing with the next iteration.
- `update_animation_data`: Updates animation-related data in a global table by reading values from another table based on counter indices, then increments counters and performs conditional updates until specific conditions are met.
- `increment_and_check_counter`: Increments a counter at a specific offset, loads its value into a register, performs a left shift operation, accesses a table at a fixed address using the shifted value as an index, compares the value at that location with a constant, and branches back to itself if the comparison fails.
- `copy_word_data`: Copies word values from a table into another structure with calculated offsets, updating counters and performing bit shifts before configuring a hardware register.
- `update_graphics_data_2`: Updates word values in a data structure at offset 56812 by performing bit shifts and calculations on data from another structure, with conditional branching based on comparison results.
- `update_graphics_data`: Updates word values in a data structure at offset 56812 by performing bit shifts and calculations on data from another structure.
- `frag_link_clr_bra_2`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `increment_and_check_counter_2`: Increments a word value at offset -2 relative to a5, loads the updated value into a register, shifts it left by one bit, uses the result as an index to access a table at a fixed address, compares the value at that table location with 384, and branches if they are not equal.
- `update_graphics_data_3`: Copies word values from a table at offset 39574 to another table at offset 30926 using calculated offsets based on values in the structure pointed to by a5, then updates those values and performs conditional operations on the data.
- `update_graphics_data_v2_2`: Updates word values in a data structure at offset 30926 by performing bit shifts and calculations on data from another structure, with conditional branching based on comparison results.
- `update_graphics_data_v2`: Updates word values in a data structure at offset 30926 by performing bit shifts and calculations on data from another structure.
- `frag_link_tst_beq_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests a fixed memory address, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `clear_global_variables`: Clears several global longword variables and calls a function that may perform additional initialization, then returns.
- `frag_jsr_tst_bne_pea_addq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_jsr_tst_bne_pea_addq_bra_2`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_jsr_tst_bne_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_jsr_tst_bne_bra`: Short code fragment that clears a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `load_angel_files`: Loads Angel.fx and Angel.pkt files using a file loading routine, then clears a word value at a specific offset in a5 before branching to another location.
- `copy_and_load_files`: Copies word values between memory regions based on an index counter, then calls multiple file loading routines to process different data files and handles error conditions by returning zero.
- `update_memory_region`: Transfers word values between memory regions based on an index counter, continues until reaching a limit, then calls a function and handles its result with conditional logic.
- `frag_move_clr_jsr_bra`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then copies 8 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `load_and_process_data`: Loads and processes various game data files including map and object files, updates global variables with loaded values, and calls multiple routines to handle file processing and memory management.
- `frag_link_pea_jsr_addq_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then calls another routine, then tests d0, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `setup_and_execute_audio`: Sets up a stack frame and calls multiple routines to handle audio processing, including preparing parameters for audio channel setup and updating global audio state variables before returning.
- `process_game_loop`: Iterates through a game loop counter, calling routines with varying parameters and updating global state based on bit tests.
- `initialize_game_object`: Initializes a game object structure with function pointers and clears related global variables, then performs conditional operations based on keyboard input and game state before returning.
- `update_global_offset_and_call`: Reads a value from a caller's stack frame, subtracts it from a global variable, adds the result to another global word, then calls a subroutine.
- `handle_special_case`: Reads a global variable and if it equals 25, enters a loop that continues reading the variable until it equals 25 again, then resets the variable to -1 before returning.
- `decrement_and_store_word`: Decrements a word value at a specific memory location using a pointer from the stack, loads a constant byte value into a register, then jumps to another routine with an invalid address calculation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_data_block`: Reads sprite data from a pointer loaded through the stack frame, extracts row count and size, loops over rows calling another routine to process each row using a lookup table.
- `swap_bytes_via_lookup_table`: Performs a nested loop that swaps pairs of bytes between two buffers using a byte-lookup table indexed by register a2.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_for_four_transfers`: Reads a parameter structure from the stack, computes a blitter size word by combining width and height fields, then sets BLTCON0, BLTCON1, BLTDMOD, and BLTDPTH registers.
- `configure_blitter_for_multiple_transfers`: Sets up blitter registers with specific values including BLTCON0, BLTCON1, BLTDMOD, BLTAMOD, BLTAFWM, and BLTALWM. It then performs multiple blitter operations by writing different source addresses from two parameter structures to BLTAPTH and BLTDPTH registers along with the computed size value.
- `compute_blitter_parameters`: Calculates horizontal clipping offsets between two bitmaps based on their widths and relative positions, then configures Agnus blitter registers with modulo values, first/last word masks, and control settings for a multi-pass copper-synchronized display operation.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 33792 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `set_dma_enable`: Writes a constant value to a global variable, which corresponds to enabling a DMA channel.
- `frag_move_andi_rts`: Short code fragment that copies 8 to a fixed memory address, then masks a fixed memory address with 191, then returns.
- `frag_move_rts`: Short code fragment that copies 136 to a fixed memory address, then returns.
- `read_keyboard_byte`: Reads a byte from the keyboard serial register when a key interrupt is pending, then performs a bit rotation and exclusive OR operation on the result before returning it.
- `frag_ori_moveq_dbra_andi_rts`: Short code fragment that merges 64 into a fixed memory address, then loads 100 into d1, then loops back while counting down d1, then masks a fixed memory address with 191, then returns.
- `process_linked_list_node`: Traverses a doubly linked list starting at a pointer in a register, processes each node by calling another routine, and updates pointers to remove the current node from the list.
- `patch_doubly_linked_list_pointers_2`: Updates the next pointer of a previous node and the previous pointer of a following node to skip over a target node, then clears the head pointer.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_pea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `get_next_linked_list_item`: Checks if a linked list is empty, calls another routine with a string parameter if it is, otherwise retrieves and returns the next item in the list.
- `update_linked_list_pointers`: Updates multiple pointers in a linked list structure by copying data between nodes and adjusting next and previous node references to maintain list integrity.
- `patch_doubly_linked_list_pointers`: Updates the next pointer of a previous node and the previous pointer of a following node to skip over a target node, then calls another routine with the target node's address.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `process_linked_list_item`: Retrieves an item from a linked list using a routine that checks for empty lists, and if the list is not empty, it calls another routine with a string parameter.
- `frag_move_bra`: Short code fragment that copies a2 to d0, then jumps to another point in the code.
- `handle_blitter_interrupt_request`: Checks for a specific interrupt flag in the hardware register, acknowledges pending interrupts by writing to another register, then calls a handler routine via global function pointers.
- `frag_movem_move_and_lea_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then masks d1 with d0, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `update_dma_and_coprocessor`: Increments a global counter, calls two functions for DMA processing, then writes a fixed set of addresses to coprocessor registers.
- `copy_and_swap_words`: Clears a bit in a global variable, then copies and swaps word values from a source buffer to multiple destination locations in memory using a loop structure.
- `frag_btst_beq_bsr_moveq_rts`: Short code fragment that tests bit 7 of d1, then branches if the last result was zero, then calls another routine, then loads 0 into d0, then returns.
- `toggle_global_flag_and_reset_fields`: Writes specific 16-bit values to structure offsets, checks a global flag variable, and based on its value either returns immediately or performs additional writes to reset certain fields.
- `process_dma_queue`: Increments a counter in a global variable, then iterates through a linked list structure calling function pointers stored at specific offsets when conditions are met, finally enabling DMA channels.
- `setup_coprocessor_and_update_counter`: Calculates an address offset using a global variable, writes to a coprocessor register, updates a global counter, and performs a loop that continues until a specific condition is met.
- `setup_coprocessor_and_update_counter_v2`: Calculates an address offset using a global variable, writes to a coprocessor register, updates a global counter, and returns without performing any loop operations.
- `frag_link_clr_bra_3`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `update_and_check_counter`: Increments a word value at a specific offset from a5, loads that value into a data register, shifts it left by one bit, then compares it with a fixed value at a calculated address.
- `copy_and_update_word_values`: Copies word values from a source buffer to multiple destination locations in memory using calculated offsets, then calls another routine to complete the operation.
- `process_and_update_word_array`: Processes an array of words through multiple nested loops, performing bit manipulation operations on values before storing updated results back to memory locations.
- `update_pattern_table`: Updates a pattern table by processing 16 rows and 16 columns of data, performing bit manipulation operations on values read from a parameter pointer and storing results back into the table.
- `frag_link_move_clr_bra`: Short code fragment that creates a stack frame in a5, then copies 32 to a fixed memory address, then clears the memory at an offset from a5, then jumps to another point in the code.
- `initialize_sprite_data`: Initializes sprite data by writing specific values to multiple hardware registers through calculated offsets, then increments a counter until it reaches a maximum value of eight.
- `start_audio_channel_via_dma`: Looks up an audio descriptor from a table indexed by a parameter, sets global state bytes, masks and restores INTENA and INTREQ, writes the descriptor fields to AUD0LCH, AUD0LEN, AUD0PER, and AUD0VOL registers, then enables DMA with bit 15 set in DMACON.
- `frag_link_move_or_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `wait_until_global_counter_reaches_target`: Reads a signed byte parameter from the stack frame, adds it to a global counter value, and enters a loop that repeatedly compares the global counter against the computed target, branching back until the counter is no longer less than the target.
- `update_pattern_data`: Processes 16-word pattern data by shifting bits in chunks of four, updates a global table with modified values, and iterates through a sequence of operations until reaching a specific marker value.
- `update_pattern_data_2`: Processes pattern data by shifting bits through multiple loops, updating values in a table based on comparisons, and calling another routine with a constant parameter before returning.
- `update_pattern_table_2`: Updates a pattern table by processing 16 rows and 16 columns of data, modifying values based on comparisons with another data source, then writes the results to a global table and calls another routine.
- `read_joystick_input`: Reads joystick input from a hardware register, performs bitwise operations to extract movement data, and maps the result to specific output values based on comparison conditions.
- `initialize_game_object_2`: Allocates memory for a game object structure, initializes various fields including pointers to data tables, sets multiple word and byte values in the structure, and updates global variables with specific constants before returning the initialized structure pointer.
- `update_game_state`: Updates various game state variables and handles conditional logic based on global flags and structure offsets, including sprite animation states and scrolling parameters.
- `update_animation_state_3`: Updates an animation state variable and related data based on a comparison between a global value and a register, then stores a table index.
- `frag_cmp_bne_tst_beq_clr_bra_move`: Short code fragment that compares d4 with 3, then branches if the last result was not zero, then tests the memory at an offset from a2, then branches if the last result was zero, then clears the memory at an offset from a2, then jumps to another point in the code, then copies 1 to the memory at an offset from a2, then jumps to another point in the code.
- `update_animation_state_4`: Compares a global variable with a register value and updates animation data based on the comparison result.
- `update_animation_state_5`: Compares a global variable with a register value and updates animation data based on the comparison result.
- `update_animation_state_6`: Checks if a register value equals 9 or 2, then compares it with a global variable.
- `update_animation_state`: Updates an animation state variable and related data based on a comparison between a global value and a register, then stores a table index and clears a flag byte.
- `update_linked_list_entries`: Iterates through up to eleven entries in a linked list, updating pointers and calling initialization routines for each entry, then performs cleanup and returns.
- `initialize_game_state`: Initializes various game state variables and performs linked list processing operations.
- `setup_display_elements`: Configures display elements based on a global variable index, calls different routines depending on the index value, and sets up sprite rendering parameters for visual elements.
- `allocate_linked_list_item`: Links a stack frame, saves registers, calls another routine to get a linked list item, checks if the result is null, and handles allocation failure by calling an error routine with a string parameter.
- `frag_move_bra_2`: Short code fragment that copies a2 to d0, then jumps to another point in the code.
- `update_object_list`: Iterates through up to 10 object list entries, initializes each entry, copies data from source objects, updates pointers and fields, and manages linked list structures.
- `update_parallax_layers`: Updates parallax scrolling layer positions and handles linked list operations for multiple layers, adjusting offsets and managing node pointers in a doubly-linked structure.
- `iterate_and_free_linked_nodes`: Loops over 11 entries indexed by a counter from 0 to 10, calling a deallocation routine twice per entry with size 14 on two separate global tables, then walks a linked list through a third table; for each node whose byte at offset 23 has bit 1 set it calls another routine with the value at offset 8 of that node before advancing to the next pointer.
- `validate_linked_list_item`: Checks if a linked list item exists and validates it, returning immediately if the item is not found.
- `setup_entity_structure`: Sets up an entity structure by initializing various pointer fields with specific addresses, clearing a memory location, and storing a code address in a field at offset 12 of the structure.
- `process_linked_list_entries_by_type`: Iterates over five linked lists indexed 4 through 8 from a pointer table, walking each list via next pointers; for indices 6 and 7 it checks bit 7 at offset 21 of a sub-structure and dispatches to one of two called routines based on a type word at offset 16, and for other entries calls a third routine with coordinates from offsets 18 and 20 plus a pointer from a global table.
- `process_linked_list_entries_with_bounds`: Iterates over linked lists within a specified range of indices, walking each list via next pointers; for indices 6 through 8 it checks bit 7 at offset 21 of a sub-structure and dispatches to one of two called routines based on a type word at offset 16, and for other entries calls a third routine with coordinates from offsets 18 and 20 plus a pointer from a global table.
- `call_and_store_result`: Calls another routine with predefined parameters, stores the returned value in a local stack location, and conditionally sets a return value based on whether the result is zero.
- `frag_move_jsr_addq_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_pea_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `update_structure_fields`: Calls another routine with fixed parameters, updates structure fields with values from the stack frame, and performs conditional operations to modify specific memory locations.
- `process_node_link`: Checks if a global variable is non-zero, and if so, recursively calls itself with the same value, then calls another routine with the value and a constant 14.
- `check_and_handle_mover`: Checks if a global variable is non-zero, and if so, retrieves and returns the next item in the linked list; otherwise it calls another routine with a string parameter and returns zero.
- `frag_tst_beq_move_jsr_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_pea_addq_bsr_bra`: Short code fragment that copies a2 to a fixed memory address, then pushes the address of a fixed memory address onto the stack, then copies a2 to d0, then adds 8 to d0, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies a2 to d0, then jumps to another point in the code.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_entity_with_animation`: Initializes an entity structure with animation-related data by calling setup routines, storing addresses in pointer fields, updating various memory locations with predefined values, and setting specific flags based on a global variable.
- `initialize_structure_fields`: Initializes various fields of a structure with predefined values, including word-sized and byte-sized data, and sets specific memory locations based on global variables and input parameters.
- `update_entity_animation_state`: Updates animation state variables based on comparison conditions, modifies linked list pointers, and handles animation frame transitions by updating position values and status flags in a structure.
- `initialize_knife_entity`: Initializes a knife entity structure by calling setup routines, storing addresses in pointer fields, updating various memory locations with predefined values, and setting specific flags based on a global variable.
- `process_entity_and_sub_entity`: Reads an entity pointer from offset 8 of the stack frame into a2, then reads a sub-pointer from offset 16 of that entity into a3; it calls another routine with the sub-pointer, then calls a library routine at a fixed address with the entity pointer.
- `update_movement_parameters`: Updates movement-related parameters in a structure based on comparison conditions, modifies acceleration and position values, and adjusts velocity components according to calculated differences.
- `initialize_bullet_entity`: Initializes a bullet entity structure by calling setup routines, storing addresses in pointer fields, updating various memory locations with predefined values, and setting specific flags based on a global variable.
- `process_entity_and_sub_entity_2`: Reads an entity pointer from the stack frame, retrieves a sub-pointer from that entity, calls another routine with the sub-pointer, and then calls a library routine with the original entity pointer.
- `update_sprite_position`: Updates sprite horizontal position based on global variable and screen dimensions, then configures sprite rendering parameters and state transitions depending on current sprite type and counter values.
- `copy_memory_blocks`: Copies memory blocks from one location to another using a loop that processes data in chunks, with specific offsets and counts for each memory operation.
- `setup_entity_structure_2`: Initializes an entity structure by setting up various pointer fields, clearing memory locations, configuring animation parameters, and updating linked list pointers for object management.
- `invoke_two_methods_on_object`: Loads an object pointer from offset 8 of the stack frame into a2, pushes the longword at offset 16 of that object onto the stack and calls a subroutine via bsr, then pushes the object pointer again and calls another routine via jsr to an absolute address, restoring the stack between calls.
- `update_position_and_status_2`: Updates a position value and status flag based on comparisons with a global variable, then stores the updated position to another structure; modifies acceleration and velocity values in response to game state conditions.
- `update_animation_frame_2`: Updates animation frame values based on comparison conditions, modifies position and status flags in a structure, and adjusts acceleration and velocity values in response to game state conditions.
- `frag_cmp_bne_lea_move_bra`: Short code fragment that compares d4 with 1, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then copies 17 to the memory at an offset from a2, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `update_position_and_status`: Updates a position value and status flag based on comparisons with a global variable, then stores the updated position to another structure.
- `update_game_state_and_graphics`: Updates game state variables based on comparison conditions, manages animation frames by calling a handler routine, and modifies structure fields related to graphics and timing.
- `set_collision_flags`: Compares position values between two structures, sets specific bits in a global variable based on distance conditions, and performs conditional operations to determine collision states.
- `handle_sprite_collision`: Processes collision states for a sprite based on its type and position relative to another object, updating flags and triggering audio effects when specific conditions are met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a3, then jumps to another point in the code.
- `update_sprite_position_2`: Loads a fixed address into a register and stores it at an offset in another structure, then performs multiple conditional comparisons between word values from two structures to determine position adjustments.
- `check_enemy_condition`: Tests a byte value at offset 45 of a structure in a2 and branches to different locations based on the result.
- `validate_enemy_state_2`: Tests a byte value at offset 45 of a structure in a2 and branches to different locations based on the result.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `process_enemy_collision_2`: Tests a byte value at offset 45 of a structure in a2 and branches to different locations based on the result.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `handle_sprite_collision_2`: Tests a byte value at offset 45 of a structure in a2 and branches to different locations based on the result.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `process_enemy_collision`: Tests various conditions related to enemy state and position, then calls other routines to handle collision detection and audio playback based on the results of those tests.
- `update_enemy_animation`: Updates enemy animation state based on current frame and triggers audio playback when specific conditions are met, modifying sprite pointers and frame counters accordingly.
- `validate_enemy_state`: Compares specific word values from a structure with fixed constants and branches to different locations based on equality conditions.
- `frag_moveq_move_asl_lea_sub_bra`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then subtracts d1 from the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_sub_bra_2`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then subtracts d1 from the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_sub_bra_3`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then subtracts d1 from the memory at an offset from a2, then jumps to another point in the code.
- `update_health_subtract`: Subtracts a byte value from a health counter at offset 44 of a structure, then conditionally updates the structure's animation and position data based on the result.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `update_animation_frame_4`: Updates animation frame data by setting a specific byte value, increments a global counter, and calls a blitter routine to process animation updates.
- `frag_move_addi_bra`: Short code fragment that copies 12 to the memory at an offset from a2, then adds 100 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies 12 to the memory at an offset from a2, then adds 200 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addi_bra_3`: Short code fragment that copies 12 to the memory at an offset from a2, then adds 300 to a fixed memory address, then jumps to another point in the code.
- `update_animation_frame_3`: Updates animation frame data by setting a specific byte value, increments a global counter, and calls a blitter routine to process animation frames with calculated parameters.
- `update_enemy_state`: Updates the state of an enemy object, modifying its position and animation frame based on a decrementing counter, and triggers specific actions when the counter reaches zero.
- `check_collision`: Performs collision detection calculations between two structures using coordinate offsets and compares results to determine a return value indicating collision state.
- `format_and_execute`: Pushes a formatted string onto the stack, calls a formatting routine with that string as the format specifier, and then calls another routine with the result.
- `update_animation_frame`: Increments a frame counter and processes animation data for up to eight frames, updating a global variable with values from a lookup table based on the current frame index.
- `process_animation_frames`: Iterates through six animation frames, calculates parameters for each frame based on a lookup table, and calls a blitter routine with those parameters.
- `frag_link_movem_movea_subq_move_ext`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then subtracts 1 from a fixed memory address, then copies a fixed memory address to d0, then sign-extends d0.
- `update_and_process_frames`: Processes three animation frames by calculating blitter parameters, updating a global counter, and decrementing another global variable if it's positive.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `update_input_buffer`: Processes input data by updating a buffer with character values from a lookup table, managing a counter and handling joystick/fire button states through a loop that continues until a specific condition is met.
- `handle_game_input`: Processes input from joystick and mouse devices by reading CIA registers, handles different input states through conditional branches, and manages game state based on input conditions.
- `process_pixel_data`: Processes pixel data through a lookup table using indexed offsets, making two sequential calls to another routine with calculated parameters before incrementing a counter and looping until completion.
- `process_pixel_data_2`: Processes pixel data from a source buffer using offsets and parameters from the routine's context, then calls a blitter configuration routine for each processed element.
- `frag_link_movem_move_movea_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d4, then copies the memory at an offset from a5 to a2, then copies the memory at an offset from a5 to d5, then loads 0 into d6, then jumps to another point in the code.
- `update_sprite_attributes`: Updates sprite attribute bytes in a global table by reading from a source buffer, performing calculations based on coordinates and dimensions, and calling a blitter configuration routine twice per iteration.
- `modify_sprite_state`: Temporarily modifies sprite state bytes in a global table, performs blitter operations using calculated parameters, and restores the original state bytes after each operation.
- `configure_multiple_blitter_transfers`: Sets up multiple blitter transfers by configuring various parameters for different screen regions, then calls routines to perform the actual blitter operations with calculated offsets and sizes.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `render_background_pattern`: Processes background pattern data by iterating through multiple configuration loops, updating pattern tables with shifted bit values, and invoking blitter setup routines for screen rendering.
- `execute_sequence_based_on_counter`: Uses a global byte counter to determine which sequence of operations to execute, calling different routines based on the counter's value and then decrementing it.
- `copy_pattern_data`: Copies 16 words of pattern data from a source table to a destination table, then calls another routine with specific parameters for each word.
- `process_pattern_table`: Processes pattern table data by copying 16 words between tables, then iterates through a loop calling routines with varying parameters until reaching a counter limit.
- `update_display_buffers`: Updates display buffers by copying pattern data, calls multiple routines with different parameters, and performs a final routine call with specific arguments before returning.
- `apply_scaling_factor`: Applies a scaling factor to a value from a lookup table and adds it to a global variable, storing the result at an offset in a structure.
- `initialize_lookup_tables`: Initializes multiple lookup tables by shifting values from previous entries and performing mathematical operations with constants.
- `process_audio_data`: Reads audio data from a table, updates a counter, and configures DMA channel parameters based on the data read.
- `setup_audio_channel`: Initializes audio channel parameters by loading a global value to a memory location, setting a fixed word value, and copying a memory address from a global table.
- `configure_audio_channel_2`: Configures audio channel settings including volume, period, length, and buffer address based on input data, then enables DMA for the channel.
- `update_audio_settings`: Updates audio channel parameters by writing a global variable value to a memory offset, setting a fixed word value at another offset, and copying a memory address from a global table to a different offset.
- `setup_audio_parameters`: Initializes audio channel parameters by loading a global value to a memory location, setting a fixed word value, and copying a memory address from a global table.
- `configure_audio_settings`: Configures audio channel settings including volume, period, length, and buffer address based on input data, then enables DMA for the channel.
- `update_audio_period`: Loads a global variable, writes a word value to offset 30 of the structure in a0, then loads another global variable and writes half its value to offset 24 of the structure in a0.
- `setup_audio_buffer`: Configures audio channel buffer settings by loading a global value to a memory location, setting a fixed word value, and copying a memory address from a global table.
- `initialize_audio_dma`: Sets up audio DMA parameters by loading a global value to a memory location, setting a fixed word value, and copying a memory address from a global table.
- `setup_audio_channel_2`: Configures audio channel parameters by loading values from global memory locations and storing them at specific offsets within a structure, then branches to an exit label.
- `configure_audio_channel`: Configures audio channel parameters including volume, period, length, and buffer address based on input data, then enables DMA for the channel.
- `initialize_dma_channels`: Sets up DMA channel parameters by writing specific values to hardware control registers and initializes data structures in memory.
- `initialize_audio_parameters`: Initializes audio DMA channel parameters by setting up pointers to various data structures and calculating memory addresses based on a counter value.
- `update_animation_state_2`: Updates animation position and state variables based on a table lookup, modifies linked list pointers, and handles animation frame transitions.
- `setup_object_parameters`: Configures various object properties by reading from global variables, performing arithmetic operations on values fetched from tables, and writing results to structure fields at specific offsets.
- `set_structure_fields`: Sets specific fields in a structure including a byte value, a word value, and pointers to fixed memory addresses.
- `set_structure_fields_2`: Sets specific fields in a structure including a byte value, a word value, and pointers to fixed memory addresses with different constants.
- `set_structure_fields_3`: Sets specific fields in a structure including a byte value, a word value, and pointers to fixed memory addresses with yet another set of constants.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_tst_beq_subq_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `check_and_update_pointer`: Reads a global word variable, compares it to two, and if equal, writes a specific address into a structure field at offset 28.
- `process_audio_update`: Processes audio updates by checking global variables, updating channel parameters, calling other routines based on conditions, and modifying memory locations related to audio state.
- `update_activation_state`: Updates an activation flag and clears a status byte in a structure based on comparisons with a global variable.
- `process_collision_response`: Reads collision parameters from two structures and updates global variables based on their values, then performs conditional operations including calling another routine with specific parameters and modifying status bits in a global variable.
- `frag_move_bra_3`: Short code fragment that copies 3 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `process_collision_detection`: Performs collision detection calculations between two structures using coordinate offsets, compares results to determine return value, and updates game state flags based on collision outcomes.
- `update_enemy_animation_2`: Updates enemy object animation state based on a global variable and enemy type, modifying animation frame pointers and state flags accordingly.
- `update_animation_state_7`: Updates animation state based on a countdown timer, modifies frame pointers and control flags, and manages state transitions between different animation phases.
- `update_audio_state`: Loads a word value from offset 32 of a structure, branches based on its value, stores a fixed address at offset 28 of the structure, and returns a zero value.
- `frag_link_move_movea_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then loads 0 into d0, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `check_and_execute_audio`: Compares a byte value at offset 42 of a structure with seven, clears a stack location and calls a routine when they match, then compares the same byte with twelve and updates global variables.
- `process_audio_request`: Calls a routine with a parameter, then checks if the returned value is zero, loads a fixed address into a0 and stores it at offset 28 of a structure when the condition is met.
- `load_and_store_address`: Loads a fixed memory address into a0, stores it at an offset in a2, clears a global word variable, then branches to another routine.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_ble_lea_move_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was not zero, then compares the memory at an offset from a2 with 200, then branches if the comparison was less or equal, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_tst_bne_cmpi_bge_lea_move_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then compares the memory at an offset from a2 with 120, then branches if the comparison was greater or equal, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_lea_move_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_beq_lea_move_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then tests d0, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_btst_beq_lea_move_clr_bra`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then clears a fixed memory address, then jumps to another point in the code.
- `store_fixed_address`: Stores one of two fixed addresses in a structure and then returns immediately without further processing.
- `frag_link_move_movea_moveq_bra_2`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then loads 0 into d0, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `check_audio_condition`: Tests a global variable's value and branches based on the comparison result, then updates two global variables before branching to another location.
- `save_pointer_and_branch`: Saves a pointer from a2 onto the stack, calls a routine, then stores a fixed address into a structure at offset 28 if the called routine returns zero.
- `load_and_store_address_2`: Loads a fixed memory address into a0, stores it at an offset in a2, sets a global word variable to one, then branches to another routine.
- `frag_btst_beq_move_lea_bra`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then copies 2 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_lea_move_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `push_and_call`: Pushes a word value onto the stack, calls a routine, adjusts the stack pointer, and conditionally branches based on the returned value.
- `check_and_store_pointer`: Tests conditions based on values at specific offsets of a2, and if the conditions are met, stores a memory address into another offset of a2.
- `frag_tst_bne_cmpi_bge_lea_move_bra_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then compares the memory at an offset from a2 with 80, then branches if the comparison was greater or equal, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_lea_move_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_jsr_addq_btst_beq_lea_bra`: Short code fragment that copies a2 to the stack, then calls another routine, then adds 4 to a7, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a2, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `initialize_global_pointer`: Initializes a global pointer with a fixed memory address and then performs a series of conditional operations based on a counter value.
- `configure_blitter_parameters`: Loads values from global variables, calculates blitter parameters based on these values, calls a routine with calculated parameters, and updates global variables based on comparison results.
- `process_parallax_scrolling`: Processes parallax scrolling by setting up multiple blitter operations with different parameters based on a counter value, then calls routines to update layer positions and handle linked list operations.
- `process_scrolling_with_conditions`: Processes scrolling operations with conditional logic that updates a counter based on comparison results, then performs multiple blitter operations with varying parameters for different screen regions.
- `update_scroll_offset`: Updates a scroll offset value in a global structure based on conditional logic, then performs multiple calls to another routine with varying parameters derived from the offset and a table lookup.
- `update_destination_selection`: Processes joystick input to adjust a selected destination index, updating visual display elements accordingly, and writes the final selection to a global variable before returning.
- `update_parallax_scrolling`: Updates parallax scrolling layer positions by calculating offsets based on global variables and table lookups, then configures blitter parameters and coprocessor registers for rendering.
- `update_scrolling_positions`: Calculates and updates scrolling offsets for multiple layers based on a global variable, then performs a series of operations including blitter parameter setup and coprocessor register updates.
- `clear_memory_and_call`: Clears a block of memory, sets up system variables, and calls a supervisor function if a specific bit is set in the system status register.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `copy_limited_string_with_pad`: Copies bytes from a source pointer to a destination pointer for a given count, stopping on a zero byte, and fills any remaining space with zero bytes.
- `format_and_null_terminate`: Stores the first argument pointer into a global variable, then calls a formatting routine with that pointer as the format string and the second argument as data.
- `store_byte_and_advance_pointer`: Stores the low byte of a local variable into a buffer pointed to by a global pointer, then increments that global pointer by one.
- `process_number_with_buffer`: Processes a number using a buffer, performs division operations, and stores results in the buffer while handling negative values and flags.
- `parse_format_string`: Processes a format string to extract conversion specifiers and associated arguments, handling flags, field widths, and precision values while managing argument pointers.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `perform_signed_division_2`: Performs signed integer division by checking signs of inputs, calling another routine for calculation, and combining results into a 32-bit value.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `perform_32bit_division`: Calculates the quotient and remainder of a 32-bit integer division using inputs in registers d0 and d1, returning the result in a concatenated 64-bit value.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
