# Game 3056 (celica gt rally (1990)(gremlin)[cr five dimension]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03056). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (943390 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 660 raw-word lines |
| Functions named and described | pass, 251 of 251 named (0 author symbols), 251 of 251 described (103 by rule, 128 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2935 of 2935 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 22 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6313 of 6313 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 79171 |
| code | 21800 |
| data | 500387 |
| padding | 16 |
| unused | 342016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf:bootblock | 1 | 16 | 1 |
| logged disk load from Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2563 | 100 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1111 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1631 | 36 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 228 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 492 | 15 |
| Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 191 | 21 |
| Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf bytes 495616-496640 (code never loaded by a reference run) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 47 | 2 |

## Cases handled

- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: custom-format (non-DOS) disk, 1090 non-empty blocks: matched against track-loaded segments
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: the boot block reads 65536 bytes from disk offset 506880 to an address (found statically); recovered as a unit
- runtime segment an address: 1663 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 220 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 402 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 213 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 426 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: bytes 495616-496640 look like code no run loaded: recovered position-independently (load address unknown)
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: 3 logged loads cover 67584 bytes of the image
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- celica gt rally (1990)(gremlin)[cr five dimension]/Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf: blocks 979-980 (bytes 501248-502272) outside the filesystem hold data, not code (opcode density 0.047, entropy 4.45)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 286 bytes, added as run-time units
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 488960 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `check_and_modify_flags` (runtime segment an address): Checks a global variable and hardware status, clears or sets specific bits in memory locations based on conditional tests. Kind: disk hardware check. Pass path: The check passes if CIAB_PRB bit 3 is set (0x8), and the routine modifies flags accordingly. The 'bsr.w an address' after the call suggests a further check or action, likely related to disk integrity verification..
- `update_disk_dma` (runtime segment an address): Updates disk DMA settings and transfers data blocks using hardware registers, while maintaining a counter for iterations. Kind: disk track sync check. Pass path: the branch where *pcVar10 == '\0' and the loop continues without triggering early exit at u2__l0_03C2.
- `update_counter_and_flags` (runtime segment an address): Updates a counter variable based on bit comparisons and modifies flags in memory locations according to conditional logic involving hardware registers. Kind: disk hardware check (CIAB_PRB manipulation). Pass path: The routine manipulates CIAB_PRB to read disk hardware state and checks against expected values via sub_04CC() and sub_04D2(), with a successful pass taking the branch that updates the counter and flags accordingly, likely verifying a speci.
- `update_disk_dma_settings` (runtime segment an address): Saves and restores global variables, performs disk DMA configuration using hardware registers, executes delay loops with specific counts, and handles interrupt status checking. Kind: disk track sync check. Pass path: The routine completes successfully without triggering any error conditions; the check passes if the disk hardware responds correctly to the DSKLEN settings and the interrupt is handled properly, allowing execution to continue after the fina.

## Functions


### Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf:bootblock

- `initialize_dma_registers`: Sets up DMA control registers with specific values and performs a library call to configure hardware, then writes a fixed value to a memory location and jumps to another routine.

### logged disk load from Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_input_state`: Processes joystick and mouse input states, updating global variables based on bit tests of hardware registers and conditional logic.
- `unpack_and_store_bytes`: Unpacks bytes from a source location, rotates and shifts them, then stores the results in a destination buffer with specific offset calculations.
- `initialize_and_process_data`: Initializes a table with fixed values, performs bit manipulation operations on data from memory locations, and stores results in a structured memory layout.
- `check_and_modify_flags`: Checks a global variable and hardware status, clears or sets specific bits in memory locations based on conditional tests.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.
- `frag_bsr_move_rts_bra`: Short code fragment that calls another routine, then copies 16384 to the memory at an offset from a6, then copies 33296 to the memory at an offset from a6, then copies 32512 to the memory at an offset from a6, then copies 17545 to the memory at an offset from a6, then copies 255 to the memory at an offset from a5, then copies 3 to the memory at an offset from a5, then returns, then jumps to another point in the code.
- `update_disk_dma_settings_2`: Saves and restores register states, configures disk DMA hardware registers with specific values, performs delay loops, and handles interrupt requests during disk data transfers.
- `update_disk_dma`: Updates disk DMA settings and transfers data blocks using hardware registers, while maintaining a counter for iterations.
- `process_data_blocks`: Processes data blocks by performing bitwise operations on long words, updating memory locations and maintaining a counter for iterations.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `update_counter_and_flags`: Updates a counter variable based on bit comparisons and modifies flags in memory locations according to conditional logic involving hardware registers.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 1 of the memory at a1, then clears bit 0 of the memory at a1, then sets bit 0 of the memory at a1, then copies d0 to the stack, then copies 3584 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `update_disk_dma_settings`: Saves and restores global variables, performs disk DMA configuration using hardware registers, executes delay loops with specific counts, and handles interrupt status checking.
- `initialize_pattern_data`: Sets up a pattern of alternating bit values in memory, then performs multiple operations on data structures including copying values and calling other routines to update memory locations.
- `clear_top_bit_if_flag`: Clears the top bit of the byte at the current pointer when the byte just before it has its lowest bit set.
- `clear_sign_bits_word_pairs`: Walks pairs of long words, calling another routine for each pair, and clears the top bit of each value when the byte before its matching slot has its lowest bit set, then writes both values back.
- `call_two_routines_in_order`: Calls two other routines one after another and returns.
- `frag_move_lsl_lsr_bra`: Short code fragment that copies d7 to d3, then shifts d3 left by 1, then copies d0 to d1, then copies d0 to d2, then shifts d1 left by 1, then shifts d2 right by 1, then jumps to another point in the code.
- `frag_or_eor_rts`: Short code fragment that merges d1 into d2, then exclusive-ors d2 into d3, then merges d0 into d3, then returns.
- `uppercase_26_byte_buffer`: Reads bytes from the source string pointed to by a1, converting ASCII uppercase letters (A-Z) to lowercase by adding 32, and writes them into a buffer at offset 26 from a2.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies 5 to a fixed memory address, then calls another routine, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `process_input_events`: Reads input state from hardware registers, processes bit patterns to update global variables, and configures joystick/mouse fire button handling.
- `update_rally_graphics`: Updates rally-related graphics parameters based on a global counter, modifies hardware status bits, and processes conditional data based on global variable states.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies 8192 to the memory at an offset from a6, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `update_rally_data`: Updates rally-related data based on a global variable's value, writing structured information to a memory location pointed to by another routine's register, and sets multiple fields in a data structure.
- `increment_and_wrap_counter`: Increments a global counter variable and wraps its value to zero when reaching nineteen, while also modifying other global variables based on conditional checks.
- `bcd_increment_counter`: Performs binary coded decimal arithmetic on a byte value through a pointer, increments it by one, and resets it to zero when reaching a specific threshold of 96.
- `conditional_data_processing`: Checks a global byte value and branches based on its state, then processes data from memory locations and calls another routine with specific parameters before returning.
- `frag_andi_move_lsr_addi_bsr`: Short code fragment that masks d0 with 255, then copies d0 to d1, then shifts d0 right by 4, then adds 48 to d0, then calls another routine, then copies d1 to d0, then masks d0 with 15, then adds 48 to d0.
- `copy_pixel_data`: Copies multiple bytes from a lookup table to memory locations with fixed offsets relative to a destination pointer based on a processed input value.
- `initialize_rally_parameters`: Initializes various rally-related graphics and movement parameters in a structure, sets up memory offsets for graphics data, and configures control flags based on global state checks.
- `frag_move_rte`: Short code fragment that copies 1536 to the memory at an offset from a6, then copies 23974 to a fixed memory address, then returns from the exception.
- `setup_graphics_parameters`: Initializes various graphics-related values in a structure, clears a global byte flag, and sets up register values for subsequent operations.
- `store_input_value`: Stores a word value from the input register into a global variable and returns immediately without further processing.
- `process_input_coordinates_2`: Reads input bytes from memory, performs conditional operations based on byte values, and updates coordinate tracking variables.
- `process_input_coordinates`: Processes input data by reading bytes from memory, performing conditional operations based on byte values, updating coordinate tracking variables, and calculating final coordinate values using arithmetic operations.
- `calculate_coordinates`: Performs arithmetic operations on input values to compute coordinates and store them in a structure, with conditional logic based on bit flags.
- `process_memory_blocks_2`: Copies data from a fixed memory address to multiple locations with conditional execution based on a global variable, then performs bit rotation operations and calls other routines multiple times.
- `frag_add_lsl_jmp`: Short code fragment that adds a fixed memory address to d0, then shifts d0 left by 3, then adds a fixed memory address to d1, then jumps to another point in the code.
- `process_memory_blocks`: Processes memory blocks by copying data from a fixed address to multiple locations, with conditional execution based on a global variable value.
- `frag_move_cmp_beq_rts_lea_moveq_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 1, then branches if the last result was zero, then returns, then loads the address of a fixed memory address into a0, then loads 11 into d0, then loads 38 into d1, then jumps to another point in the code.
- `frag_move_cmp_beq_rts_lea_moveq_bra_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 1, then branches if the last result was zero, then returns, then loads the address of a fixed memory address into a0, then loads 245 into d0, then loads 32 into d1, then jumps to another point in the code.
- `execute_sequence_operations`: Executes a sequence of function calls with varying parameters and loop counts, followed by conditional execution of additional function calls based on a bit flag.
- `execute_multiple_operations`: Calls a subroutine multiple times in sequence with different global variable states, potentially controlling execution flow based on bit flag conditions before returning.
- `compute_division_result`: Performs complex arithmetic operations including division, bit manipulation, and table lookups to compute a final result based on input values.
- `perform_bit_operations`: Executes a loop of bit shifting and addition operations with carry handling, accumulating results in multiple registers before returning.
- `initialize_rally_data_2`: Loads a fixed memory address into a0, then calls another routine twice, and finally jumps to a specific location in the code.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `update_rally_data_4`: Loads rally data from a fixed memory location, updates table values using bitwise operations and arithmetic, and performs division and multiplication on memory values.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_table_values_2`: Calculates table indices using bitwise operations and arithmetic, performs division and multiplication operations on memory values, and updates a global variable with results from another routine.
- `frag_move_bsr_cmp_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then copies 1000 to d0, then calls another routine, then compares d0 with d1, then copies the status register to d0, then copies the top of the stack to d1, then copies d0 to the status register, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to the memory at a0 (advancing a0) (2 times in a row), then loads the address of a fixed memory address into a0, then copies an address to the memory at a0 (advancing a0) (2 times in a row), then returns.
- `update_table_entries_2`: Updates entries in a data table by writing word values to memory locations, performs arithmetic operations including division and bit manipulation, and manages table indexing with conditional logic.
- `update_table_entries_2_2`: Calculates table indices using bitwise operations and arithmetic, performs division and multiplication operations on memory values, and updates table entries with computed results.
- `frag_move_add_jmp`: Short code fragment that copies 3 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `calculate_and_store_values_2`: Processes values through bitwise and arithmetic operations, negates results based on conditions, stores computed values to memory locations, and handles conditional execution with loop counters.
- `calculate_and_store_values`: Calls a subroutine to get a value, processes it through bitwise and arithmetic operations, negates the result when a condition is met, and stores the final value in memory locations.
- `frag_move_add_jmp_2`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `update_accumulator_2`: Reads from a table using a calculated index, stores the result to memory, performs conditional checks on memory values, and updates loop counters while handling branch conditions.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `update_display_buffer`: Updates a display buffer by calculating memory addresses, calling subroutines for data processing, and writing values to specific offsets.
- `update_accumulator_2_2`: Processes accumulator values by performing bit manipulation operations, arithmetic calculations including multiplication and division, and conditional negation.
- `frag_move_add_jmp_3`: Short code fragment that copies 3 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `process_and_store_values_2`: Processes input values through bitwise operations and arithmetic calculations, stores results to memory locations with conditional clearing, and handles loop iterations with multiple branch conditions.
- `process_and_store_values`: Calls a subroutine to get a value, processes it through bitwise and arithmetic operations, inverts a global byte value, negates the result when the inverted value is zero, and stores the final value in memory locations.
- `frag_move_add_jmp_4`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13_2`: Loads data from a table using an index calculated from a global variable, stores the result to memory, performs conditional checks on memory values, and updates loop counters while handling branch conditions.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `update_table_values`: Performs bit shifting operations on values in a data table, updates memory locations with calculated results, and manages table indexing based on global variable values before returning.
- `frag_move_btst_bne_moveq_bra`: Short code fragment that copies d0 to the stack, then tests bit 15 of d0, then branches if the last result was not zero, then loads 32 into d0, then jumps to another point in the code.
- `format_number_string`: Formats a number string by calling a formatting function, performs bit manipulation operations on data from the stack, and returns a specific value through trap instructions.
- `divide_and_convert`: Performs unsigned division of a word value by ten, swaps the quotient and remainder, stores the remainder on the stack, checks if quotient is zero, branches to itself recursively if not, then adds 48 to the remainder and makes a trap call before returning.
- `update_accumulator`: Increments a value at offset 10 of a structure, adds values from multiple memory locations to a global variable, performs bit rotation operations on the structure's components, and updates carry bits based on arithmetic overflow.
- `initialize_and_loop`: Initializes three memory locations with values from a register and a global variable, then executes a loop that calls another routine 500 times before performing a multiplication operation and conditional jump.
- `frag_move_bsr_clr_swap_divu_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then calls another routine, then clears d0, then swaps the halves of d0, then divides d0 by d1 (unsigned), then swaps the halves of d0, then copies the top of the stack to d1, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_suba_jmp`: Short code fragment that copies 7063 to a0, then subtracts 7059 from a0, then copies the memory at a0 to a0, then jumps to the address in a0.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `conditional_memory_operations`: Performs conditional checks on global variables, calculates address offsets using table lookups, and executes a loop that applies bitwise AND operations between memory locations while decrementing a counter.
- `update_bit_pattern_2`: Updates bit patterns in a memory block by rotating and OR-ing bytes from a table, using counters to determine offsets and positions.
- `update_bit_pattern`: Updates bit patterns in a memory block by rotating and OR-ing bytes from a table, using counters to determine offsets and positions.
- `initialize_memory_block`: Clears or fills a memory block with zeros or negative ones depending on a global variable's value, using pointer arithmetic to iterate through the block and write values at specific offsets.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `copy_memory_blocks`: Copies data between memory locations in chunks of 32 bytes, uses movem instructions to transfer multiple registers at once, and continues copying until reaching a specific address boundary.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a0, so the target is only known at run time.
- `frag_move_add_jmp_5`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `load_and_copy_table_entry`: Loads a table entry based on a value from the stack, copies 8 words from the loaded address to another location, and stores the last word of the source data to a global variable.
- `frag_cmpi_bne_suba_adda_clr_tst_beq_mov`: Short code fragment that compares a fixed memory address with 6320, then branches if the last result was not zero, then subtracts a0 from a0, then adds a location in the code to a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then copies 65535 to the memory at an offset from a6, then copies 32767 to the memory at an offset from a6, then returns.
- `update_global_variable`: Processes conditional logic involving bitwise operations and arithmetic to modify a global variable based on multiple checks and calculations.
- `update_global_var`: Updates a global variable based on conditional logic involving bitwise operations and arithmetic, with branches that modify the variable's value or set it to specific limits depending on its current state.
- `update_global_var_2`: Updates a global variable based on conditional checks and table lookups, with branches modifying the variable's value or triggering specific actions depending on its current state.
- `normalize_velocity`: Processes and normalizes a velocity value based on multiple conditional checks and arithmetic operations, updating a global variable with the result.
- `frag_jsr_andi_movea_jmp`: Short code fragment that calls another routine, then masks d0 with 65534, then copies d0 to a0, then jumps to the address in a0.
- `load_position_data`: Checks if a byte value at offset 2370 is non-zero, returns immediately if it is, otherwise stores a word value on the stack, calculates an address using a shift operation, loads a word from that address, and stores it in offset 2054.
- `update_speed_factors`: Decrements a byte value at offset 2338 and performs several arithmetic operations on word values from various memory locations, storing the final result in two different memory locations.
- `calculate_movement_values`: Performs arithmetic operations on a global variable using multiplication, division, and table lookups, then updates the global variable with calculated results.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_addq_rts`: Short code fragment that adds 3 to a fixed memory address, then returns.
- `frag_tst_ble_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the comparison was less or equal, then subtracts 3 from a fixed memory address, then returns.
- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_movea_bra`: Short code fragment that copies an address to a fixed memory address, then copies a0 to the stack, then copies a fixed memory address to a0, then copies a0 to the user stack pointer, then copies the top of the stack to a0, then copies 500 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_add_move_bmi_addq_rts`: Short code fragment that restores saved registers from the stack, then adds d0 to d0, then copies a location in the code to d0, then branches if the last result was negative, then copies d0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `update_counter_and_process`: Updates a counter value by shifting and adding, compares it against a threshold, and processes data from a table based on conditional checks.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `compute_and_update_values_2`: Calculates values using multiplication, division, and table lookups based on a global variable's state, then updates two global variables with computed results.
- `frag_move_bra_2`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `process_global_variables`: Processes a global variable through multiple conditional branches and arithmetic operations, including comparisons, shifts, and additions with specific constants.
- `calculate_acceleration`: Sets a byte value at offset 2360, copies a word value from offset 2056 to offset 2362, performs arithmetic operations on values from memory and registers, then stores the result in offset 2364.
- `frag_move_sub_asr_add_rts`: Short code fragment that copies 1 to a fixed memory address, then copies the memory at an offset from a0 to d0, then subtracts a fixed memory address from d0, then shifts d0 right by 1, then adds d0 to a fixed memory address, then returns.
- `process_movement_data`: Calculates two word values using multiplication and shifting operations based on data from tables, stores one result in offset 2050 and another in offset 2046, then performs additional calculations involving memory addresses and stores results.
- `compute_and_update_values`: Calculates values using multiplication, division, and table lookups based on a global variable's state, then updates two global variables with the results.
- `frag_jsr_andi_movea_jmp_2`: Short code fragment that calls another routine, then masks d0 with 65534, then copies d0 to a0, then jumps to the address in a0.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `compute_force_component`: Sets a byte at offset 2378, performs arithmetic operations on values from memory locations, checks if the result of a division is negative, and clears the same byte if it is.
- `frag_move_cmp_blt_tst_bpl_clr_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then tests a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then jumps to another point in the code.
- `compute_velocity_component`: Clears a byte at offset 2378, performs arithmetic operations on values from memory locations, checks if the result of a division is positive, and clears the same byte if it is negative.
- `validate_position_range`: Compares a word value from offset 2126 with another word value from offset 2132, clears a byte at offset 2378 if the first is less than the second, then performs additional comparisons and clears the same byte based on conditions.
- `check_boundary_conditions`: Compares word values from memory with fixed constants, branches to different routines when conditions are met, and returns immediately if none of the conditions are satisfied.
- `frag_move_bra_4`: Short code fragment that copies 120 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 233 to a fixed memory address, then jumps to another point in the code.
- `frag_move_st_rts_2`: Short code fragment that copies 122 to a fixed memory address, then sets a fixed memory address to all ones (3 times in a row), then returns.
- `frag_move_bra_6`: Short code fragment that copies the top of the stack to d7, then jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the top of the stack to d7, then jumps to another point in the code.
- `frag_move_asr_sub_st_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 2, then subtracts d0 from a fixed memory address, then sets a fixed memory address to all ones, then copies the top of the stack to d7, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `process_global_variable`: Processes a global variable through multiple conditional branches and arithmetic operations, including comparisons, shifts, and additions with constants.
- `initialize_display_buffers`: Initializes display buffer structures by calling graphics routines, setting up screen parameters, and configuring video registers.
- `process_input_byte`: Reads a byte from a global variable, performs a bitwise NOT operation on it, and stores the result in a register based on the outcome.
- `skip_to_marker`: Reads characters from a buffer until it encounters a specific marker byte, advancing the buffer pointer through each character read.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `string_scan_and_trap`: Scans through a string buffer byte by byte, compares each byte to a specific value, and triggers a trap instruction when a match is found.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_add_jmp_6`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_beq_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_rts_3`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_rts_4`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_rts_5`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 20 to a fixed memory address, then returns.
- `conditional_execute`: Checks if a word value at offset 2428 is negative, returns immediately if it is, otherwise executes two function calls with specific parameters and then returns.
- `frag_move_st_bsr_bra`: Short code fragment that copies a7 to a fixed memory address, then sets a fixed memory address to all ones (2 times in a row), then calls another routine (2 times in a row), then jumps to another point in the code.
- `conditional_execute_and_restore`: Performs conditional checks on global variables, calls routines based on those conditions, clears a variable, and restores the stack pointer before returning.
- `execute_render_sequence`: Executes a sequence of hardware and system calls including DMA operations, memory transfers, and conditional jumps based on specific register values.
- `frag_moveq_jsr_lea_movea`: Short code fragment that loads 14 into d0, then calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a location in the code into a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `memory_address_operations`: Executes a series of memory address calculations and data manipulations involving register operations, pointer arithmetic, and conditional data writes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_rally_data_2`: Checks a global variable for the value '_', and if matched, executes a series of initialization and state update operations including clearing flags, setting counters, and calling other routines.
- `initialize_and_execute`: Initializes a counter and performs a loop to write specific bytes to memory locations, then calls another routine before executing a trap instruction.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_rally_state`: Initializes global variables related to rally game state, sets up control flags and memory locations, then performs conditional updates based on input values.
- `swap_and_execute`: Swaps two address pointers based on a condition, writes specific bytes to memory locations, and executes a trap instruction followed by a routine call.
- `process_input_buffer`: Processes character input from a buffer, handling cursor movement, text insertion, backspace, and escape sequences while managing a global text buffer and position indicator.
- `frag_subq_bne_movea_jsr_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then calls another routine, then copies 20 to a fixed memory address, then returns.
- `copy_until_marker`: Copies bytes from a source buffer to a destination, stopping when it encounters a byte with the value 31.
- `initialize_rally_data`: Initializes global data structures and clears memory regions, then processes input bytes to update flags and control flow based on conditional logic.
- `frag_clr_cmpi_beq_tst_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with 69, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `update_memory_structure`: Updates a memory structure with calculated values through loops, bit manipulation, and conditional checks while managing pointer arithmetic and data movement.
- `bcd_add_adjust`: Performs binary-coded decimal addition with carry propagation across multiple bytes, updating values in a structure pointed to by a0 through sequential abcd operations and conditional adjustments.
- `frag_ext_divu_bsr_move_swap_lsl_or_rts`: Short code fragment that sign-extends d0, then divides d0 by 60 (unsigned), then calls another routine, then copies d0 to d1, then swaps the halves of d0, then calls another routine, then shifts d1 left by 8, then merges d1 into d0, then returns.
- `frag_move_ext_divu_lsl_swap_or_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then sign-extends d1, then divides d1 by 10 (unsigned), then copies d1 to d0, then shifts d0 left by 4, then swaps the halves of d1, then merges d1 into d0, then copies the top of the stack to d1, then returns.
- `initialize_and_sort`: Initializes a table with sequential byte values starting from zero, then performs bubble sort on the same table using comparisons between adjacent elements and swapping when necessary.
- `frag_move_bne_subq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then branches if the last result was not zero, then subtracts 1 from a1, then returns.
- `format_race_results`: Formats race stage results by processing a counter value and storing formatted digits into a text buffer, then writes a termination marker and performs additional text rendering operations.
- `copy_and_process`: Copies a fixed number of bytes from a calculated source address to a destination address, then conditionally processes additional data based on a value at a specific memory location.
- `frag_move_lsr_addi_andi_rts`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then copies the top of the stack to d0, then masks d0 with 15, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then returns.
- `format_number_string_2`: Converts a signed 16-bit integer into a four-character string representation with a decimal point, storing the result through a pointer.
- `sort_rally_records`: Sorts rally data records by inserting new entries into a sorted list and updating associated fields.
- `frag_suba_addq_movea_jmp_rts`: Short code fragment that subtracts a0 from a0, then adds 1 to a0 (4 times in a row), then copies the memory at a0 to a0, then jumps to the address in a0, then returns.
- `process_input_byte_2`: Processes input bytes to modify a global counter and update bit flags in a data structure, with conditional logic based on byte values and counter states.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 499 to d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `update_rally_data_2`: Processes rally-related data by performing arithmetic operations on global variables, updating values in memory locations, and handling conditional logic based on byte comparisons.
- `initialize_graphics_parameters`: Checks a global flag and sets it to four if zero, then performs arithmetic operations on word values from memory locations and stores the results to a structure at offset 340 of a6.
- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `process_byte_with_flags`: Processes a byte value by calling another routine if it's non-zero, and checks bit 3 to determine whether to write a specific value to the output stream.
- `frag_andi_beq_cmp_add_lea_move_tst`: Short code fragment that masks d1 with 7, then branches if the last result was zero, then compares d1 with 7, then branches if the last result was zero, then adds d1 to d1 (2 times in a row), then loads the address of a location in the code into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then tests the memory at a1.
- `copy_until_zero`: Copies bytes from one memory location to another until encountering a zero byte, advancing both pointers during the copy operation.
- `update_table_entries`: Updates table entries by reading pairs of values and writing the second value to an offset in a structure, skipping negative values in the first entry.
- `process_rally_data`: Reads a global variable and conditionally updates memory locations based on its value, then calls multiple routines in sequence.
- `frag_move_dbra_clr_rts`: Short code fragment that copies d0 to the stack, then copies 750 to d0, then copies d0 to the memory at an offset from a6, then loops back while counting down d0, then clears the memory at an offset from a6, then copies the top of the stack to d0, then returns.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_btst_andi_bchg`: Short code fragment that tests bit d0 of the memory at a1, then masks the memory just below a2 (moving a2 down) with 68, then flips bit d2 of the memory at a5, then masks d0 with 0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `update_rally_data_3`: Processes byte values from memory, performs bitwise operations and shifts, updates word values in memory locations, and handles conditional logic based on global variables and table lookups.
- `process_memory_addresses`: Processes byte values from memory, performs bitwise operations and shifts, updates word values in memory locations, and handles conditional data transfers based on specific byte comparisons.
- `update_speed_value`: Updates a speed-related value based on a control byte and clamps it within specific bounds before storing the result.
- `clear_interrupt_registers`: Saves registers, loads a custom hardware address, reads interrupt status registers, clears specific bits, writes modified values back to interrupt control registers, and returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bsr_move_movea_clr_tst_beq_rts`: Short code fragment that calls another routine, then copies a0 to the stack, then copies a location in the code to a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_movea_tst_bne_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `scan_for_signature_and_decode`: Scans memory for a specific signature pattern, then decodes compressed bitstream data into a buffer until the signature is found.
- `lz_bitstream_shift_refill_words`: Shifts the d0 bitstream left, refilling from d4-d7 and pulling a longword from -(a0) when it empties, and repeats d1 times before returning.
- `copy_byte_with_mask`: Copies a byte from a source buffer to multiple destinations based on bit flags in a control word, advancing through 8 destination locations with specific offsets.
- `calculate_offset_and_store`: Calculates an offset using multiplication and addition operations, then stores the result into a global variable at a specific memory location.
- `parse_control_sequence`: Processes a sequence of bytes from a buffer, handling different control codes to modify a value and copy data to multiple destinations based on bit flags.
- `copy_and_scale_word_pairs`: Copies word values from a source buffer to two destination buffers, scaling each value by a factor of 2 before storing.
- `copy_and_process_nibbles`: Copies 16 words from one memory location to another, then processes each word through a routine that extracts and combines nibble components, storing results in two separate locations.
- `iterate_and_transform_words`: Copies 16 words from one memory area to another, then iterates 17 times performing word transformations with a routine that processes nibble components, storing results in two different memory locations.
- `process_pixel_components`: Processes a 16-bit input value by extracting and combining its nibble components through masking, shifting, and multiplication operations to produce a final result.
- `copy_and_transform_data`: Copies data between memory locations using multiple word-sized transfers and performs bit manipulation operations on registers during the process.
- `setup_render_data`: Initializes a global buffer with color and positioning values through multiple word and byte writes, then performs loops to configure additional data entries before calling rendering routines.
- `accumulate_and_shift_bits`: Reads longwords from memory, performs multiple bit accumulation and shifting operations on registers d0-d4, then reads another longword and repeats the process.

### Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf bytes 1024-2048 (code never loaded by a reference run)

- `frag_lea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of the memory at a0 into a1, then jumps to another point in the code.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.
- `initialize_hardware_registers`: Sets multiple hardware register values at fixed offsets from a6, writes specific byte values to memory locations at offsets from a5, and performs bit operations on a memory location at offset 256 from a5.
- `set_clear_bits_with_delay`: Sets and clears specific bits in a memory location, performs a delay loop with a fixed count, then checks a bit condition before returning.
- `frag_bset_nop_bclr_rts`: Short code fragment that sets bit 3 of the memory at an offset from a5, then pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then returns.
- `conditional_bit_operations`: Clears and sets specific bits based on input conditions, performs arithmetic operations on word values, and manages bit flags in memory locations.
- `frag_bsr_move_dbra_rts`: Short code fragment that calls another routine, then copies 6000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_bset_btst_beq_move_dbra_bsr_bra`: Short code fragment that sets bit 1 of the memory at an offset from a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies d0 to the stack, then copies 6000 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts`: Short code fragment that clears the memory at a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `set_clear_bits_with_loop`: Sets and clears a bit in memory, performs a delay loop with a fixed count, then checks a bit condition before returning.
- `frag_btst_bne_beq_move_rts`: Short code fragment that tests bit 4 of the memory at an offset from a5, then branches if the last result was not zero, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 2, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `perform_word_operations_2`: Processes word values from memory through bitwise AND, OR, and addition operations, stores results to another memory location, and manages a loop counter for processing multiple data pairs.
- `perform_word_operations`: Processes word values through a series of bitwise operations including AND, OR, and addition, then stores results to memory while managing loop counters and conditional branches.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `process_string_conversion`: Copies bytes from one memory location to another while converting uppercase letters to lowercase, stops when reaching a limit or encountering a null byte, and then returns.
- `frag_cmpa_beq_move_bra`: Short code fragment that compares a3 with a2, then branches if the last result was zero, then copies 32 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.

### Celica GT Rally (1990)(Gremlin)[cr Five Dimension].adf bytes 495616-496640 (code never loaded by a reference run)

- `frag_lea_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_pairs`: Copies eight 32-bit values from a source location to two destinations, advancing both pointers during the operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `invert_bytes_at_offsets`: Inverts bytes at specific offsets from a base address, processing 32 bytes with fixed offset intervals of 64 bytes each.
- `copy_bytes_with_offset_loop`: Copies bytes from one memory location to another in a loop, advancing both pointers by fixed offsets after each iteration.
