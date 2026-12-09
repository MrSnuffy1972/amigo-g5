# Game 703 (Bug Bomber): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00703). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (920760 top-level bytes in 35 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 29 of 29 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 359 of 359 named (0 author symbols), 359 of 359 described (182 by rule, 155 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2862 of 2862 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 346014 bytes, 45 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6088 of 6088 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 112782 |
| code | 22398 |
| data | 401019 |
| padding | 3633 |
| unused | 380928 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bug Bomber.adf:bugbomber | 1 | 116 | 5 |
| disk-validator | 1 | 386 | 1 |
| Bug Bomber.adf:IP.txt | 2 | 24 | 4 |
| Bug Bomber.adf:-l-Bug | 3 | 938 | 42 |
| Bug Bomber.adf:ip! | 2 | 116 | 3 |
| Bug Bomber.adf:iconx | 12 | 806 | 37 |
| Bug Bomber.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1668 | 49 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 112 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1183 | 134 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Bug Bomber.adf:mainpart (raw code file, load address unknown) | 1 | 672 | 45 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- extended reference run ignored: it does not re-execute 654 of the 1841 PCs the canonical run logged (4113 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 15 64 KB pages each with >= 29491 distinct PCs executed, 335477 of its 348777 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 80 64 KB pages each with >= 29491 distinct PCs executed, 1344006 of its 1346379 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 88 64 KB pages each with >= 29491 distinct PCs executed, 1464075 of its 1466539 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 74 64 KB pages each with >= 29491 distinct PCs executed, 1250249 of its 1252550 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- runtime segment an address (play-k2-rs-m1500): 1233 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 100 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 588 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Bug Bomber/Bug Bomber.adf:ip!: Time Cruncher 1.7 (xfd) stream found by ancient scan (1324 -> 2048 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- Bug Bomber/Bug Bomber.adf:mainpart: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 7 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 branch displacement, 1 immediate+address, 1 address, 1 immediate, 1 displacement, 1 operand
- RAMSCAN: 14 confirmed routine segment(s) from the run-end RAM image, 246 bytes, added as run-time units
- 1 never-loaded region(s), 346014 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `modify_memory_and_flags` (-l-Bug): Sets bits in a global variable and writes specific values to memory locations using an offset. Kind: checksum/integrity trap. Pass path: the routine continues execution normally (the instructions following the call sites are executed).

## Functions


### Bug Bomber.adf:bugbomber

- `initialize_and_copy_code`: Opens a file and allocates memory, then performs a delay loop before copying a block of code to a new location.
- `update_palette_from_data`: Copies a block of memory and processes its bytes to update a hardware color register.
- `copy_and_process_bytes`: Copies a block of memory and then enters a loop to process bytes based on their signed values.
- `process_byte_loop`: Negates a byte, decrements a counter, and enters a loop that copies bytes from one memory area to another.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### disk-validator

- `format_display_string`: Converts a numeric value into a character representation and stores it in a buffer.

### Bug Bomber.adf:IP.txt

- `call_library_entry`: Invokes another routine and checks the zero flag.
- `open_dos_library`: Calls the exec library function OldOpenLibrary to load dos.library.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Bug Bomber.adf:-l-Bug

- `initialize_hardware_and_tables`: Configures hardware registers for DMA and interrupts, initializes memory tables, and performs a series of data transformations and recursive copies.
- `execute_sequence_of_routines`: Calls several different routines in sequence and then sets a global variable to a constant value.
- `return_low_byte_d0`: The routine performs no work of its own: it simply returns whatever byte is held in the low byte of data register D0 to its caller.
- `return_d0_byte_value`: Returns the byte currently stored in a data register.
- `return_d0_byte`: Returns the byte currently held in a data register.
- `return_register_byte_3`: This routine returns the byte value currently held in a data register.
- `return_register_byte_2`: Returns the byte value currently held in a data register.
- `return_register_byte`: Returns the byte value currently held in a register.
- `return_d0_value`: Returns the value currently held in register D0.
- `return_empty_subroutine_2`: This routine performs no operations and immediately returns to its caller.
- `return_empty_subroutine`: This routine is empty and performs no operations before returning to its caller.
- `return_from_subroutine`: This routine is empty and performs no operations before returning.
- `perform_bit_rotation`: Performs a bitwise rotation and negation on a value.
- `initialize_memory_tables`: Clears a large block of memory and populates several tables with specific constant values.
- `modify_memory_and_flags`: Sets bits in a global variable and writes specific values to memory locations using an offset.
- `search_and_update_tables`: Searches through a data block for a specific byte value, then uses the result to populate a table with calculated offsets and clears several other memory locations.
- `reset_audio_volumes`: Sets four memory locations to zero and sets a global variable to fifteen.
- `call_multiple_subroutines`: Loads several pairs of source and destination pointers into registers and calls a subroutine for each pair.
- `decrement_byte_with_limit`: Checks a byte at a pointer; if non-zero, it calculates a value based on a bit-shifted version of that byte and stores it at a new location before clearing the original byte.
- `check_and_replace_byte`: Compares a byte at a memory location to a constant and replaces it with a different byte if the comparison fails.
- `clamp_difference_value`: Calculates the difference between two values, applies signed clamping logic to the result, and stores the final value in a global variable.
- `frag_moveq_movem_move_andi_lsl_or_rts`: Short code fragment that loads 0 into d4, then saves registers on the stack, then loads 0 into d1, then copies a fixed memory address to d4, then copies a fixed memory address to d1, then masks d1 with 4, then shifts d1 left by 6, then merges d1 into d4, then copies the top of the stack to d1, then returns.
- `extract_bits_to_global`: Extracts a byte and a specific bit from a passed longword and stores them into a global variable.
- `nop_padding_sequence`: This routine is empty and performs no operations.
- `update_global_bit`: Extracts a specific bit from a register and stores the result into a global variable.
- `recurse_and_copy_data`: Recursively calls itself based on a comparison and performs nested data block copies using a loop.
- `check_limit_and_recurse`: Compares a value in a register against a constant and calls itself if the condition is met.
- `copy_data_blocks`: Performs a nested loop to copy multiple blocks of data from a source table to a destination buffer using calculated offsets.
- `toggle_table_bits`: Iterates through a table of structures to find a specific byte based on a series of conditional checks and then performs a bitwise NOT operation on that byte.
- `check_range_bounds`: Compares several values against a global variable and returns zero if the value is within a specific range, otherwise returns a maximum value.
- `wait_for_input`: Polls a global variable in a loop until a specific bit is set, effectively waiting for a hardware status change.
- `initialize_data_block`: Executes a loop twice to write several constant values and register contents into a block of memory at various offsets.
- `wait_for_bit`: Enters a loop that continues as long as a specific bit in a byte at an offset is set.
- `process_input_and_state`: Checks a hardware register and modifies several global variables and pointers based on character comparisons and loop iterations.
- `update_pointer_and_compare`: Increments a long value at a memory location, updates a pointer, and compares a byte at that pointer to a constant before branching.
- `update_memory_table`: Iterates through a memory range, writing specific byte values to various offsets within each block based on the existing content.
- `manage_buffer_state`: Updates several global pointers and counters while populating a structure with data from a memory buffer in a loop.
- `initialize_data_table`: Fills a large memory area with a repeating pattern of short integers using nested loops.
- `modify_short_array`: Iterates through an array of short integers and applies a mathematical transformation to each element.
- `increment_and_check_counter`: Increments a longword, compares it to a constant, and either branches to another routine or clears the longword.
- `branch_on_nibble`: Extracts a nibble from a byte and branches to different locations based on its value.
- `update_entity_state`: Parses a command byte to update entity attributes, including position, sprite data, and state flags.

### Bug Bomber.adf:ip!

- `update_color_palette`: Processes bitstream data to generate new color values by shifting and masking bits from a source table.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.

### Bug Bomber.adf:iconx

- `parse_startup_arguments`: Parses command-line arguments or Workbench icon parameters into a structured list of strings.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking parameters and interacting with the icon library and system memory.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above the control range into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: The routine receives a pointer to a zero-terminated byte string and returns the number of bytes before the terminating zero.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `append_string_end_and_call`: Advances a pointer to the terminating zero of a string, then passes that position and a second argument to a helper routine.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `recurse_with_stack_slot`: Calls another routine passing two parameters and a pointer to a specific location on the stack.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_to_address`: Stores a single byte from a register into a memory location pointed to by another register.

### Bug Bomber.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `conditionally_decrement_sprite_bytes`: Loads a base address from a global table and adds the word in d2 to form a pointer, then compares the byte at (a0) against values 0 through 4.
- `frag_lea_adda_add_move_bra`: Short code fragment that loads the address of a fixed memory address into a4, then adds d2 to a4, then adds d6 to a4, then adds d2 to d6, then copies d6 to the memory at an offset from a0, then jumps to another point in the code.
- `increment_sprite_coordinate_bytes`: Loads a base address from a global table and adds the word in d2 to form a pointer, then adds 6 to five byte locations spaced 256 bytes apart at offset 0, and adds 5 to twenty additional byte locations at offsets -20, 1, 20, and -1 relative to each of the five 256-byte-stride groups, incrementing multiple coordinate-like fields across all five sprite slots.
- `frag_lea_clr_move_adda_bra`: Short code fragment that loads the address of a fixed memory address into a4, then clears d4, then copies the memory at an offset from a0 to d4, then adds d4 to a4, then jumps to another point in the code.
- `decrement_sprite_coordinate_bytes`: Loads a base address from a global table and adds the word in d2 to form a pointer, then subtracts 6 from five byte locations spaced 256 bytes apart at offset 0, and subtracts 5 from twenty additional byte locations at offsets -20, 1, 20, and -1 relative to each of the five 256-byte-stride groups, reversing the increments across all five sprite slots.
- `validate_table_entry_range`: Checks whether byte 6 of the structure in a0 equals 1; if not, it uses that byte minus 2 as an index into a 16-byte-per-entry table at absolute address 31380 and verifies that the word at offset 10 of the selected entry is between 60 and 103 (exclusive of 96-103 except exactly 104) and that the byte at offset 0 is non-negative, branching away if any check fails.
- `find_best_matching_table_entry`: Loops over a 16-byte-per-entry table at absolute address 31380, filtering entries by type (byte at offset 0 less than 5, not equal to the byte in a0) and range (byte at offset 10 between 60 and 103 inclusive, excluding 104), then compares each qualifying entry's byte at offset 11 against a running best value initialized to -1, tracking the highest match.
- `iterate_table_entries_with_bounds_check`: Compares d6 against the word at offset 4 of the structure in a4 and branches forward if above or equal.
- `frag_cmpi_beq_swap_addq_move_rts`: Short code fragment that compares d5 with 255, then branches if the last result was zero, then swaps the halves of d6, then adds 1 to an indexed entry from a5, then adds 2 to d6, then copies d6 to the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a0, then returns.
- `evaluate_collision_mask`: Builds a four-bit bitmask by testing neighbor occupancy flags at offsets -20, 1, 20, and -1 from a base table indexed by an object's type and position, branching on the type byte at offset 10 of the input structure to select between three evaluation modes.
- `update_bomb_position`: Decrements a countdown timer at offset 12 of the entity structure in a0; while it is positive, moves the bomb's sub-pixel position based on direction (offset 11), selects an animation frame word from values 200-206 depending on direction and parity, writes the frame and coordinates to a rendering buffer via a3, then returns.
- `frag_ori_rts`: Short code fragment that merges 0 into the condition codes, then returns.
- `frag_lea_move_addq_tst_bpl_cmp_bcs_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 3 to d1, then adds 1 to d1, then loads the address of the memory at an offset from a1 into a1, then tests the memory at a1, then branches if the last result was not negative, then compares d1 with a fixed memory address, then branches if the carry flag is set, then copies d1 to a fixed memory address, then returns.
- `clear_slot_and_adjust_counter`: Stores a byte value of -1 at a memory address computed from a global counter shifted left by four and added to a base table, then loops backward in 16-byte steps decrementing the counter while each slot equals -1.
- `wait_for_input_toggle`: Calls an input polling routine three times, each time followed by reading a status value; waits until that value becomes nonzero, then waits until it becomes zero again, calling the input poller between checks.
- `copy_and_clear_data_blocks`: Copies data blocks from one memory location to another, then clears a subsequent block of memory with zeros.
- `initialize_level_state`: Clears several global variables, sets two pointer values, fills 256 sprite slots with 255 via a loop of 256 iterations stepping by 16 bytes, then calls a slot-allocation routine four times to populate sprite descriptors (type, position, velocity, animation fields) at different screen coordinates depending on a difficulty value stored in a global variable, storing an increasing score threshold after each allocation.
- `conditionally_fill_grid_entries`: Iterates over a nested double loop of four outer and six inner iterations across a grid at a fixed memory address, writing a byte from d1 into each entry whose current value equals 2.
- `set_blitter_color_by_mode`: Tests a global mode variable against values 1, 2, and 3 in sequence, calling a blitter setup routine with different register parameters for each case and storing a corresponding color value (272, 819, 1911, or 4095) into a global word at offset 286.
- `process_blitter_flags`: Reads a word of flags from a global variable, clears it to zero, then tests each of twelve bit positions in sequence.
- `blitter_parameter_calculation`: Calculates blitter parameters based on input values through a series of conditional comparisons and arithmetic operations, then calls another routine with calculated coordinates.
- `update_blitter_parameters`: Calculates blitter parameters using table lookups and register inputs, then updates multiple hardware registers including bitplane and area parameters for graphics rendering.
- `configure_blitter_from_tables`: Looks up source and destination addresses from two separate tables indexed by d2 and d1 respectively, then waits for the blitter to be idle by polling bit 6 of DMACONR. It writes BLTAPTH, BLTDPTH, BLTALWM set to -1, BLTCON0, BLTAMOD, and BLTSIZE registers, then repeats the register writes with the destination path offset by a constant after waiting again.
- `configure_blitter_with_a1_source`: Saves the incoming a1 pointer, advances it by 160 bytes, then computes a destination address from two lookup tables indexed by d1 and d0.
- `setup_blitter_with_condition`: Writes a word from d1 through the pointer in a1, computes source and destination addresses from lookup tables indexed by d2 and d1, then reads a long value from a third table at offset 4.
- `process_display_entry_queue`: Clears the blitter first-word mask register to all-ones, then iterates through a table of 16-bit entries starting at a fixed memory address, decrementing a global counter each time.
- `wait_for_vertical_position_2`: Checks a global flag word and branches accordingly: if nonzero it reads VPOSR twice, masking to the vertical position bits, and waits until the value is below 65536; if zero it performs the same double read but waits until the masked value is below 60160.
- `update_blitter_parameters_2`: Writes a sentinel word to the data stream, reads a long value and computes an offset by adding a constant, then tests a flag word from the stream; based on bit 6 of a status byte at offset 2 of the structure in a6, it stores the source position at offset 84, the computed offset at offset 80, a control word at offset 64, and selects between two different pairs of values for offsets 100 and 88 before returning.
- `copy_and_clear_byte_arrays`: Loops 260 times copying bytes from a source array to a destination array while clearing three separate byte arrays by writing zero to each.
- `configure_blitter_pattern_grid`: Iterates over a 13-by-20 grid by reading bytes from a pattern table at a fixed address, calling one blitter configuration routine when the byte equals 1 and another when it is nonzero but not 1, while computing source offsets by shifting row and column counters left by 4 bits.
- `initialize_coppper_and_dma`: Tests a global flag word to select between two different COPPER instruction addresses stored in a table.
- `wait_for_condition_and_set_flag`: Enters a loop that decrements a counter while checking a bitmask against a global variable, setting specific values to global variables depending on whether the condition is met before the loop expires.
- `frag_move_dbra_rts_3`: Short code fragment that copies 50 to d0, then loops back while counting down d0, then returns.
- `handle_ciaa_keyboard_interrupt`: Checks the CIA-A interrupt flag; if set, reads the keyboard serial data register into a global word at offset 256, sets bit 6 of the CIA-A control register to begin a timed delay loop of 50 iterations, then clears that bit and stores the same value to offset 258.
- `frag_move_rte`: Short code fragment that copies the top of the stack to d0, then copies 32767 to a fixed memory address (2 times in a row), then copies an address to the memory at an offset from a7, then copies 4 to a fixed memory address, then returns from the exception.
- `poll_input_devices_update`: Saves previous input state words at offsets 104 through 118, then processes a pending event code from offset 100: codes 65 and 117 toggle a direction flag and set or clear a global variable, while code 205 calls another routine in a loop until no new event arrives, then applies OR or AND masking from a lookup table at offset 26854 to the joystick direction words.
- `process_audio_bitmask`: Iterates through bits in a word, performs actions based on specific bit settings, and decrements several global counters.
- `select_first_available_audio_channel`: Tests four consecutive global bytes at offsets 322 through 325 in order, and for the first one that is zero sets a channel index in d4 (0 to 3), loads a pointer to the corresponding audio hardware register block into a1 (starting at chip base plus 160 with stride 16), and a pointer to the matching global byte into a3, then returns; if all four are nonzero it defaults to channel 3.
- `trigger_audio_channels_from_bitmask`: Tests bits 0 through 3 of a global bitmask byte at offset 327 and, for each set bit, writes the same longword value into one audio channel's period register (AUDnLCH) and sets that channel's length register (AUDnLEN) to 1; after processing all four channels it clears the 16-bit word at offset 326 and returns.
- `calculate_vertical_position`: Performs a series of bit operations and arithmetic calculations using hardware register values to determine a vertical position value.
- `xor_screen_pattern_vposr`: Reads the vertical beam position from VHPOSR, computes a chip memory pointer from it, then XORs sixteen longwords spaced 400 bytes apart at that base with a fixed mask to scramble a screen pattern.
- `xor_memory_blocks`: Calculates an offset based on a global variable and performs a bitwise XOR operation on sixteen consecutive 32-bit memory locations.
- `initialize_game_objects`: Clears a 256-byte grid at 24672, then either populates an object descriptor from random values via lookup tables or selects one from a pre-existing array based on a global difficulty variable.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to d4, then returns.
- `frag_move_swap_eor_rts`: Short code fragment that copies d1 to d0, then swaps the halves of d0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then exclusive-ors d1 into d0, then swaps the halves of d0, then copies d0 to d1, then swaps the halves of d0, then returns.
- `frag_move_subq_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `initialize_data_tables`: Populates two separate memory tables with calculated integer values using loops.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_recursive_call`: This routine performs a recursive call to itself.
- `execute_complex_sequence`: Clears a block of memory, performs several indirect function calls, and iterates through a null-terminated string to execute further routines.
- `branch_and_jump`: Calls a subroutine and then performs a relative branch to another location.
- `write_constants_to_memory`: Compares a value at a pointer to zero, writes two words to specific memory locations if not zero, and increments the pointer.
- `set_specific_address`: Stores a specific constant value into a global variable.
- `set_alternative_address`: Stores a different specific constant value into a global variable.
- `write_constants_and_test_bit`: Writes several constant values to memory locations, calls two other routines, and tests a specific bit in a hardware register.
- `frag_move_rts_bsr`: Short code fragment that copies 102 to a fixed memory address, then returns, then calls branch_to_offset, then calls set_specific_address, then copies 94 to a fixed memory address, then returns.
- `update_and_check_status`: Updates a global variable by adding a fixed offset, stores values to multiple memory locations, decrements another variable, and checks its value.
- `branch_to_offset`: Performs a short relative branch to another location.
- `process_string_and_library_calls`: Iterates through a null-terminated string to perform calculations and indirect function calls, then potentially calls functions from a library.
- `store_constant_values`: Stores three specific constant values into three consecutive memory locations.
- `frag_move_jmp`: Short code fragment that copies 20216 to a fixed memory address, then copies 256 to a fixed memory address, then jumps to another point in the code.
- `copy_code_recursively`: Copies a block of code from one location to another and then calls itself.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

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
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `update_audio_periods_and_volumes`: Saves registers, loads a global structure pointer into a6, reads a word at offset 54 and writes it to AUD0PER; if nonzero, tests bits 0 through 3 of that word and conditionally writes the value 9 to each of the four AUDxPER registers, then clears the word.
- `execute_sprite_commands_with_retry`: Loads a sprite pointer from a table via a5, copies it into a4, decrements a frame counter at offset 16 of the structure in a6 and reloads it from offset 6 of the table when negative.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
- `execute_sprite_command`: Reads a command byte from offset 12 of the structure in a6 and dispatches on its lower nibble through a jump table to handle sprite state changes, including setting direction at offset 72, decrementing a counter at offset 106, advancing a frame index at offset 104, or loading a new pointer table from offset 40.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_addq`: Short code fragment that jumps to another point in the code, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_st_move_cmp_bne_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `increment_counter_and_apply_frame`: Increments a word at offset 4 of the structure in a5, calls another routine to apply sprite frame data, then stores -1 (byte value) at offset 9 of the context in a6.
- `store_sprite_direction_frame`: Stores a direction byte from offset 13 of the structure in a6 into offset 72 of the object in a0, doubles it twice to index a pointer table at offset 40 of the structure in a6, adds the base address in a4, and writes the resulting pointer to offset 40 of the object.
- `frag_clr_st_rts_move_bsr_bra`: Short code fragment that clears the memory at an offset from a6, then sets the memory at an offset from a0 to all ones, then returns, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `copy_sprite_position_and_direction`: Copies the longword at offset 40 to offset 136 and the word at offset 104 to offset 168 of the sprite in a0.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `init_bomber_direction_once`: Checks a global flag at a table offset; if zero, sets it to one and copies bytes from offsets 15 and 13 of the structure in a6 into offsets 29, 30, and 31.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_move_andi_add_bra`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a6 to d0, then masks d0 with 3, then adds d0 to d0, then copies the memory at an offset from a6 to an indexed entry from a1, then jumps to another point in the code.
- `spawn_entity_from_command`: Computes a four-byte slot index by masking the low byte at offset 14 of the command structure in a6 with seven and doubling twice, then stores the bytes from offsets 13 and 15 into that entity slot at offsets 72 and 73.
- `apply_sprite_frame_offsets`: Reads eight 16-bit frame entries from a sprite data table indexed by a slot number, storing each as a word at offsets 72 through 100 of the structure in a5.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `resolve_sprite_frame_pointers`: Reads eight 16-bit sprite frame entries from a data table pointed to by a0, storing each as a word at offsets 72 through 100 of the structure in a5; for each non-negative entry it computes a pointer into a chunk referenced via a4 and stores it at offsets 40 through 68, clears a corresponding longword field, and sets an active flag byte.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_tst_beq_bmi_subq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies 65535 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `update_sprite_animation_state`: Increments a 16-bit counter at offset 4 of the structure in a5, then if a global flag is zero sets it to one and initializes animation fields at offsets 29–31 and 11 of the entity in a6 from bytes in a0, comparing direction values to set or negate the facing byte at offset 11.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `process_sprite_timers_dispatch`: Loads a pointer from offset 76 of the structure in a5, decrements a word timer at offset 62 or clears bytes at offsets 60 and 61 if negative, then checks a longword at offset 84 and if nonzero clears it, calls another routine, and copies byte 61 to byte 60.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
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
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_bra_66`: Short code fragment that jumps to another point in the code.
- `frag_bra_67`: Short code fragment that jumps to another point in the code.
- `frag_bra_68`: Short code fragment that jumps to another point in the code.
- `frag_bra_69`: Short code fragment that jumps to another point in the code.
- `frag_bra_70`: Short code fragment that jumps to another point in the code.
- `frag_bra_71`: Short code fragment that jumps to another point in the code.
- `frag_bra_72`: Short code fragment that jumps to another point in the code.
- `dispatch_sprite_state_handler`: Reads a state byte at offset 90 of the sprite structure in a5; if zero, sets it to -1, advances a frame counter at offset 16, and dispatches through a jump table indexed by a byte from the object in a6.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a6 to d1, then sign-extends d1, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then adds d1 to d0, then jumps to another point in the code.
- `accumulate_velocity_and_advance_frame`: Adds the word at offset 14 of the context in a6 to the accumulated value at offset 52 of the sprite in a5, stores the result back to both offset 52 and offset 4 of another structure in a4, increments the frame counter at offset 16 of the sprite, then branches to shared dispatch code.
- `frag_move_clr_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `decrement_and_check_counter`: Decrements a value stored in a table and checks if it has reached zero, potentially resetting a byte or updating a global variable.
- `frag_move_cmp_bcc_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_bcc_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_addq_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `check_timer_and_reload_countdown`: Tests byte 54 of the sprite in a5; if zero it increments the frame counter at offset 16, otherwise it checks byte 26 as a countdown (setting it to -1 if already zero, or decrementing it, reloading from context byte 13 minus one if it was -1) and copies context word 14 into sprite offset 16.
- `frag_move_add_addq_bra`: Short code fragment that copies d3 to the memory at an offset from a6, then copies the memory at an offset from a5 to d0, then adds d0 to d0, then adds the memory at an offset from a5 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmpi_bne_move_clr_lea_bra`: Short code fragment that compares the memory at an offset from a6 with 254, then branches if the last result was not zero, then copies the memory at an offset from a5 to d2, then copies the memory at an offset from a6 to d3, then clears the memory at an offset from a6, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_addq_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_lsl_or_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a6, then copies the memory at an offset from a5 to d0, then shifts d0 left by 4, then merges d0 into the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `compute_sprite_animation_frame`: Reads a direction or type byte at offset 4 or 5 of the sprite structure in a5, adds it to a byte at offset 13 of the context in a6, masks the sum to 0–63, and looks up a word from a table.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `store_frame_and_check_timer`: Copies a byte from offset 13 of the structure in a6 to offset 34 of the sprite in a5 and sets offset 35 to one.
- `initialize_sprite_motion_parameters`: Copies context byte 13 into sprite offsets 38 and 39 (the latter shifted right by one), copies context byte 15 into offset 32, sets offset 33 to 1, then checks word at offset 48: if zero it copies word from offset 40 into offset 88 and clears offset 36.
- `clear_sprite_fields_and_dispatch`: Clears bytes at offsets 3, 28, 38 and word at offset 48 of the sprite structure in a5, then branches to shared code that tests byte 54 and a countdown byte at offset 26 (decrementing it or reloading from context byte 15 minus one), before falling through to a dispatch via jump table.
- `save_position_and_look_up_target`: Saves the long at offset 12 of the sprite in a5 into offset 56 and word at offset 16 into offset 64.
- `restore_position_or_apply_velocity`: One path restores the saved long from offset 56 back to offset 12 and the saved word from offset 64 back to offset 16 of the sprite in a5.
- `update_sprite_motion_and_state`: Stores a word from offset 14 of the structure in a6 into a table entry selected by the lower two bits of byte 13 at a6.
- `update_sprite_properties`: Updates a sprite or object structure in a table based on a decoded command or value in a register.
- `store_direction_and_compare_threshold`: Stores the low byte of d0 at offset 29 and the high byte at offsets 30 and 31 of a data structure pointed to by a6, then sets a word flag to 1 in a secondary structure via a5.
- `frag_move_clr_movem_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a0, then returns.
- `initialize_entity_from_lookup_table`: Stores d0 as a word at offset 100 of the structure in a5, sets a flag word to 1 in the main structure via a6, then indexes into a pointer table loaded from offset 40 of that structure using bits shifted from d0.
- `initialize_entity_with_direct_pointer`: Sets a flag word to 1 in the main data structure via a6, stores d0 as a word at offset 100 of the entity structure in a5, and copies the pointer from a1 directly into offset 68.
- `branch_on_zero_field_before_processing`: Saves registers d1 through d3 and a4 through a6, copies d0 into d2, loads a base pointer from offset 0 of the structure in a6 into a5, then tests the longword at offset 464 of that structure.
- `frag_movea_lsl_cmpi_bne_move_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to a5, then shifts d2 left by 3, then compares an indexed entry from a5 with 251, then branches if the last result was not zero, then copies an indexed entry from a5 to d0, then calls another routine, then jumps to another point in the code.
- `update_object_attribute_table`: Checks a condition based on a value in a table and a sign bit, then updates a structure's pointer, byte, and word values using data from a source list.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_system_state`: Clears several global variables and hardware registers including audio volumes, DMA control, and interrupt settings.
- `frag_movem_lea_ori_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then merges 256 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_game_state_and_load_level`: Calls another routine, clears fields at offsets 18 and 26 of a global structure in a6, loads sprite data from a table indexed by byte 25 (masked to 31), copies position words from the source data into the active sprite slot, optionally overwrites from a second table when bit 0 of byte 24 is set, then loops eight times initializing pointer and mask fields at offsets 28 through 127 from a base structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_movem_rts`: Short code fragment that adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (nop) and then falls through into the code that follows, with no return of its own.

### Bug Bomber.adf:mainpart (raw code file, load address unknown)

- `compare_and_update_counter`: Compares a word value with multiple other word values, updates a counter when matches are found, and returns with a specific value in d0.
- `clear_and_copy`: Clears a word-sized counter in a global variable, then copies bytes from four different memory locations to another set of locations using a helper routine.
- `frag_move_dbra_rts`: Short code fragment that copies 260 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_btst_addq_bset_rts`: Short code fragment that tests bit d0 of the memory at an offset from a7, then adds 4 to the memory at an offset from a0, then sets bit d1 of a fixed memory address, then returns.
- `frag_or_move_addq_bset_rts`: Short code fragment that merges the memory at a3 into d5, then copies an indexed entry from a0 to d2, then adds 8 to the memory at an offset from a0, then copies 108 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then sets bit 0 of a fixed memory address, then returns.
- `frag_lea_cmp_bcs_move_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then compares d3 with the memory at a1, then branches if the carry flag is set, then copies the memory at an offset from a1 to the memory at an offset from a0, then returns.
- `frag_lea_clr_move_tst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a4, then clears d2, then copies the memory at an offset from a0 to d2, then tests an indexed entry from a4, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then tests an indexed entry from a4, then returns.
- `update_coordinates`: Updates byte values at specific offsets in memory by adding 8 to source values and masking with 240, then stores the results in a table indexed by register values.
- `frag_move_clr_add_rts`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies 170 to d2, then adds the memory at a0 to d2, then copies d2 to the memory at a2 (advancing a2), then copies the memory at an offset from a1 to the memory at a2 (advancing a2), then returns.
- `set_position_values`: Sets word-sized values at multiple memory locations including a global variable, and initializes several other variables to specific constant values.
- `frag_lsr_addi_move_rts`: Short code fragment that shifts d3 right by 1, then adds 44 to d3, then copies d3 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `increment_and_check`: Increments a counter in memory, performs bitwise operations on the counter value, and conditionally writes data to memory based on the counter's state.
- `frag_clr_lea_move_bra`: Short code fragment that clears the memory at an offset from a0, then loads the address of a fixed memory address into a4, then clears an indexed entry from a4, then copies 12 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_bne_addi_move_rts`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then adds 217 to d1, then copies d1 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `frag_andi_bne_addi_move_rts_2`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then adds 180 to d1, then copies d1 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `frag_andi_bne_addi_move_rts_3`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then adds 185 to d1, then copies d1 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `update_blitter_flags`: Sets specific bits in a global variable and updates a counter at a fixed offset, then performs conditional operations on a word value based on comparison results before storing the final value to a memory location.
- `configure_blitter_parameters`: Clears a byte at an offset from a4, sets several word and byte values at fixed offsets from a0, clears two words at a2, and then branches to another routine.
- `initialize_blitter_structure`: Sets specific bits in memory locations, increments a word value, performs conditional arithmetic operations, and stores calculated values to memory locations.
- `initialize_structure`: Clears specific memory locations, sets several byte and word values at fixed offsets from a pointer, and writes data to two memory locations using a helper routine.
- `frag_bchg_tst_beq_eori_lsr_bcc_addi_mov`: Short code fragment that flips bit d0 of d0, then tests d3, then branches if the last result was zero, then exclusive-ors 15 into d3, then shifts d3 right by 1, then branches if the carry flag is clear, then adds 44 to d3, then copies d3 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `toggle_bit_and_write`: Clears a memory location, sets several byte and word values at fixed offsets from a pointer, toggles a bit in another memory location, and writes data to two memory locations using a helper routine.
- `frag_andi_bne_move_rts`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then copies 230 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `frag_andi_bne_move_rts_2`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then copies 231 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.
- `compare_and_update`: Reads a value from a table, performs comparisons with specific constants, and conditionally updates memory values based on the comparison results.
- `frag_addi_move_rts`: Short code fragment that adds 300 to d4, then copies d4 to the memory at a3 (advancing a3), then copies the memory at an offset from a0 to the memory at a3 (advancing a3), then returns.
- `frag_bchg_move_rts`: Short code fragment that flips bit d0 of the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at a3 (advancing a3), then returns.
- `accumulate_and_shift`: Performs bitwise AND operation on a register value, accumulates the result with other values, increments a counter in memory, and performs bit testing operations.
- `decrement_and_set_flags`: Subtracts a value from memory, sets specific bits in another memory location, and calculates a new value based on byte values at fixed offsets.
- `subtract_and_decrement`: Performs arithmetic operations on register values, decrements values in multiple memory locations using loop counters, and updates memory locations with decrementing values.
- `update_byte_values`: Updates byte values at multiple offsets from a base address based on the value at address a0, decrementing by 8 for each matching condition.
- `decrement_multiple_bytes`: Decrements byte values at specific offsets from a base address by 5 or 6 depending on the offset, using a fixed pattern of memory locations.
- `calculate_and_store_position`: Calculates a position value based on bytes from a buffer, stores it at an offset, and writes a constant word and bytes to another location.
- `setup_dma_parameters`: Sets up DMA parameters including memory addresses, size values, and control registers after waiting for a bit to clear in a hardware register.
- `configure_blitter_operations`: Configures blitter operations by setting up source and destination addresses, size values, and control registers, with multiple blitter calls.
- `initialize_blitter_dma`: Initializes blitter DMA parameters including addresses, size values, and control registers after waiting for a bit to clear in a hardware register.
- `wait_for_vertical_position`: Waits for vertical position values from a hardware register to be less than a specific threshold by polling the register continuously.
- `swap_and_xor_registers`: Swaps bytes in a word value, reads from hardware registers, performs XOR operation, and returns a modified value with swapped bytes.
- `frag_add_move_clr_st_movem_rts`: Short code fragment that adds a4 to d0, then copies d0 to the memory at an offset from a5, then clears the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then restores saved registers from the stack, then returns.
- `update_table_index`: Sets a byte to one in a global variable, calculates a new pointer using a table lookup based on a bit-shifted value from d0, and stores this pointer in a structure.
- `update_state_structure`: Sets a byte to one in a global variable, stores a word from d0 and a long from a1 into a structure pointed to by a5, clears a long at offset 132 of that structure.
- `frag_addi_move_movem_rts`: Short code fragment that adds 62 to d0, then copies d2 to the memory at an offset from a4, then restores saved registers from the stack, then returns.
- `initialize_audio_channels`: Clears a byte and a long word in a structure, then sets multiple audio volume registers to zero, clears four DMA control registers, writes specific values to several custom hardware registers including interrupt enable and DMA control, and returns.
- `setup_game_parameters`: Calculates and stores three different values based on input parameters into a structure, checks a condition in the structure, loads data from memory locations, sets up multiple values in arrays, and initializes several memory locations with specific values.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_not_ror_rts`: Short code fragment that inverts d0, then rotates d0 right by 1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_lea_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_lea_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_lea_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_lea_rts_6`: Short code fragment that loads the address of a fixed memory address into a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts_2`: Short code fragment that copies 260 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_subq_bclr_addq_rts`: Short code fragment that copies 255 to the memory at a0, then subtracts 4 from d1, then clears bit d1 of a fixed memory address, then adds 4 to d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lsr_addi_move_rts_2`: Short code fragment that shifts d3 right by 1, then adds 44 to d3, then copies d3 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addi_move_rts_2`: Short code fragment that adds 150 to d1, then copies d1 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_bne_move_rts_3`: Short code fragment that masks d3 with 7, then branches if the last result was not zero, then copies 229 to the memory at a2 (advancing a2), then copies the memory at an offset from a0 to the memory at a2 (advancing a2), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addi_move_movem_rts_2`: Short code fragment that adds 62 to d0, then copies d2 to the memory at an offset from a4, then restores saved registers from the stack, then returns.
