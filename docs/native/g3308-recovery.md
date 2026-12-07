# Game 3308 (dan wilder (1994)(mirage)(pl)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03308). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1804240 top-level bytes in 79 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 181 of 181 named (0 author symbols), 181 of 181 described (48 by rule, 126 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 921 of 921 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 18064 bytes, 15 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12642 of 12642 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1436705 |
| code | 45764 |
| data | 151454 |
| padding | 20301 |
| unused | 150016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:g3 | 1 | 10552 | 107 |
| Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:HDInstall | 1 | 813 | 23 |
| Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 325 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:lib (raw code file, load address unknown) | 1 | 16 | 0 |
| Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:PTPL (raw code file, load address unknown) | 1 | 922 | 15 |

## Cases handled

- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- dan wilder (1994)(mirage)(pl)(disk 1 of 2)/Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:lib: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- dan wilder (1994)(mirage)(pl)(disk 1 of 2)/Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:PTPL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- dan wilder (1994)(mirage)(pl)(disk 2 of 2)/Dan Wilder (1994)(Mirage)(Pl)(Disk 2 of 2).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 1 never-loaded region(s), 12788 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `setup_interrupt_handlers` (runtime segment an address): Checks for specific hardware flags, calls a library function to set up interrupt vectors, configures custom hardware registers with interrupt settings, and returns the updated interrupt enable value. Kind: Disk Hardware Check. Pass path: The routine sets up interrupt handlers and enables specific interrupts (CUSTOM_INTENA = uVar1), indicating a check on disk hardware or track integrity. The use of CIAB_PRB and CIAB_ICR suggests a hardware-based verification, likely a track .

## Functions


### Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:g3

- `initialize_game_resources`: Allocates memory for game structures and initializes pointers to system resources including task information, message ports, and library connections.
- `cleanup_resources`: Closes file handles, frees memory blocks, closes library connections, and replies to messages before returning.
- `setup_stack_frames`: Allocates and initializes multiple stack frames with specific memory sizes and zero values, then calls another routine and returns a result.
- `frag_link_lea_move_clr`: Short code fragment that creates a stack frame in a5, then loads the address of the memory at an offset from a7 into a7, then copies a7 to the memory at an offset from a5, then clears the top of the stack, then copies an address to the stack, then clears the stack.
- `frag_moveq_move_lea_bra`: Short code fragment that loads 255 into d0, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the stack, then loads the address of a location in the code into a0, then copies a0 to d0, then jumps to another point in the code.
- `initialize_game_state_2`: Sets up game state variables including timers, view parameters, and memory allocations by calling a initialization routine with specific parameters.
- `initialize_game_state`: Initializes various game state variables including timers, view parameters, and memory allocations.
- `update_and_process`: Updates a global timer value by incrementing it with 500, stores the result in a memory location, then calls another routine with the updated timer value as parameter.
- `format_and_write_string`: Formats a string using a template and writes it to a file handle stored in a global variable, then advances a pointer through a buffer until it reaches the end marker.
- `process_data_sequence`: Writes data to a memory location, processes a sequence of bytes, and stores results at calculated offsets in a table.
- `iterate_and_process`: Iterates through data, calls functions with incrementing parameters, and performs bit shifting operations on returned values.
- `process_data_loop`: Processes data in a loop, performing bit shifting operations and comparisons on values from memory, updating a maximum value when conditions are met, and calling multiple subroutines with calculated parameters.
- `iterate_and_update_values`: Initializes a counter, calls subroutines with incrementing parameters, processes returned values through bit shifting operations, and updates a maximum value while maintaining loop control.
- `update_and_compare`: Updates a counter value by adding eight to it, calls a subroutine with the updated value, and continues looping while checking for specific conditions before returning a result.
- `process_data_with_iteration`: Iterates through data, calls functions with incrementing parameters, and performs bit shifting operations on returned values.
- `update_view_parameters`: Updates view parameters in graphics structures, performs calculations on coordinates, and calls graphics library functions to initialize and load views when the current view differs from a stored value.
- `render_and_sync`: Processes graphics rendering commands and synchronizes with vertical blank interrupts using hardware DMA control, updating multiple global variables during the loop execution.
- `update_timer_and_dispatch_2`: Sets up timer values, performs arithmetic operations on stored data, calls multiple subroutines with computed parameters, and manages a loop counter that controls execution flow.
- `frag_link_move_divs_swap_ext_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a5 to d1, then divides d0 by d1 (signed), then swaps the halves of d0, then sign-extends d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `process_input_and_animation`: Processes input and animation data by updating counters, handling conditional logic based on comparison results, and managing state variables through multiple subroutine calls.
- `initialize_view_data`: Initializes view-related data structures and sets up timer values for dispatching.
- `update_game_state_3`: Updates a global state variable and manages conditional logic based on comparison results, while handling animation and input processing.
- `process_game_state`: Updates a global state variable and manages conditional logic based on comparison results, while handling animation and input processing through multiple subroutine calls.
- `handle_animation_logic`: Processes animation state changes based on comparison results and updates counters.
- `initialize_game_view`: Initializes game view parameters by setting up coordinates and calling graphics routines with specific values, then performs cleanup and system calls before returning.
- `initialize_graphics_view`: Sets up graphics view parameters by calling routines with specific coordinate and dimension values, initializes multiple graphical elements with calculated offsets, and manages timer-based dispatch operations.
- `call_with_parameters`: Loads a value from memory, adds a constant to it, then calls another routine with two parameters and returns zero.
- `manage_game_loop`: Controls game loop execution by decrementing a counter and calling hardware or system routines.
- `execute_repeated_operations`: Executes a loop of function calls based on a counter, updates values in memory, and returns zero when complete.
- `update_animation_counter`: Increments an animation frame counter and compares it with a maximum value, returning a specific code based on the comparison result.
- `process_game_input_2`: Handles game input processing by reading input state, updating internal counters and flags, managing conditional execution paths, and calling graphics routines based on input conditions.
- `process_input_state_3`: Reads input state from a global structure, updates internal counters and flags based on input values, and manages conditional execution paths.
- `process_file_operations_3`: Handles file locking, information retrieval, and reading operations while managing counters and conditional logic based on file size and a global variable.
- `compare_and_update_values`: Compares values from two memory locations, performs arithmetic operations, and updates a result flag based on comparison outcomes.
- `process_file_operations_2`: Processes file locking, information retrieval, and reading operations while managing counters and conditional logic based on file size and a global variable.
- `process_file_operations`: Processes file locking, information retrieval, and reading operations while managing counters and conditional logic based on file size and global state.
- `process_save_data`: Processes save file data by iterating through specific offsets, reading values, and updating internal counters and state variables based on file contents.
- `load_save_file`: Loads and processes save file data by locking, opening, and reading specific offsets from a file, then updates internal counters and state variables based on read values.
- `update_frame_counter`: Increments a frame counter stored at offset -4 relative to a5, then calls a global function pointer table entry 8 times.
- `update_game_state`: Processes game state updates based on input parameters, modifies global variables, and manages conditional execution paths.
- `frag_link_moveq_move`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then loads 20 into d0, then copies d0 to the memory at an offset from a5.
- `update_animation_state`: Updates animation state based on input conditions and manages frame counters, then calls rendering routines depending on the current state.
- `frag_bra_moveq_move_unlk_rts`: Short code fragment that jumps to another point in the code, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `handle_input_and_update_state`: Processes input events, executes conditional operations based on state flags, and updates memory locations with incremented values.
- `frag_link_moveq_move_2`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then loads 20 into d0, then copies d0 to the memory at an offset from a5.
- `update_animation_state_2`: Updates animation state based on conditional checks involving global counters and flags, modifying internal state variables and calling handler routines.
- `handle_input_state`: Processes input state changes and manages game flow based on input conditions, updating internal counters and calling graphics routines.
- `wait_and_call`: Waits for a condition from a library call to become true, then calls another library routine and returns zero.
- `update_character_state`: Updates character state based on input conditions and manages animation frame pointers, while handling timer-based transitions and rendering calls.
- `frag_bra_move_cmpi_seq_ext_tst_beq`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a5 to d0, then compares d0 with 65533, then sets d0 if the last result was zero, then sign-extends d0 (2 times in a row), then tests d0, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `update_timer_and_state`: Updates a timer value at offset -40 relative to a5, checks against specific constants, and modifies state based on comparison results.
- `update_game_state_4`: Updates position values and a counter based on comparisons with global variables, performs conditional operations including multiplication, and writes computed results to global memory locations.
- `update_game_state_2`: Updates timer values and dispatches game events based on conditional checks, while managing global variables and calling handler routines.
- `initialize_graphics_data_2`: Initializes multiple graphics-related data structures by calling another routine with various parameters and storing the results at specific offsets in a global structure.
- `update_game_state_5`: Processes input state conditions based on two global variables, updates a counter in memory, and calls graphics functions to render view parallax effects.
- `process_input_state_2`: Processes input state conditions based on two global variables, updates a counter in memory, and calls graphics functions to render view parameters.
- `process_game_input`: Processes game input state conditions based on two global variables, updates a counter in memory, and calls graphics functions to render view parameters.
- `process_input_state`: Processes input state conditions based on two global variables, updates a counter in memory, and calls graphics functions to render view parameters.
- `frag_move_jsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then copies d0 to the stack, then copies 3200 to d0, then copies d0 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the memory at an offset from a4 to d0, then removes the stack frame held in a5, then returns.
- `process_object_data`: Iterates through object data entries, calling routines with specific parameters derived from object offsets and values, then performs conditional operations based on returned values and updates object state.
- `initialize_graphics_data`: Sets up graphics data structures by copying values from memory locations at offsets from a4, performs several graphics library calls with specific parameters, and returns zero after completing the initialization sequence.
- `initialize_game_data`: Initializes game data by allocating memory blocks, reading structured game data from memory locations pointed to by a5, and performing multiple operations including decompression.
- `update_timer_and_dispatch`: Updates a timer value by 500, stores it locally, and dispatches based on a conditional check.
- `update_game_timer`: Increments a timer value by 500 and stores it in a local variable, then calls a subroutine with the timer value as parameter.
- `handle_file_operations`: Handles file operations by reading a file header to identify its type, routing file processing based on the type, and calling system functions for memory management.
- `process_collision_data`: Processes collision detection data by calculating offsets and calling subroutines with calculated values, updating counters and performing loop iterations.
- `process_file_data`: Reads a file header to identify its type, then routes the file processing based on the type, handling different data formats and performing decompression or direct reading operations accordingly.
- `read_file_data`: Reads data from a file handle using dos.Read, processes the data based on a condition, and handles memory allocation for decompressed data.
- `close_file_handle`: Closes a file handle stored in the parameter and returns zero.
- `open_file_with_mode`: Opens a file with a specific mode value and stores the result in local memory.
- `decode_compressed_block`: Copies data from a source pointer to local storage, then calls another routine with multiple parameters including the copied data.
- `decode_compressed_data`: Decodes compressed data by reading bytes from source, comparing with a reference byte, and copying data from a calculated offset to destination.
- `process_game_data`: Reads and processes structured game data from memory locations pointed to by a5, performing multiple operations including decompression, memory copying, and table lookups before returning a zero value.
- `process_game_objects`: Processes game objects by checking various conditions, calling subroutines with parameters, and updating object states based on comparisons.
- `execute_function_pointer`: Loads a function pointer from a global table, adds 32 to it, then calls the function through the pointer with parameters from registers.
- `update_and_call`: Loads a function pointer from a global variable, adds 58 to it, stores the result in a local variable, then calls the function through the pointer and returns the value in d0.
- `handle_game_events`: Handles game events by calling library functions, processing object data, and updating object states based on conditions and comparisons.
- `update_position_values`: Updates position values and a counter based on comparisons with global variables, performs conditional operations including multiplication, and returns calculated position values.
- `frag_bra_moveq`: Short code fragment that jumps to another point in the code, then loads 0 into d0, then jumps to another point in the code.
- `update_position_and_counter`: Updates a position value and a counter based on comparisons with global variables, then performs conditional operations including multiplication and addition before returning a calculated result.
- `frag_bra_move_cmp_seq_ext_tst_beq`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then sets d0 if the last result was zero, then sign-extends d0 (2 times in a row), then tests d0, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `loop_counter_increment`: Performs a loop increment operation by adding values from specific memory locations and updating a counter until a comparison condition is met.
- `process_object_collision`: Processes object collision detection by comparing coordinates, calling library functions with parameters, and updating object positions and states.
- `handle_workbench_close`: Closes the WorkBench environment, waits for a frame to finish, then repeatedly calls another routine until it returns a specific value, and finally enables DMA channels.
- `frag_link_move_andi_asr_ext_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to d0, then masks d0 with 65280, then shifts d0 right by 4 (2 times in a row), then sign-extends d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `calculate_offset_and_call`: Calculates an address by adding a fixed offset to a parameter, then calls another routine with that calculated address as an argument.
- `calculate_offset_and_call_2`: Calculates an address by adding a fixed offset to a parameter, then calls another routine with that calculated address as an argument.
- `calculate_pointer_offset`: Calculates a memory address by adding a value from a global table to a base address, stores the result on the stack, and calls another routine with this address as argument.
- `write_formatted_string`: Formats a string using a template and writes it to a file handle stored in a global variable, then advances a pointer through a buffer until reaching a null terminator.
- `open_output_file`: Opens an output file using dos.Open with specific parameters, stores the file handle in global variables, and branches to error handling or continuation code.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at a0 to d0, then returns.
- `frag_movea_moveq_move_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then copies the memory at a0 to d0, then returns.
- `read_byte_at_pointer`: Reads and returns the byte stored at the address passed in.
- `frag_movea_move_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to the memory at a0, then returns.
- `frag_movea_move_rts_3`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to the memory at a0, then returns.
- `frag_movea_move_rts_4`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to the memory at a0, then returns.
- `allocate_memory_block`: Allocates a memory block through the exec library and returns a pointer to it, or null when the allocation fails.
- `frag_move_movea_jmp`: Short code fragment that copies the memory at an offset from a7 to the memory at an offset from a4, then copies the memory at an offset from a4 to a0, then jumps to the address in a0.
- `frag_clr_movea_move_beq_jsr_rts`: Short code fragment that clears the memory at an offset from a4, then copies the memory at an offset from a7 to a0, then copies a0 to d0, then branches if the last result was zero, then copies the memory at an offset from a4 to a6, then calls another routine, then returns.
- `frag_move_and_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then masks d0 with the memory at an offset from a7, then returns.
- `compare_strings_up_to_length`: Compares characters of two strings up to a given count and returns minus one when the count runs out or a string ends.
- `copy_string_with_limit`: Copies characters from one string to another with a length limit, updates a size field in the destination buffer, and returns after copying.
- `copy_string_with_offset`: Copies characters from one string to another with a length limit, adjusts position based on an offset, and updates a size field in the destination buffer.
- `frag_movea_move_tst_bne_subq_sub_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d1, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then subtracts d1 from d0, then returns.
- `examine_file_info`: Locks a file, examines its information block, and returns the file size after processing the examination results.
- `frag_move_jsr_rts_bsr_moveq`: Short code fragment that copies d7 to d1, then calls another routine, then returns, then calls another routine, then loads 255 into d0, then returns.
- `free_memory_block`: Frees a memory block by traversing a linked list of blocks and calling a system function to release memory when a matching size is found.

### Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:HDInstall

- `initialize_system`: Allocates memory, initializes stack frames, opens system libraries, and sets up global data structures for the program's execution environment.
- `cleanup_and_close_files`: Closes files, frees allocated memory blocks, closes library connections, and replies to messages before returning.
- `setup_buffer_pointers`: Initializes two local buffers on the stack and stores their addresses in a global variable structure.
- `setup_directory_structure`: Initializes a local buffer, calls a routine to allocate memory, and stores the result in a global variable.
- `create_directory_and_file`: Creates a directory using a file path from global memory, unlocks the created directory handle, and opens a file for writing.
- `install_directory`: Creates a directory using a file path from global memory, unlocks the created directory handle, and opens a file for writing.
- `install_game_files`: Traverses directory entries to copy game files, processes file names, and performs file operations including opening, reading, and closing.
- `scan_directory_entries`: Traverses directory entries starting at a given path, processes file names, and performs file operations including opening, reading, and closing files based on entry types and content checks.
- `write_device_data`: Formats a string using a template and writes it to a device handle stored in a global variable, then advances a pointer through a buffer until reaching a null terminator.
- `initialize_device`: Opens a device using a predefined path string and stores the result handle in multiple global locations, then returns immediately if the operation fails.
- `frag_movea_move_rts_5`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at a0 to d0, then returns.
- `read_byte_at_pointer_2`: Reads and returns the byte stored at the address passed in.
- `frag_movea_move_rts_6`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to the memory at a0, then returns.
- `allocate_memory_block_2`: Allocates a memory block through the exec library and returns a pointer to it, or null when the allocation fails.
- `frag_move_movea_jmp_2`: Short code fragment that copies the memory at an offset from a7 to the memory at an offset from a4, then copies the memory at an offset from a4 to a0, then jumps to the address in a0.
- `compare_strings_up_to_length_2`: Compares characters of two strings up to a given count and returns minus one when the count runs out or a string ends.
- `copy_string_with_limit_2`: Copies characters from a source string to a destination buffer up to a specified length limit, then updates the buffer's length field with the number of characters copied.
- `copy_string_with_offset_2`: Copies characters from a source string to a destination buffer starting at an offset position, up to a specified length limit, then updates the buffer's length field with the number of characters copied.
- `frag_movea_move_tst_bne_subq_sub_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d1, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then subtracts d1 from d0, then returns.
- `copy_string_with_limit_3`: Copies characters from a source buffer to a destination buffer with a length limit, updating the destination's length field afterward.
- `get_file_size_from_lock`: Locks a file using a path string, examines its information block, and returns the file size if successful, otherwise returns -1.
- `frag_move_jsr_rts_bsr_moveq_2`: Short code fragment that copies d7 to d1, then calls another routine, then returns, then calls another routine, then loads 255 into d0, then returns.
- `free_memory_block_2`: Frees a memory block by comparing its size with a given parameter, then calls the system's FreeMem function to release the memory.

### Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `check_disk_status`: Reads the CIAA_PRA register to check disk status and returns true if the disk is not ready or busy.
- `frag_move_jsr_subi_bne_rts`: Short code fragment that copies d0 to a fixed memory address, then calls another routine, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movea_tst_bne_jsr_rts`: Short code fragment that copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a location in the code to a6, then calls another routine, then returns.
- `frag_lea_move_cmp_beq_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then copies the memory at a1 to d0, then compares d0 with the memory at a1, then branches if the last result was zero, then returns.
- `setup_interrupt_handlers`: Checks for specific hardware flags, calls a library function to set up interrupt vectors, configures custom hardware registers with interrupt settings, and returns the updated interrupt enable value.
- `handle_interrupt_request`: Checks for pending interrupts from the custom hardware, clears the interrupt request flags, and dispatches the appropriate interrupt handler based on the interrupt type.
- `frag_btst_beq_move_movea_jmp`: Short code fragment that tests bit 5 of d0, then branches if the last result was zero, then copies 32 to the memory at an offset from a0, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a6 to a5, then jumps to the address in a5.
- `frag_move_movem_rte`: Short code fragment that copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `update_counter_and_flags`: Increments a counter at a specific memory location, copies data from one structure to another, updates flags based on a condition, and returns from the routine.
- `frag_movea_tst_bra`: Short code fragment that copies the memory at a1 to a2, then tests the memory at an offset from a2, then jumps to another point in the code.
- `decrement_and_copy`: Decrements a counter at offset 14 of a structure and copies several word-sized values from the structure to another structure, then decrements the counter again.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `setup_interrupt_vectors`: Initializes interrupt vector table entries for two hardware interrupts by loading code and data pointers from a structure, then enables those interrupts using hardware registers.
- `process_color_data_2`: Processes 32 color words from a source location through a multiplication and bit shifting operation, writing results to a color register address while maintaining a loop counter.
- `process_color_data`: Processes 16 words of color data from one memory location to two destinations in another location, applying a multiplication and bit shifting operation to each word before storing the results.
- `copy_byte_block`: Copies exactly 64 bytes from one memory location to another using a loop that decrements a counter until zero, with no conditional branches or additional operations.
- `process_color_loop`: Executes a loop that processes color data 17 times, calling two routines with different parameters each iteration while incrementing a counter.
- `process_color_reverse`: Executes a loop that processes color data 16 times in reverse order, calling two routines with different parameters each iteration while decrementing a counter.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then copies d3 to a fixed memory address, then returns.
- `read_joystick_input`: Reads joystick movement data from hardware registers, uses it as an index into a lookup table, and sets a bit in the result based on the state of a hardware port.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a location in the code into a6, then copies 11 to the memory at an offset from a6, then clears the memory at an offset from a6, then returns.

### Dan Wilder (1994)(Mirage)(Pl)(Disk 1 of 2).adf:PTPL (raw code file, load address unknown)

- `update_global_pointer`: Increments a value in a table by eight, stores a 16-bit register value into a global variable, copies an address from another global variable into a third global variable, then calls two routines before setting a global variable to 255 and returning.
- `initialize_game_resources_2`: Initializes game resources by opening libraries and resources, configuring hardware registers, and setting up audio system parameters for multiple audio channels.
- `clear_audio_flag`: Clears a bit in an audio control structure and sets a global variable to zero before making a library call.
- `initialize_audio_system`: Initializes audio system by clearing memory blocks, setting up pointers in a data structure, and configuring multiple hardware registers to zero or default values.
- `initialize_audio`: Clears audio volume registers for four channels, sets a DMA control register to enable all audio channels, and initializes a global variable to zero.
- `update_audio_registers`: Updates audio channel registers based on input data and performs bit manipulation to calculate values, storing results in a structure.
- `process_input_data`: Processes input data from a structure, performs bit manipulation and table lookups to compute values, stores results in the same structure, and updates audio registers based on the computed values.
- `process_audio_command`: Processes an audio command based on a nibble value from input, updates audio parameters and registers accordingly.
- `calculate_and_store_value`: Performs division and bit manipulation operations on input data, uses the result as an index to access memory locations, and stores computed values at specific addresses based on conditional branches.
- `process_input_value`: Processes an input value through a lookup table with bounds checking, updates a global variable based on the result, and sets flags in a structure depending on comparison outcomes.
- `update_audio_parameter`: Updates a value in a structure based on byte and word parameters, performs comparisons and arithmetic operations, and calculates an audio-related value using a lookup table.
- `calculate_audio_value`: Calculates an audio value based on input parameters and stores the result in a global variable, then updates related audio registers.
- `process_input_byte`: Processes a byte from the input structure, extracts nibbles for indexing, performs bit manipulation on hardware registers, and stores computed values in memory locations.
- `extract_nibble`: Extracts the lower nibble of a byte value and stores it at an offset in the structure pointed to by a6.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
