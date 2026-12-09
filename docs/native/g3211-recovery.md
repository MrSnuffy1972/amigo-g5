# Game 3211 (Cortex (Europe)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03211). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4896883 top-level bytes in 60 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 276 of 276 named (0 author symbols), 276 of 276 described (107 by rule, 145 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1412 of 1412 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 65408 bytes, 106 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9832 of 12136 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2501918 |
| code | 50928 |
| data | 1153815 |
| padding | 16718 |
| unused | 1173504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cortex (Europe).adf:LOADER | 2 | 465 | 43 |
| Cortex (Europe).ipf#adf:LOADER | 2 | 465 | 43 |
| Cortex (Europe).adf:bootblock | 1 | 93 | 8 |
| Cortex (Europe).ipf#adf:bootblock | 1 | 93 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2884 | 68 |
| Cortex (Europe).adf:SPACE (raw code file, load address unknown) | 1 | 4068 | 53 |
| Cortex (Europe).ipf#adf:SPACE (raw code file, load address unknown) | 1 | 4068 | 53 |

## Cases handled

- Cortex (Europe)/Cortex (Europe).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- runtime segment an address: 1119 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Cortex (Europe)/Cortex (Europe).adf:SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Cortex (Europe)/Cortex (Europe).ipf#adf:SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cortex (Europe).adf:LOADER

- `initialize_loader`: Initializes the loader by allocating memory, copying data from a fixed source to a destination buffer, and setting up system registers before jumping to the main game routine.
- `frag_tst_beq_jsr_movea_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer`: Processes a block of 16-bit words by ORing five source rows together, inverting the result, and storing it in one destination row while copying the source rows to five further destination rows at fixed offsets.
- `call_super_state`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `scan_directory_entries_2`: Scans directory entries using DOS calls and stores the lock handle in a global variable.
- `lists_directory_entries_until_done`: Repeatedly calls the DOS directory-scan call on a directory handle, and for each entry found calls two other routines; when the scan returns zero it reads the DOS error code, then closes the handle.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string`: Counts the bytes of a null-terminated string starting at the address in d0, then passes the string and its length to the DOS write call on the standard output handle.
- `frag_move_bsr`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `frag_movem_move_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies d0 to the memory at a1, then copies a1 to d2, then copies 1 to d3, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `process_input_characters`: Processes character input from user input, storing characters in a buffer until a carriage return is encountered.
- `frag_clr_suba_move_movem_rts`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `decrement_and_clear_byte`: Decrements a pointer in a2 by one word, then clears the byte at that address.
- `frag_move_lea_movea_jsr_clr_rts`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `load_game_data`: Loads multiple blocks of game data from fixed memory locations into destination buffers, with error checking after each load operation.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_4`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_5`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_6`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_7`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_8`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_9`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_10`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_11`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_12`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_13`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_14`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_15`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_16`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_17`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_18`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_19`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_20`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.

### Cortex (Europe).ipf#adf:LOADER

- `initialize_system_3`: Initializes system memory and hardware state by allocating memory blocks, clearing memory regions, setting up interrupt handlers, and preparing the execution environment before transferring control to the main game routine.
- `frag_tst_beq_jsr_movea_moveq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer_2`: Processes a block of 16-bit words by ORing five source rows together, inverting the result, and storing it in one destination row while copying the source rows to five further destination rows at fixed offsets.
- `call_super_state_2`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state_2`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts_2`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `scan_directory_entries_3`: Scans directory entries using DOS calls and stores the lock handle in a global variable, then performs another DOS examine operation on the same lock.
- `scan_directory_entries`: Repeatedly scans directory entries using a handle, calling two routines for each entry until no more entries are found, then closes the handle.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts_3`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string_2`: Counts the bytes of a null-terminated string starting at the address in d0, then passes the string and its length to the DOS write call on the standard output handle.
- `frag_move_bsr_2`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `writes_byte_to_output_handle`: Saves all registers on the stack, stores the low byte of d0 into a global variable, and writes that single byte to the standard output handle via the DOS write call.
- `frag_move_movea_jsr_tst_rts_4`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `read_input_characters`: Reads input characters from a source, handles backspace and delete key presses by decrementing a pointer and clearing bytes, and stores valid characters until a carriage return is encountered.
- `frag_clr_suba_move_movem_rts_2`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `clear_input_buffer`: Compares an address with a fixed value, branches if equal, writes a byte to a memory location, calls another routine with different values, clears a byte at an address, decrements the address, and then branches back.
- `frag_move_lea_movea_jsr_clr_rts_2`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts_2`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `copy_data_blocks`: Copies multiple blocks of data from source to destination addresses using a series of memory copy operations with error checking, and jumps to an exit routine if any copy operation fails.
- `call_open_21`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_22`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_23`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_24`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_25`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_26`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_27`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_28`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_29`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_30`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_31`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_32`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_33`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_34`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_35`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_36`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_37`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_38`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_39`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_40`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write_2`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read_2`: Wrapper that calls the dos library function Read and returns its result to the caller.

### Cortex (Europe).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `run_two_step_setup`: In the Icon.Library shared library, runs a first routine on the last two arguments and, when it returns a value, runs a second routine with that value.
- `allocate_and_initialize_node`: Calls an allocation routine with type 96 and size 65536, then if a non-null pointer is returned, writes the value 10 as a word at offset 14 of the allocated block and also stores 10 as a word through the output pointer in a2.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_result_with_expected`: Calls another routine with three parameters taken from its own stack frame, then compares the returned value against a fourth parameter also read from the stack.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_result_with_expected_2`: Calls another routine with three parameters taken from the stack, then compares the returned value against a fourth parameter also on the stack.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### Cortex (Europe).ipf#adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `run_two_step_setup_2`: In the Icon.Library shared library, runs a first routine on the last two arguments and, when it returns a value, runs a second routine with that value.
- `allocate_and_copy_block`: Allocates 65536 bytes of memory for a block type 96, stores value 10 at offset 14 of the allocated block and at the first word pointed to by the second argument, then copies data from the allocated block into the area starting two words past that pointer.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_call_result_against_argument`: Calls an external routine with three arguments taken from its own stack frame, then compares the returned value against a fourth argument also read from the stack.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_result_with_expected_3`: Calls an Exec routine with three arguments taken from its own stack frame, then compares the returned value against a fourth argument also read from the stack.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_memory`: Clears memory areas starting at 61440 and a fixed address, configures interrupt enable registers, and sets up global variables related to game state and display control.
- `update_game_state`: Increments a counter in a global variable and checks multiple timer values, updating DMA control registers based on timer conditions.
- `initialize_game_state_2`: Initializes multiple global variables to zero or specific values, sets up tile data pointers based on a game state counter, and performs a memory clearing operation.
- `initialize_game_state`: Initializes multiple global variables to zero or specific values, sets up tile data pointers based on a game state counter, and performs a loop of an address iterations before updating the game state counter.
- `copy_tile_data`: Copies tile data from two different source addresses to a destination address, processing multiple rows and columns of tile information.
- `copy_object_data`: Copies data from multiple source addresses to destination addresses based on flags in global variables, with each copy operation using a common routine.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `update_game_state_2`: Updates game state variables based on input flags and performs boundary checks on position coordinates.
- `process_object_list`: Iterates through a list of objects by checking for end markers, calling a collision handler routine for each object, and advancing to the next object in memory until reaching a specific marker value.
- `update_object_collision`: Checks for collisions between an object and other game elements, updating the object's state and properties when a collision is detected.
- `check_object_collision`: Iterates through object entries to detect collisions with a global coordinate, updating flags when collisions are found.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `process_tile_animation`: Processes tile animation states by decrementing a counter and updating tile entry data based on state transitions.
- `update_tile_animation`: Increments a tile animation counter and initializes a tile entry when the counter reaches six, then processes tile data entries by updating their state and coordinates.
- `increment_tile_counter`: Increments a counter at offset 10 in a structure, checks if it reaches 8, and if so, calls another routine and updates the structure.
- `initialize_tile_entry`: Initializes a tile entry by setting its header to -1, then processes up to 5 entries in a loop, checking for empty slots and updating tile data.
- `create_object_entry`: Searches for an empty slot in an object array, copies position data from input address to that slot, and calls another routine with the object's coordinates.
- `update_object_counter`: Decrements a counter in a global variable, and if it reaches zero or below, resets it to 2 and searches for an empty slot in an object array to initialize a new entry.
- `update_object_state`: Updates object state based on current mode and counters, modifying position and behavior flags.
- `frag_and_asl_add_movea_rts`: Short code fragment that masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then returns.
- `frag_and_asl_add_movea_rts_2`: Short code fragment that masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then returns.
- `manage_object_sequence`: Checks a global flag and decrements a counter, and if the counter reaches zero, initializes an object with data from multiple global variables and searches for an empty slot in an array to place it.
- `initialize_render_buffer`: Clears memory at a fixed address, processes tile data by copying it to a render buffer, and updates several global variables after completing the operation.
- `update_string_character`: Iterates through a string, increments character values, and handles carry operations when characters reach specific thresholds, updating the string in place.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_render_data`: Processes character data from an input address, calculates source offsets based on bit operations, and copies tile data to a destination buffer with multiple row and column iterations.
- `update_tile_data`: Processes tile data by copying bytes from one buffer to another, updating global variables, and handling character transformations based on comparison results.
- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_tile_data`: Reads bytes from a buffer, increments a counter, and continues until it encounters a byte with the value 255, then returns.
- `copy_render_data_v2`: Processes character data from an input address, calculates source offsets using bit masking and shifting, and copies tile data to a destination buffer with multiple row and column iterations.
- `frag_move_dbra_rts_5`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `update_pointer_chain`: Updates a pointer chain by moving data from one location to another and adjusting pointers in a loop until a specific condition is met, then stores the final pointer value.
- `copy_tile_data_2`: Copies tile data from a source table to a destination buffer using multiple indexed offsets and performs a loop of 16 iterations for each of two rows.
- `update_sprite_data`: Processes sprite data by copying and combining word values between multiple memory locations, updating sprite attributes and bitmaps through bitwise operations across a series of iterations.
- `transfer_sprite_data`: Transfers sprite data between memory locations by copying word values from a source table to multiple destination addresses, processing 16 rows with 16 iterations per row.
- `process_sprite_data`: Processes sprite transformation data by calculating screen positions, copying transformed coordinates, and performing bit rotation operations on sprite data arrays.
- `calculate_direction`: Calculates a direction value based on comparisons between input coordinates and thresholds, then uses that value to index into a table and returns a word from that table.
- `compute_movement_pattern`: Computes a movement pattern by performing bitwise operations on input values, comparing results with thresholds, and using the outcome to select an index in a lookup table for returning a word value.
- `increment_and_reset_counters_2`: Iterates through a data structure, checking conditions at specific offsets and setting a counter to one when those conditions are met, repeating this process up to 64 times.
- `update_projectile_data`: Processes projectile entries in a data structure, updating their state and rendering information based on calculated offsets and counters, then advances to the next entry.
- `process_tile_data_2`: Processes tile data by performing bitwise AND operations between source and destination data, then OR operations to combine results, storing.
- `process_tile_data`: Processes tile data by performing bitwise AND operations between source and destination data, then OR operations to combine results, storing the final values back to the destination structure.
- `copy_sprite_attributes`: Copies sprite attribute data from a calculated memory location to specific global variables based on input parameters.
- `initialize_memory_blocks`: Initializes multiple memory blocks with a fixed address values, first clearing 64 blocks of 4 words each, then 128 words starting at address a fixed address, and finally 16 blocks of 8 words each.
- `copy_pattern_data`: Copies pattern data from a source table to a destination buffer, processing sequences of words and terminating each sequence with a -1 marker.
- `frag_subq_bcc`: Short code fragment that subtracts 2 from a fixed memory address, then subtracts 4 from the memory at an offset from a2, then subtracts 7 from an indexed entry from a0, then branches if the carry flag is clear.
- `update_tile_coordinates`: Processes coordinate data from memory locations and writes transformed values to specific offsets in a memory area starting at address f000.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `load_tile_data`: Loads tile data from memory locations calculated using input parameters, copying 16 words from two source addresses to two destination addresses in a loop.
- `adjust_coordinate_value`: Reads a value from a global memory location, modifies it by adding 2 and masking with 4094, then uses this adjusted value as an address to read another value.
- `update_sprite_positions`: Updates sprite positions by adding input values to coordinates, storing results in global variables and calling another routine to process the data.
- `update_object_data`: Updates object data by copying values from a source buffer to an object structure, handling termination conditions and maintaining proper indexing through a loop.
- `copy_pattern_data_2`: Copies pattern data from a source location to multiple destination locations using nested loops with specific offsets and counters.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `load_background_data`: Loads background data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `increment_and_reset_counters`: Increments a counter and checks if it reaches zero after masking with 15; if so, increments another counter and continues with a sequence of operations including resets and calls to other routines.
- `load_sprite_data_3`: Loads sprite data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `process_joystick_input`: Reads joystick input from hardware registers, processes button states using bitwise operations, and stores the result in a global variable.
- `read_joystick_input`: Reads joystick input from hardware registers, processes button states using bitwise operations, and stores the result in a global variable.
- `update_color_palette`: Calculates color values based on input data, writes these values to multiple color registers, and updates a palette table with 32 color entries.
- `initialize_display_registers`: Waits for a specific interrupt signal, configures display timing and DMA control registers, clears memory areas, and sets up copper list pointers for video rendering.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_6`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_4`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.

### Cortex (Europe).adf:SPACE (raw code file, load address unknown)

- `initialize_system`: Initializes system memory regions by clearing large blocks of RAM, configures interrupt and DMA control registers, and performs a series of subroutine calls with specific register values before returning.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `decrement_timer_and_spawn_object_slot`: Decrements a global word counter at a fixed address and returns if the result is non-negative.
- `initialize_level_and_display_data`: Copies word fields from a source structure in a1 into a destination structure in a0, sets type and flag words at offsets 8, 16, 18, and 20 based on global counters, decrements three global countdown variables, and clears a global flag when one reaches zero.
- `check_linked_list_entry_validity`: Reads a global counter at a fixed address, shifts it right by 4 bits, adds the value of a global variable at a fixed address, and compares the result against a long word stored in the node pointed to by a global pointer at a fixed address.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `copy_tile_data_to_bitplane_memory`: Reads a 16-bit tile index from a global table at a fixed address, multiplies it by 160 to compute an offset into a source table at a fixed address, then copies five words per row across 16 rows into chip RAM at 48640 with a stride of 80 bytes per row.
- `update_display_buffers`: Updates display buffer pointers and calls a data loading routine while incrementing a counter, then jumps to another routine when counter reaches 16.
- `load_sprite_data`: Loads sprite data from multiple source addresses into a destination buffer with specific offsets and increments, then returns.
- `initialize_buffer_loop`: Initializes buffer pointers and loops through data with specific increments until counter reaches 16, then returns.
- `handle_audio_video`: Handles audio and video register updates including sound channels, display registers, and interrupt control, then calls another routine before returning.
- `scan_sprite_table_for_free_slot_2`: Loads a fixed source address into a0 and a chip-RAM destination at 17000 into a1, clears d7 as a loop counter, then checks if the word at a0 is -1.
- `copy_bitmap_data_to_chip_memory`: Checks whether the word at offset 28 of the structure in a0 is 65535 and skips if so.
- `scan_structure_entries_for_free_slot`: Loads a structure pointer from global address a fixed address into a0 and a table base at a fixed address into a1, then clears d7.
- `frag_move_bra`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `transform_sprite_bitmaps`: Computes a screen position from global coordinates and a structure field, then copies five rows of 16-bit words from a source bitmap table (indexed by a multiplier of 192) into a destination buffer at offset 64 in a1, zeroing every sixth word.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_table_index_from_bounds`: Subtracts d0 from d2 to get a difference, stores it in d2 and copies it to d0 as the upper bound.
- `frag_movem_clr_cmp_ble_or_sub_bra_2`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_2`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compare_shifted_values_for_index_lookup`: Subtracts d0 from d2 to get a difference in d0, multiplies the original d4 by 10 and adds a fixed address to form a table pointer in a0.
- `adjust_index_via_shifted_comparisons`: Compares d1 shifted right by 1 against d0, incrementing d4 by 2 when less; then compares d1 shifted left by 1 against d0, adding another 2 if still less; finally compares d0 shifted right by 1 against d1, adding a last 2 if greater.
- `activate_eligible_table_entries`: Loads a base address of a 64-entry table with 16-byte stride into a0 and clears a counter in d7.
- `render_entity_tiles_to_bitplane_2`: Computes a base screen row from a global scroll value and iterates over up to 64 entity slots of 16 bytes each, checking each entity's Y-position for on-screen visibility.
- `mark_entity_offscreen`: Reads the Y-position word at offset 2 of the entity structure in a0, shifts it right by 4, and subtracts a global scroll variable; if the result is negative (entity above the visible area), stores -1 into the entity's active flag at offset 0.
- `render_entity_tiles_to_bitplane`: For each active entity slot (type field at offset 10 equal to 2), computes a chip-RAM bitplane destination from the entity's position fields and a global scroll value, then copies five words of tile data per row across sixteen rows spaced by hardware bitplane strides into that destination.
- `frag_move_jmp`: Short code fragment that copies 7 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_sprite_tiles_to_vram`: Computes a chip-memory destination address from a position value and an entity field, then copies 16 words of tile data from a source table (indexed by a counter in d7 with stride 320) into five separate chip-memory regions spaced at offsets 0, 32768, 49152, and 65536 from the destination base, advancing the destination by 80 bytes per iteration.
- `scan_map_for_active_tiles`: Computes a camera row offset by multiplying a global value by 16, adding another global, then shifting right by 4, and stores the result in a global variable.
- `frag_clr_move_lsr_add_sub_bpl_jmp`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then adds 2 to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `spawn_objects_from_template`: Iterates over up to 128 object slots of 64 bytes each, checking a visibility condition against a global scroll value and a horizontal range of 0 to 27.
- `spawn_object_from_template`: Computes an absolute position by adding coordinates from two source structures into a destination structure, then copies thirty-nine longwords of graphics data from a global template table to a specific memory slot.
- `blend_tile_rows_into_buffer`: Shifts a block of longwords in the structure pointed to by a6 upward by one slot using a loop of thirty-nine copies, then iterates eight times over source data at a chip-RAM address computed from d0 multiplied by 192 plus an offset.
- `read_sprite_data_to_globals`: Computes a chip-RAM address from two input coordinates by shifting each right four bits, scaling one by 320 and doubling the other, then reads nine words at fixed offsets (0, 320, and 640 bytes) across three rows and stores them into consecutive global word variables starting at an absolute address.
- `fill_memory_regions_with_ones`: Fills a block of 64 entries of four longwords each at an absolute address with the value -1, then fills 2047 consecutive longwords at another absolute address with -1, and finally writes pairs of longwords at offsets 0 and 24 across sixteen 32-byte-strided slots at a third absolute address, all set to -1.
- `load_pointer_from_fixed_table`: Masks the lower 16 bits of d0, doubles it, adds a base offset to form an address into a global table, and loads a longword pointer from that entry.
- `copy_header_and_sublist_words`: Copies six words from the source structure in a0 to offsets 2 through 12 of the destination in a1, then stores -1 at offset 14.
- `unpack_level_tile_data`: Unpacks compressed level tile data into chip RAM at 61440, writing word tiles to two planar bit-map buffers and setting up collision attributes with a high-bit flag for solid tiles.
- `place_sprites_with_offsets`: Loops up to six times reading entries from a source list in a0, copying a word from a1 into each entry, then if the type field at offset 6 is not -1 it computes a destination address by multiplying that field by 16 and adding a base, stores two accumulated coordinate offsets plus one into fields of a structure there, and calls another routine to process tile data for that sprite.
- `deactivate_sprites_by_clearing`: Loops up to six times reading entries from a source list in a0, copying a word from a1 into each entry, then if the type field at offset 6 is not -1 it writes -1 into that field and also writes -1 into the first word of the corresponding structure in a table indexed by multiplying the type field by 16 and adding a base address.
- `copy_tile_block_to_screen`: Reads a pointer from a global table indexed by the low nibble of d0 multiplied by 4, then performs a triple-nested loop copying words from source rows into destination memory: an inner loop of nineteen word copies, a middle loop of eleven row advances with a stride jump, and an outer loop of eight iterations advancing the destination by twenty words each time.
- `build_full_screen_map`: Iterates over a 40-by-12 grid using two counters, computing source addresses from a global table entry multiplied by 160 plus a base, then copies fifteen rows of five words each (at offsets 0, 32, 64, 96, and 128 bytes) into a destination buffer in chip RAM at offset an address, advancing the destination by eighty bytes per row.
- `frag_move_add_and_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `advance_scroll_and_wrap_columns`: Increments a global column counter at one address and compares it to 20; when equal, adds 20 to a second global row-offset variable and checks if it reaches 160.
- `draw_two_adjacent_map_columns`: Reads two global word values as coordinates, adds twenty to each to form the first argument pair and calls another routine, then decrements the first coordinate by one and adjusts the second by nineteen to form a second argument pair and calls the same routine again.
- `copy_map_column_to_buffer`: Takes two coordinates in d0 and d1, computes source and destination addresses from them using multiplication by 320 and 2 respectively plus fixed base offsets, then loops eleven times reading a row index from the source table, multiplying it by 160 to find a tile source, and copying fifteen rows of five words each (at byte offsets 0, 32, 64, 96, and 128) into the destination with an eighty-byte stride per row.
- `compute_bitmasks_copy_word_table`: Reads a global word value, shifts it right by 3 and masks off the low bits to form an offset added to five base addresses (starting at a fixed address in steps of 16384), storing each result as a full 32-bit word into a table at offset 10 through 42 of a structure.
- `init_display_hardware`: Waits for the bit-five interrupt flag, clears it after a delay loop, then sets display mode registers, zeroes eight chip memory regions, copies thirty-two color words and a COP2-length block from tables, stores the COP1 list address at offset 128 of the custom structure, loads a value from offset 136, writes DMACON to enable DMA channels, and returns.
- `frag_move_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.

### Cortex (Europe).ipf#adf:SPACE (raw code file, load address unknown)

- `initialize_system_2`: Initializes system memory regions by clearing large blocks of RAM, configures interrupt and DMA control registers, and performs a series of subroutine calls with specific register values before returning.
- `frag_tst_bne_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `decrement_timer_spawn_object_slot`: Decrements a global word timer by one and returns if still non-negative; otherwise computes an index from two global coordinates into a table at offset a fixed address, reloads the timer from word offset 2 of the selected entry, then scans up to 14 slots of 32 bytes each starting at a fixed address for one whose first word equals -1.
- `init_level_entity_slot`: Initializes a 26-byte entity slot pointed to by a0 by copying four word fields from a source record in a1, setting type to 5 and active flag to 1, then decrements three global countdown timers and clears a fourth when it reaches zero.
- `validate_pointer_and_update`: Computes a 16-bit value by shifting a global word right by 4 bits and adding another global word into it, then loads a pointer from a global variable and checks whether the long word at that pointer equals 65534; if not, it branches away.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra_2`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `deinterleave_word_table_rows`: Reads 20 two-byte indices from a table at a fixed address, each used as an offset into a source area at a fixed address (scaled by 160), and copies five words per index from that source into a destination buffer at 48640 with a stride of 80 bytes between the five word slots.
- `update_display_buffers_2`: Updates display buffer pointers and calls a data loading routine while incrementing a counter, then jumps to another routine when counter reaches 16.
- `load_sprite_data_2`: Loads sprite data from multiple source addresses into a destination buffer with specific offsets and increments, then returns.
- `initialize_buffer_loop_2`: Initializes buffer pointers and loops through data with specific increments until counter reaches 16, then returns.
- `initialize_audio_dma`: Sets up audio DMA registers and configures bit 15 of DMACON to enable DMA channels, then returns.
- `iterate_bitmap_structures_in_loop`: Loops up to 16 times using a counter in d7, checking whether the word at offset 0 of the structure in a0 equals 65535 and branching out if so.
- `copy_sprite_planes_to_chip_ram`: Scans up to 16 sprite table entries for one whose first word equals 255, marks it as used by writing -1 into that word, then copies 16 rows of 80-byte data from a source buffer (in a1) into five separate chip-RAM plane regions offset by 16384 bytes each from the pointer stored at offset 28 of the sprite entry.
- `scan_sprite_table_for_free_slot`: Loads a fixed source address into a0 and a chip-RAM destination at 17000 into a1, clears d7 as a loop counter, then checks if the word at a0 is -1.
- `frag_move_bra_3`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `transform_sprite_bitmaps_2`: Computes a screen position from global scroll offsets and parameters at offsets 2, 4, and 6 of the structure in a0, storing the result at offset 24.
- `frag_movem_clr_cmp_ble_or_sub_bra_3`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_3`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_table_index_from_difference`: Subtracts d0 from d2 to form a difference, scales d4 by 8 and adds a fixed base offset to compute a table address in a0, then adjusts the byte offset in d4 through up to three comparisons between shifted values of d1 and d0.
- `frag_movem_clr_cmp_ble_or_sub_bra_4`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_4`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_quadrant_from_coordinate_delta`: Subtracts d0 from d2 to get a delta in d0, multiplies the original d4 by 10 and adds it to a global table base to form a pointer in a0.
- `adjust_index_and_read_table_word`: Adjusts a byte offset in d4 by adding 2 through up to three successive comparisons between shifted values of d1 and d0, then reads a 16-bit word from the address in a0 plus that offset into d0.
- `activate_table_entries_conditionally`: Loops 64 times over a table of 16-byte entries starting at a fixed address, checking each entry's first word for not-equal-to-minus-one and its word at offset 10 for zero.
- `render_entity_tiles_to_bitplane_3`: Computes a scroll-adjusted screen row from global coordinates, then iterates over up to 64 entity slots of 16 bytes each starting at a fixed address, checking each entity's type word for -1 (inactive).
- `mark_entity_offscreen_2`: Reads the Y-position word at offset 2 of the entity structure in a0, shifts it right by 4, and subtracts a global scroll variable; if the result is negative (entity above the visible area), stores -1 into the entity's active flag at offset 0.
- `render_entity_tiles_to_bitplane_2_2`: Iterates over up to 64 entity slots, computes a screen-row offset from a global scroll value and each entity's Y-position, then copies five groups of tile words from a source table into chip memory at computed bitplane addresses spaced by a row stride.
- `frag_move_jmp_2`: Short code fragment that copies 7 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_sprite_tile_block`: Computes a destination address from a base offset derived from a global variable and a field at offset 4 of the structure in a0, then computes a source address from a register value scaled by 320 plus a fixed offset.
- `scan_fragment_grid_for_spawns`: Computes a camera-derived reference value by reading two global variables, multiplying one by 16, adding the other, then shifting right by 4 and storing the result in a third global.
- `frag_clr_move_lsr_add_sub_bpl_jmp_2`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then adds 2 to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `spawn_objects_from_template_list`: Iterates over up to six template entries at offset 16 of the structure in a0, checking each for a valid type (not -1), a horizontal position within bounds relative to a global scroll value, and an unused slot (offset 6 equals -1); for each qualifying entry it searches through a table of 64 object slots starting at a fixed address for a free one, then copies the template's coordinates and attributes into that slot.
- `spawn_object_from_template_2`: Populates an object slot by combining base coordinates from one structure with offset values from another, storing the summed position and type fields into the destination at offsets 2 through 12, then copies a block of 39 longwords from a source table indexed by a global scroll value to a destination buffer indexed by a slot counter.
- `shift_and_blend_map_rows`: Shifts a block of longwords in the structure at a6 upward by one slot using a loop of 39 iterations, then blends eight rows of five longwords each from a source table addressed via d0 into the shifted destination: each destination longword is ANDed with the first source word and ORed with a corresponding offset word from the same source row.
- `read_map_words_to_globals`: Computes a chip-memory address from two coordinate registers d0 and d1 by shifting each right by 4, scaling d1 by 320 and doubling d0, then reads nine words at offsets 0, 320, and 640 from that address across three groups and stores them into consecutive global word variables starting at a fixed address.
- `fill_memory_regions_with_ones_2`: Fills three separate memory regions with the value -1: first 256 longwords at an absolute address in a loop of 64 iterations, then 2047 longwords starting at another fixed address, and finally 32 longwords spread across a third region at a stride of 32 bytes in a loop of 16 iterations.
- `validate_and_load_sprite_pointer`: Masks d0 to 16 bits, doubles it, adds a fixed offset of 46092 bytes to form an address in a0, then dereferences that address to load another pointer into a0.
- `copy_terminated_word_groups`: Copies groups of three words from the source buffer in a0 into the destination buffer in a1, appending a 65535 sentinel after each group of three.
- `copy_level_data_to_bitmaps`: Copies 16-bit word data from a source table at chip RAM offset a fixed address into two destination buffers in chip RAM (offsets 62468 and 62980 for the first pair, 63492 and 64004 for the second), reading 16 rows of four words each with a stride of 2 bytes per row.
- `place_objects_with_tile_blend`: Loops up to 6 times over entries in a0, copying words from a1 into each entry; for each valid entry it computes an object slot index multiplied by 16, adds base offsets from d4 and d5 to set position fields at offsets 2 and 4 of the object structure, stores type and data values, then calls another routine to blend tile data from chip memory into a second buffer addressed via the scaled index.
- `clear_object_entries_and_slots`: Loops up to 6 times over entries in a0, copying words from a1; for each valid entry it reads an object slot index from offset 6 of the entry, then writes -1 to both the entry's type field at offset 6 and the first word of the corresponding object structure in a table at a fixed base address, effectively removing those objects.
- `copy_screen_block_from_source`: Copies an 8-by-19 block of words from a source buffer selected by a low-nibble index into a global table through a pointer lookup; the copy uses three nested loops with row strides of 20 words in the destination and 143 words between column groups.
- `build_planar_bitmaps_from_tiles`: Iterates over a 40-by-12 grid, computing source tile addresses from a map table and copying five words per cell (at offsets 0, 32, 64, 96, and 128) into four separate planar bit-map buffers in chip memory at fixed base addresses with indexed offsets of 32768, 49152, and 65536 bytes.
- `frag_move_add_and_cmp_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `advance_scroll_and_wrap_columns_2`: Increments a global column counter at one address and compares it to 20; when equal, adds 20 to a second global row-offset variable and checks if it reaches 160.
- `call_copy_routine_twice_with_offsets`: Reads two global word coordinates, adds offset 20 to both and combines them into arguments, then calls another routine; repeats with the first coordinate decremented by 1 and the second incremented by 13, making two calls total with slightly different positions.
- `copy_bitmaps_and_read_joystick`: A multi-entry routine: one entry copies an 11-by-15 block of words from a tile source into planar bit-map buffers using indexed offsets; another entry reads CIAA_PRA to decode joystick direction bits (up, down, left, right) and a fire-button state from CHIPRESTART, combining them into a single byte stored in a global variable.
- `compute_bitplane_modulos_and_copy_coplist`: Reads a global word, shifts it right by 3 and masks to get a base value added to five chip memory addresses starting at a fixed address in steps of 16384.
- `initialize_display_and_load_coplist`: Waits for bit 5 of INTENAR to be set, then spins a delay loop of 1024 iterations.
- `frag_move_rts_3`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
