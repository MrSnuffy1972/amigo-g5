# Game 3861 (grib it (1990)(amiga computing)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03861). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 42 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 426 of 426 named (10 author symbols), 426 of 426 described (168 by rule, 200 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 214 of 214 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7749 of 7749 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9076 |
| code | 29662 |
| data | 71091 |
| padding | 9467 |
| unused | 781824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 759 | 12 |
| Xicon | 6 | 1455 | 62 |
| CD | 2 | 494 | 12 |
| Gribit | 2 | 7038 | 339 |
| Grib It (1990)(Amiga Computing).adf:bootblock | 1 | 18 | 1 |

## Cases handled

- grib it (1990)(amiga computing)/Grib It (1990)(Amiga Computing).adf:GRIBIT/Gribit.BAS.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (7932 -> 19071 bytes)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E75) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- `build_error_message_text` (Gribit): Builds a message in a buffer: when no optional formatter is set or it produces an empty string, it copies a fixed string instead. Kind: disk/track check. Pass path: The routine copies a default error message (from u3__d1_31F9) and calls u3__sub_1_555E() when the protection check fails or is not triggered. When the check passes, it continues with the normal flow, appending an additional string from u3__.

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_tile_data`: Writes multiple fields in a structure using values from registers and a table, then updates related fields based on calculated offsets.
- `update_tile_data_3`: Reads a byte from a table using an index, stores it in a structure, then updates multiple fields in the structure based on calculated offsets and conditional logic.
- `update_tile_data_2`: Updates tile data structures by copying values between memory locations based on calculated offsets, then performs conditional updates to a global structure.
- `update_tile_data`: Updates tile data structures by copying values between memory locations based on calculated offsets, then performs conditional updates to a counter field and calls a library routine.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `copy_and_initialize`: Copies data from one structure to another and initializes multiple fields in the destination structure, including setting a counter to zero and copying values from other locations.
- `initialize_structure_2`: Initializes fields in a data structure pointed to by a1, including setting a counter to zero and copying values from other locations.
- `initialize_structure`: Initializes fields in a data structure pointed to by a1, including setting a counter to zero and copying values from other locations.

### Xicon

- `initialize_and_process_message`: Initializes a data structure at an offset in a global area, processes a message from a port, updates global variables with message contents, and performs file operations based on the message data.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_n_terminated_bytes`: The routine copies bytes from a source pointer to a destination pointer until a zero byte is encountered, stopping early if a counter reaches zero and returning the original destination pointer.
- `frag_movea_move_tst_bne_subq_suba_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then subtracts d0 from a0, then copies a0 to d0, then returns.
- `strcpy_copy_until_null`: Copies bytes from the source string pointer to the destination pointer one at a time until a null byte is copied, then returns the destination pointer in d0.
- `compare_c_strings`: Compares two null-terminated strings byte by byte.
- `frag_movea_move_tst_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `copy_memory_block`: Copies a block of bytes from source to destination.
- `cleanup_display_context`: Conditionally invokes a callback when a structure field is nonzero, then writes reset values at two fixed offsets.
- `initialize_and_link_object`: Allocates a structure and populates its fields with provided arguments, a value from a function call, and a system-derived value.
- `free_linked_list_of_memory`: Iterates through a linked list of memory blocks starting from a global pointer, calls a routine to free each block, and then clears the global pointers.
- `process_directory_and_files`: Checks a global variable, opens libraries, and enters a loop that iterates through a list of file pointers, calling a routine to process each entry, updating a counter and a pointer in a structure, and eventually calling routines to handle signals, library management, and memory.
- `process_directory_entry`: Retrieves the current directory lock, opens a file with a specific mode, reads a single byte from it, and if the byte is a period, recursively processes the entry; otherwise, it calls another routine to handle the file.
- `open_and_execute_file`: Opens a file with a specific mode, and if successful, calls three different routines to populate a buffer, executes the file, and then closes it.
- `prepare_execution_buffer`: Populates a buffer via three calls to other routines, then calls another routine to execute the buffer.
- `execute_with_multiple_buffers`: Populates a buffer using five calls to other routines and then calls another routine to execute it.
- `process_directory_entries`: Iterates through directory entries, locks each directory, processes contents by calling another routine, writes quote markers and space characters into a local buffer, unlocks the directory, and advances to the next entry.
- `process_file_resource`: Reads file attributes, opens a file with specific mode, writes a buffer to it, and closes the file.
- `process_gadget_message_table`: Iterates through a table of structures, using values from each entry to call various routines that populate buffers, execute files, or manipulate file streams.
- `enumerate_directory_contents`: Allocates memory and recursively traverses a directory structure, writing directory separators and file names into a destination buffer.
- `initialize_file_resource`: Opens a file, allocates memory, and performs a series of calls to other routines to configure a structure, including setting a bit in a global variable based on a byte from a structure field.
- `remove_gadget_and_modify_idcmp`: If a global variable is nonzero, it calls two routines to remove a gadget and modify IDCMP, then frees the memory pointed to by that global variable.
- `write_buffer_to_file`: Calculates the length of a string and calls another routine to write that string to a file.
- `open_and_process_file`: Opens a file using a global variable as the filename, reads data into a local buffer, processes the data based on specific byte values and a counter, then closes the file.
- `read_and_store_byte`: Decrements a counter in a global variable, calls another routine to read data, stores the result in a byte at a location pointed to by a global variable, and returns the result as a longword.
- `read_buffer_from_dos`: If a global index is less than a threshold, it reads 200 bytes from a file into a buffer using a system call.
- `process_gadget_messages`: Processes gadget messages by calling multiple routines with specific parameters, updates a pointer in a table, and returns a value from d0.
- `wait_for_specific_messages`: Waits for messages from a queue and processes them based on specific bitmask and type checks, potentially calling another routine to modify IDCMP or handle specific message types.
- `jump_to__setwindowtitles`: Jump stub: passes control straight on to _SetWindowTitles.
- `jump_to__findtooltype`: Jump stub: passes control straight on to _FindToolType.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `jump_to__refreshgadgets`: Jump stub: passes control straight on to _RefreshGadgets.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `jump_to__freediskobject`: Jump stub: passes control straight on to _FreeDiskObject.
- `jump_to__addgadget`: Jump stub: passes control straight on to _AddGadget.
- `jump_to__matchtoolvalue`: Jump stub: passes control straight on to _MatchToolValue.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `jump_to__getdiskobject`: Jump stub: passes control straight on to _GetDiskObject.
- `jump_to__refreshwindowframe`: Jump stub: passes control straight on to _RefreshWindowFrame.
- `jump_to__removegadget`: Jump stub: passes control straight on to _RemoveGadget.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `jump_to__modifyidcmp`: Jump stub: passes control straight on to _ModifyIDCMP.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `allocate_map_buffer`: Allocates a memory block, checks a value in a structure, calls another routine to process data from a pointer, and then updates two global variables with values from the allocated block before freeing the memory.
- `send_message_and_wait`: Allocates a message structure, populates it with data from a list, sends it to a port, waits for a response, and then frees the memory.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `_GetDiskObject`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_FreeDiskObject`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `_FindToolType`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `_MatchToolValue`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `_AddGadget`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `_ModifyIDCMP`: Library stub: loads a library base from a global variable and calls the library function at offset minus 150 of that base, returning its result to the caller.
- `_RefreshGadgets`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `_RemoveGadget`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `_SetWindowTitles`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `_RefreshWindowFrame`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.

### CD

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_game_state_3`: Initializes various game state variables by setting specific memory locations to calculated values based on input pointers and constants, then performs multiple subroutine calls with different parameters.
- `initialize_game_state_2`: Initializes various game state variables and performs multiple subroutine calls with different parameters, handling conditional logic based on pointer values and updating global state variables.
- `initialize_game_state`: Initializes various game state variables and performs multiple subroutine calls with different parameters.
- `clear_byte_at_offset`: Clears a byte at an offset calculated from a register value in a table, then decrements a counter and compares it with zero before branching.
- `update_and_copy_data`: Copies data from memory locations relative to a1 and a2 registers, performs arithmetic operations on the copied values, and stores results back to memory locations.
- `copy_and_process_data`: Copies data from memory locations relative to a1 and a2 registers, performs arithmetic operations on the copied values, and stores results back to specific offsets in the structure pointed to by a1.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `check_collision`: Reads two bytes from a table using indices derived from data in a structure, compares their values, and branches if the first is less than or equal to the second.
- `update_and_check_byte`: Updates an index value, reads a byte from memory using the updated index, compares it with a constant, and performs conditional operations based on the comparison result.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### Gribit

- `setup_display`: Configures display-related settings by modifying flags in a global structure, setting up jump targets in the stack, and calling several routines related to graphics and screen management.
- `initialize_graphics`: Initializes graphics-related data by setting specific values in global variables and calling multiple subroutines with different offsets.
- `process_graphics_data`: Processes graphics-related data by calling multiple subroutines with different offsets, storing intermediate results in memory locations, and managing data flow between registers and stack locations.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `frag_jsr_move_moveq_tst_bne_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 8 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `calculate_coordinates`: Performs coordinate calculations using data from global structures, manipulates values through arithmetic operations, and stores results in memory locations while maintaining a complex data flow through the stack.
- `render_frame_loop`: Executes a rendering loop that calls multiple graphics routines, updates frame counters, manages stack data for rendering parameters, and performs iterative operations until reaching a specific frame limit.
- `frag_jsr_cmpi_beq_bra`: Short code fragment that calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_jsr_movea_jmp`: Short code fragment that calls another routine, then copies 3758 to a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `initialize_render_loop`: Initializes counters in global variables and performs a nested loop structure that increments these counters, storing their values on the stack before calling a library function.
- `update_animation_counters_2`: Increments two 16-bit counters in a global structure, performs boundary checks on them, and updates related fields in the same structure based on the counter values.
- `update_animation_states`: Increments animation frame counters and manages state transitions based on counter values, while updating global variables with animation data.
- `update_animation_counters`: Increments multiple animation frame counters stored in global variables and manages state transitions based on counter values.
- `update_animation_state`: Updates animation frame counters in global variables and manages state transitions for animation sequences.
- `load_position_data`: Loads position coordinates from global variables and stores them on the stack, then calls several subroutines to process these values.
- `frag_jsr_moveq_move_neg_lea_bra`: Short code fragment that calls another routine, then loads 9 into d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 0 into d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 1 into d7, then negates d7, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then jumps to another point in the code.
- `store_coordinates`: Stores zero and a value from a global variable at offset 3958 into the stack, then performs calculations using table pointers and stores results.
- `update_animation_counter`: Increments a global counter and updates related values in global variables, then performs a series of operations involving table lookups and arithmetic calculations before decrementing another global variable and returning.
- `process_pair_coordinates`: Loads two values from global variables at offsets 3952 and 3958, stores them on the stack, and processes these coordinates through multiple calculations.
- `update_counter_value`: Reads a value from a global variable, stores it on the stack, negates it, adds the original value, stores the result back to the global variable, and loops while the value is not zero.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `increment_and_check_counter`: Increments a counter in a global variable and checks if it has reached a limit of 10, then increments another counter and checks if it has reached 1000 before continuing.
- `process_loop_with_conditions`: Processes a loop that increments a counter up to 66, performs calculations with global variables, and stores results in memory locations.
- `count_and_execute`: Increments a counter from 2 to 15, stores the counter value on the stack, and calls a library function with multiple zero values before continuing the loop.
- `initialize_render_data`: Populates a data structure with sequential word and longword values, including specific floating-point representations, for use in rendering operations.
- `calculate_and_store_values`: Calculates sums of global variables with constants, stores these values on the stack, performs several library calls, and then stores additional calculated values.
- `frag_jsr_moveq_move_tst_bne_bra`: Short code fragment that calls another routine, then loads 1 into d7, then calls another routine, then copies d7 to the memory just below a6 (moving a6 down), then copies 279 to d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `indirect_jump_stub_4`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `update_game_state`: Updates game state variables based on condition checks, modifies values in memory locations, and performs conditional operations including setting a status byte to 2 before returning.
- `initialize_and_check_condition`: Initializes a value to 1, calls a library function, negates it, adds it to the original value, calls another library function, stores the result in a global variable, and checks if it's non-zero.
- `indirect_jump_stub_5`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `frag_jsr_move_moveq_tst_bne_bra_2`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 15 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `indirect_jump_stub_6`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `setup_and_execute_call`: Sets up several values on the stack including constants and extended values from a global variable, calls library functions with these parameters, and then jumps to another routine.
- `manage_render_state`: Manages rendering state by updating global variables, calling graphics routines with stack values, and performing conditional logic based on stack contents before returning.
- `update_animation_frames`: Updates animation frame counters and calls several graphics routines while managing a stack of word values.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_jsr_move_moveq_tst_bne_bra_3`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 13 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `update_animation_frames_2`: Updates animation frame counters by copying values from global memory locations, calling coordinate calculation routines, and managing a stack of word values for animation state tracking.
- `update_game_state_2`: Updates game state variables including display buffer counters and memory offsets, then performs conditional operations based on specific flags before returning.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_jsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_game_state_3`: Updates game object coordinates and memory locations with computed values, then performs conditional operations based on a retrieved word value before returning.
- `process_game_objects`: Iterates through a fixed number of game object entries, performing calculations on coordinates and updating memory locations with computed values.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_jsr_move_moveq_tst_bne_bra_4`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 13 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_jsr_movea_bra`: Short code fragment that calls another routine, then copies 10274 to a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `update_sprite_data`: Updates sprite position and attribute data by calculating coordinates using table lookups and arithmetic operations, then stores the results in memory locations relative to a5.
- `calculate_coordinates_2`: Performs coordinate calculations using table lookups and arithmetic operations, storing results in memory locations relative to a5.
- `render_game_elements`: Processes game element rendering by calculating coordinates and calling graphics routines with specific parameters.
- `setup_rendering_data`: Initializes rendering data structures by calculating coordinate values and calling graphics routines with specific parameters.
- `calculate_coordinates_2_2`: Performs multiple coordinate calculations using table lookups and arithmetic operations, storing results in memory locations relative to a5, and calls several graphics rendering functions with calculated parameters.
- `initialize_graphics_buffer`: Sets up initial graphics buffer values by copying predefined constants to the stack and calling graphics routines.
- `update_graphics_parameters`: Updates graphics buffer parameters by incrementing coordinate values and setting specific register values, then calls initialization routines and performs conditional updates based on coordinate limits.
- `initialize_game_graphics`: Sets up initial graphics buffer values by copying predefined constants to the stack and calling graphics routines.
- `generate_pattern_data`: Generates pattern data for rendering by calculating coordinate offsets and calling graphics routines with specific parameters.
- `setup_rendering_parameters`: Initializes rendering parameters by setting up coordinate values and calling graphics routines with specific parameters.
- `update_game_state_4`: Updates a global counter and modifies values in a data structure repeatedly within a loop that runs fifteen times, then performs final updates to the data structure and calls several routines.
- `update_position_coordinates`: Reads position coordinates and a timer value from a structure, updates rendering parameters, and calls rendering functions with calculated values.
- `update_and_render_2`: Reads position coordinates and a timer value from a structure, updates rendering parameters, and calls rendering functions with calculated values.
- `update_position_and_render_2`: Updates position coordinates stored at offsets 3894 and 3888 of a structure, performs rendering operations, and manages state transitions based on coordinate values.
- `update_and_render`: Updates position coordinates stored at offsets 3894 and 3888 of a structure, performs rendering operations, and manages state transitions based on calculated values.
- `update_position_and_render`: Updates position coordinates stored at offsets 3894 and 3888 of a structure, performs rendering operations, and manages state transitions based on coordinate thresholds.
- `load_and_process_counter`: Loads a long value from a global variable at offset 3872 into register d7, stores that value on the stack, clears register d7, extends it to long format, then calls another routine with the extended value.
- `update_and_store_counter`: Increments a word value at offset 3872 in a global variable, then calls two routines before storing a word from that variable on the stack.
- `clear_and_update`: Clears two 32-bit values at specific offsets in a global variable and updates graphics parameters, then calls another routine before jumping to a handler.
- `update_graphics_parameters_2`: Updates graphics buffer parameters by incrementing two word values at offsets 3888 and 3894 in a global variable, checks for overflow conditions, and calls graphics routines to set up buffer values before jumping to another routine.
- `process_frame_data`: Processes sequential frame data by incrementing a counter, performing coordinate calculations in a loop, storing results to memory locations, and calling graphics rendering functions with calculated parameters.
- `frag_jsr_move_addq_cmpi_beq_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then adds 1 to d7, then copies d7 to the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then copies the memory at an offset from a5 to d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jsr_tst_bne_bra`: Short code fragment that copies 3 to the memory at an offset from a5, then calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then copies the memory at an offset from a5 to d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jsr_cmpi_beq_bra`: Short code fragment that copies 1 to the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 6, then branches if the last result was zero, then jumps to another point in the code.
- `load_frame_data`: Loads frame data from memory locations and calls a graphics routine based on the loaded value.
- `frag_move_jsr_tst_bne_bra_2`: Short code fragment that copies 2 to the memory at an offset from a5, then calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then copies the memory at an offset from a5 to d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_jsr_cmpi_beq_bra`: Short code fragment that clears the memory at an offset from a5, then calls another routine, then clears the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_addq_jsr_cmpi_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d7, then adds 1 to d7, then copies d7 to the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_addq_jsr_cmpi_beq_bra_2`: Short code fragment that copies the memory at an offset from a5 to d7, then adds 1 to d7, then copies d7 to the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 2, then branches if the last result was zero, then jumps to another point in the code.
- `update_position_coordinates_2`: Reads a word value from a global offset, stores it on the stack, loads another word value from the same global offset, negates it, adds it to the stacked value, stores the result back to the global offset, and calls another routine.
- `update_game_logic`: Updates game state variables including position coordinates and flags, performs calculations on global data structures, and prepares parameters for subsequent operations.
- `update_game_state_5`: Updates game state variables including position coordinates and flags, performs calculations on global data structures, and prepares parameters for subsequent rendering or logic routines.
- `update_rendering_state`: Updates rendering state by copying values between memory locations, calling graphics routines with specific parameters, and performing arithmetic operations.
- `push_init_data`: Pushes initialization data onto the stack and repeatedly calls two routines while updating a global variable with a fixed value of 100.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_and_store_coordinates_4`: Increments a word value at offset 3888 in a global variable, calls a routine, loads another word value from offset 3872 into register d7, stores the result on the stack, and performs bitwise OR operations with values loaded from the stack before storing the final result back to the global variable.
- `update_and_store_coordinates_3`: Increments a word value at offset 3888 in a global variable, calls a routine, loads another word value from offset 3872 into register d7, stores the value from d7 to offset 4088 in the global variable, and updates a counter at offset 4102 in the global variable.
- `update_and_store_coordinates_2`: Increments a word value at offset 3888 in a global variable, calls a routine, loads another word value from offset 3872 into register d7, stores the value in memory, and updates multiple coordinates in a global structure based on calculations involving offsets 4094, 4098, 4102, 4156, 3872, 3888, and 3900.
- `update_and_store_coordinates`: Increments a word value at offset 3888 in a global variable, calls a routine, loads another word value from offset 3872 into register d7, stores that value on the stack, loads a word value from offset 3876 into register d7, and calls another routine with that value.
- `process_position_coordinates`: Reads position coordinates from global variables, updates them by adding values from tables, stores results on the stack, and calls routines to handle movement data processing.
- `position_update_loop`: Updates position coordinates by reading from global variables, storing them on the stack, and calling a routine to process movement data with specific arithmetic operations.
- `update_position`: Reads position coordinates from global variables, updates them by adding values from tables, stores the results on the stack, and calls a dispatch routine.
- `update_and_dispatch`: Loads a word value from a global variable, stores it on the stack, decrements it by one, and writes the result back to the same global variable.
- `process_collision_check`: Reads collision data from a structure, performs bitwise operations on the values, and calls a routine based on the results.
- `indirect_jump_stub_7`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `process_collision`: Processes collision detection by reading values from a structure, performing bitwise operations, and calling routines based on the results.
- `indirect_jump_stub_8`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `frag_jsr_cmpi_beq_bra_2`: Short code fragment that calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `update_and_branch`: Increments a global counter, performs a conditional jump based on a comparison result, and then branches to a different location in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_and_copy_coordinates`: Initializes a counter variable to zero, then copies coordinate values from one memory location to another, and sets a flag bit in a structure.
- `process_coordinate_data`: Processes coordinate values through multiple routines, stores intermediate results, and performs bitwise operations on flags before making a conditional jump based on the final result.
- `indirect_jump_stub_9`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `setup_and_process_coordinates`: Prepares a series of coordinate data by copying values from various offsets, processes them through multiple routines, and stores results in a stack buffer before calling another routine.
- `process_collision_data`: Clears a counter variable, performs arithmetic operations on coordinate data, and calls several routines to process collision detection info.
- `update_and_process_collision_data`: Clears a counter variable, performs arithmetic operations on coordinate data, and calls several routines to process collision detection information while updating game state variables.
- `frag_jsr_move_tst_bne_bra_2`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `indirect_jump_stub_10`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `frag_jsr_movea_move_jmp`: Short code fragment that calls another routine, then copies 23602 to a0, then calls another routine (2 times in a row), then copies 186 to the memory at an offset from a5, then calls another routine, then copies 23138 to a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `adjust_and_execute_game_loop`: Updates a timer value by adding ten, modifies a position coordinate by subtracting four, and prepares parameters for a game loop execution routine.
- `increment_and_process_frame_data`: Resets a frame counter to zero, processes coordinate data through multiple iterations, and updates a counter until it reaches eleven before returning.
- `iterate_and_execute`: Initializes a loop counter, processes coordinate data in a loop, sets up parameters for offset calculations, and calls routines to execute operations.
- `indirect_jump_stub_11`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `calculate_and_execute_offset`: Sets up parameters for an offset calculation by negating a value, performs arithmetic operations on coordinates, and calls a routine to execute an offset operation.
- `process_coordinate_loop`: Enters an infinite loop processing coordinate data with specific offset values, calling routines to handle coordinate calculations and updates continuously.
- `frag_jsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `setup_and_execute_parameter_calculation`: Prepares parameters for a calculation by setting up values in a stack buffer, performs arithmetic operations on a coordinate value, and calls a routine to execute the calculation.
- `process_coordinate_loop_with_offset`: Enters an infinite loop processing coordinate data with offset values of nine, calling routines to handle coordinate calculations and updates continuously.
- `frag_jsr_jmp_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_move_moveq_tst_bne_bra_5`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 1 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `indirect_jump_stub_12`: Jump stub: passes control to an address held in or computed from register a5, so the target is only known at run time.
- `update_and_execute_frame_calculation`: Increments a frame counter, performs arithmetic operations on coordinate data, and calls a routine to execute a frame-based calculation with offset parameters.
- `process_game_data`: Reads a word value from a memory location, copies it to the stack, then stores several constants and calls multiple routines including a hardware register handler.
- `frag_jsr_jmp_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `increment_and_check`: Increments a word value at a specific offset in a global variable, then performs a loop that continues until a condition is met, branching based on the result.
- `frag_move_jmp_3`: Short code fragment that copies 8 to the memory at an offset from a5, then jumps to another point in the code.
- `load_with_hunk_check`: Loads data using AmigaDOS hunk type codes, performs arithmetic operations on coordinates, and calls initialization routines with specific loading parameters.
- `process_object_data`: Reads a word value from a different memory location, copies it to the stack, then stores several constants and calls multiple routines including a hardware register handler.
- `initialize_loading`: Sets up loading parameters with specific AmigaDOS hunk type codes, increments a counter, and performs conditional checks before calling a memory handler routine.
- `load_and_initialize`: Loads data using AmigaDOS hunk type codes, performs arithmetic operations on coordinates, and initializes parameters before calling routines to set up loading sequences.
- `frag_clr_jmp`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `load_with_value_check`: Loads data using AmigaDOS hunk type codes, performs arithmetic operations on coordinates, and calls initialization routines with specific loading parameters while incrementing a counter.
- `process_game_data_zero`: Reads a word value from a memory location, copies it to the stack, then stores zero constants and calls multiple routines including a hardware register handler.
- `initialize_loading_with_value`: Sets up loading parameters with specific AmigaDOS hunk type codes, increments a counter, and performs conditional checks before setting a specific value in memory and calling a routine.
- `frag_jsr_move_moveq_tst_bne_bra_6`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to d7, then copies d7 to the memory just below a6 (moving a6 down), then loads 0 into d7, then calls another routine, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_jsr_cmpi_beq_bra_3`: Short code fragment that calls another routine, then compares the memory at an offset from a5 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `update_coordinate_counter`: Increments a coordinate counter stored at a specific offset in a global structure, then performs multiple operations including clearing a word-sized field and calling routines to handle data processing.
- `initialize_and_execute_loop`: Calls routines to set up coordinate data for processing, stores multiple values on the stack, then calls routines to execute loading sequences with specific parameters.
- `setup_and_execute`: Sets up coordinate data for processing by storing multiple values on the stack, then calls routines to execute loading sequences with specific parameters and constants.
- `handle_loading_sequence`: Initializes a counter, performs multiplication operations with constants, calls several routines to set up loading parameters, and manages a loop that increments the counter until reaching a limit.
- `handle_loading_sequence_extended`: Initializes a counter, performs multiplication operations with different constants, calls several routines to set up loading parameters, and manages a loop that increments the counter until reaching a limit.
- `frag_jsr_move_addq_cmpi_ble_jmp`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a5, then calls another routine, then adds 1 to the memory at an offset from a5, then compares the memory at an offset from a5 with 2000, then branches if the comparison was less or equal, then calls another routine, then jumps to another point in the code.
- `handle_loading_loop`: Increments a counter and performs conditional checks, then calls multiple routines including a hardware register handler and a memory management routine, and finally branches based on a test result.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_jsr_lea_move_ori_or_bne_bra`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a5 into a0, then copies a0 to d7, then copies d7 to the memory just below a6 (moving a6 down), then calls another routine, then merges 171 into d0, then merges d4 into the memory at an offset from a4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `setup_loading_parameters`: Sets up loading parameters with specific AmigaDOS hunk type codes and calls a hardware register handler before returning to the caller.
- `update_memory_pointer`: Writes a fixed value to memory, reads a word from memory, extends it to long format, stores it on stack, moves it to address register, writes byte value to memory location, and manages a loop that increments the counter until reaching a limit.
- `update_animation_frame`: Updates an animation frame counter and writes data to memory locations through a series of subroutine calls and pointer operations, resetting the counter after reaching a limit of 63.
- `update_display_buffer`: Maintains a display buffer counter and performs memory operations including writing values to specific offsets, with the counter incremented until it reaches 31.
- `process_input_message`: Reads input from a message queue, parses numeric data from a buffer, and processes command strings.
- `parse_numeric_string`: Reads consecutive numeric characters from a buffer pointed to by a0, converts them into a decimal value stored in d6, and returns when a non-numeric character is encountered.
- `open_library_and_initialize`: Attempts to open a library and initializes various data structures, returning early if the operation fails or if a memory allocation is unsuccessful.
- `find_first_empty_entry`: Scans a table of eight-byte entries from a fixed base field and returns the index of the first entry whose leading byte is zero.
- `frag_move_bsr_ori_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then merges 64 into d0, then jumps to another point in the code.
- `swap_byte_and_long`: Reads a byte through the pointer in a0 into d0, stores the longword from d4 through the same pointer, then writes the saved byte from d0 back through the pointer and returns.
- `store_data_structure`: Stores the longword from d4 and then the byte from d0 through the pointer in a0, and writes the longword from a1 at offset 4 of that pointer, then returns.
- `frag_move_andi_movea_rts`: Short code fragment that copies the memory at a0 to d4, then masks d4 with an address, then copies the memory at an offset from a0 to a1, then copies the memory at a0 to d0, then returns.
- `initialize_memory_allocation`: Sets up memory allocation parameters by copying pointers, calculating sizes, and performing conditional checks before returning a status value.
- `setup_and_process_data`: Loads address of a code location into a3 register, copies address from a0 to memory location pointed by a1, calculates pointer differences, and calls routine through a3 register.
- `frag_lea_move_sub_lsr_subq_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to the memory at a1 (advancing a1), then copies a1 to the memory at an offset from a5, then copies a1 to d0, then subtracts the memory at an offset from a5 from d0, then shifts d0 right by 2, then subtracts 2 from d0, then copies d0 to the memory at an offset from a5, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_data_with_loop_2`: Processes data through a loop that adds values to pointers, decrements counters, and performs bitwise operations on memory locations, handling conditional branches based on data values.
- `process_data_with_loop`: Processes data through a loop that adds values to pointers, decrements counters, and performs bitwise operations on memory locations.
- `frag_adda_dbra_subi_bcc_bra`: Short code fragment that adds d0 to a2 (2 times in a row), then loops back while counting down d4, then subtracts 65536 from d4, then branches if the carry flag is clear, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `sort_pointers_2`: Compares memory pointers based on values and performs conditional swaps to organize data structures, managing pointer arithmetic and branch conditions to sort elements.
- `sort_pointers`: Sorts memory pointers based on comparison values, managing pointer arithmetic and conditional branches to organize data structures.
- `handle_pointer_operations`: Performs conditional checks on pointers, advances memory addresses, stores calculated values, and manages pointer arithmetic in a loop structure.
- `frag_cmpa_bcc_movea_bra`: Short code fragment that compares a6 with d4, then branches if the carry flag is clear, then copies the memory at a6 (advancing a6) to a3, then copies the memory at a6 (advancing a6) to a2, then jumps to another point in the code.
- `compare_and_shift_data`: Compares values from two structures, performs bit testing operations, shifts data pointers, and stores results in memory locations based on comparison outcomes.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movea_suba_bra`: Short code fragment that copies a1 to the memory at an offset from a5, then copies the memory at an offset from a5 to a1, then subtracts d4 from a1, then copies a1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d4 to the memory at an offset from a5, then copies the top of the stack to d4, then returns.
- `initialize_system_resources`: Initializes system resources by setting up task-related variables, configuring port registers, and preparing memory structures for subsequent operations.
- `handle_character_input`: Processes character input by checking against specific values and bit flags, returning early if conditions are met or performing a stack cleanup before returning.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `store_pointer_and_return_exception`: Loads a pointer from a PC-relative address into a register, stores that pointer into a location two bytes above the current stack pointer, and returns from an exception.
- `allocate_signal_and_port`: Allocates a signal bit and a memory block, fills the block in as a message port record with a port type of four, registers the port with the system and returns the record.
- `remove_port_and_free`: Removes a message port from the system, marks its signal field as unused, frees the signal and then frees the memory block.
- `allocate_and_initialize_structure`: Allocates a memory block of size 65537, sets a byte at offset 8 to 5, stores a longword at offset 14 from a register, and stores a word at offset 18 from another register.
- `mark_and_free_memory`: Sets a byte at offset 8 of a structure to 255, sets longwords at offsets 20 and 24 to an address, and then calls a routine to free the memory block.
- `process_message_queue`: Processes system messages by checking a queue pointer, handling message data, and calling a memory management routine when necessary.
- `handle_message_queue`: Manages system message queue operations by calling Forbid and GetMsg functions, processes received messages, and calls Permit and ReplyMsg when appropriate.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `calculate_and_store_coordinates`: Calculates half-width and half-height values from a structure, performs arithmetic shifts on these values, and stores the results in specific memory locations.
- `frag_moveq_move_movea_jsr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then loads 0 into d1, then copies the memory at an offset from a4 to d1, then copies a3 to a1, then copies a6 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `compare_and_branch`: Compares input values against multiple thresholds and branches to different code sections based on comparison results, returning zero when no conditions are met.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 68 into d0, then returns.
- `frag_moveq_bra`: Short code fragment that loads 0 into d1, then jumps to another point in the code.
- `perform_graphics_operations`: Executes a series of graphics-related operations including moving data between registers and memory, performing arithmetic calculations, and calling library functions for rendering tasks.
- `frag_st_moveq_rts`: Short code fragment that sets the memory at an offset from a4 to all ones, then loads 0 into d0, then returns.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a4, then jumps to another point in the code.
- `tiny_moveq_rts_5`: Small routine of 2 instructions that loads 17 into d0, then returns.
- `handle_collision`: Tests a long integer for zero, loads a byte from memory, checks if another byte is zero, performs arithmetic operations on values, and calls routines to process collision events.
- `frag_move_movem_bsr_subq_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `handle_input_event`: Compares input byte values against specific constants, updates counters in memory, calls other routines to process events, and stores coordinate data based on the input received.
- `calculate_coordinate_difference`: Calculates a coordinate difference by adding and subtracting values from memory locations, performs arithmetic operations on the results, and compares them with threshold values.
- `handle_collision_detection`: Performs collision detection by comparing coordinates, decrementing a counter, and calling another routine to process the results of the comparison.
- `frag_bsr_movea_move_jsr_moveq_rts`: Short code fragment that calls another routine, then copies a3 to a1, then copies the memory at an offset from a3 to d0, then copies a6 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then loads 0 into d0, then returns.
- `frag_move_bmi_movea_jsr_moveq_rts`: Short code fragment that copies the top of the stack to d0, then branches if the last result was negative, then copies a3 to a1, then copies a6 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then loads 0 into d0, then returns.
- `process_coordinate_range`: Processes coordinate values by checking for specific conditions, performing arithmetic operations on byte values, and either calling a library function or jumping to another routine based on the outcome.
- `interleave_and_add_coordinates`: Reads multiple word values from memory, performs bit testing operations, and adds specific offset values to coordinate pairs based on test results.
- `interleave_and_store_coordinates`: Interleaves coordinate values from multiple sources, stores them in memory locations, and calls library functions to process the stored data with specific parameters.
- `compare_and_exchange_values`: Compares coordinate values with threshold values, exchanges them when conditions are met, and calls a library function to perform further processing of the exchanged values.
- `frag_move_mulu_add_movem_moveq_rts`: Short code fragment that copies d1 to the memory at an offset from a4, then multiplies d1 by the memory at an offset from a3 (unsigned), then multiplies d2 by the memory at an offset from a3 (unsigned), then adds the memory at an offset from a3 to d2, then copies several registers to or from memory, then loads 0 into d0, then returns.
- `validate_and_process_coordinates`: Validates coordinate values against bounds defined in a structure, performs arithmetic operations on the results, and calls library functions to process the validated coordinates.
- `allocate_and_initialize_block`: Allocates a memory block, initializes it with specific parameters, and sets up pointers for subsequent processing while handling conditional branches based on memory state.
- `copy_and_process_data_2`: Copies word values from a structure to memory pointed by a0, then calls three library functions with various parameters and returns the value in d0.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_suba_move_movea_jsr_rts`: Short code fragment that subtracts a0 from a0, then copies a6 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_addi_asr_bclr_mulu_rts`: Short code fragment that adds 15 to d0, then shifts d0 right by 3, then clears bit 0 of d0, then multiplies d0 by d1 (unsigned), then returns.
- `frag_movea_movem_btst_beq_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then copies several registers to or from memory, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then copies several registers to or from memory, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then returns.
- `allocate_and_process_memory`: Allocates memory with specific parameters, processes data through subroutine calls, and stores results in a structure before returning a value.
- `store_scaled_result`: Calls another routine to calculate a scaled result, stores the pointer in a structure, then calls a library function with parameters from another location.
- `validate_and_update_coordinates`: Validates coordinate values against bounds defined in a structure, performs arithmetic operations on the results, and calls library functions to process the validated coordinates with specific parameters.
- `compare_and_negate`: Negates input values and compares them, then calls a library function with specific parameters based on comparison results.
- `manage_coordinate_processing`: Manages coordinate processing by allocating memory blocks, calling library functions for initialization, updating coordinate values, and handling conditional branches based on validation results.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `validate_coordinates`: Validates coordinate values against bounds defined in a structure, returning 0 if valid or 5 if invalid.
- `set_flag_and_call_library`: Sets a bit in memory, then calls library functions with parameters from a structure and returns a value based on conditional checks.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `frag_moveq_move_divu_rts`: Short code fragment that loads 0 into d1, then copies the memory at an offset from a4 to d1, then divides d1 by the memory at an offset from a3 (unsigned), then loads 0 into d0, then returns.
- `update_coordinates`: Processes coordinate values by checking for specific conditions, performing arithmetic operations on byte values, and either calling a library routine or updating memory locations with computed results.
- `process_input_byte`: Processes a byte value from a register, performs conditional operations based on its value, and either calls another routine or updates data in a structure depending on the byte's comparison with specific constants.
- `update_status_byte`: Tests a library function result, updates a global status word with the returned value, and stores a specific byte constant in a memory location.
- `frag_movem_bra`: Short code fragment that saves registers on the stack, then jumps to another point in the code.
- `initialize_icon_library_2`: Opens the icon library if not already open, initializes data structures by copying values from predefined locations, and sets up pointers for library operations.
- `initialize_icon_library`: Opens the icon library if not already open, initializes data structures by copying values from predefined locations, and sets up pointers for further processing.
- `frag_tst_beq_movea_clr_move_jsr_rts`: Short code fragment that tests the memory at a2 (advancing a2), then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to a0, then clears the memory at a2 (advancing a2), then copies a6 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `shutdown_io_and_resources`: Calls each registered handler in a table, aborts and waits on any pending I/O request, closes the device, clears stored handles and calls cleanup routines for the remaining objects, then returns a result from a final subroutine when one is set.
- `notify_flagged_handle`: When a stored handle and a second stored object are both set and a query call returns nonzero, it issues two library calls on them.
- `validate_size_or_fail`: Checks an input value against a limit of 265 and its low thirteen bits; when it is in range and not aligned, it returns the value passed in the data register after a subroutine call, otherwise it returns 52.
- `call_subroutine_repeatedly`: Calls a subroutine 265 times in a loop and returns.
- `frag_movem_bsr_bne_tst_rts`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack (2 times in a row), then tests d0, then returns.
- `frag_movea_jmp`: Short code fragment that copies the memory at an offset from a4 to a0, then jumps to another point in the code.
- `allocate_memory_block`: Allocates a memory block using a system call, initializes its header fields with data from a global variable, links it into a linked list, and returns a pointer to the allocated block's data area.
- `free_memory_block`: Frees a memory block by updating linked list pointers and calling the system memory deallocation function with the block's size.
- `frag_move_beq_addq_movea_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then branches if the last result was zero, then adds 8 to d0, then copies d0 to a0, then calls another routine, then jumps to another point in the code.
- `format_and_close_library`: Formats text output with decimal numbers, manages library handles, performs cleanup operations, and closes library connections when processing is complete.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bsr_btst`: Short code fragment that calls another routine, then tests bit d5 of d0.
- `cleanup_and_exit`: Copies a string from one location to another, closes multiple library connections in a loop, handles task trap code assignment, frees memory blocks, and replies to messages before returning a computed value.
- `initialize_data_structure`: Reads bytes from a pointer, stores them into registers, then calls multiple subroutines to build error messages and prepare abort handling before returning.
- `frag_move_bra_6`: Short code fragment that copies d0 to d4, then copies d3 to d5, then jumps to another point in the code.
- `build_error_message_text`: Builds a message in a buffer: when no optional formatter is set or it produces an empty string, it copies a fixed string instead.
- `copy_numbered_string_entry`: Clears the output buffer and copies a fixed string into it.
- `prepare_abort_message`: Calls subroutines that prepare an abort message, then makes a library call through a stored library base before returning.
- `frag_move_clr_rts`: Short code fragment that copies 0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then clears the memory at a1 (advancing a1), then copies a2 to the memory at a1 (advancing a1), then clears the memory at a1 (advancing a1), then returns.
- `frag_move_bsr_beq_movea_tst_bne_moveq_j`: Short code fragment that copies the memory at an offset from a5 to d0, then calls frag_movem_bsr_bne_tst_rts, then branches if the last result was zero, then copies d0 to a0, then calls open_library_and_initialize, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d7, then branches if the last result was zero, then jumps to another point in the code.
- `validate_entry`: Checks if a value equals zero, loads a memory address, tests a byte at that address, and compares values from memory locations before returning a result.
- `allocate_memory_block_2`: Initializes a data structure, allocates memory using system calls, performs arithmetic operations on coordinates, and stores the resulting block information in a linked list.
- `close_device_and_free_port`: Closes the device if one is open and clears its handle, then removes the message port, marks its signal as unused, frees the signal and releases the memory block.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_wait_i_o`: Library stub: loads its arguments and the exec library base, calls WaitIO and returns its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `frag_move_movea_jsr_rts`: Short code fragment that copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `frag_move_bsr_rts`: Short code fragment that copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d0, then calls another routine, then copies a0 to d0, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then copies d1 to d7, then calls another routine, then copies d7 to d0, then restores saved registers from the stack, then returns.
- `record_key_event_code`: Releases a stored handle if present.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns.
- `frag_addq_bra`: Short code fragment that adds 4 to a7, then jumps to another point in the code.
- `process_multiplication`: Tests if a 32-bit value is zero, then performs multiplication of two 16-bit values and swaps the result halves before returning.
- `frag_tst_beq_swap_mulu_bne_add_bcs_rts`: Short code fragment that tests d1, then branches if the last result was zero, then swaps the halves of d0, then multiplies d1 by d0 (unsigned), then swaps the halves of d1, then tests d1, then branches if the last result was not zero, then adds d1 to d7, then branches if the carry flag is set, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_move_rts_2`: Short code fragment that copies 2 to the condition codes, then returns.
- `compute_signed_product`: Performs arithmetic operations on 32-bit values including negation and multiplication, with conditional branches based on sign and overflow flags before returning.
- `compute_division`: Performs division of two 32-bit values using bit shifting and subtraction techniques, handling negative inputs by converting them to positive first.
- `frag_divs_rts`: Short code fragment that divides d0 by 0 (signed), then returns.
- `compare_word_less_equal_flag`: Compares the word at the pointer in a6 with d7, advancing a6 by two bytes, then sets d7 to one if the compared value is less than or equal, sign-extends d7 to a word, and returns.
- `compare_less_than_word`: Compares the word at the address in a6 (which is then post-incremented) with the low word of d7 and sets the low byte of d7 to 1 if that word is less than d7, otherwise 0, then sign-extends it to a word and returns.
- `compare_equal_word`: Compares the word at the address in a6 (which is then post-incremented) with the low word of d7 and sets the low byte of d7 to 1 if they are equal, otherwise 0, then sign-extends it to a word and returns.
- `frag_sub_bne_rts`: Short code fragment that subtracts the memory at a6 (advancing a6) from d7, then branches if the last result was not zero, then returns.
- `compare_greater_equal_word`: Compares the word at the address in a6 (which is then post-incremented) with the low word of d7 and sets the low byte of d7 to 1 if that word is greater than or equal to d7, otherwise 0, then sign-extends it to a word and returns.
- `compare_greater_than_word`: Compares the word at the address in a6 (which is then post-incremented) with the low word of d7 and sets the low byte of d7 to 1 if that word is greater than d7, otherwise 0, then sign-extends it to a word and returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `compare_less_equal_long`: Compares the longword at the address in a6 (which is then post-incremented) with d7 and sets the low byte of d7 to 1 if that longword is less than or equal to d7, otherwise 0, then sign-extends it to a word and returns.
- `compare_less_than_long`: Compares the longword at the address in a6 (which is then post-incremented) with d7 and sets the low byte of d7 to 1 if that longword is less than d7, otherwise 0, then sign-extends it to a word and returns.
- `frag_cmp_seq_ext_rts`: Short code fragment that compares d7 with the memory at a6 (advancing a6), then sets d7 if the last result was zero, then sign-extends d7, then returns.
- `frag_sub_bne_rts_2`: Short code fragment that subtracts the memory at a6 (advancing a6) from d7, then branches if the last result was not zero, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `frag_move_bra_8`: Short code fragment that copies d3 to d1, then jumps to another point in the code.
- `validate_and_accumulate`: Validates word values from a table against a global variable, accumulates results through multiplication and bit shifting, and updates pointers in a loop.
- `frag_move_bra_9`: Short code fragment that copies d3 to d1, then jumps to another point in the code.
- `frag_move_lsl_adda_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d4, then shifts d1 left by d4, then adds d1 to a1, then copies a1 to d7, then returns.
- `populate_data_structure`: Copies data from stack and registers into a memory structure, performs arithmetic operations including multiplication and bit shifts, then writes final values to the structure.
- `frag_move_dbra_sub_bcc_movea_rts`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then loops back while counting down d4, then subtracts d1 from d4, then branches if the carry flag is clear, then copies the top of the stack to a3, then returns.
- `populate_memory_structure`: Copies data from stack and registers into a memory structure, performs arithmetic operations including subtraction and multiplication, then writes results to memory locations.
- `frag_lea_bsr_eori_addq`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then calls another routine, then exclusive-ors 16384 into d7, then adds 3 to d7, then calls another routine, then exclusive-ors 21845 into d7.
- `frag_cmp_bcs_subi_bra_tst_bne_moveq_mov`: Short code fragment that compares d7 with 30268, then branches if the carry flag is set, then subtracts 30268 from d7, then jumps to another point in the code, then tests d7, then branches if the last result was not zero, then loads 7 into d7, then copies d7 to the memory at a0 (advancing a0), then returns.
- `format_signed_decimal_text`: Formats a signed long as decimal text in a buffer: it writes a leading space or minus sign, then extracts each digit by repeated subtraction against a table of descending place values and appends the final digit.
- `convert_signed_to_unsigned`: Converts signed values to unsigned representations using bit shifting and arithmetic operations, returning results based on various condition checks.
- `frag_move_rts_divu_ori_bmi_moveq`: Short code fragment that copies an address to d7, then returns, then divides d7 by 0 (unsigned), then returns, then copies an address to d7, then merges 2 into the condition codes, then returns, then branches if the last result was negative, then loads 0 into d7, then returns.
- `perform_arithmetic_operations`: Performs complex arithmetic operations including division, multiplication, and bit manipulation on input values, returning computed results through multiple conditional paths.
- `process_byte_value`: Processes a byte value through conditional branches and bit operations, ultimately returning a computed result based on the input value.
- `frag_ori_rts`: Short code fragment that merges 2 into the condition codes, then returns.
- `tiny_moveq_rts_6`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_clr_subi_bmi_bpl_neg_lsr_rts`: Short code fragment that clears d7, then subtracts 193 from d5, then branches if the last result was negative, then subtracts 31 from d5, then branches if the last result was not negative, then negates d5, then shifts d7 right by d5, then negates d7, then returns.
- `frag_bne_neg_tst_bpl_rts`: Short code fragment that branches if the last result was not zero, then negates d7, then tests d7, then branches if the last result was not negative, then returns.
- `compute_scaled_value`: Computes a scaled value from input data using bit manipulation and arithmetic operations, returning the final result in d7.
- `convert_numeric_value`: Processes a numeric value through bit manipulation and conditional operations, performs comparisons against lookup table entries, and generates character representations of the processed value in a buffer.
- `frag_lea_addq_cmp_bgt_beq_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then adds 1 to d3, then compares d6 with the memory at a0, then branches if the comparison was greater, then branches if the last result was zero, then jumps to another point in the code.
- `process_numeric_conversion`: Processes numeric values through bit shifting and conditional operations, updates character buffers with computed values, and handles special case branching for digit formatting.
- `format_string_buffer`: Adjusts string buffer pointers based on input differences, performs character comparisons and modifications, then writes formatted numeric data to memory locations.
- `frag_move_cmpi_beq_addq_bne_bra`: Short code fragment that copies a0 to the stack, then compares the memory just below a0 (moving a0 down) with 46, then branches if the last result was zero, then adds 1 to the memory at a0, then compares the memory at a0 with 58, then branches if the last result was not zero, then copies 48 to the memory at a0, then jumps to another point in the code.
- `modify_character_sequence`: Swaps byte values in a sequence, compares specific characters, modifies buffer contents based on conditional checks, and updates adjacent memory locations with incremented or decremented values.
- `modify_string_characters`: Modifies characters in a string by checking for specific byte values, updating them with new characters, and handling special cases like incrementing or decrementing values.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_bne_moveq_rts`: Short code fragment that saves registers on the stack, then copies d0 to d7, then branches if the last result was not zero, then copies 32 to the memory at a0 (advancing a0), then copies 48 to the memory at a0, then loads 2 into d2, then restores saved registers from the stack, then returns.
- `increment_decimal_digit`: Processes a decimal digit at a calculated memory address, incrementing it and handling carry operations when the digit exceeds '9'. It also manages formatting and positioning of numeric values in a buffer.
- `frag_move_addq_movea_cmpi_beq_bra`: Short code fragment that copies 49 to the memory at an offset from a2, then adds 1 to d7, then copies the top of the stack to a2, then compares the memory at a2 with 69, then branches if the last result was zero, then copies 48 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `format_float_string`: Processes a floating-point number string by inserting decimal points and exponent markers, handling negative numbers and adjusting character positions based on magnitude comparisons.
- `frag_moveq_move_cmp_bcc_bra`: Short code fragment that loads 1 into d6, then copies d6 to d7, then compares d7 with 8, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_neg_subq_bcs_bra`: Short code fragment that copies 46 to the memory at a0 (advancing a0), then copies d7 to d0, then negates d0, then subtracts 1 from d0, then branches if the carry flag is set, then copies 48 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_subq_bne_adda_movem_sub_rts`: Short code fragment that copies d6 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then adds 14 to a7, then copies a0 to d2, then restores saved registers from the stack, then subtracts a0 from d2, then returns.
- `copy_and_adjust_bytes`: Copies bytes from one memory location to another while decrementing a counter, performs conditional subtraction and byte insertion based on comparison results.
- `format_number_string`: Copies characters from input to output buffer, inserts decimal points and exponent markers, handles negative numbers by adjusting character values, and performs digit arithmetic.
- `frag_move_beq_bsr_tst_bpl_cmp_bne_rts`: Short code fragment that copies d7 to d3, then branches if the last result was zero, then calls another routine, then tests d3, then branches if the last result was not negative, then compares d3 with d7, then branches if the last result was not zero, then returns.
- `frag_move_bra_5`: Short code fragment that copies an address to d6, then jumps to another point in the code.
- `shift_and_combine_bits`: Shifts bits in an input value based on calculated shifts and combines them with original bits to produce a final result.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_moveq_rts_bsr_move`: Short code fragment that loads 0 into d6, then loads 0 into d7, then returns, then calls another routine, then copies 2 to the condition codes, then returns.
- `combine_and_normalize`: Combines two values through bit operations, performs conditional arithmetic, and returns normalized results based on multiple condition checks.
- `compare_and_merge`: Saves a register to the stack, performs bitwise operations on a value, compares it against specific constants, and branches based on the comparison results before returning.
- `frag_ori_bra`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `frag_moveq_ori_bra`: Short code fragment that loads 0 into d1, then loads 0 into d2, then merges an address into d0, then jumps to another point in the code.
- `process_signed_value_2`: Processes a signed value through multiple arithmetic operations including bit manipulation, conditional jumps, and register swaps before returning the result in d6.
- `process_signed_value`: Processes a signed value through multiple arithmetic operations including bit manipulation, conditional jumps, and register swaps before returning the result in d7.
- `validate_string_characters`: Compares bytes in a string with '0' character, decrements a counter for each match, and returns when either all characters are validated or the counter reaches zero.
- `decode_hex_string`: Reads a packed hexadecimal string from memory, converts each nibble to ASCII characters, and stores the result in another memory location.
- `frag_andi_add_move_lsl_rts`: Short code fragment that masks d0 with 15, then adds d5 to d5, then copies d5 to d1, then shifts d5 left by 2, then adds d1 to d5, then adds d0 to d5, then returns.

### Grib It (1990)(Amiga Computing).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
