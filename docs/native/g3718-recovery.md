# Game 3718 (fred (1989)(ubi soft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03718). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (917184 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 399 of 399 named (0 author symbols), 399 of 399 described (211 by rule, 168 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 637 of 637 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 26112 bytes, 198 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5636 of 5636 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 24418 |
| data | 892728 |
| padding | 38 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Fred (1989)(UBI Soft).adf:bootblock | 1 | 156 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 893 | 25 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2230 | 162 |
| Fred (1989)(UBI Soft).adf bytes 10240-32256 (code never loaded by a reference run) | 1 | 1606 | 141 |
| Fred (1989)(UBI Soft).adf bytes 32768-36864 (code never loaded by a reference run) | 1 | 748 | 57 |

## Cases handled

- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 328 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 306 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: bytes 10240-32256 look like code no run loaded: recovered position-independently (load address unknown)
- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: bytes 32768-36864 look like code no run loaded: recovered position-independently (load address unknown)
- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: 2 logged loads cover 26112 bytes of the image
- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: 21 track-loaded blocks found in recovered runtime segments and classified through them
- fred (1989)(ubi soft)/Fred (1989)(UBI Soft).adf: blocks 2-4 (bytes 1024-2560) outside the filesystem hold data, not code (opcode density 0.014, entropy 3.29)
- 1 packed track region(s), 861696 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Fred (1989)(UBI Soft).adf:bootblock

- `frag_move_bsr_addq_movea_moveq_rts`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to a0, then loads 0 into d0, then returns.
- `load_amigados_hunk_executable`: Loads an AmigaDOS executable by allocating memory through the exec library, reading each hunk's size and memory flags, and processing code, data, BSS, 32-bit relocation and symbol blocks.
- `dispatch_hunk_relocation_codes`: Calls another routine to read a value, subtracts 999 from it and branches on the result through a jump table to handle AmigaDOS hunk type codes for executable loading and relocation.
- `initialize_dma_transfer`: Initializes a direct memory access transfer structure pointed to by a global variable, then updates the global variable's fields including a counter and status flag before branching to a common exit point.
- `frag_link_move_bsr_subq_movea_addq_unlk`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then calls another routine, then subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to a6, then adds 4 to the memory at an offset from a2, then copies the memory at a6 to d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `call_helper_repeatedly`: Calls its helper once for each unit of its argument and stops when the count reaches zero.
- `frag_link_movem_move_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d4, then jumps to another point in the code.
- `store_values_into_output_buffer`: Reads a pointer from offset 8 of the frame in a5, advances that pointer by 4 bytes, calls another routine to obtain a value, stores the returned value at the pointer location, decrements a counter in d4, and loops back while the counter is greater than zero.
- `call_free_mem`: Wrapper that calls the exec library function FreeMem and returns its result to the caller.
- `call_do_i_o`: Wrapper that calls the exec library function DoIO and returns its result to the caller.
- `call_alloc_mem`: Wrapper that calls the exec library function AllocMem and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_color_components`: Processes color components from a source table by applying multiplication and division operations, storing results in a destination table while cycling through different multipliers.
- `process_color_components_reverse`: Processes color components from a source table by applying multiplication and division operations, storing results in a destination table while incrementing multipliers from zero to fifteen.
- `frag_link_clr_bra`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `copy_color_data`: Copies color data from a source table to a destination table using indexed addressing with pre-calculated offsets, and updates multiple counters and pointers during the process.
- `update_game_state`: Updates game state variables based on comparisons between different values, including decrementing counters and modifying frame-related parameters when certain conditions are met.
- `update_game_counters`: Updates various game counters and flags based on comparison results between different values, including incrementing a frame counter and modifying a decrementing timer.
- `frag_link_movem_lea_movea_move_sub_move`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a4 into a6, then copies a6 to a2, then copies the memory at an offset from a2 to d5, then subtracts the memory at an offset from a4 from d5, then loads 0 into d6, then copies the memory at a2 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_cmp_bge_moveq_bra`: Short code fragment that compares d5 with 96, then branches if the comparison was greater or equal, then loads 254 into d6, then jumps to another point in the code.
- `frag_cmp_ble_moveq_bra`: Short code fragment that compares d5 with 84, then branches if the comparison was less or equal, then loads 2 into d6, then jumps to another point in the code.
- `frag_cmp_ble_moveq_bra_2`: Short code fragment that compares d5 with 80, then branches if the comparison was less or equal, then loads 4 into d6, then jumps to another point in the code.
- `frag_cmp_ble_moveq_bra_3`: Short code fragment that compares d5 with 137, then branches if the comparison was less or equal, then loads 4 into d6, then jumps to another point in the code.
- `handle_numeric_conditions`: Processes a numeric value through a series of conditional checks with specific thresholds, updating a register based on the comparison results.
- `validate_and_update_position`: Validates a position value against boundary conditions and updates it in a global structure if valid, then calculates and stores related coordinates.
- `copy_structure_data`: Copies data from multiple source structures to corresponding destination structures, performing specific memory operations for different data types.
- `update_and_validate_structures`: Updates values in multiple structures and validates conditions, modifying structure fields based on comparison results and incrementing pointers.
- `process_active_structures_backward`: Processes active structures in reverse order, calling a function with specific parameters from each structure and decrementing a pointer until reaching a boundary.
- `process_active_structures_forward`: Processes active structures in forward order, calling a function with specific parameters from each structure and incrementing a pointer until reaching a boundary.
- `store_result_and_call`: Stores a 32-bit value from a routine call into a global variable, then calls another routine with two parameters from global memory locations.
- `state_machine_handler`: Implements a state machine that conditionally calls different routines based on the value of a global byte variable, updating the variable's state after each call.
- `process_object_data`: Processes object data by calculating offsets, performing conditional operations based on specific values, and updating various fields in a structure depending on the input parameters.
- `update_position_and_call`: Updates position coordinates for objects in a list, calls a routine with calculated parameters, and sets global variables when encountering a specific object type.
- `apply_gravity_and_update`: Applies gravity to objects by incrementing vertical velocity, updates position coordinates, and modifies object state based on boundary conditions and velocity thresholds.
- `process_object_states`: Processes object data by calculating offsets, performing conditional operations based on specific values, and updating various fields in a structure while managing a state machine with multiple branches.
- `initialize_object_state`: Initializes an object's state by setting a specific field to a constant value, calling another routine for processing, and incrementing a pointer until it reaches a boundary condition.
- `process_structures_and_update_flags`: Processes multiple structures, updates flags based on conditions, and calls various routines with calculated parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_joystick_input`: Reads joystick state from hardware registers and updates global position variables based on movement and button presses.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `synchronize_display`: Synchronizes display operations by waiting for vertical blanking periods and frame counter conditions, then swaps two memory locations and calls a copper list setup routine.
- `frag_tst_bne_not_move_jsr_rts`: Short code fragment that tests the memory at an offset from a7, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then inverts the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a4, then calls another routine, then returns.
- `frag_tst_beq_not_move_lea_jsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then inverts the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a4, then loads the address of the memory at an offset from a4 into a0, then copies a0 to the memory at an offset from a4, then calls another routine, then returns.
- `update_global_vars`: Updates two global variables with values from a structure referenced by a6, then branches to a common exit point.
- `frag_lsl_lea_move_jsr_unlk_rts`: Short code fragment that shifts d0 left by 2, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to the memory at an offset from a4 (2 times in a row), then calls another routine, then copies the top of the stack to d0, then removes the stack frame held in a6, then returns.
- `decode_sequence`: Processes a sequence of bytes from a source buffer, updating internal tables and copying data to destination buffers based on decoded values.
- `frag_move_bne_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies d1 to d0, then copies an indexed entry from a3 to d5, then branches if the last result was not zero, then copies d0 to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies an indexed entry from a3 to d0, then copies 0 to the stack (2 times in a row), then jumps to another point in the code.
- `update_counter`: Updates a counter based on values from memory locations and performs conditional jumps based on comparisons, then returns.
- `frag_move_lea_bra`: Short code fragment that copies an indexed entry from a3 to d0, then loads the address of the memory at an offset from a5 into a6, then copies an indexed entry from a6 to d2, then copies d0 to the stack, then copies d2 to the stack, then loads the address of the memory at an offset from a5 into a6, then copies an indexed entry from a6 to d1, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies d2 to d1, then copies d1 to the memory at a1 (advancing a1), then copies the top of the stack to d2, then copies the top of the stack to d0, then branches if the last result was zero, then copies d2 to d1, then jumps to another point in the code.
- `frag_move_subq_dbra_bra`: Short code fragment that copies the memory at an offset from a5 to d7, then subtracts 1 from d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `manage_memory_operations`: Coordinates multiple memory allocation and validation operations by calling helper routines with stacked parameters and returns the final processed value.
- `coordinate_memory_handling`: Manages memory operations through a sequence of allocation, validation, and processing calls while maintaining stack-based parameter handling.
- `rotate_bits`: Performs bit rotation operations on data stored at specific offsets in memory, updating values through a loop that runs 16 times.
- `frag_bsr_divu_swap_rts`: Short code fragment that calls another routine, then divides d0 by the memory at an offset from a7 (unsigned), then swaps the halves of d0, then returns.
- `execute_blitter_sequence`: Performs a sequence of operations involving blitter hardware registers, waits for the blitter to become idle, and executes a library function and an indirect function call.
- `setup_blitter`: Configures several blitter hardware registers including control and data modification settings, then calls library functions to manage blitter operations.
- `setup_blitter_transfer_parameters`: Configures a series of memory locations with values for a blitter operation and sets specific parameters via registers.
- `configure_audio_interrupts`: Sets up audio interrupt handlers by configuring hardware registers and calling the system's AddIntServer function with specific parameters.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `update_sprite_attributes`: Processes sprite configuration bits and updates corresponding attributes in a structure, including position, visibility, and rendering flags, while iterating through four sprite entries.
- `find_record_by_key`: Searches a zero-terminated list of three-word records for the key passed in a data register and leaves its address register pointing at the matching record.
- `frag_move_andi_rts`: Short code fragment that copies d5 to the memory at an offset from a6 (2 times in a row), then masks the condition codes with 254, then returns.
- `frag_move_andi_rts_3`: Short code fragment that copies d5 to the memory at an offset from a6, then masks the condition codes with 254, then returns.
- `frag_move_andi_rts_4`: Short code fragment that copies d5 to the memory at an offset from a6, then masks the condition codes with 254, then returns.
- `initialize_structure`: Initializes a data structure at offset 26 of a memory area pointed to by a6, then performs a series of indexed lookups and assignments using a table pointer from a0 and offsets calculated from the input value in d0.
- `update_flags_and_values`: Processes bit flags from input data to update various byte values in a memory area, including conditional operations based on bit tests and updates to a counter variable.
- `update_audio_channels_2`: Updates audio channel parameters including volume, period, and length using data from a table, then sets up DMA control and updates state flags.
- `frag_tst_beq_cmp_bne_moveq_lsl_ori_move`: Short code fragment that tests d3, then branches if the last result was zero, then compares d3 with 1, then branches if the last result was not zero, then loads 1 into d2, then shifts d2 left by d7, then merges 33280 into d2, then copies d2 to a fixed memory address, then copies 2 to the memory at a2, then jumps to another point in the code.
- `update_audio_channels`: Updates audio channel parameters including volume, period, and length using data from a table, then sets up DMA control and updates state flags in a global structure.
- `process_audio_data`: Updates audio parameters by reading from a table, modifying counters and flags, and performing arithmetic operations on values stored in the structure pointed to by a0.
- `frag_bset_rts`: Short code fragment that sets bit 2 of the memory at an offset from a0, then returns.
- `update_channel_counter`: Increments and manages a channel counter based on comparisons with threshold values, resetting the counter when thresholds are exceeded.
- `decrement_and_process`: Decrements a counter at offset 43 of a structure, clears bit 0 of another field, and processes data from two buffers based on conditional checks.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_addq_and_lsl_movea_adda_bra`: Short code fragment that copies a0 to the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then masks d0 with 255, then shifts d0 left by 1, then copies the memory at an offset from a6 to a0, then copies an indexed entry from a0 to a0, then adds the memory at an offset from a6 to a0, then copies a0 to the memory at an offset from a3, then jumps to another point in the code.
- `initialize_sound_channel`: Initializes sound channel data structures by clearing multiple registers and setting specific bits, then performs volume calculations and updates global variables.
- `frag_btst_bne_beq_and_move_bra`: Short code fragment that tests bit 6 of d0, then branches if the last result was not zero, then tests bit 5 of d0, then branches if the last result was zero, then masks d0 with 31, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_and_lea_move_bra`: Short code fragment that masks d0 with 15, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a3 (2 times in a row), then jumps to another point in the code.
- `load_and_process_data`: Loads data from a table using a counter value, processes the data, and stores results in a structure.
- `frag_lea_and_lsl_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then masks d0 with 7, then shifts d0 left by 2, then copies an indexed entry from a0 to the stack, then returns.
- `compute_channel_volume_output`: Subtracts an attenuation taken from the channel's field from a helper's level, floored at zero, and writes the result with a second helper value into the channel's two output words.
- `clear_dma_control_register`: Writes zero to the DMA control register and sets a global variable to a bit mask built from the low six bits of an input value.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a3 to a0, then copies the memory at a0 (advancing a0) to the memory at an offset from a3, then copies a0 to the memory at an offset from a3, then jumps to another point in the code.
- `initialize_and_process`: Initializes multiple fields in a structure pointed to by a2, clears several bytes and words, sets bit 0 of a field, and updates a pointer in the structure.
- `initialize_buffer_data`: Reads a byte from a buffer, updates pointers, clears multiple fields in a structure, sets specific bits, and stores the updated pointer back to the structure.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_lea_moveq_move_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies an address to a1, then loads the address of the memory at an offset from a4 into a6, then loads 15 into d0, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at a1 (advancing a1), then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_move_beq_addq_jsr_bra`: Short code fragment that copies the memory at an offset from a4 to a1, then copies a1 to d0, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then adds 8 to d0, then copies the memory at an offset from a4 to a6, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to a1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `allocate_memory_block`: Allocates a memory block from a pool and initializes its header fields with data from the stack and a global variable, then updates the pool pointer.
- `free_memory_block`: Frees a memory block by removing it from a linked list and calling a cleanup routine through a function pointer in a global table.
- `setup_copper_list`: Writes a series of 16-bit values to a copper list structure, incrementing the target address and adding a constant value after each write operation.
- `initialize_copper_data`: Initializes a copper list data structure by copying values from global variables to specific offsets in memory, then writes a fixed pattern of 16-bit values with incrementing addresses.
- `execute_function_pointers`: Iterates through an array of function pointers, calling each one if its corresponding entry is non-zero, processing up to eight entries in sequence.
- `frag_movea_lea_moveq_tst_bne_move_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then loads the address of the memory at an offset from a4 into a0, then loads 7 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_cmpa_bne_clr_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then loads the address of the memory at an offset from a4 into a0, then loads 7 into d0, then compares a1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_dbra_rts_2`: Short code fragment that loops back while counting down d0, then returns.
- `initialize_video_system`: Configures video display registers including color settings, DMA control, and copper list pointers while allocating memory for graphics operations.
- `free_memory_and_clear_interrupt`: Frees a memory block and removes an interrupt server, then writes a value to a hardware register and calls another routine.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_rts`: Short code fragment that copies 33792 to the memory at an offset from a2, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1024 to the memory at an offset from a2, then returns.
- `setup_dma_transfer_4`: Configures multiple DMA control registers with specific values and sets up transfer parameters for graphics operations using bit manipulation and memory addressing.
- `copy_table_entries`: Copies byte values from a lookup table using indices from two source locations and stores them back to the original locations, processing a grid of data with nested loops.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a7 to the memory at an offset from a4 (2 times in a row), then returns.
- `frag_move_asr_add_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then shifts d0 right by 4, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then adds 15 to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a4, then returns.
- `wait_blitter_idle_keep_value`: Spins while the blitter busy flag is set, then returns its data register unchanged.
- `compare_strings_case_insensitive`: Compares two strings character by character, converting lowercase letters to uppercase before comparison, and returns the difference between the first differing characters.
- `frag_move_ext_tst_bne_moveq_bra`: Short code fragment that copies d4 to d3, then sign-extends d3, then tests d3, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `process_object_fields`: Updates multiple fields in a structure referenced via a global variable, including coordinates, flags, and a status byte, then checks a condition and returns 0 or 1 based on that check.
- `check_condition_and_return`: Calls a routine, checks if the result is zero, and returns 0 if so, otherwise returns 1.
- `frag_clr_bra`: Short code fragment that clears d0, then jumps to another point in the code.
- `compare_and_count_matches`: Compares memory blocks pointed to by two addresses, decrementing a counter and branching based on comparison results, with a loop that continues until 50 iterations or a match is found.
- `frag_adda_addq_cmp_blt_moveq_bra`: Short code fragment that adds 20 to a3, then adds 1 to d4, then compares d4 with 50, then branches if the comparison was less, then loads 255 into d0, then jumps to another point in the code.
- `frag_link_move_muls_movea_adda_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d3, then multiplies d3 by 20 (signed), then copies d3 to a6, then adds the memory at an offset from a4 to a6, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a5, then returns.
- `frag_link_move_subq_asl_lea_bsr_addq_un`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d3, then subtracts 1 from d3, then shifts d3 left by 3, then loads the address of the memory at an offset from a4 into a6, then copies an indexed entry from a6 to the stack, then calls another routine, then adds 2 to a7, then removes the stack frame held in a5, then returns.
- `save_and_compare`: Saves d4 on the stack, calls another routine with data from a global variable, then compares the result with -1 and branches if not equal.
- `frag_move_bsr_addq_bra`: Short code fragment that copies d4 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `setup_dma_transfer`: Sets up DMA transfer parameters when a condition is met, clears a flag, and sets another flag to 1.
- `frag_link_move_asl_lea_movea_adda_bra`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to d3, then shifts d3 left by 3, then loads the address of the memory at an offset from a4 into a6, then copies d3 to a2, then adds a6 to a2, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to the memory at a2, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies the memory at an offset from a5 to d3, then adds d3 to the memory at a2, then jumps to another point in the code.
- `frag_move_muls_movea_adda_add_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then multiplies d3 by 20 (signed), then copies d3 to a6, then adds the memory at an offset from a4 to a6, then copies the memory at an offset from a6 to d3, then adds the memory at an offset from a5 to d3, then copies d3 to the memory at a2, then jumps to another point in the code.
- `frag_sub_beq_subq_move_movea_unlk_rts`: Short code fragment that subtracts an address from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then copies the memory at a2 to d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_link_move_and_cmp_bne_moveq_unlk_r`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then copies the memory at an offset from a5 to d4, then masks d4 with an address, then compares d4 with the memory at an offset from a4, then branches if the last result was not zero, then loads 1 into d0, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `frag_jsr_move_pea_lea_bra`: Short code fragment that calls another routine, then copies d4 to the memory at an offset from a4, then pushes the address of a fixed memory address onto the stack, then copies d4 to the stack, then copies the memory at an offset from a4 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_link_movem_movea_move_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to d4, then copies a2 to d3, then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_movea_addq_move_subq_cmp_bgt_bra`: Short code fragment that copies a2 to a6, then adds 1 to a2, then copies a3 to a1, then adds 1 to a3, then copies the memory at a1 to the memory at a6, then subtracts 1 from d4, then compares d4 with 0, then branches if the comparison was greater, then jumps to another point in the code.
- `process_hunk_validation`: Validates hunk type codes and performs collision calculations based on memory addresses, returning a processed result value.
- `handle_object_collision`: Processes object collision detection by comparing coordinates, calculating distance differences, and calling a validation routine with computed parameters.
- `frag_movea_add_and_tst_bne_move_bra`: Short code fragment that copies d5 to a6, then adds d7 to the memory at a6, then masks d6 with 511, then tests d6, then branches if the last result was not zero, then copies d4 to d0, then jumps to another point in the code.
- `update_and_loop_data`: Adds d7 to a2, sets d7 to 512, copies d5 to a6, loads a value from offset 12 of a3 to d3, adds the value at a6 to d3, pushes d3 to the stack, calls another routine, adjusts the stack pointer, tests d0, branches if not zero, moves d4 to d0, subtracts d6 from d0, and then branches unconditionally.
- `update_and_loop_2`: Compares d7 with d6, branches if d6 is greater than or equal to d7, moves d6 to the stack, copies a value from a global variable to a6, adds 512 to a6, subtracts d7 from a6, pushes a6 and a2 onto the stack, calls another routine, adjusts the stack pointer, adds d6 to a6, and then branches unconditionally.
- `update_and_loop`: Updates a pointer and a counter using values from registers, then performs a loop with conditional calls based on calculated parameters.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_link_move_add_moveq_lsr_asl_unlk_r`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then adds 511 to d0, then loads 9 into d3, then shifts d0 right by d3, then loads 9 into d3, then shifts d0 left by d3, then removes the stack frame held in a5, then returns.
- `validate_and_process_data`: Validates data against specific hunk type codes and processes collision information when matches are found, returning a calculated value.
- `process_collision_data`: Calculates collision distances and updates position values based on comparison results, then calls a handler routine with computed parameters.
- `update_and_process_data_2`: Compares d6 with d5, branches if d5 is greater than or equal to d6, moves d5 to the stack, pushes 12(a5) and a value from a global variable to the stack, copies a value from a global variable to a6, adds 512 to a6, subtracts d6 from a6, pushes a6 onto the stack, calls another routine, adjusts the stack pointer, sets a word at offset -16018 of a global variable to 1, adds d5 to a3, and then branches unconditionally.
- `update_and_process_data`: Updates data structures and calls routines with calculated parameters, continuing a loop until a condition is met.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `validate_hunk_type`: Checks if a value at a specific offset in the stack matches a known hunk type code, and if so, calls another routine to process it, returning zero if the match fails.
- `frag_move_jsr_addq_cmp_bne_cmpi_moveq_b`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to d4, then compares d4 with 65535, then branches if the last result was not zero, then compares the memory at an offset from a5 with 1005, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `validate_hunk_type_2`: Copies a value from offset -6418 of a global variable to a3, sets d4 to 0, tests the value at offset 12 of a3, branches if it's zero, adds 20 to a3, increments d4, compares d4 with 50, branches if less than 50, compares d4 with 50 again, and branches if not equal to 50.
- `validate_and_set_fields`: Validates hunk type codes and sets specific fields in a structure based on the validation results.
- `frag_addq_cmp_blt_moveq_bra`: Short code fragment that adds 8 to a2, then adds 1 to d5, then compares d5 with 2, then branches if the comparison was less, then loads 0 into d0, then jumps to another point in the code.
- `process_dma_entry`: Reads a word value from a table, compares it with a fixed constant, and if equal, stores a long value from the table into another structure.
- `setup_dma_transfer_3`: Adds 8 to a2, decrements d4, compares d4 with 0, branches if greater than 0, calls another routine, tests a word at offset -16016 of a global variable, branches if zero, clears that word, calls another routine, calls another routine, sets d0 to 1, and then branches.
- `update_object_fields`: Updates multiple fields in a structure referenced via a global variable, including coordinates, flags, and a status byte, then checks a condition and sets a return value based on that check.
- `tiny_clr_unlk_rts`: Small routine of 3 instructions that clears d0, then removes the stack frame held in a5, then returns.
- `setup_dma_transfer_2`: Sets up DMA transfer parameters with a different transfer type code, copies data from the stack to specific offsets in a structure, then calls a library function and checks a result flag.
- `tiny_clr_unlk_rts_2`: Small routine of 3 instructions that clears d0, then removes the stack frame held in a5, then returns.
- `clear_and_set_flag`: Clears a longword at offset 36 of a structure, sets a word at offset 28 to 9, and copies a longword from a table to offset 48 of the same structure.
- `tiny_clr_unlk_rts_3`: Small routine of 3 instructions that clears d0, then removes the stack frame held in a5, then returns.
- `set_status_flag`: Sets a status flag to value 4 at offset 28 of a structure, then copies a global variable's value to offset 48 of the same structure, and calls another routine with that global variable as parameter.
- `tiny_clr_unlk_rts_4`: Small routine of 3 instructions that clears d0, then removes the stack frame held in a5, then returns.
- `frag_link_movea_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a6, then copies 15 to the memory at an offset from a6, then copies the memory at an offset from a4 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a4 to a6, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a5, then returns.
- `process_resource_blocks`: Checks multiple conditions on global variables and calls different routines based on those conditions, performing resource management operations including memory allocation and deallocation.
- `initialize_resource_blocks`: Allocates memory for resource management operations, performs initialization checks, and returns a status value based on success conditions.
- `process_resource_blocks_2`: Pushes 56 onto the stack, copies a value from offset -7798 of a global variable to the stack, calls another routine, adjusts the stack pointer, moves the result to offset -6410 of a global variable, tests that value, branches if not zero, calls another routine, and sets d0 to 0.
- `check_and_handle_device`: Checks a device condition, updates a global variable, and calls another routine if the condition is not met.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `compare_memory_blocks`: Compares memory blocks pointed to by two addresses, decrementing a counter and branching based on comparison results, with a loop that continues until the counter reaches zero.
- `frag_bls_moveq_rts`: Short code fragment that branches if the comparison was lower or same (unsigned), then loads 1 into d0, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_movea_move_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `initialize_and_process_data_2`: Creates a stack frame in a5, saves d4 and a2 registers, pushes 65535 onto the stack, calls another routine, adjusts the stack pointer, moves the result to d4, compares d4 with -1, branches if not equal to -1, sets d0 to 0, restores registers, and returns.
- `initialize_and_process_data`: Initializes data structures and processes them through multiple library calls with various parameters.
- `initialize_structure_fields`: Copies data from a5 register area to a2 structure, sets specific fields including a byte value and clears others, then calls library functions to process the structure data.
- `frag_pea_jsr_addq_move_bra`: Short code fragment that pushes the address of the memory at an offset from a2 onto the stack, then calls another routine, then adds 4 to a7, then copies a2 to d0, then jumps to another point in the code.
- `reset_record_and_release_resources`: Releases a record's sub-block when one is present, marks the record's state as inactive and clears its counter field.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `frag_link_move_tst_bne_moveq_movea_unlk`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_pea_move_jsr_addq_movea_tst_bne_mo`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to a2, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 5 to the memory at an offset from a2, then copies the memory at an offset from a5 to the memory at an offset from a2 (2 times in a row), then copies a2 to d0, then jumps to another point in the code.
- `frag_link_move_movea_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then copies a2 to d3, then branches if the last result was not zero, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_move_moveq_jsr_addq_bra`: Short code fragment that copies 255 to the memory at an offset from a2, then copies an address to the memory at an offset from a2 (2 times in a row), then loads 0 into d3, then copies the memory at an offset from a2 to d3, then copies d3 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_456_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.

### Fred (1989)(UBI Soft).adf bytes 10240-32256 (code never loaded by a reference run)

- `copy_words_between_buffers`: Computes two addresses relative to a4 (one at offset minus 7724 for source, one at offset minus 29920 plus 2 for destination), then loops 16 times copying a word from the source buffer to the destination buffer.
- `clear_and_fill_tile_buffers`: Loads two base pointers from offsets minus 15984 and minus 15988 relative to a4, adds offset 6400 to the first and offset 6536 to the second.
- `wait_with_nested_delay_loops`: Tests a word at offset 8 of the stack frame; if zero it exits immediately.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_move_and_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then masks d0 with 127, then copies a location in the code to d0, then returns.
- `frag_move_and_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then masks d0 with 128, then returns.
- `extract_packed_bytes_from_table`: Reads a 16-bit index from offset 4 of the structure pointed to by offset 8 in the frame, uses it to compute an offset (index times 4) into a table at offset 6, reads a longword there and adds it to the table base to get an entry address.
- `frag_movea_cmpi_beq_adda_cmpa_bcs_rts`: Short code fragment that copies the memory at an offset from a4 to a5, then compares the memory at an offset from a5 with 65535, then branches if the last result was zero, then adds 22 to a5, then compares a5 with the memory at an offset from a4, then branches if the carry flag is set, then returns.
- `populate_sprite_descriptor_fields`: Copies multiple word and byte fields from a source structure in a1 and a template table in a2 into a destination structure in a5, including position offsets adjusted by plus 30 or minus 12 depending on whether a field at offset 12 of the source is nonzero.
- `advance_sprite_frame_and_update_offset`: Looks up the current sprite entry in an 8-byte-per-entry table, checks whether its frame index matches a target or triggers a wrap-around to call another routine for replacement data, then advances the frame counter and applies per-frame X/Y offsets from the frame data to accumulated position fields in the structure.
- `advance_entry_index_and_apply_offsets`: Increments a 16-bit counter at offset 2 of the structure in a1, then computes an address into a table pointed to by offset 4 of a3 using that counter multiplied by 6.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_dma_settings`: Sets up DMA control registers by writing specific values to memory locations, configuring bit 15 of a status word and clearing another word in a global structure.
- `frag_move_add_rts`: Short code fragment that copies 54067 to d2, then adds 29014 to d2, then returns.
- `validate_data_block`: Compares data values from memory locations against specific thresholds and returns a validation result based on bitwise operations and conditional branches.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `process_data_blocks`: Processes data blocks through multiple operations including bitwise AND, shifts, and comparisons, with several conditional branches and loop iterations.
- `scan_memory_blocks_for_signature`: Clears d6, calls another routine, then loops 16 times over an outer pass.
- `frag_moveq_subq_cmpi_beq_bsr_dbra_rts`: Short code fragment that loads 64 into d1, then subtracts 6 from a0, then compares the memory at a0 with an address, then branches if the last result was zero, then calls frag_bsr_move_clr, then loops back while counting down d1, then returns.
- `verify_bit_interleaved_pattern`: Loops 1664 times reading pairs of longwords from memory pointed to by a0 (decrementing).
- `tiny_swap_move_rts`: Small routine of 3 instructions that swaps the halves of d3, then copies d3 to d6, then returns.
- `frag_bsr_move_clr`: Short code fragment that calls frag_btst_bne_rts_2, then copies a2 to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6 (2 times in a row), then copies 65535 to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6, then copies 6640 to the memory at an offset from a6, then copies 6656 to the memory at an offset from a6.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_bclr_bra`: Short code fragment that clears bit 2 of the memory at a5, then jumps to another point in the code.
- `set_flag_and_check_bits`: Sets a bit in memory, performs bit manipulation on a register value, and checks bits in another memory location before returning a result.
- `shift_mask_and_delay_loop`: Shifts d0 left by 3, inverts it, masks with 125, and stores the result as a byte at offset 0 of the structure pointed to by a5.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 0 into d1, then returns.
- `frag_move_btst_beq_bsr_addq_bra`: Short code fragment that copies the memory at a3 to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then adds 1 to d5, then calls another routine, then jumps to another point in the code.
- `frag_bset_subq_bra`: Short code fragment that sets bit 1 of the memory at a5, then subtracts 1 from d5, then jumps to another point in the code.
- `frag_bclr_nop_bset_bra`: Short code fragment that clears bit 0 of the memory at a5, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a5, then jumps to another point in the code.
- `frag_move_nop_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 3840 to d7, then pauses for one no-operation step, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 5 of the memory at a3, then branches if the last result was not zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (moveq, moveq, lsl.w) and then falls through into the code that follows, with no return of its own.
- `update_and_compare_values`: Updates values in a structure based on comparisons and conditional logic, with multiple branches that modify flags and perform arithmetic operations.
- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then loads the address of a fixed memory address into a0, then copies a0 to the stack, then loads the address of a location in the code into a1, then loads 18 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_clr_subq_bne_movea_adda_j`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then copies an address to a0, then adds an address to a0, then jumps to the address in a0.
- `compute_tile_map_offset`: Reads three 16-bit values from the stack frame (offsets 8, 10, and 12), multiplies the first by 6, adds a global word value, and compares the sum with the third value.
- `frag_cmp_blt_ble_move_bra`: Short code fragment that compares d5 with the memory at an offset from a4, then branches if the comparison was less, then compares d5 with the memory at an offset from a4, then branches if the comparison was less or equal, then copies 64512 to d0, then jumps to another point in the code.
- `frag_cmp_bne_moveq_bra`: Short code fragment that compares d4 with 2, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `compute_tile_map_pixel_value`: Computes an address into a word array by combining a base pointer from a global table indexed by d4, a row offset derived from d6 shifted right by 4 and multiplied by a global stride, and a column offset from d5 shifted right by 4 times 2.
- `frag_link_movem_lea_movea_move_ext_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a4 into a6, then copies a6 to a2, then copies the memory at a2 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_move_muls_movea_adda_tst_beq_ext_b`: Short code fragment that copies the memory at an offset from a2 to d3, then multiplies d3 by 6 (signed), then copies d3 to a3, then adds the memory at an offset from a4 to a3, then tests the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a3 to d3, then sign-extends d3, then jumps to another point in the code.
- `frag_move_ext_sub_subq_moveq_movem_unlk`: Short code fragment that copies the memory at an offset from a3 to d3, then sign-extends d3, then subtracts d3 from the memory at an offset from a2, then subtracts 1 from the memory at an offset from a2, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_moveq_bra_2`: Short code fragment that loads 31 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 40 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `dispatch_on_type_code`: Tests d0 for zero and branches if so, then successively subtracts 32, 3, 4, and 1 from d0, branching to different exit points when each subtraction yields zero.
- `frag_link_movem_lea_movea_move_tst_beq`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a4 into a6, then copies a6 to a2, then copies the memory at a2 to d4, then tests the memory at an offset from a4, then branches if the last result was zero, then copies d4 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads 7 into d4, then jumps to another point in the code.
- `frag_moveq_tst_beq_move_ext_bra`: Short code fragment that loads 6 into d4, then tests the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 16 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_subq_beq_bra`: Short code fragment that subtracts 1 from d0, then branches if the last result was zero, then subtracts 4 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_sub_cmp_bcc_asl_move_jmp`: Short code fragment that subtracts 29 from d0, then compares d0 with 12, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_cmpi_bne_jsr_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_jsr_move_movem_unlk_rts`: Short code fragment that calls another routine, then copies d0 to d4, then copies d4 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_link_movem_lea_movea_tst_bne_moveq`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a4 into a6, then copies a6 to a2, then tests the memory at an offset from a4, then branches if the last result was not zero, then loads 2 into d4, then jumps to another point in the code.
- `frag_move_jsr_tst_beq_ext_bra`: Short code fragment that copies the memory at a2 to d4, then calls another routine, then copies d0 to d5, then calls another routine, then tests d0, then branches if the last result was zero, then copies d5 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 9, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies d5 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_jsr_move_bra`: Short code fragment that calls another routine, then copies d0 to d4, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_2`: Short code fragment that compares d0 with 9, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_movea_eori_tst_beq_moveq`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then exclusive-ors 32768 into the memory at an offset from a2, then tests the memory at an offset from a2, then branches if the last result was zero, then loads 248 into d3, then jumps to another point in the code.
- `frag_moveq_add_movea_unlk_rts`: Short code fragment that loads 8 into d3, then adds d3 to the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `clamp_field_against_global_limit`: Loads the structure pointer from the stack frame into a2, compares the word at offset 36 of that structure with 40, and if greater loads the word at offset 14 into d3.
- `frag_clr_movea_unlk_rts`: Short code fragment that clears the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `test_rectangle_overlap_bounds`: Compares two structures passed via stack frame pointers at offsets 8 and 12, checking that a type field matches, that one x-coordinate is less than another, and that an adjusted boundary exceeds it.
- `frag_clr_bra_2`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_move_sub_ext_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then subtracts the memory at an offset from a3 from d3, then copies the memory at an offset from a3 to d2, then sign-extends d2, then compares d3 with d2, then branches if the comparison was greater or equal, then copies 1 to d0, then jumps to another point in the code.
- `frag_clr_movem_unlk_rts`: Short code fragment that clears d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `increment_counter_with_wraparound`: Increments the byte at offset 9 of the structure pointed to by a2.
- `increment_counter_with_reset`: Increments the 16-bit word at offset 8 of the structure pointed to by a2.
- `decrement_timer_and_advance_buffer`: Decrements a global 16-bit counter by 1 and increments another global counter by 1.
- `clear_slot_and_set_flag`: Computes an index from the stack argument plus 2, multiplied by 12, added to a base address.
- `frag_move_ori_bra`: Short code fragment that copies 500 to the memory at an offset from a4, then merges 8 into the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 500 to the memory at an offset from a4, then copies 1 to the memory at a2, then jumps to another point in the code.
- `clear_entry_table_and_set_pointer`: Loops from index 7 to 9, clearing the byte at offset 0 of each 12-byte entry in a global table and storing 5 as a word at offset 3 within each entry.
- `frag_subq_beq_movem_unlk_rts`: Short code fragment that subtracts 2 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `activate_entity_and_propagate_flag`: Checks that the word at offset 16 of the structure in a2 is zero and that a global byte pointer is nonzero, then clears that byte.
- `set_tile_map_scroll_offset`: Reads a word at offset 10 of the structure in a2, multiplies it by 6, adds a global word value from offset -7120 in a4, and stores the result as the new value at offset 16 of that structure.
- `align_stack_pointer_field_downward`: Reads the word at offset 16 of the structure in a2, adds 2, masks off the low 4 bits with an AND against 65520, subtracts 1, and writes the result back to offset 16.
- `query_tile_map_collision`: Pushes three 16-bit arguments onto the stack from fields at offsets 16, 14, and 10 of the structure in a2 (with offset 42 sign-extended, halved, and added to offset 14 for the second argument), then calls another routine with those coordinates.
- `frag_link_movem_movea_move_tst_beq_addq`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then copies the memory at an offset from a5 to d4, then tests d4, then branches if the last result was zero, then copies the memory at an offset from a2 to d3, then adds 1 to d3, then copies d3 to d5, then jumps to another point in the code.
- `validate_counter_range_early_exit`: Reads the word at offset 10 of the structure in a2, decrements it by one, and compares the result to zero; if negative or greater than two, it zeroes d0, restores registers from the stack, and returns immediately.
- `test_three_tile_positions_for_movement`: Calls another routine three times with different coordinate offsets derived from fields at offsets 14 and 16 of the structure in a2, checking each result.
- `frag_move_jsr_addq_cmp_bne_tst_beq_move`: Short code fragment that copies a2 to the stack, then calls another routine, then adds 4 to a7, then compares d0 with 3072, then branches if the last result was not zero, then tests d4, then branches if the last result was zero, then loads 6 into d3, then jumps to another point in the code.
- `frag_moveq_add_bra`: Short code fragment that loads 250 into d3, then adds d3 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests d4, then branches if the last result was zero, then loads 254 into d3, then jumps to another point in the code.
- `frag_moveq_add_move_bra`: Short code fragment that loads 2 into d3, then adds d3 to the memory at an offset from a2, then copies d5 to the memory at an offset from a2, then loads 1 into d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_move_moveq_bra`: Short code fragment that copies d4 to the memory at an offset from a2, then loads 1 into d0, then jumps to another point in the code.
- `subtract_velocity_from_entity_position`: Reads the type index at offset 0 of the entity in a2, looks up a matching byte in a global table scaled by 8, and if it matches the index at offset 2, retrieves a pointer from another scaled table.
- `frag_move_ext_sub_bra`: Short code fragment that copies the memory at an offset from a3 to d3, then sign-extends d3, then subtracts d3 from the memory at an offset from a2, then jumps to another point in the code.
- `subtract_byte_from_entity_field`: Computes a table address by scaling d4 by 8 and adding it to a base in a4, then indexes into that table using the word at offset 2 of the structure in a2 multiplied by 6.
- `frag_move_ext_sub_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a3 to d3, then sign-extends d3, then subtracts d3 from the memory at an offset from a2, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_link_movem_movea_move_cmp_bne_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then copies the memory at an offset from a2 to d3, then compares d3 with the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to d4, then jumps to another point in the code.
- `compare_entity_fields_against_globals`: Clears d4 and immediately tests it, branching to exit since it is always zero.
- `frag_clr_bra_3`: Short code fragment that clears d3, then jumps to another point in the code.
- `frag_move_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then compares d3 with the memory at an offset from a4, then branches if the comparison was greater or equal, then copies 1 to d3, then jumps to another point in the code.
- `frag_clr_tst_bne_move_jsr_addq_movem_un`: Short code fragment that clears d3, then tests d3, then branches if the last result was not zero, then copies a2 to the stack, then calls another routine, then adds 4 to a7, then copies d4 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `test_entity_field_against_global`: Links a frame with zero local size, pushes a2, and loads a new structure pointer from offset 8 of the frame.
- `frag_clr_bra_4`: Short code fragment that clears d3, then jumps to another point in the code.
- `frag_move_cmp_bge_bra_2`: Short code fragment that copies the memory at an offset from a2 to d3, then compares d3 with the memory at an offset from a4, then branches if the comparison was greater or equal, then copies 1 to d3, then jumps to another point in the code.
- `adjust_field_by_threshold_difference`: Clears d3 and tests it, branching away since it is always zero.
- `frag_move_add_cmp_ble_sub_movea_unlk_rt`: Short code fragment that copies the memory at an offset from a4 to d3, then adds 40 to d3, then copies the memory at an offset from a2 to d2, then compares d2 with d3, then branches if the comparison was less or equal, then copies the memory at an offset from a2 to d3, then subtracts d3 from the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_link_move_movea_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `check_proximity_and_set_direction_flag`: Compares the word at offset 10 of the passed structure against a global value and exits if they differ or if another global word is zero.
- `frag_clr_bra_5`: Short code fragment that clears d3, then jumps to another point in the code.
- `frag_move_ext_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then sign-extends d3, then copies the memory at an offset from a2 to d2, then compares d2 with d3, then branches if the comparison was greater or equal, then copies 1 to d3, then jumps to another point in the code.
- `frag_clr_tst_beq_move_cmp_ble_sub_bra`: Short code fragment that clears d3, then tests d3, then branches if the last result was zero, then copies the memory at an offset from a2 to d3, then compares d3 with the memory at an offset from a4, then branches if the comparison was less or equal, then copies the memory at an offset from a2 to d3, then subtracts the memory at an offset from a4 from d3, then copies d3 to d4, then jumps to another point in the code.
- `compute_distance_and_compare_threshold`: Subtracts the word at offset 16 of the structure in a2 from a global value, placing the result in d4.
- `frag_clr_bra_6`: Short code fragment that clears d3, then jumps to another point in the code.
- `frag_move_ext_cmp_bge_bra_2`: Short code fragment that copies the memory at an offset from a2 to d3, then sign-extends d3, then compares d4 with d3, then branches if the comparison was greater or equal, then copies 1 to d3, then jumps to another point in the code.
- `store_pointer_and_test_direction_flag`: Clears d3 and tests it, branching away since it is always zero.
- `frag_clr_bra_7`: Short code fragment that clears d3, then jumps to another point in the code.
- `frag_move_cmp_bge_bra_3`: Short code fragment that copies the memory at an offset from a2 to d3, then compares d3 with the memory at an offset from a4, then branches if the comparison was greater or equal, then copies 1 to d3, then jumps to another point in the code.
- `frag_clr_move_ext_addq_movem_unlk_rts`: Short code fragment that clears d3, then copies d3 to the memory at an offset from a2, then copies the memory at an offset from a2 to d3, then sign-extends d3, then adds 2 to d3, then copies d3 to the memory at an offset from a3, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `check_coordinate_window_trigger_action`: Loads a structure pointer from offset 8 of the frame and compares the word at offset 14 of that structure against a global value (at offset -7530 from a4) plus 10 as a lower bound and plus 310 as an upper bound.
- `set_pointer_from_table_lookup`: Reads the word at offset 0 of the structure in a2, scales it by 8, and uses it as an index into a byte table based in a4.
- `frag_lea_move_movem_unlk_rts`: Short code fragment that loads the address of a location in the code into a6, then copies a6 to the memory at an offset from a2, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `set_state_if_field_below_threshold`: Loads the object pointer from the stack frame, compares the word at offset 36 to 150, and branches away if it is greater or equal.
- `frag_ori_movea_unlk_rts`: Short code fragment that merges 8 into the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `initialize_state_if_field_below_four`: Checks if the word at offset 10 is less than 4; if so, it stores 8 at offset 18, -5 at offset 20, and writes a table address into the pointer at offset 26 of the object.
- `clear_flag_if_field_below_three`: Tests if the word at offset 10 is less than 3; if true, it clears the byte at offset 41 and writes a table address into the pointer at offset 26 of the object structure.
- `frag_link_move_movea_lea_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then loads the address of a location in the code into a6, then copies a6 to the memory at an offset from a2, then copies 2 to the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `set_state_based_on_global_value`: Reads a byte from a global variable relative to a4 and compares it to 21.
- `match_type_trigger_sprite_update`: Loads a structure pointer from offset 8 of the frame and checks that the word at offset 36 is less than 70 and that the word at offset 10 equals a global value at offset -7516 from a4.
- `frag_link_movea_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a6, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a6, then copies the memory at an offset from a5 to a6, then copies 2 to the memory at an offset from a6, then removes the stack frame held in a5, then returns.
- `copy_coordinates_and_set_state`: Stores 8 into the byte at offset 40, copies words from offsets 14 and 16 to offsets 22 and 24.
- `reset_entity_state_below_threshold`: Loads a structure pointer from offset 8 of the frame and checks that the word at offset 36 is less than 100.
- `frag_move_ori_movea_unlk_rts`: Short code fragment that copies 8 to the memory at an offset from a2, then merges 8 into the memory at an offset from a2, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `reset_state_and_clear_counter`: Stores 8 into the byte at offset 40 of the object, clears the word at offset 12 to zero, and writes a table address into the pointer at offset 26 before returning.
- `frag_btst_bne_rts_5`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_rts_6`: Short code fragment that copies 33792 to the memory at an offset from a2, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1024 to the memory at an offset from a2, then returns.
- `blit_bitplanes_via_copper`: Configures the blitter for four bitplanes by setting BLTCON0 and BLTDMOD, then loops over rows to transfer data from source addresses calculated with a mask to destination offsets in chip memory.
- `composite_sprite_onto_bitmap`: Reads 16-bit words from a source buffer, ORs four of them together to create a transparency mask, and uses that mask to AND and OR the data into a destination bitmap buffer across multiple rows.
- `composite_single_sprite_row`: Processes one row of a sprite by reading words from source memory, combining them to form a mask, and applying the result to the destination bitmap using AND and OR operations at offsets separated by 8000 bytes.
- `blit_sprites_and_poll_input`: Transfers sprite data to screen memory using the blitter registers, then polls the CIAA serial data register for keyboard input and reads joystick ports to update global movement variables with clamping.

### Fred (1989)(UBI Soft).adf bytes 32768-36864 (code never loaded by a reference run)

- `rotate_and_accumulate`: Performs bit rotation operations on word values from memory locations, accumulating results through a loop with shifting and exclusive OR operations.
- `configure_dma_channels_2`: Sets up DMA channel configurations by calculating addresses and writing values to hardware registers, enabling specific DMA functionality through bit manipulation.
- `init_timer_b_interrupt`: Initializes an interrupt node at a global memory location by setting its priority to 216, type to 2, and test word to 32032, then registers it as an interrupt server for custom interrupt 13 via exec.AddIntServer.
- `call_rem_int_server_2`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `configure_audio_dma_channels`: Iterates over up to four audio channel structures selected by a bitmask, writing volume bytes at offsets 43 and 47, setting period pointers, and toggling bits in the control register at offset 38 for each channel.
- `frag_move_beq_cmp_lea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d3, then branches if the last result was zero, then compares d1 with d3, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `tiny_movea_move_rts`: Small routine of 3 instructions that copies (a0) to a0, then copies a0 to -(a7), then returns.
- `frag_ori_rts`: Short code fragment that merges 1 into the condition codes, then returns.
- `frag_move_andi_rts_2`: Short code fragment that copies d5 to the memory at an offset from a6 (2 times in a row), then masks the condition codes with 254, then returns.
- `frag_move_andi_rts_5`: Short code fragment that copies d5 to the memory at an offset from a6, then masks the condition codes with 254, then returns.
- `frag_move_andi_rts_6`: Short code fragment that copies d5 to the memory at an offset from a6, then masks the condition codes with 254, then returns.
- `parse_sprite_data_block`: Reads a pointer from the parameter structure at offset 10 of the frame, indexes into it using the word at offset 8 shifted left by one, then sequentially reads 16-bit offsets from the resulting data to resolve pointers stored into global fields at offsets 4, 8, 12, and 16 of a global structure.
- `configure_audio_channel_settings`: Iterates over four audio channel structures, reading a bitmask to conditionally set volume bytes, clear control registers, and configure DMA channels via a subroutine call.
- `refresh_audio_channels`: Loops through four audio channels, writing period and volume values from a structure into custom chip registers.
- `set_dma_channel_by_flag`: Tests a flag byte in d3; if it equals one, shifts the value seven left into d2, ORs with a constant to set bits eleven and fifteen (enabling DMA channels), writes the result to the DMACON register, and stores two into the byte at offset zero of the structure pointed to by a2.
- `load_next_sample_slot`: Computes an absolute sample address by adding a 32-bit offset from a global table (indexed by a byte at offset 4 of the structure in a2, shifted left by 4) to the table base, then stores that address as a 32-bit value and a 16-bit length from offset 14 into the output buffer pointed to by a1 with index d1.
- `update_state_machine`: Updates state flags in a structure based on comparisons between values, with conditional branches that increment counters and modify memory locations.
- `frag_bset_rts_2`: Short code fragment that sets bit 2 of the memory at an offset from a0, then returns.
- `update_fred_state`: Updates state flags in a structure based on comparisons between values, with conditional branches that increment counters and modify memory.
- `decrement_channel_delay_and_check_end`: Decrements the delay counter at offset 43 of the channel structure in a3, clears bit 0 of the flags at offset 39, and if that bit was set exits early.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then clears the memory at an offset from a3, then jumps to another point in the code.
- `store_pointer_via_word_table`: Stores the value in a0 into offset 12 of the structure in a3 and increments the word at offset 36 of that structure by one.
- `process_channel_event_byte`: Masks an event byte, branches on bits 7, 6, and 5 to handle channel stop (clearing two sub-channel structures at offsets 16 and 20 of the parent), sample pointer assignment from a table, or volume set.
- `frag_btst_bne_beq_and_move_bra_2`: Short code fragment that tests bit 6 of d0, then branches if the last result was not zero, then tests bit 5 of d0, then branches if the last result was zero, then masks d0 with 31, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_and_lea_move_bra_2`: Short code fragment that masks d0 with 15, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a3 (2 times in a row), then jumps to another point in the code.
- `init_channel_from_event_data`: If bit 5 of d0 is clear, indexes a 13-byte-per-entry table via the pointer at offset 4 of a6 using the low 5 bits of d0 multiplied by 13, then copies two bytes from that entry into the channel structure pointed to by offset 16 of a3: bit 7 of the first byte is stored at offset 11 and the lower 7 bits of the second byte at offset 8.
- `frag_lea_and_lsl_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then masks d0 with 7, then shifts d0 left by 2, then copies an indexed entry from a0 to the stack, then returns.
- `compute_channel_volume_output_2`: Subtracts an attenuation taken from the channel's field from a helper's level, floored at zero, and writes the result with a second helper value into the channel's two output words.
- `configure_dma_channels`: Configures DMA channels by calculating addresses and writing values to hardware registers, enabling specific DMA functionality through bit manipulation.
- `load_graphics_data`: Loads graphics data from memory into specific structure offsets, performing bit manipulation operations and updating pointers for subsequent processing.
- `advance_sprite_frame_pointer`: Reads the next byte from the script stream pointed to by offset 8 of the channel structure in a3, multiplies it by 13 to index into a sprite data table at offset 8 of the structure in a6, resets fields of the sprite entry at offset 20 of the channel structure, stores the advanced pointer into that sprite entry, and branches to the main interpreter loop.
- `advance_sprite_frame_pointer_2`: Reads the next byte from the script stream pointed to by offset 8 of the channel structure in a3, multiplies it by 13 to index into a sprite data table at offset 8 of the global structure in a6, then resets the sprite entry at offset 20 of the channel: clears its position and velocity fields, sets bit 7 and bit 0 of the flags byte at offset 11, and stores the resulting pointer past the indexed entry into offset 4.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `transfer_word_data`: Transfers word values between memory locations using a loop that processes 16 words, with operations on pointers and memory addresses.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `process_memory_reference`: Loads a memory address from global variables, checks if it's valid, and if so, loads another value and calls a library function with that value as parameter.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `free_memory_block_2`: Frees a memory block by calling an OS library function, updates a linked list pointer, and returns the freed block's address in a register.
- `unlink_linked_list_node`: Walks a singly-linked list starting from a global pointer in a4, searching for the node whose next-pointer equals the address computed as the argument in a1 minus 8.
- `frag_move_addq_movea_jsr_bra`: Short code fragment that copies the memory at a1 to the memory at an offset from a4, then copies the memory at an offset from a1 to d0, then adds 8 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies a1 to d0, then copies the memory at a1 to a1, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `update_copper_list`: Updates copper list registers with specific values, performs bit manipulation on a counter, and loops to set multiple register values while incrementing an address pointer.
- `write_copper_data`: Writes alternating 16-bit values to a memory area starting at an address loaded from a global variable, using a loop that processes seven iterations and increments the write pointer after each iteration.
- `invoke_callback_table_entries`: Iterates over 8 consecutive longword entries in a table at offset -16542 from a1, calling each non-null entry as a function pointer via jsr.
- `check_and_store_pointer`: Loads a pointer from stack, calculates another address, sets up a loop counter, checks if a memory location is zero, and stores the pointer value to that location if the check passes.
- `frag_dbra_rts_3`: Short code fragment that loops back while counting down d0, then returns.
- `check_and_clear_pointer`: Loads a pointer from the stack, compares it with a value in a table, and clears a memory location if the comparison fails.
- `frag_dbra_rts_4`: Short code fragment that loops back while counting down d0, then returns.
- `frag_btst_bne_rts_4`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_rts_3`: Short code fragment that copies 33792 to the memory at an offset from a2, then returns.
- `frag_move_rts_8`: Short code fragment that copies 1024 to the memory at an offset from a2, then returns.
- `swap_and_translate_byte_pairs`: Swaps bytes between two positions in a buffer, mapping each byte through a 256-entry translation table at address 16456 as it goes.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a7 to the memory at an offset from a4 (2 times in a row), then returns.
- `store_scaled_values`: Stores word values to global variables after performing bit shifts and arithmetic operations on input values, with different scaling factors applied to each stored value.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_move_moveq_divs_btst_bne_rts`: Short code fragment that copies d0 to the stack, then loads 1 into d0, then divides d0 by d0 (signed), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
