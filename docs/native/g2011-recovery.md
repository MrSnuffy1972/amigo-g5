# Game 2011 (populous (1989)(electronic arts)[cr unicorn]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02011). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910032 top-level bytes in 42 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 426 of 426 named (0 author symbols), 426 of 426 described (114 by rule, 111 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1344 of 1344 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 15320 of 15320 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 625444 |
| code | 52006 |
| data | 219309 |
| padding | 10713 |
| unused | 2560 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Populous (1989)(Electronic Arts)[cr Unicorn].adf:more | 2 | 206 | 7 |
| Disk-Validator | 1 | 386 | 1 |
| Populous (1989)(Electronic Arts)[cr Unicorn].adf:Populous | 3 | 3642 | 135 |
| UNICORN | 2 | 24 | 4 |
| Populous (1989)(Electronic Arts)[cr Unicorn].adf:populous.prg | 7 | 8247 | 86 |
| icon.library | 10 | 1421 | 110 |
| Populous (1989)(Electronic Arts)[cr Unicorn].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| unit:u0#packproof-None#unpacked | 18 | 1365 | 77 |

## Cases handled

- 1 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- populous (1989)(electronic arts)[cr unicorn]/Populous (1989)(Electronic Arts)[cr Unicorn].adf:more: PowerPacker 2.3 (xfd) stream found by ancient scan (5096 -> 8640 bytes) but only 0 of 5 sampled windows are in reference RAM: not used
- u0#packproof-None: code lead from fmtread (8640 bytes, hunk exe), 0 of 5 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- populous (1989)(electronic arts)[cr unicorn]/Populous (1989)(Electronic Arts)[cr Unicorn].adf:more: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `disable_audio_channels_dma` (Populous): Clears a global status byte and writes masks to the audio control and DMA control registers, which clears the audio DMA enable bits. Kind: disk hardware/ADKCON check. Pass path: sub_0_2DD8 (the routine itself).

## Functions


### Populous (1989)(Electronic Arts)[cr Unicorn].adf:more

- `load_executable_hunks`: Loads an AmigaDOS executable's hunks into allocated memory, copying code and data hunks and reserving space for BSS hunks.
- `stub_empty_routine`: Contains no instructions beyond returning, so it is an empty stub.
- `delay_by_counting_down`: Spins in a countdown loop over a register value for the requested count, with no other effects.
- `unpack_compressed_stream_backwards`: Unpacks a compressed byte stream from run-length codes by copying literal runs or back-references into a buffer, writing from the end toward the beginning.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_byte_with_space_wrap`: Decrements a byte register once for each unit of a counter, replacing a zero result with a space character.
- `stub_bad_instruction_data`: Contains only undecodable instruction data, so it is a stub with no usable behaviour.

### Disk-Validator

- `scan_bitmask_transitions`: Walks tables of bit-mask words, comparing each bit with the previous one and calling through a function table when the value changes, while counting the changes in a global.

### Populous (1989)(Electronic Arts)[cr Unicorn].adf:Populous

- `zero_data_block_and_setup`: Clears a block of longwords in the data area and records the global base pointer.
- `initialize_demo_resources`: The routine stores handles obtained from library calls into global variables and initializes several fields of a structure using values derived from a register.
- `start_copper_list_2`: The routine points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1, then returns.
- `manage_interrupt_flag`: This routine performs several indirect calls through a global variable table with constant arguments and writes a constant to a global variable.
- `initialize_process_structure`: Library code that loads data from a global variable, calls library routines to create a process and load a segment, writes several fields into a structure, and starts the process.
- `setup_memory_table`: Library code that allocates a block, stores the address in a global variable, fills an array with incremental offsets, calls another routine, and copies values between global variables.
- `store_fixed_count_and_call`: Stores the constant 399 in a word slot of the frame and then calls another routine.
- `process_stored_buffer_block`: Passes the buffer allocated earlier and its size of 1152 bytes to another routine.
- `call_with_two_stored_values`: Calls another routine twice, first with a stored pointer and then with a second stored value.
- `call_library_vector_with_word`: Passes a stored value and the low word of its argument to a library stub, which loads a library base and jumps through its vector.
- `call_single_routine`: Calls another routine with no arguments and returns.
- `wait_for_bit_and_call`: The routine stores a parameter into a global variable and loops until a bit in the global variable is set, combining values from the parameter and the global variable.
- `swap_pair_and_call`: Swaps two stored four-byte values in the frame and then calls another routine with the swapped pair.
- `initialize_graphics_resources`: The routine stores values obtained from other routines into fields of a structure, checks return values and conditionally calls another routine.
- `wait_for_selection_then_dispatch`: Calls a routine repeatedly until it returns one, two or three, then calls another routine with a stored value and a frame address.
- `load_pic_and_wait_sync`: It then sets a global flag based on comparisons of global shorts and returns the flag.
- `initialize_game_state`: The routine installs two function pointers in a global table, writes three short constants into globals, clears a short array pointed to by a global until a zero terminator, then zero-initialises a 16-entry structure array by copying a short from another global array and setting fixed fields.
- `step_byte_coded_event_stream`: Steps through a byte-coded event stream for a set of channels, treating small codes as note updates, middle codes as table updates and the top codes as pattern-control commands, and calling routines to output each event.
- `stub_empty_return`: Contains only a return, so it is an empty stub.
- `setup_entries_and_run_loop`: Initialises eighteen table entries with a fixed value and a three-bit value from a called routine, then loops calling routines to output each entry's offset until a stop flag is set.
- `fill_short_arrays_modulo`: This routine loops a number of times given by a parameter and stores computed short values into two arrays referenced via a pointer.
- `update_short_arrays`: The routine loops over a count derived from its argument, reads and updates two short arrays referenced via a global variable, and returns the first updated value.
- `process_demo_pic_sequence`: This routine performs a sequence of library and helper calls, conditionally processes input and updates tables using global variables, and manipulates several global flags and pointers.
- `initialize_dma_list_entries`: The routine initializes a DMA list structure in memory with constant words and copies data from parameters into the list using loops.
- `load_32000_bytes_from_file`: Opens the named file for reading, reads 32000 bytes into a stored buffer, passes the buffer on to another routine and closes the file.
- `load_font_land_and_sprite_files`: Opens and loads three files into memory buffers, copying data to the font, land and sprite areas, calling a display setup between the first and second loads, and closing each file.
- `conditional_load_with_params`: The routine calls another routine with a parameter and a constant, and if the result is non-zero it calls another routine with the result and the two parameters, then calls another routine with the result and a global variable, and finally calls another routine with the result.
- `rotate_and_combine_word_table`: The routine conditionally rotates a 16-bit word table by a nibble-derived amount and combines the rotated words with a destination word buffer using bitwise AND and OR. It iterates over a small fixed count, updating four interleaved word planes in the destination buffer with the rotated source words.
- `apply_mask_to_tiles`: Saves registers, loads addresses from a structure, performs a bit operation using those addresses, and restores registers before returning to the next routine.
- `apply_rotated_mask_to_map_tiles`: The routine conditionally processes a block of map tiles using a mask table indexed by an input value.
- `call_routine_return_pair`: Calls another routine and returns the register values it leaves as a pair.
- `apply_tile_mask_table`: The routine indexes a table with a global variable and a register value and uses the entry to mask and combine words at offsets derived from two registers.
- `reorder_struct_fields`: Iterates over a global variable table and reorders fields within each entry by copying and shifting words and bytes.
- `shift_byte_buffer`: Loops over a fixed-size byte buffer at a constant address and left-shifts each byte by three bits.
- `nested_tile_mask_loops`: The routine performs nested loops over a range of indices, calling another routine that indexes a table with a global variable and a register value and uses the entry to mask and combine words at offsets derived from it.
- `concatenate_registers`: The routine calls another routine and returns a 32-bit value formed by concatenating the contents of two data registers.
- `set_text_pointer_to_global`: Stores the address of a global buffer in a pointer variable.
- `initialize_buffer_from_string`: It updates a global pointer based on the string.
- `initialize_system_library_interface`: Attempts to open a library via a vector table and, upon success, initializes several global pointers and sets multiple global variables to a specific constant value.
- `open_library_via_vector_table_2`: Looks up a library through a vector table and, when it is found, calls its setup vectors and stores several global values before returning.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_audio_flag`: Checks a global byte flag at offset 374 of a structure, calls an audio update routine if the flag is set, then clears the flag and returns.
- `initialize_dispatch_and_free`: The routine clears global flags, builds dispatch tables, writes constants to global variables, performs an indirect call, and returns a combined value from registers.
- `dispatch_status_code_and_clear`: Calls a routine for a status code of ten or one, then clears the status byte at a fixed offset in the structure before returning.
- `clear_status_after_code_one`: Calls a routine when the code is one, then clears the status byte at a fixed offset in the structure before returning.
- `reset_structure_status_byte`: Clears a single byte at a fixed offset within a data structure pointed to by a register.
- `clear_structure_status_byte`: Sets a single byte to zero at a fixed offset within a data structure pointed to by a register.
- `clear_status_byte_2`: The routine clears a byte at a fixed offset within a structure and returns the value it was given.
- `clear_status_byte`: The routine clears a byte at a fixed offset in a structure and returns the value it was given.
- `poll_interrupt_flag_bit`: Checks one flag bit in a global word and, when it is set, writes a status byte, updates the word and calls another routine.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `init_interrupts`: Initializes interrupt handling by clearing a control register, setting an interrupt control byte, writing a routine address to a global location, enabling specific interrupts, and setting a byte in memory to ff.
- `handle_input_and_interrupts`: Reads interrupt status from hardware registers, clears specific interrupt bits, reads input data from memory, checks for certain bit conditions, and branches to other routines based on those conditions before returning.
- `update_flags_and_shift`: Stores a byte from a memory location, sets a flag bit, updates multiple memory locations with specific values, performs a bitwise rotation on the stored byte, and writes the result to another memory location.
- `build_dispatch_tables`: The routine builds dispatch tables by reading values from a global variable area and writing computed pointers and constants into memory, then initializes additional tables and global variables.
- `disable_audio_channels_dma`: Clears a global status byte and writes masks to the audio control and DMA control registers, which clears the audio DMA enable bits.
- `update_audio_channel_registers`: Returns early when a global flag byte is clear.
- `combine_word_planes`: Iterates over a block of words and combines each word with entries from a global table using bitwise AND, OR and NOT operations.
- `mask_word_planes`: Loops over a source and destination word arrays and masks destination words with source words and a global table using bitwise AND, NOT and OR. The routine updates four spaced locations per iteration.
- `store_stack_word_and_call`: Stores a word passed on the stack into a global variable and then calls another routine.
- `call_other_routine`: The routine calls another routine and then returns.
- `update_global_pseudorandom`: Updates a global variable with a linear congruential calculation and masks the result.
- `update_god_state_entry_2`: The routine checks a global variable and, if set, updates several global variables with scaled values derived from a global variable and a table, then calls another routine and updates a global variable based on a computed byte.
- `read_joy0dat_and_update_state`: The routine reads the mouse port movement from JOY0DAT, stores a byte from a global variable through a pointer and updates several global variables, then calls another routine.
- `save_interrupt_state_and_enable`: Saves the current interrupt enable word in two saved globals, then writes a set-bits mask to the interrupt enable register.
- `restore_saved_interrupt_enable`: If a saved interrupt enable value is non-zero, it clears all enable bits, writes back the saved value with its top two bits set, clears the saved value and returns it.
- `build_dma_list`: Initializes a DMA list structure in memory with constant words and copies data from parameters into the list using loops.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `write_request_bit_and_wait`: Writes its argument and then a value four higher to a global register, then loops until the request bit is set.
- `wait_for_request_bit_set`: Writes the request bit value to a global register and polls the same register until that bit reads back as set, then returns that bit.
- `patch_dma_entry`: Searches a short array for a marker value and then copies a number of shorts from a source pointer into the array starting after the marker.
- `copy_sprite_frame_to_two_buffers`: Indexes a table by the first argument times 160, then copies 16 longwords from that entry into two destination buffers offset by 4 and 72 bytes, writing a leading 128 and trailing zero longwords.
- `process_table_entry`: Loads data from a table using an index, processes it through several arithmetic operations, and stores results into two different structures based on a conditional check.
- `initialize_struct_from_args`: Clears two words in a structure pointed to by a1, then copies the high word of an argument and the low word of the same argument into four locations of a structure pointed to by a0.
- `update_byte_buffer_from_params`: The routine indexes a table with a parameter to obtain a byte buffer pointer, then writes several bytes into that buffer derived from the two parameters and a global variable, including conditional flag bits.
- `read_keyboard_serial`: Reads a raw keyboard code from the keyboard serial register, ignores key releases and converts the code to a character through a key table.
- `copy_32000_byte_block`: Copies 8000 longwords, which is 32000 bytes, from one buffer to another.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `decrement_nibble_counters`: The routine copies a block of words from a source pointer to a stack buffer and repeatedly decrements each nibble of the words until all nibbles are zero, waiting for a hardware register bit and calling another routine each iteration.
- `call_then_forward_result`: Calls one routine with no arguments, then passes its two arguments through to another routine and returns that routine's result.
- `call_and_conditional_followup`: Passes its argument to another routine and then calls a second routine when a stored value is non-zero.
- `store_offset_and_extract_bits`: The routine calls another routine, adds a constant to the result and stores it into a global variable, then returns the high 15 bits of that stored value.
- `store_high_word_to_global`: The routine stores the high word of its parameter into a global variable and returns.
- `initialize_window_resources_2`: Initializes window resources by loading a string address from memory, calling a library function with that address, storing the result to a global variable, and then calling another library function with a fixed value.
- `stub_empty_return_routine`: Contains only a return and does nothing.
- `initialize_window_resources`: The routine obtains a handle from another routine using a value from a global variable, stores it in a global variable and initializes several fields of the pointed structure, then sets up a table entry and calls other routines to process a resource.
- `tiny_move`: Small routine of 1 instruction that copies d0 to d5.
- `copy_named_string_to_record`: Copies a null-terminated string from a global table entry into a newly allocated buffer, storing its length and pointer in the record.
- `append_string_bounded`: Appends a null-terminated source string to a destination string, copying no more than 32767 characters and terminating the result when the copy is cut short.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `multiply_32_bit_values_2`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `open_window_and_icon_resources`: Opens icon.library and obtains a window-related entry from it, storing the returned pointers in the record.
- `call_stored_callback_then_routine`: Calls a stored routine pointer when it is set, then calls another routine.
- `check_global_flags_and_cleanup`: The routine checks a global variable for non-zero and calls an indirect function obtained from it, then calls another routine.
- `process_global_flags_and_cleanup`: The routine checks several global variables for non-zero and conditionally calls other routines or indirect functions obtained from a global variable.
- `process_global_flags_and_cleanup_2`: Processes global flags by checking conditions and calling library functions with parameters from memory locations, then cleans up the stack before returning.
- `tiny_move_unlk_rts`: Small routine of 3 instructions that copies (a7)+ to d4, then removes the stack frame held in a5, then returns.
- `close_table_entry_handle`: Checks that an index is within the table and that its entry is in use, returning minus one and setting error code 2 otherwise.
- `call_dos_close_vector`: Calls the library vector for closing through the stored library base at a fixed offset, and returns.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_load_seg`: Wrapper that calls the dos library function LoadSeg and returns its result to the caller.
- `call_dos_open_vector`: Calls the library vector for opening through the stored library base at a fixed offset, and returns.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_stored_library_vector`: Calls a library vector through a stored base pointer at a fixed offset, passing no arguments of its own, and returns.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_offset_198`: The routine loads a library base from a global variable and calls a function at a specific offset within that library.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `execute_indirect_library_function`: Loads a function pointer from a nested offset within a structure pointed to by a global variable and executes it.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `execute_indirect_function`: Fetches a function pointer from a nested structure within a global variable and executes it.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `execute_indirect_library_function_2`: Loads a function address from a nested pointer structure and executes it.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `execute_indirect_function_2`: Loads a function pointer from a nested offset within a structure pointed to by a global variable and executes it.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_300`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_stored_library_vector_2`: Calls a library vector through a stored base pointer at a fixed offset from a different stored base, passing no arguments of its own, and returns.

### UNICORN

- `call_library_close_sequence`: Calls a routine and, when the zero flag is clear, calls a second routine and then a library vector through a stored base.
- `open_dos_library`: Opens dos.library through the exec library's open entry and stores the returned handle in a global variable.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_library_vector`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.

### Populous (1989)(Electronic Arts)[cr Unicorn].adf:populous.prg

- `launch_program_process_from_startup`: Opens dos.library, looks up the task, and creates a process for populous.prg, exchanging messages with it and releasing memory afterwards.
- `initialize_hardware_interrupts`: The routine calls several routines via pointers derived from a register, writes values to a global variable that corresponds to the INTENA hardware register, and invokes two callbacks with constant arguments derived from a register.
- `invoke_two_callbacks`: The routine calls two routines via pointers derived from a register, passing constant arguments and an address derived from the register, and then returns.
- `open_serial_ports_11_and_0`: Builds two IO request blocks with code pointers and buffers, opening serial unit 11 and then unit 0 via the library call.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 2049 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `call_empty_and_dispatch_twice`: The routine calls an empty compiled C function, then calls a routine via a pointer derived from a register twice, each time passing a short value loaded from a different location derived from the register, and then returns.
- `initialize_graphics_and_intuition`: Initializes graphics and intuition libraries by calling library functions with specific parameters, storing results to global variables, and checking for errors before returning.
- `update_tile_counters`: Updates tile-related counters and animation states based on grid values and flags, then performs conditional operations on global data structures.
- `initialize_city_state`: Initializes city-related counters and flags, clears tile-related variables, and sets up global data structures for city management.
- `initialize_game_state_2`: Initializes multiple global variables and data structures related to game state, including counters, flags, and arrays.
- `call_other_routine_three_times`: The routine calls another routine three times with constant arguments 4, 2 and 3 in sequence and then returns.
- `clamp_coordinates`: Reads two grid coordinates, performs arithmetic operations on them, and clamps the results between zero and sixty-four in both dimensions.
- `update_grid_cell_values`: Updates grid cell values based on coordinates, performs arithmetic operations on neighboring cells, and updates boundary values in global variables when certain conditions are met.
- `calculate_and_store_cell_data`: Calculates cell data by performing arithmetic operations on neighboring grid values, stores results to global arrays, and updates flags based on comparison results before returning.
- `process_grid_coordinates`: Processes grid coordinates by calculating offsets, reading from memory locations, calling a library function with calculated parameters, and updating loop counters before returning.
- `update_position_bounds`: Adjusts position coordinates based on boundary checks and updates global variables with clamped values.
- `handle_game_event`: Processes different game events based on a value read from a table and calls a handler routine with specific parameters.
- `check_and_dispatch_event`: Checks bit 2 and bit 3 of a global byte value and calls a handler routine with different parameters based on the results.
- `validate_and_set_timer`: Iterates through a table of coordinates, compares them against current values, and if conditions are met, calls another routine to set a timer.
- `process_structure`: Reads data from a structure table based on a counter value, performs conditional operations including calls to drawing routines, and writes results to a global buffer.
- `store_parameter_and_set_timer`: The routine copies a short value from a global variable to another if a timer flag is zero, stores the incoming parameter into a global short and sets the timer flag to ten.
- `check_threshold`: Iterates through a table to find an entry that exceeds a threshold value, and if found, calls two routines with parameters; otherwise, it calls one routine.
- `initialize_city_data`: Initializes city-related data structures by clearing counters, setting flags, and processing tile information based on loop iterations and conditional checks.
- `update_city_structure`: Processes city structure data by checking conditions, updating counters, modifying table entries, and handling position calculations based on tile grid comparisons.
- `update_city_values`: Updates city-related values based on iterative checks and comparisons, storing results in global variables and returning specific computed values.
- `update_position_delta`: Calculates and stores position deltas for X and Y coordinates based on tile grid comparisons, updating global counters and handling conditional logic for movement direction.
- `find_nearest_target`: Scans a table of structures to find the closest matching entry based on position coordinates and updates a global variable with the pointer to the nearest match.
- `update_structure_data`: Processes two structure pointers to update health values, adjust counters, modify table entries, and perform conditional operations based on coordinate comparisons.
- `process_message_flags`: The routine clears two bytes in the argument block, conditionally clears a flag byte in a table entry and calls another routine when a flag is set, then clears several global flags based on parameters and calls another routine with a word from the block.
- `update_animation_counter`: Increments an animation frame counter and manages its overflow behavior based on state flags, returning a non-zero value when the counter reaches specific thresholds.
- `update_tile_flags`: Processes tile data based on position and flags, updating terrain types and clearing specific tile markers.
- `adjust_city_heights`: Adjusts terrain heights of two city tiles based on comparison of calculated values, then calls routines to process the tiles and updates their height data accordingly.
- `update_city_tile`: Processes city tile data based on position and flags, updating terrain types and clearing specific tile markers while managing animation states.
- `update_tile_data`: Calculates and stores tile coordinates based on input parameters, updates animation frame counters, and manages tile state flags in a global data structure.
- `update_population_data`: Updates population-related data by calculating positions, modifying counters, and transferring properties between structures based on comparisons.
- `update_animation_frame`: Increments an animation frame counter in a global variable and manages its overflow behavior based on state flags, returning a non-zero value when the counter overflows.
- `update_city_coordinates`: Calculates and stores city map coordinates based on input parameters, then performs boundary checks and updates related global variables.
- `update_animation_state`: Updates an animation frame counter based on state flags and manages its overflow behavior, then performs conditional operations on global data structures before returning.
- `update_message_flag`: Reads a word from offset 8 of the stack frame, extends it to long, shifts it left by four bits, and uses it as an index to store another word from offset 10 into a table.
- `process_tile_updates`: Iterates through a grid of tiles, performs calculations on coordinates, checks tile properties, and writes updated values to two different tables based on conditions.
- `update_population`: Updates population data based on movement calculations and terrain checks, modifying structure fields and global arrays according to position and type.
- `update_city_buildings`: Processes city building updates based on game state, modifies structure fields including position and status flags, and updates global counters before returning.
- `process_tile_placement`: Processes tile placement logic by calculating coordinates, checking terrain types, and updating tile states based on conditions.
- `calculate_terrain_height`: Calculates terrain height values by summing neighboring tile heights and comparing against thresholds to determine placement actions.
- `validate_and_set_coordinates_2`: Validates coordinate ranges and sets tile coordinates in a structure, performing boundary checks and value adjustments.
- `validate_and_set_coordinates`: Validates coordinate ranges and sets tile coordinates in a structure, performing boundary checks and value adjustments.
- `update_manx_structure`: Updates a data structure based on conditions involving coordinates, counters, and global variables, setting specific flags and values depending on comparisons and branch outcomes.
- `initialize_manx_structure`: Initializes a complex data structure with various parameters including offsets, values, and arrays of coordinates for DMA operations.
- `clear_two_globals`: The routine stores zero into two global variables and then returns.
- `check_serial_byte_readiness`: Loads a longword from offset 10 of the structure in a5 and branches if it is zero, then compares it against 255 and branches if greater.
- `wait_for_serial_byte`: The routine loops calling a bounds-check routine and waiting for a condition on a global flag, then processes a byte stream using pointers and a counter, updating a global flag and a short field, and returns a combined value when a condition is met.
- `measure_null_terminated_string_length`: Reads the argument pointer from offset 4 of the stack frame and scans forward byte by byte until it finds a zero terminator, computing the string length as the difference between the end position and the start.
- `allocate_and_init_manx_runtime`: Allocates a runtime block, writes the MANX signature, sets up stack and heap fields, opens the runtime library and calls the exit handler.
- `parse_command_line`: The routine reads a command string from a global variable, allocates a temporary buffer and copies the string into it, then tokenises the buffer into words handling quoted strings and whitespace, storing the token pointers in a newly allocated table.
- `copy_string_with_limit_2`: The routine copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter in the third argument reaches -1.
- `copy_string_with_padding_2`: Copies a string from one location to another while padding remaining space with null bytes up to a specified length.
- `multiply_32_bit_values`: The routine takes two 32-bit values from registers and returns a 64-bit product formed from the high and low 16-bit halves of each operand.
- `release_window_object`: The routine stores a window object reference in a global variable and then opens a window using the WINDOW text and icon.library.
- `frag_tst_beq_neg_movem_rts`: Short code fragment that tests d4, then branches if the last result was zero, then negates d0, then restores saved registers from the stack, then tests d0, then returns.
- `adjust_signed_division_result`: The routine calls another routine and conditionally negates the returned value based on the sign of an input, then combines the result with another input to form a 64-bit value.
- `perform_64bit_division`: The routine divides a 64-bit dividend in two registers by a 32-bit divisor, using a loop that doubles the divisor with carry propagation when the high word of the divisor is non-zero, and a simpler 32-bit division path when the high word is zero.
- `divide_64_bit_unsigned_integer`: Performs a 16-iteration restoring division of a 64-bit dividend in d0:d1 by a 32-bit divisor, shifting the dividend left one bit at a time and subtracting the divisor when the partial remainder is large enough, setting each quotient bit accordingly.
- `release_all_window_resources`: Iterates over all entries in a table of six-byte records by calling another routine for each index, then frees the entire table via a memory-free helper.
- `free_single_table_entry`: Computes a pointer into a table of six-byte entries from an index argument and a base pointer in a global variable, then validates the index against bounds.
- `call_library_vector_36_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_30_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `frag_jmp_move_movea`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `call_library_vector_108_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_30_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_378_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.

### icon.library

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `increment_counter_clear_bit`: Library code, part of icon.library: increments a 16-bit counter at a fixed offset from a base pointer and clears one bit in a status byte at another offset.
- `decrement_counter_and_dispatch`: Library code, part of icon.library: decrements a 16-bit counter at a fixed offset and, when it reaches zero with a flag bit set, calls another routine and returns its result.
- `unlink_node_and_release`: Library code, part of icon.library: when a counter field is zero, it unlinks a node from a doubly linked list and calls a library vector to release it.
- `set_flag_bit_return_zero`: Library code, part of icon.library: sets one flag bit in a status byte and returns zero.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `store_library_result_in_record`: Library code, part of icon.library: stores its arguments in a structure, calls a library vector and records the result.
- `copy_record_fields_to_globals`: Library code, part of icon.library: copies two stored fields from a structure into two global variables.
- `call_library_handler`: This library routine simply calls another routine and then returns.
- `forward_library_call_stub`: Library code, part of icon.library: calls one routine with no arguments and returns, doing nothing else.
- `call_icon_init_routine`: This library routine invokes a single initialization function to set up icon data structures and then returns.
- `call_icon_data_copy`: This library routine unconditionally calls a helper routine to copy icon data to the stack and then returns.
- `invoke_handler_pointer`: This library routine retrieves a function pointer from a data structure and calls it.
- `call_handler_via_offset`: This library routine calls another routine using a pointer and a second argument retrieved from a fixed offset, then returns.
- `call_library_helper`: Library code that calls another routine to allocate memory and initialize a structure, then returns.
- `invoke_icon_initialization`: This library routine serves as a wrapper that calls a single initialization function to set up icon data structures and then returns.
- `call_library_handler_2`: This library routine calls another routine and then returns.
- `call_handler_via_pointer`: This library routine retrieves a pointer from a data structure and calls the routine located at that address.
- `call_other_routine_2`: The routine calls another routine and then returns.
- `call_match_segment`: This library routine calls another routine and then returns.
- `call_parse_copy_count_text`: This routine calls another routine and then returns.
- `call_vector_and_store_field`: Calls a library vector with its first argument and stores its second argument at a fixed offset in the structure that the vector returns.
- `obtain_record_and_copy_frame`: Obtains a record from a routine and, when a second call succeeds, copies ten saved longwords and several saved values into the record's fields.
- `copy_frame_into_record_links`: Copies ten saved longwords and several saved values from the frame into a record's fields, then links the record back to its owner when its link field is non-zero.
- `return_zero_stub`: The routine is an empty stub that immediately returns the constant zero.
- `copy_icon_data_to_stack`: Builds a stack header from a fixed signature and version, copies ten longwords and several icon fields from the caller's structure into local slots, then passes the header to another library routine with the first two arguments.
- `load_icon_from_info_file`: Opens the icon's .info file by name, checks its header signature and version, and reads the image and tool-type data into the icon structure, allocating memory for the optional sections.
- `read_icon_header_sections`: Checks the icon header signature and version, then reads the optional image and tool-type sections through the library's read calls, allocating memory for each entry.
- `read_icon_extra_sections`: Reads the remaining optional sections of an icon: a pointer list whose length is counted from the stack, plus a further section read only when its pointer is set.
- `read_icon_pointer_list`: Fills an array of longwords by reading each entry through the library read call and storing it, decrementing a byte count kept on the stack until it reaches four or less.
- `call_then_return_zero`: Calls one library routine, discards its result, and returns zero.
- `empty_routine`: The routine contains four instructions and performs no observable work; it ends immediately with a return.
- `save_icon_with_buffer`: Allocates a temporary buffer, reporting an error and returning zero if that fails.
- `write_icon_info_sections`: Writes the optional image and tool-type sections of an icon to a .info file, measuring each entry before writing it through library calls.
- `write_icon_extra_sections`: Writes the remaining optional sections of an icon, including a length-prefixed block when its pointer is set, a pointer list with each entry's length, and a final block, all through library calls.
- `write_icon_list_tail`: Measures the byte length of a null-terminated pointer list by counting its entries, then writes each entry's pointer through library calls, followed by an optional trailing section.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `walk_node_list_until_head`: Passes each node of a circular list to a library routine, starting after the header node, until the list returns to its head or runs out.
- `iterate_linked_list_nodes`: Passes the current node to a library routine, obtains the next node through another library call, and stops when that call returns nothing or the header link points back to the start.
- `call_with_offset_pointer`: Passes its first argument and a second argument moved forward by a fixed offset to another routine, then returns.
- `allocate_cleared_record`: Allocates a cleared block of fixed size and stores a pointer to its link field, then passes the record's next field to a routine that fills it.
- `call_routine_then_return`: Calls one library routine with no arguments and returns.
- `return_constant_zero`: Returns the constant zero without calling any routine or touching its arguments.
- `store_pair_in_table_entry`: Decrements a 16-bit count and, when it runs out, asks a library routine to expand the table.
- `decrement_counter_and_store_pair`: Decrements a 16-bit counter through its pointer, then stores two values from registers into consecutive entries of the table referenced by a field of the structure, selected by the new counter.
- `allocate_and_link_record`: Allocates a cleared record and stores a pointer to its second field, then passes the record through two library routines that set it up from the caller's arguments.
- `return_immediately_empty`: Contains only a return, with no work and no calls.
- `call_routine_return_zero`: Calls one library routine and then returns the constant zero, ignoring the routine's result.
- `advance_pointer_and_call`: Passes its first argument and the second argument advanced by a fixed step to another routine, then returns.
- `find_tooltype_value`: Converts a base value through a library routine, then searches a null-terminated list of entries for one whose text is followed by an equals sign, and returns a pointer to the value after that sign.
- `locate_value_after_equals`: Walks a null-terminated list of pointers and checks each entry at a selected position, returning the text after the equals sign once a library routine reports success.
- `find_entry_value_after_equals`: Walks a null-terminated list of pointers, passing each entry to a library routine, and returns the text after the equals sign at the offset of the first entry for which that routine returns zero.
- `match_segment_in_list`: Walks a string of entries separated by a delimiter character, locating each separator through a library call and comparing each segment's length with a reference value.
- `find_matching_segment`: Steps through separator-delimited entries with a library routine, returning one when an entry's length equals the reference value and a second library call confirms it.
- `scan_delimited_segments`: Steps through separator-delimited segments, comparing each segment's length with a reference value and confirming a match through a library routine.
- `scan_segments_for_length`: Walks delimiter-separated segments and returns one as soon as a segment has the expected length and the confirming library routine reports zero.
- `find_segment_with_length`: Iterates over delimiter-separated segments, using library calls to find each separator and to test the segment length.
- `parse_copy_count_text`: Parses a text field that starts with a fixed copy phrase, reads a decimal count from it, and records that count with the text that follows in the structure.
- `parse_prefixed_decimal_field`: Checks a three-character prefix at a fixed position, then reads the decimal digits after it and checks a further four-character tag.
- `parse_decimal_digits_then_tag`: Reads decimal digits from a string into a numeric value, then checks a four-character tag that follows them.
- `parse_decimal_count_suffix`: Accumulates decimal digits from a string into a count, then checks the four characters that follow against a text constant.
- `convert_decimal_digit_char`: Returns the numeric value of a character when it is a decimal digit, and minus one for any other character.
- `return_minus_one`: Returns minus one without doing anything else.
- `call_library_function_and_return`: Calls one function of a library whose base is held in a global variable, passing no arguments, and then returns.
- `call_second_library_function`: Calls a different library function through the same global library base, with no arguments, and then returns.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `allocate_block_with_default_count`: Allocates a cleared block, stores a default count of ten in the block and in the caller's word, and passes the caller's buffer and the new block to a library routine.
- `return_zero_value_only`: Returns the constant zero and nothing else.
- `verify_library_result_or_zero`: Calls a library routine with three arguments and returns the fourth argument when the routine's result matches it, or zero when it does not.
- `tiny_move_rts`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `verify_second_library_result`: Calls a different library function with three arguments and returns the fourth argument when the result matches it, or zero otherwise.
- `exit_without_action`: Returns immediately without any work.
- `divide_32_bit_unsigned`: Divides a 32-bit dividend by a divisor and returns the quotient and remainder as a pair.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_call_to_helper`: Calls one helper and returns, with no other work.
- `shift_and_divide`: Moves data between registers, calls a 32-bit unsigned division routine, and returns the result in a data register.
- `negate_result_on_flag`: Checks if the result from a division operation is non-zero and negates it before returning.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `call_raw_format_function`: Calls the exec text formatting function, RawDoFmt, through the library base held in a global variable, using arguments the caller has already placed in registers.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `measure_string_length`: Counts the characters of a null-terminated string using a 16-bit counter, stopping at the terminator or when the counter runs out.
- `find_character_in_string`: Scans a null-terminated string for a given character and returns a pointer to its first occurrence.
- `return_zero_status`: Returns the constant zero and does nothing else.
- `copy_c_string`: Copies bytes from a source string to a destination buffer, including the terminating zero byte, advancing both pointers until the terminator has been copied.
- `append_c_string`: Advances to the terminating zero of the destination string, then copies the source string into that position, including its own terminator.
- `compare_bounded_strings`: Compares two strings byte by byte for at most a given count, returning one as soon as they differ.
- `return_one`: This library routine returns a constant value of one.
- `walk_string_up_to_count`: Walks a string for up to a given number of characters, and when it reaches the terminating zero it calls a library routine to handle the end of the string.
- `forward_call_no_result`: Calls one library routine with no arguments and returns, discarding any result.
- `copy_string_with_padding`: Copies a string into a buffer of a given size, stopping after the terminating zero, then fills the rest of the buffer with zero bytes.
- `return_without_effect`: Returns immediately with no effect.
- `initialize_list_header_node`: Sets the first longword of a block to point just past its start, clears the next longword, and stores the block's own address in the third longword.
- `process_icon_request`: Returns one when given no entry.
- `process_entry_list_nodes`: Walks a linked list of entries through their next field, running a library check on each entry and then a second routine with the entry's pointer and a size taken from a byte field.
- `check_entry_chain_pair`: Walks a chain of entries through their next link, calling two library routines on each one.
- `return_zero_result`: Returns the constant zero without any other work.
- `allocate_and_fill_entry`: Allocates a cleared twenty-byte block and fills it through library routines, storing a value from a library call in its pointer-sized field.
- `return_minus_one_status`: Returns minus one with no other work.
- `build_entry_chain`: Allocates cleared entries one at a time, linking each new entry to the previous one through its next field and filling it through library calls.
- `fill_entry_chain_fields`: Walks a chain of entries, linking each to the previous one and filling its pointer field through library calls.
- `fill_entries_from_stack`: Stores a pointer argument into each entry's link field, then fills entries through library calls until one has no further link.
- `return_negative_one`: This library routine returns a constant value of negative one.

### Populous (1989)(Electronic Arts)[cr Unicorn].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_minus_one_stub`: Returns minus one and performs no other work.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_rts`: Short code fragment that copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_immediately_stub`: Returns immediately without any work.

### unit:u0#packproof-None#unpacked

- `setup_file_operations`: Initializes file handling by opening required libraries and setting up directory structures.
- `cleanup_and_exit`: Cleans up resources by closing files, closing libraries, and replying messages before returning a value from the stack.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 0 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input_2`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_2`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock_2`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_current_dir_2`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `initialize_file_operations`: Initializes file handling by opening libraries, setting up directory structures, and preparing file operations.
- `validate_byte_range`: Calls two different routines, then checks a value at an offset of a table; if the value is within specific ranges, it returns 1, otherwise it returns 0.
- `process_status_code`: Sets a global variable to one, calls a status checking routine, stores the result in a local variable, and then jumps to different locations based on comparison results.
- `frag_ori_bra`: Short code fragment that merges 24576 into the memory at an offset from a0, then merges 62 into d0, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `push_arguments_and_call_routine`: Calls a routine, pushes a constant of negative one and two values from a table onto the stack, then calls another routine.
- `verify_and_execute_seek`: Sets a global value to 1 and clears a word in a global variable, calls a routine via a pointer, stores the result in a global variable, calls another routine, and if the first global value is positive, a word comparison at offsets 40 and 44 of a structure fails, and the cleared word remains zero, calls a final routine via a branch to subroutine.
- `call_routine_with_stack_args`: Pushes values onto the stack and calls a routine, handling file operations and memory updates based on specific conditions.
- `update_file_data`: Reads from a file, compares bytes with specific values, updates pointers, seeks to positions, and writes specific byte sequences to memory when certain conditions are met.
- `iterate_and_call_routines`: Initializes a counter, iterates up to a limit, calls routines with parameters from a table, and increments the counter in a loop until completion.
- `frag_pea_bsr_addq_jsr_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then calls another routine, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `seek_and_update_flag`: Seeks to a file position based on a global variable, updates a flag to one, and performs conditional seeks and updates based on comparison results.
- `signals_seek_and_sets_flag`: Loads a value minus one into a register, pushes it along with local and global values onto the stack, calls a seek routine, stores 1 into a global variable, and returns zero.
- `seek_file_start_then_scan`: Calls a seek routine to move to the start of the file and then calls a backward line-scanning routine with a count read from the structure at offset 44.
- `seek_then_scan_previous_line`: Seeks to the beginning of the file, then calls a backward line-scanning routine using a count taken from the structure at offset 44, reduced by one.
- `seek_and_read_file_data`: Seeks through a file, reads data, and processes byte sequences while tracking position and state flags during file operations.
- `seeks_by_computed_offset`: Compares a frame local with a parameter, and when they are equal or a flag is set, calls a seek routine with an offset computed from frame locals plus two, then calls the same seek routine again with zero offset.
- `dispatch_task_via_stack`: It pushes a value from offset 8 of the stack into a0, pushes a constant onto the stack, and calls a routine using the address in a0.
- `execute_indirect_call`: Loads a pointer from offset 8 of a structure in a0, increments the longword at that pointer, and calls a routine using the incremented value as a stack argument.
- `initialize_structure_and_call`: It calls several routines, pushes specific addresses onto the stack, and uses a value from a structure to perform an extended load before calling another routine.
- `execute_file_operations`: It calls several routines to handle file and memory operations, including a call to a routine with an address from a pointer, and stores the result in a local variable before returning.
- `compare_and_update_byte`: Calls another routine, stores the result in a byte at a pointer from a6, and if the result is not 10, it either increments a value at a pointer from a6 and a local variable or clears a byte at a pointer from a6 before returning.
- `compare_and_return`: Loads two values from the stack, calls a routine with each value, stores the results in local variables, compares them, and returns zero if the first is greater than or equal to the second.
- `advance_and_compare`: Increments a pointer value and compares it with another pointer, returning early if the increment exceeds the limit.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_clr_movea_addq_tst_beq_bra`: Short code fragment that creates a stack frame in a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then adds 1 to the memory at an offset from a6, then tests the memory at a0, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `compare_bytes_and_return`: Initializes a counter, compares bytes from two pointers up to a limit, returns one if all match or zero if any differ, and increments the counter in a loop.
- `frag_addq_bra_2`: Short code fragment that adds 1 to the memory at an offset from a6 (3 times in a row), then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `handle_library_and_files`: Performs cleanup operations including closing files, libraries, and directories while executing conditional checks and status validations.
- `allocate_and_initialize_structure`: Calls a routine to obtain a pointer in d0, uses the pointer to access a structure and retrieves a pointer at offset 164, then calls another routine with a pointer from the structure, a constant, a value from the stack, and a constant 1.
- `allocate_and_copy_data`: Calls a routine to allocate memory of size 36, then if successful, calls another routine to initialize a structure, updates two global pointers using values from the allocated memory, and finally calls a third routine to copy data into the allocated memory.
- `initialize_and_copy_structure`: Allocates memory for a structure, initializes it with values from parameters, copies data between tables based on a count, and returns a value after cleanup operations.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_close_library_2`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `execute_with_status_check`: Calls a routine via a global pointer and returns either a byte from a stack-allocated buffer or a negative error code if the call fails or returns a non-success status.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `frag_move_mulu_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then multiplies d0 by the memory at an offset from a7 (unsigned), then returns.
- `frag_move_muls_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then multiplies d0 by the memory at an offset from a7 (signed), then returns.
- `frag_move_divs_ext_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then divides d0 by the memory at an offset from a7 (signed), then sign-extends d0, then returns.
- `frag_move_divu_swap_clr_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then divides d0 by the memory at an offset from a7 (unsigned), then swaps the halves of d0, then clears d0, then swaps the halves of d0, then returns.
- `format_string_via_rawdofmt`: Loads the format string and argument pointer from the stack, then calls exec RawDoFmt through the library base in a6 to format output.
- `tiny_move_rts_4`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `allocate_message_entry`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `setup_pointer_chain`: The routine stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
