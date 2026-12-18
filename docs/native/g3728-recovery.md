# Game 3728 (FrostByte v0501.1 1529): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03728). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (719220 top-level bytes in 23 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 34 raw-word lines |
| Functions named and described | pass, 333 of 333 named (0 author symbols), 333 of 333 described (162 by rule, 157 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2280 of 2281 (99.96%) |
| Recovered without load address (counted in proof 1, flagged) | 2704 bytes, 12 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5451 of 5451 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 277114 |
| code | 25332 |
| data | 415828 |
| padding | 946 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 142 | 12 |
| .prg | 1 | 2611 | 146 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2501 | 134 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 53 | 29 |
| sp (raw code file, load address unknown) | 1 | 144 | 12 |

## Cases handled

- FrostByte_v0501.1_1529/FrostByte_v0501.1_1529.hdf: hard-disk image (AmigaDOS OFS, 768 blocks): its filesystem parses and all 19 files in it are byte-identical to the extracted tree FrostByte_v0501.1_1529_hdf, which is recovered file by file; no block outside the filesystem holds data
- 27 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 22 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- FrostByte_v0501.1_1529/FrostByte_v0501.1_1529_hdf/FrostByte/data/sp: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 2 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- `setup_audio_dma_channels` (.prg): Configures audio DMA channels by copying data from a table to specific hardware registers, sets up multiple channel parameters, and enables DMA with specific bit patterns. Kind: disk hardware check. Pass path: The routine sets up DMA channels and ADKCON register, suggesting a check on disk hardware or track integrity. The call from sub_4D2C implies this is part of a validation routine that must pass for the program to continue execution..

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_slave_stack_and_load_program`: Sets two stack locations, calls initialization, clears the status register, saves the new stack pointer, invokes host vectors at offsets 28, 80, and 100 around another call, then returns zero.
- `apply_option_controlled_game_patches`: Saves all general registers, tests option bits in d0, conditionally writes patch bytes or no-operation instruction pairs at four game offsets, restores registers, and returns.
- `frag_move_rts_5`: Short code fragment that copies an indexed entry from a0 to the stack, then returns.
- `service_serial_interrupt_and_acknowledge`: Saves registers, checks a CIA interrupt bit, reads and clears serial data, toggles the CIA control bit around repeated VHPOSR comparisons, calls game code, restores registers, acknowledges interrupt 8, and returns from exception.
- `acknowledge_interrupt_level_five`: Writes 32 to INTREQ and returns from the exception.
- `configure_dma_interrupts_and_chain`: Saves a6, disables interrupts, DMA, and pending requests, enables selected interrupt and DMA bits, restores a6, then places a return address and adjusted base pointer on the stack.
- `wait_for_mouse_button_sequence`: Saves registers, tests an enable value, repeatedly calls a beam wait and checks CIAA_PRA plus POTGOR button bits through a press-release sequence, then branches to register restoration.
- `wait_for_blitter_busy_transition`: Polls bit 0 at offset 5 of a0 until it becomes set, then continues polling until it clears, and returns.
- `call_host_vector_with_d1_pointer`: Saves all general registers, copies d1 to a1, calls host vector offset 28 through a2, restores registers, clears d0, and returns.
- `capture_host_base_and_validate_version`: Saves registers, stores a0 as the host base, calls vector offset 52, compares one version byte with 14 and another with zero, then restores registers and returns when accepted.
- `prepare_failure_args_and_return_target`: Pushes zero, zero, and 5, branches over an alternate minus-one argument, then pushes the host base adjusted by 4 and returns through that constructed stack target.

### .prg

- `frag_move_bsr`: Short code fragment that copies a7 to a fixed memory address, then calls another routine (2 times in a row).
- `copy_and_expand_data`: Copies 4000 words from a source to four different destination tables, then copies 8000 words from the first destination table to a new location pointed to by the stack.
- `process_data_table_entries`: Iterates through a data table, processes entries by calling another routine with calculated parameters, and then calls multiple routines with fixed addresses.
- `copy_word_pairs`: Copies word pairs from a source area to two destination areas, advancing pointers until reaching a specific address limit.
- `clear_memory_blocks`: Clears word values at multiple offsets within two memory blocks, iterating through a loop of 160 iterations.
- `initialize_color_table`: Initializes a color table by clearing memory locations and copying word values from source tables, then sets multiple global variables to specific values before returning.
- `initialize_game_state_2`: Initializes multiple global variables to zero or specific values, performs a delay loop, and calls other routines to set up game state.
- `process_game_state`: Checks global variables for specific values and calls other routines based on conditional branches, performing operations like incrementing counters and updating memory locations.
- `initialize_game_state`: Initializes multiple global variables to zero or specific values, performs a delay loop, and calls other routines to set up game state.
- `update_counter_state`: Toggles a global flag and updates another global counter based on conditions involving other global variables.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a5 to a fixed memory address (2 times in a row), then returns.
- `frag_move_cmpi_bne_rts`: Short code fragment that copies 0 to a fixed memory address, then copies d1 to a fixed memory address, then compares a fixed memory address with 65535, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address (2 times in a row), then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lsl_andi_move_eori_bsr_rts`: Short code fragment that copies 2902 to a0, then shifts d0 left by 2, then masks d0 with 7, then copies an indexed entry from a0 to d1, then exclusive-ors 4 into d0, then copies an indexed entry from a0 to a fixed memory address, then calls another routine, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_subq_rts`: Short code fragment that copies 65535 to a fixed memory address, then subtracts 1 from a fixed memory address, then returns.
- `frag_cmpi_ori`: Short code fragment that compares a fixed memory address with 16, then merges 176 into d6, then merges 27 into the memory at a0, then merges 56 into d6, then merges 28 into the memory at a0.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 124 into d4, then merges 15 into the memory at a4, then merges 76 into d4, then merges 15 into the memory at a4.
- `validate_and_assign`: Validates data from a table and assigns a word value to a global variable if conditions are met.
- `iterate_and_execute`: Initializes a counter to zero, executes a loop that processes data and calls another routine until the counter reaches sixteen iterations.
- `process_object_data`: Processes object data by reading from tables, performing calculations, and writing structured data to memory locations.
- `copy_word_block`: Copies word values from a source to multiple destinations in a structured pattern, advancing pointers through nested loops.
- `handle_data_structure_iteration`: Processes entries in a data structure by comparing values, advancing pointers through nested loops, and calling another routine with specific parameters based on the iteration count.
- `frag_tst_bpl_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then copies 1 to a fixed memory address, then returns.
- `validate_and_process_data`: Clears a global variable, iterates through memory locations with specific offsets, and performs bit operations on data values before calling another routine.
- `frag_bsr`: Short code fragment that calls another routine.
- `update_and_jump_conditionally`: Increments a counter, updates a global variable with bit operations, checks conditions in a table, and either jumps to itself or calls another routine based on the comparison results.
- `initialize_object_fields`: Initializes object fields by copying data from tables and performing arithmetic operations on global variables.
- `frag_move_movea_bsr_addi_cmp_blt_rts`: Short code fragment that copies 0 to d6, then copies 2932 to a0, then copies 7804 to a1, then calls another routine, then adds 1 to d6, then compares d6 with 16, then branches if the comparison was less, then returns.
- `update_object_state`: Updates the state of an object based on its type and position, modifying counters, flags, and coordinates in global structures.
- `iterate_and_copy`: Initializes counters, iterates through a nested loop structure, performs calculations using memory values, and copies data between memory blocks when certain conditions are met.
- `frag_movea_move_cmpa_blt_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the comparison was less, then returns.
- `copy_sprite_data`: Copies sprite data from a source address to four destination addresses, advancing the source pointer by 40 bytes after each copy operation.
- `frag_move_clr_rts`: Short code fragment that copies 5 to a fixed memory address, then clears a fixed memory address, then copies 65535 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 2 to a fixed memory address, then clears a fixed memory address, then returns.
- `initialize_variables`: Initializes several global variables with values from other global variables and performs bit operations based on conditional checks.
- `update_position_data`: Processes movement coordinates and updates global variables based on conditional checks and arithmetic operations.
- `update_movement_state`: Updates movement state variables based on conditional checks and modifies related counters and flags accordingly.
- `calculate_tile_index`: Calculates a tile index using bit shifts, arithmetic operations, and table lookups to determine a byte value from memory.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `process_table_lookup`: Performs a table lookup based on input values and stores the result in a global variable before jumping to another routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_2`: Short code fragment that calls another routine (2 times in a row).
- `frag_move_andi_cmp_bgt_bge_clr_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 18, then branches if the comparison was greater, then compares d1 with 14, then branches if the comparison was greater or equal, then clears d0, then returns.
- `frag_move_andi_cmp_ble_clr_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 3, then branches if the comparison was less or equal, then clears d0, then returns.
- `frag_move_andi_cmp_bge_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then returns.
- `frag_move_andi_cmp_ble_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 15, then branches if the comparison was less or equal, then returns.
- `check_horizontal_bounds`: Checks if horizontal position values are within specified bounds and branches accordingly, otherwise returns immediately.
- `check_vertical_bounds`: Checks if vertical position values are within specified bounds and branches accordingly, otherwise returns immediately.
- `validate_position_range`: Validates position values against multiple range checks and branches based on comparison results, otherwise returns immediately.
- `verify_boundary_conditions`: Verifies boundary conditions for both horizontal and vertical positions and branches based on comparisons, otherwise returns immediately.
- `execute_table_operation`: Performs a table lookup operation and stores the result in a global variable before jumping to another routine.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_cmp_beq_clr_rts`: Short code fragment that compares d0 with 0, then branches if the last result was zero, then clears d0, then returns.
- `frag_move_andi_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 18, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_andi_cmp_ble_bge_bra`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 15, then branches if the comparison was less or equal, then copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 18, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_andi_cmp_bge_clr_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then clears d0, then returns.
- `frag_move_andi_cmp_blt_clr_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was less, then clears d0, then returns.
- `frag_move_andi_cmp_bge_bra_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_andi_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was less, then jumps to another point in the code.
- `frag_move_andi_cmp_blt_bge_bra`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was less, then copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_andi_cmp_bge_bra_3`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `decrement_and_process`: Decrements a global counter and performs bitwise operations on table entries when the counter reaches zero, then updates multiple global variables based on conditional checks.
- `update_game_state`: Updates game state variables based on conditional checks and arithmetic operations, then performs table lookups and bit manipulations before returning.
- `initialize_game_variables`: Copies coordinate values from global variables to memory locations, calls other routines for processing, and updates game state variables based on comparison results.
- `process_input_data`: Processes input data based on multiple conditions and stores results in global variables.
- `frag_movem_rts`: Short code fragment that saves registers on the stack, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_data_structure`: Iterates through a data structure, compares values with a global variable, performs calculations using table lookups, and updates memory locations with computed results.
- `initialize_flags`: Initializes flags for a grid of elements by clearing existing flags, checking multiple bit conditions, and setting a specific flag when all conditions are met.
- `update_positions`: Updates position values for grid elements by clearing a flag, adding a velocity value to a position, and resetting the position when it exceeds a threshold.
- `frag_movea_clr_move_addi_cmp_blt_rts`: Short code fragment that copies 16342 to a0, then copies 16438 to a1, then clears d0, then copies an indexed entry from a0 to an indexed entry from a1, then adds 8 to d0, then compares d0 with 96, then branches if the comparison was less, then returns.
- `process_input_data_2`: Checks multiple global variables for zero values and processes input data based on conditions, updating several global variables and tables.
- `check_and_copy_values`: Checks two global variables for zero, copies a value from one to another if the first is not zero, and returns zero or negative one based on the conditions.
- `decrement_and_clear`: Decrements a counter in memory and clears multiple memory locations with zero values in a loop.
- `load_and_shift`: Reads a word value from a global table, performs bit shifting and arithmetic operations on it, then stores the result to another global variable.
- `frag_bsr_move_cmp_blt_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with 10, then branches if the comparison was less, then copies 9 to d0, then calls another routine, then returns.
- `frag_move_bsr_subi_bne_rts`: Short code fragment that copies 999 to a fixed memory address, then calls another routine (2 times in a row), then copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `initialize_and_loop`: Initializes multiple global variables and enters a loop that updates counters, processes flags, and handles conditional branches based on counter values and status bits, repeating until specific conditions are met.
- `copy_memory_blocks`: Copies memory blocks between three different memory regions by copying word values from one location to another.
- `update_data_structure`: Updates a data structure by comparing a value with a threshold, storing results in global variables, and copying large blocks of memory between fixed addresses.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `update_digit_fields`: Updates digit values in a table based on input from a register, with carry propagation and modulo operation.
- `update_pixel_fields`: Updates pixel bit fields in memory locations based on conditions and bitwise operations with global variables.
- `update_bit_fields`: Updates bit fields in memory locations based on a condition check and bitwise operations.
- `frag_adda_subq_bne_addi_eori_cmp_blt_rt`: Short code fragment that adds 40 to a2, then adds 40 to a3, then adds 40 to a4, then subtracts 1 from d6, then branches if the last result was not zero, then adds 1 to d0, then exclusive-ors 1 into a fixed memory address, then compares d0 with 5, then branches if the comparison was less, then returns.
- `clear_memory_blocks_2`: Clears memory blocks by setting multiple word values to zero.
- `copy_word_values`: Copies word values between memory locations in a loop.
- `process_loop_iteration`: Processes a loop iteration by calling another routine, checking a condition, and continuing until a counter reaches zero.
- `copy_long_values`: Copies long values between memory locations in a loop.
- `clear_bit_fields`: Clears specific bit fields in memory locations by performing bitwise AND operations with a constant value.
- `update_memory_regions`: Updates two memory regions by setting specific bits in a loop that iterates fifteen times, advancing pointers by thirty-two bytes each iteration.
- `frag_move_rts_3`: Short code fragment that copies 12 to a fixed memory address, then copies 50 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `update_graphics_data`: Decrements a counter in a global variable and branches if it's not zero.
- `reset_install_counters`: Sets three state variables to zero and returns nothing.
- `validate_and_reset`: Validates conditions against memory values and resets specific fields to zero when conditions are met.
- `process_input_condition`: Checks if a specific memory location contains a particular value, clears that location, and performs multiple memory copy operations between several address ranges.
- `check_input_conditions`: Checks if a global variable equals 32, then verifies multiple input conditions and returns different values based on matches.
- `open_libraries_sequentially`: Attempts to open two system libraries sequentially, storing the result in global variables if the operation succeeds.
- `frag_bsr_beq_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine (3 times in a row), then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 7999 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies 19924 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 19970 to a fixed memory address, then clears the memory at an offset from a6, then copies 160 to the memory at an offset from a6, then returns.
- `frag_clr_move_beq_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_bsr_tst_beq_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `frag_movem_move_bsr_bchg_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to a fixed memory address, then flips bit 0 of a fixed memory address, then restores saved registers from the stack, then copies a fixed memory address to the stack, then returns.
- `handle_interrupt_update`: Reads Amiga custom chip registers to check for a specific interrupt condition, increments a global counter if the condition is met, updates bitplane pointers in hardware registers, and calls three routines.
- `frag_or_clr_tst_beq_rts`: Short code fragment that merges d0 into d0, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 16896 to the memory at an offset from a6, then copies 11393 to the memory at an offset from a6, then copies 62657 to the memory at an offset from a6, then copies 56 to the memory at an offset from a6, then copies 208 to the memory at an offset from a6, then copies an address to a fixed memory address, then returns.
- `store_register_values`: Stores a word value into a table at an offset determined by the lower nibble of another value, and also stores the shifted value into a hardware register at an offset determined by that same value.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `process_joystick_input`: Reads input from hardware registers to determine joystick state and sets corresponding bits in a global variable based on the input values.
- `update_table_entry`: Processes a byte value through bit rotation and exclusive OR operations, then uses the result to update a table entry and conditionally modify another table location.
- `clear_table_entry`: Clears a long global variable, masks d0 with bit 7, and clears a byte in a table at an offset determined by the masked d0 value, then returns.
- `save_and_call_subroutines`: Saves register values into global variables, calls a subroutine, and if the result is non-zero, calls two additional subroutines before returning.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `initialize_and_execute`: Initializes memory locations with specific values and executes a function pointer from a table based on a condition.
- `frag_bsr_adda_move_rts`: Short code fragment that calls another routine, then adds 8000 to a0, then adds 8000 to a1, then copies a1 to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies a0 to the memory at an offset from a6 (2 times in a row), then copies d3 to the memory at an offset from a6, then returns.
- `initialize_structure_fields`: Calls another routine to set up structure fields, then updates several memory locations with calculated values based on register contents and a constant.
- `update_structure_fields`: Stores multiple values from registers and global variables into a structure pointed to by a6, then calculates a return value using bit shifts and logical OR operations.
- `set_structure_constants`: Sets specific constant values and register contents into a structure pointed to by a6, then calculates a value in d3 using a left shift and logical OR with d2 before returning.
- `initialize_structure_fields_3`: Saves all registers to the stack, calls multiple routines, restores registers, and stores specific values from registers and global variables into fields of a structure pointed to by a6, then performs bit operations and additional routine calls.
- `initialize_structure_values`: Initializes several fields in a structure pointed to by a6 with specific values, calls another routine, and then updates three fields in the structure before returning.
- `setup_structure_fields`: Sets up multiple fields in a data structure with calculated values and updates a global variable based on a bit test result.
- `populate_structure_data`: Populates a data structure with values from global variables, registers, and memory locations, then executes multiple routine calls.
- `frag_move_lea`: Short code fragment that copies 3580 to d7, then copies 4094 to d6, then loads the address of a fixed memory address into a5, then copies 65535 to the memory at an offset from a6.
- `initialize_structure_fields_2`: Sets multiple fields in a data structure starting at address in a6 with values from registers and other addresses, then calls another routine and updates some fields based on its result.
- `calculate_address_offset`: Computes an address by performing arithmetic operations on d1 and d0 values, adds a global variable value to that address, and returns the result.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `setup_audio_dma_channels`: Configures audio DMA channels by copying data from a table to specific hardware registers, sets up multiple channel parameters, and enables DMA with specific bit patterns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 22590 to d1, then copies 720 to d0, then calls another routine, then returns.
- `decrement_channel_timers`: Decrements timers for audio channels and clears a global variable when timers reach zero, then calls another routine.
- `frag_lea_moveq_ror_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 47 into d0, then rotates  right by the memory at a0, then adds 5248 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `update_audio_parameters_2`: Modifies audio volume and period settings for a sound channel by reading values from global variables, performing bit shifts and masking operations, and writing results to memory locations.
- `update_audio_parameters`: Modifies audio volume and period settings for a sound channel by reading values from global variables, performing bit shifts and masking operations, then writes results to hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_game_state_and_run_main_loop_2`: Clears a word array, copies 16-bit palette values from a table to the COLOR00 register area, resets multiple global counters and flags, then enters a main loop that calls sub-routines for display-list building, position advancement, mode checking, and state processing.
- `process_state_and_swap_bitplanes`: Checks a global state variable against -1 and 1, requiring a second global to be 8 or 2 respectively; if conditions fail it returns.
- `reset_game_state_and_run_main_loop`: Sets display-control bits at offsets 3 and 39 of the structure in a0, performs a busy-wait delay of an address iterations, then clears numerous global variables including scroll positions, timers, counters, and entity flags to their initial values.
- `toggle_parity_and_adjust_counter`: Toggles bit 0 of a global variable and, if the result is zero, checks another global flag: when that flag is nonzero it increments a counter and clears a third global if the counter reaches 5, otherwise it decrements the counter and clears the third global if it goes negative.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_rts_6`: Short code fragment that copies a5 to a fixed memory address (2 times in a row), then returns.
- `frag_move_cmpi_bne_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies d1 to a fixed memory address, then compares a fixed memory address with 65535, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies an address to a fixed memory address (2 times in a row), then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lsl_andi_move_eori_bsr_rts_2`: Short code fragment that copies 60246 to a0, then shifts d0 left by 2, then masks d0 with 7, then copies an indexed entry from a0 to d1, then exclusive-ors 4 into d0, then copies an indexed entry from a0 to a fixed memory address, then calls another routine, then returns.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_move_subq_rts`: Short code fragment that merges 0 into d7, then copies 65535 to a fixed memory address, then subtracts 1 from a fixed memory address, then returns.
- `lookup_entry_in_ten_word_table`: Multiplies d0 by 10 to index into a table of 10-byte entries; if the first word of the entry is nonzero and the word at offset 4 is less than 200, it stores the word at offset 8 into a global variable and then walks two levels of pointer tables using offsets from the entry to load four words into d1, d2, d4, and d5; otherwise it sets a0 to minus one.
- `iterate_table_call_setup_routine`: Clears a global counter, then loops up to 16 times.
- `build_display_list_from_table`: Iterates over 16 entries of a source table in steps of 10 bytes, reading width and height counts from each entry's sub-structure, then copies word-sized pixel data from a pattern table into chip memory at either a fixed address or a fixed address depending on a global flag.
- `copy_interleaved_word_block`: Copies four words from consecutive source addresses in a2 into four destination locations spaced at fixed byte offsets (24000, 16000, 8000, and 0) from a base pointer in a4, repeating the inner copy d2 times while advancing the source by 8 bytes per iteration; after each inner pass it advances the destination base by 40 bytes and repeats until d3 iterations are done.
- `iterate_table_and_call_copy_routine`: Selects one of two table base addresses based on whether a global flag equals 1, counts entries until it finds a sentinel value of -1, then iterates backward through the counted entries loading source pointer and parameters from each 12-byte record and calling another routine to copy interleaved word blocks, decrementing the counter each iteration.
- `frag_tst_bpl_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then copies 1 to a fixed memory address, then returns.
- `process_sprite_definition_list`: Clears a global word, then iterates over a pointer table indexed by a global counter, reading 16-bit entries from each definition record.
- `copy_sprite_definition`: Reads a source definition record via an index in d0 from a pointer table, copies its fields into a 32-byte-per-entry runtime structure indexed by d1 times 10, and stores the first word of the referenced sub-record at offset 6.
- `frag_move_movea_bsr_addi_cmp_blt_rts_2`: Short code fragment that copies 0 to d6, then copies 60276 to a0, then copies 65148 to a1, then calls another routine, then adds 1 to d6, then compares d6 with 16, then branches if the comparison was less, then returns.
- `advance_fragment_movement`: Advances fragment movement by decrementing a delay counter, selecting the next animation frame from a table, and updating position coordinates based on direction vectors.
- `initialize_globals_and_copy_block`: Sets a global to -1, calls another routine, clears two counters, then runs a nested loop (inner count 8, outer count 5) calling another routine each iteration.
- `frag_movea_move_cmpa_blt_rts_2`: Short code fragment that copies an address to a0, then copies an address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the comparison was less, then returns.
- `copy_word_block_to_four_destinations`: Computes a destination base at chip RAM address a fixed address from two global indices and reads a source word from a table indexed by a value in d7.
- `frag_move_clr_rts_2`: Short code fragment that copies 5 to a fixed memory address, then clears a fixed memory address, then copies 65535 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 2 to a fixed memory address, then clears a fixed memory address, then returns.
- `copy_globals_and_decode_bitfield`: Copies four global words from source locations at offsets 8648, 1618, 1620, and 1622 into a local block starting at offset 8652, then clears a flag at offset 8774.
- `update_scroll_position_and_spawn_2`: Updates horizontal and vertical scroll offsets by per-frame deltas, checks whether the resulting position falls within bounds of 32 to 287, then adjusts spawn coordinates based on a global direction value and boundary conditions before returning.
- `update_counter_with_clamping`: Adds a global step value from offset 8652 to a counter at offset 8658 and checks the result against thresholds of 0, 5, and 10.
- `lookup_byte_from_data_table`: Computes a byte index from two global values at offsets 8654 and 8656, then reads a single byte from a data table selected via a pointer array indexed by a global at offset 59818.
- `tiny_clr_rts_2`: Small routine of 2 instructions that clears d0, then returns.
- `dispatch_via_jump_table_entry`: Reads a word from a table at offset 18178 indexed by a global value, masks the low nibble of that word, and if nonzero jumps through an address stored in absolute location a fixed address using a jump-table entry computed from the masked value minus 1.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_bra_8`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_9`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_10`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_move_andi_cmp_bgt_bge_clr_rts`: Short code fragment that calls compare_globals_with_threshold_16_alt, then calls empty_stub_4, then copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 18, then branches if the comparison was greater, then compares d1 with 14, then branches if the comparison was greater or equal, then clears d0, then returns.
- `frag_move_andi_cmp_ble_clr_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 3, then branches if the comparison was less or equal, then clears d0, then returns.
- `frag_move_andi_cmp_bge_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then returns.
- `frag_move_andi_cmp_ble_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 15, then branches if the comparison was less or equal, then returns.
- `compare_globals_with_threshold_10`: Reads a global word at offset a fixed address, masks the low 5 bits, and compares against 10 using a branch-if-less-than.
- `compare_globals_with_threshold_16`: Reads a global word at offset a fixed address, masks the low 5 bits, and compares against 16 using a branch-if-greater-or-equal.
- `compare_globals_with_threshold_15`: Reads a global word at offset a fixed address, masks the low 5 bits, and compares against 15 using a branch-if-less-or-equal.
- `compare_globals_with_threshold_16_alt`: Reads a global word at offset a fixed address, masks the low 5 bits, and compares against 16 using a branch-if-greater-or-equal to one target.
- `check_masked_word_and_jump`: Loads a word from a table indexed by a global counter, masks it to its low 4 bits, and returns if the result is nonzero.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `check_condition_and_return_constant`: Calls another routine to compare masked globals, then tests the result; if nonzero it returns immediately, otherwise it loads 5 into d0 and returns.
- `frag_bsr_bra_11`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_12`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_13`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_cmp_beq_clr_rts_2`: Short code fragment that compares d0 with 0, then branches if the last result was zero, then clears d0, then returns.
- `return_constant_2`: Returns the constant 5 in d0 to the caller without any other effect.
- `compare_globals_with_threshold_16_short`: Reads a global word at offset a fixed address, masks the low 5 bits, and compares against 16 using a branch-if-greater-or-equal.
- `compare_masked_globals_thresholds`: Reads a global word, masks it with 31, and compares against 15; if greater than 15, reads a second global word, masks with 31, compares against 18, and branches to one of two targets based on whether the result is greater or equal.
- `frag_move_andi_cmp_bge_clr_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then clears d0, then returns.
- `frag_move_andi_cmp_blt_clr_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was less, then clears d0, then returns.
- `frag_move_andi_cmp_bge_bra_4`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_andi_cmp_blt_bra_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 31, then compares d1 with 16, then branches if the comparison was less, then jumps to another point in the code.
- `compare_masked_globals_lower`: Reads a global word, masks with 31, and compares against 16; if less than 16 it branches away, otherwise reads a second global word, masks with 31, compares against 16, and branches based on whether the result is greater or equal.
- `compare_masked_globals_upper`: Reads a global word, masks with 31, and compares against 16; if greater or equal it branches away, otherwise reads a second global word, masks with 31, compares against 16, and branches to one of two targets based on the result.
- `advance_countdown_and_set_direction`: Checks three global flags (bit 7 of one, zero at two others) before proceeding.
- `update_scroll_position_and_spawn`: Advances horizontal and vertical scroll offsets by per-frame deltas, checks whether the resulting position falls within bounds of 32 to 287 horizontally and 6 or more vertically, then scans a table of entries for one whose bounding box contains the current position; if found and not yet triggered, it marks that entry as active and calls a spawn routine.
- `update_track_state_and_flags`: Copies two global values into adjacent globals (decrementing the second by 2), then calls a lookup routine and a validation routine.
- `select_entry_from_indexed_table`: Computes an index from a global value shifted left by 3 into a table base, then selects one of four word entries at offsets 0, 2, 4, or 6 based on range checks against two coordinate globals; if the selected entry is not -1, stores it to a result variable and writes type and coordinate values to output globals.
- `iterate_table_and_process_match`: Clears d0 as an index, stores a constant into a global, then loops through a table of word entries at offsets 0, 4, 8, etc.
- `test_bit_flags_across_planes`: Loops over 12 entries of 8 bytes each from a table pointer, computes a chip-memory address by multiplying a field by 40 and adding another field masked to word boundaries, then tests bit 8 at offsets 0, 16000, and 24000; if all three are clear it sets bit 8 at offset 8000 and complements the entry's flag word at offset 6.
- `advance_positions_and_clear_flags`: Loops over 12 entries of 8 bytes each, clears bit 8 at offset 8000 in chip memory if the entry's flag at offset 6 is nonzero, adds a velocity field at offset 4 to a position field at offset 2, and resets the position to zero if it exceeds 159.
- `frag_movea_clr_move_addi_cmp_blt_rts_2`: Short code fragment that copies 73686 to a0, then copies 73782 to a1, then clears d0, then copies an indexed entry from a0 to an indexed entry from a1, then adds 8 to d0, then compares d0 with 96, then branches if the comparison was less, then returns.
- `process_input_and_dispatch_mode`: Checks several global flags for early exit, then either queues an input event into a six-byte-per-entry ring buffer (storing a byte from a0 indexed by d4 and a masked pointer, incrementing the write index, clearing the source byte) or processes a pending queued event by reading it back, clearing the queue flag, and dispatching on its mode code.
- `dispatch_event_by_state_code`: Tests two global variables: if one is nonzero it copies the other into it and returns zero; if both are zero it returns zero; otherwise it returns -1.
- `clear_tile_block_array`: Decrements a global countdown variable by one (returning if it was already zero), then computes a base address from two global coordinates into a tile data table.
- `compute_tile_grid_coordinates`: Divides two global coordinate values by 32 using right shift by 5, stores the results to globals, subtracts 1 from the first, computes a linear index by combining them with a scroll offset multiplied by 40, and loads a pointer from a table indexed by another global shifted left by 2.
- `frag_bsr_move_cmp_blt_rts_2`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with 10, then branches if the comparison was less, then copies 9 to d0, then calls another routine, then returns.
- `frag_move_bsr_subi_bne_rts_2`: Short code fragment that copies 999 to a fixed memory address, then calls another routine (2 times in a row), then copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `run_level_loop_with_timer`: Initializes globals including a timer set to 180, then loops indefinitely: each iteration decrements the timer and polls for input, running game logic subroutines and toggling a display flag; when the timer expires or a specific key is pressed it increments a level counter (resetting at thresholds 10, 20, 30, 40) and wraps back to zero at 50, then restarts the entire loop from initialization.
- `copy_bitplane_data_blocks`: Copies 31 rows of 2 words each (with 36-byte row stride) from a source buffer at fixed address to two separate destination buffers, writing words at offsets 0, 8000, and 16000 within each row block.
- `copy_sprite_data_blocks`: Increments a global frame counter by 1001, and if it exceeds 1000 saves the old counter, stores the new value, calls another routine, then restores the old counter.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `increment_digit_counter_render_overlay`: Masks d7 to its low 3 bits and returns if zero, otherwise treats four bytes starting at index 3 of a table as a base-10 counter and increments it by that value with carry propagation across digits.
- `render_masked_bitplane_overlay`: Loops over 5 iterations toggling a phase flag, reads a byte index from a lookup table to compute a source address in chip memory, then for each of 11 rows applies a mask (either clear or set mode) to combine source words at offsets 0 and 8000 into two destination bitplane buffers.
- `clear_dual_bitplane_regions`: Clears four words per row (at offsets 0, 8000, 16000, and 24000) across 13 rows of 5 entries each in two destination buffers at fixed addresses, advancing by 30 bytes between row groups.
- `copy_structures_to_two_destinations`: Loops d7 times, copying seven words from each 40-byte source structure in a0 to corresponding offsets in two destination structures pointed to by a1 and a2, advancing all three pointers by 40 bytes per iteration.
- `copy_structures_to_dual_destinations`: Calls a helper to get a count, then loops that many times copying seven words from each 40-byte source structure in a0 to two destination structures at fixed addresses offset by an index.
- `mask_words_in_two_tables`: Loops 15 times, ANDing the word at each of two global table entries with the constant 32831 (hex 803F), advancing both pointers by 40 bytes per iteration.
- `set_bits_in_two_tables`: Loops 15 times, ORing the word at each of two global table entries with the constant 16320 (hex 3FC0), advancing both pointers by 40 bytes per iteration.
- `frag_move_rts_8`: Short code fragment that copies 12 to a fixed memory address, then copies 50 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `mask_tables_on_countdown_expiry`: Decrements a global countdown; when it reaches zero the routine reloads it with 50, doubles a global value, then loops 10 times ANDing that doubled value into words at four offsets (0, 8000, 16000, 24000) in each of two parallel table bases spaced 40 bytes apart.
- `reset_install_counters_2`: Sets three state variables to zero and returns nothing.
- `validate_and_reset_entry_fields`: Reads a global index, checks that a word at offset 2 of the corresponding table entry matches a global value and that another global falls within a range derived from the entry's word at offset 4 (between minus 4 and plus 28).
- `copy_block_and_finalize_phase`: Checks if a global equals -1; if so it clears that global, calls another routine, then copies words from a source block at four offsets (0, 8000, 16000, 24000) into two destination tables.
- `check_mode_and_return_flag`: Checks whether a global byte equals 32; if not it returns immediately.
- `frag_bset_ori_moveq_rts`: Short code fragment that sets bit d6 of the memory just below a2 (moving a2 down), then merges 226 into d1, then merges 72 into d1 (2 times in a row), then merges 174 into d1, then loads 255 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `open_graphics_libraries`: Saves a6 on the stack, then calls OpenLibrary twice via the DOS executive base: first with no name argument to open a library whose handle is stored in a global variable, then with a second name string to open another library whose handle is stored in a different global variable.
- `frag_bsr_beq_move_rts_2`: Short code fragment that calls configure_display_dma_registers, then branches if the last result was zero, then calls frag_lea_move_clr_rts_2, then calls frag_move_lea_clr_dbra_rts_2, then calls frag_ori_move_subq_rts, then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_lea_clr_dbra_rts_2`: Short code fragment that copies 7999 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies 77268 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 77314 to a fixed memory address, then clears the memory at an offset from a6, then copies 160 to the memory at an offset from a6, then returns.
- `frag_clr_move_beq_rts_2`: Short code fragment that clears d0, then copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_bsr_tst_beq_rts_2`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `frag_or_clr_tst_beq_rts_2`: Short code fragment that merges d0 into d0, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `configure_display_dma_registers`: Loads the custom chip base address into a6, writes 16896 to BPLCON0, sets DIWSTRT to 11393 and DIWSTOP to 62657 for display window start and stop, configures DDFSTRT to 56 and DDFSTOP to 208 for data fetch boundaries, and stores the long value a fixed address into a global variable.
- `store_register_values_2`: Stores the word from d0 into a global table at an offset determined by the lower nibble of d1 multiplied by 2, and also stores d0 shifted left by one bit into the custom chip register area at offset 384 plus that same doubled index.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `read_joystick_direction_state`: Reads bit 7 of CIAA_PRA and a word from JOY1DAT, setting individual bits in a result byte to reflect fire button and directional states (with toggling on certain bits), then stores the result byte into a global variable.
- `translate_key_and_lookup_table`: Rotates d0 right by one bit, complements it with XOR 255, masks to a byte, stores the result in a global variable, and if bit 7 is clear writes 255 into a table at that index and copies a byte from a second table into another global variable.
- `clear_table_entry_2`: Clears a long global variable, masks d0 with bit 7, and clears a byte in a table at an offset determined by the masked d0 value, then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_and_call_library_functions`: Stores a0, d1, and d0 into three consecutive global variables, then calls three library stubs in sequence via bsr; if the first call returns zero it skips the remaining two calls, and finally loads a library base from a global variable into a6 and clears d0.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `compute_sprite_render_parameters`: Computes rendering parameters by multiplying an index by 40, reads a mode from a global variable masked to 3 bits, sets up sprite state in a table of four globals, calls a helper routine to resolve a function pointer from a lookup table, configures blitter parameters via another subroutine with the custom chip base address in a6, then jumps to the resolved rendering function.
- `initialize_structure_pointers_first`: Calls another routine that returns pointers in a0 and a1, adds 8000 to each, then stores the adjusted a1 at offset 76 of the structure in a6, the constant an address at offset 80, the adjusted a0 at offsets 84 and 72, and the word from d3 at offset 88.
- `initialize_structure_pointers_second`: Calls another routine that returns pointers in a0 and a1, adds 8000 to each, then stores the adjusted a1 at offset 80 of the structure in a6, the constant an address at offset 76, the adjusted a0 at offsets 84 and 72, and the word from d3 at offset 88.
- `store_structure_fields_from_globals`: Stores two words from global variables and pointers from a0 and a1 into fields of the structure at a6, sets offset 80 to an address, copies d1 into three word fields, clears two words, then computes a return value by shifting a global word left by 12 bits and OR-ing it with d3.
- `set_structure_constants_and_shift`: Writes -1 to two word fields at offsets 68 and 70 of the structure in a6, stores a0 and a2 into pointer fields, copies d1 into two word fields, clears offset 66, writes 2544 to offset 64, then shifts d3 left by 6 and OR-s it with d2 before returning.
- `initialize_structure_and_call_helpers`: Saves all registers, calls two subroutines in separate register-save blocks, then checks if a global equals -1.
- `initialize_structure_and_call_subroutine`: Sets pointer fields in the structure at a6 using a1 plus increments of 8000 and a constant an address, stores d1 into three word fields, clears two words, writes constants to offsets 64, 68, and 70, computes a combined value from d2 and d3 into offset 88, calls another routine, then updates offsets 80, 76, 98, 84, 64, and 88 with new values before returning.
- `initialize_structure_and_set_flag`: Clears a global flag, saves all registers, sets up display parameters (d7=3520, d6=3848, a5 pointing to chip address a fixed address) and calls a configuration routine.
- `initialize_structure_with_globals`: Saves all registers and calls two setup routines.
- `frag_move_lea_2`: Short code fragment that copies 3580 to d7, then copies 4094 to d6, then loads the address of a fixed memory address into a5, then copies 65535 to the memory at an offset from a6.
- `initialize_structure_with_registers_and`: Populates pointer fields in the structure at a6 from a0 and a5 with increments of 8000, stores d1 into three word fields, clears two words, writes d6 to offset 64 and -1 to offset 68, computes a combined value from d2 and d3 into offset 88, calls another routine, then updates offsets 80, 76, 98, 84 with new values, writes d7 to offset 64, and stores the combined value again before returning.
- `frag_move_ori`: Short code fragment that copies the memory just below a2 (moving a2 down) to the memory at a1, then merges 212 into d1 (5 times in a row).
- `compute_address_from_index_and_offset`: Takes a word from d1, multiplies it by 40 via shifts and addition to form an index in d3, moves that into a0, then extracts the low nibble of d0 into d1, shifts d0 right by 3 and masks with 65534 to produce a byte offset, adds both values to a0 along with a base address loaded from a global pointer table entry.
- `copy_block_and_configure_dma_audio`: Copies 64 words from a global source table into chip RAM at address an address using a post-increment loop, then configures three audio channels by writing length, period, and volume registers in the custom chip area via two loops, sets ADKCON to 255, and enables DMA with value 32783 in DMACON.
- `init_audio_dma_channels`: Copies 64 words of audio sample data from a table into chip RAM at address a fixed address, then configures two audio DMA channels: the first pair (channels 0 and 1) with length 4 and control value 4, and the second pair (channels 2 and 3) with length 48 and control value 48.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 79934 to d1, then copies 720 to d0, then calls jump_vector_entry, then returns.
- `tick_music_channel_effects`: Loops over four music channels (indices 6, 4, 2, 0 stepping by -2) using a countdown table at a global address; for each channel with a positive countdown it decrements the counter and when it reaches zero clears a volume variable and calls update_audio_channel_volume_period.
- `frag_lea_moveq_ror_addi_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 47 into d0, then rotates  right by the memory at a0, then adds 5248 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `load_audio_channel_from_table`: Writes two bytes to global addresses, then uses the input index shifted left by 3 to read from a source table at a fixed address.
- `update_audio_channel_volume_period`: If the input byte in d0 is zero, shifts a global word variable right by 4 and sets the channel index to 3; otherwise uses the low two bits of d0 as the channel index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### sp (raw code file, load address unknown)

- `initialize_and_process`: Saves registers, sets up a data structure with values from memory locations, calls multiple routines to process the data, and then restores registers before returning.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_move_cmpa_bgt_jmp_lea_bsr_sf_rte`: Short code fragment that copies the memory at a6 (advancing a6) to d7, then compares a6 with d6, then branches if the comparison was greater, then jumps to the address in a5, then copies 9984 to the status register, then loads the address of a location in the code into a0, then calls another routine, then clears the memory at an offset from a2, then copies 9472 to the status register, then returns from the exception.
- `copy_and_expand_data_2`: Reads 32-bit and 16-bit values from an array at a calculated offset, expands them into memory locations pointed to by a4, and returns with the expanded data.
- `frag_andi_lsl_move_rte`: Short code fragment that masks d7 with 255, then shifts d7 left by 1, then copies an indexed entry from a4 to d7, then returns from the exception.
- `frag_movea_move_rts`: Short code fragment that copies an address to a0, then copies the memory at an offset from a0 to the memory at an offset from a2 (7 times in a row), then returns.
- `frag_movea_move_rts_2`: Short code fragment that copies an address to a0, then copies the memory at an offset from a2 to the memory at an offset from a0 (7 times in a row), then returns.
- `frag_move_rts_4`: Short code fragment that copies the status register to d0, then copies 9984 to the status register, then copies a0 to a fixed memory address, then copies d0 to the status register, then returns.
- `frag_movea_move_andi_lea_lsl_lsr_rts`: Short code fragment that copies an address to a1, then copies 0 to the memory at an offset from a1, then masks d0 with 7, then loads the address of a location in the code into a0, then shifts d0 left by 1, then copies an indexed entry from a0 to d0, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then returns.
- `frag_movea_move_bclr_rts`: Short code fragment that copies an address to a0, then copies 32 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies 32 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then clears bit 3 of the memory at an offset from a0, then returns.
- `write_sequence_to_port`: Writes a sequence of byte values to specific memory locations at address a fixed address, setting alternating bytes to zero and incrementing values in a pattern.
- `set_interrupt_mask`: Saves the current processor status register, sets the interrupt mask to disable all interrupts, clears a memory location, and restores the original processor status register.
