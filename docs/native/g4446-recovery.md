# Game 4446 (monster (1995)(lk avalon)(aga)(pl)[cr wt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04446). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1811064 top-level bytes in 35 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 96 raw-word lines |
| Functions named and described | pass, 344 of 344 named (0 author symbols), 344 of 344 described (96 by rule, 224 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1698 of 1698 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11657 of 11657 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 576057 |
| code | 41686 |
| data | 1062138 |
| padding | 7791 |
| unused | 123392 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 434 | 12 |
| Cls | 2 | 20 | 1 |
| mouse | 2 | 4 | 1 |
| Border | 2 | 233 | 8 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:INTRO.EXE | 1 | 245 | 6 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:Installer | 2 | 698 | 32 |
| Cls | 2 | 20 | 1 |
| Border | 2 | 233 | 8 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:GRA.EXE | 5 | 7401 | 212 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:PPShow | 2 | 267 | 8 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:bootblock | 1 | 18 | 1 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 350 | 11 |
| Border#unpacked | 1 | 350 | 11 |
| Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:PPShow#unpacked | 2 | 1359 | 28 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- monster (1995)(lk avalon)(aga)(pl)[cr wt](disk 1 of 2)/Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:C/Border: PowerPacker 3.0 (xfd) stream found by ancient scan (1988 -> 2216 bytes) but only 0 of 1 sampled windows are in reference RAM: not used
- monster (1995)(lk avalon)(aga)(pl)[cr wt](disk 2 of 2)/Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:C/Border: PowerPacker 3.0 (xfd) stream found by ancient scan (1988 -> 2216 bytes) but only 0 of 1 sampled windows are in reference RAM: not used
- monster (1995)(lk avalon)(aga)(pl)[cr wt](disk 2 of 2)/Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:PPShow: PowerPacker 4.0 (xfd) stream found by ancient scan (4552 -> 5184 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- C/Border: code lead from fmtread (2216 bytes, hunk exe), 0 of 1 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- PPShow: code lead from fmtread (5184 bytes, hunk exe), 0 of 3 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered

## Cracktros (kept, not protection)

- Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:INTRO.EXE

## Copy protection found

- `frag_movea_lea_move_jsr_tst_rts` (GRA.EXE): Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then copies 14 to the memory at an offset from a1, then calls another routine, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then returns. Kind: trackdisk.device I/O check. Pass path: The bne.b an address instructions suggest that when the trackdisk I/O operation succeeds (returns non-zero), execution continues to the next instruction after the call, which would be the branch to an address. The 'bsr.w an address' and 'bsr.w an address' calls in.

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `update_game_object_states`: Manages game object states by updating counters, checking conditions, calling routines through function pointers, and handling different object behaviors based on their properties.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_game_objects`: Updates game object states by checking counters and conditions, calling handler routines, and managing object flags based on comparison results.
- `check_object_type`: Reads a byte from a table using indexed addressing, compares it against specific values, and updates flags in a structure based on the comparison results.
- `manage_game_objects`: Manages game object states by updating counters, checking conditions, calling routines through function pointers, and handling different object types based on their properties.
- `initialize_and_process`: Initializes a global variable to 1, then repeatedly calls a routine through a function pointer multiple times while checking conditions, and finally stores the value 5 in another global variable.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### mouse

- `wait_for_fire_button_press`: Polls the CIA port register until bit six reads zero, which the register note ties to the mouse or joystick fire line, then returns zero.

### Border

- `process_hunk_headers`: Reads and processes AmigaDOS hunk headers from a data structure, allocating memory for each hunk and copying data into the allocated blocks.
- `loop_decrement_w`: Decrements a word value in d1 until it reaches zero, performing no other operations during the loop.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `shift_and_accumulate_bits`: Shifts data right while accumulating bits from the least significant end, using a loop that processes multiple iterations based on counter values and handles bit manipulation operations.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_accumulate`: Shifts data right while accumulating bits from the least significant end, using a loop that processes multiple iterations based on a counter.
- `trap_with_shift`: Performs a word read from memory at a2 plus offset 2570, shifts the result left by 16 bits, then executes a trap instruction followed by an OR operation with another register.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:INTRO.EXE

- `frag_bra_lea_moveq_add`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a1, then loads 10 into d5, then adds d5 to the memory at a1 (advancing a1).
- `initialize_and_process_2`: Initializes data structures and processes memory operations including allocation, copying, and conditional branching based on computed values.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `copy_and_process_data`: Processes data by shifting values, performing conditional branches, calling other routines for operations, and copying bytes between memory locations based on loop counters and comparisons.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:Installer

- `initialize_installer_2`: Opens required system libraries, sets up global variables with library handles, and performs initial configuration for the installation process.
- `process_message_queue`: Retrieves messages from a message port, processes them until a valid message is found, then calls a window closing routine and returns.
- `copy_and_open_file`: Copies strings from input buffers to global storage locations, opens a file using DOS library functions, reads data into memory, then closes the file handle.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a6, then copies a4 to a1, then calls another routine, then restores saved registers from the stack, then copies a4 to a1, then calls another routine, then returns.
- `copy_and_install_files`: Copies file paths by concatenating strings, performs file operations using library calls, and handles installation error conditions with error message display and library cleanup.
- `process_directory_entry`: Processes a directory entry by constructing a full path from global variables, locking the directory, and examining file information blocks while handling path separators and recursive directory traversal.
- `process_directory_entries_2`: Processes directory entries by constructing full paths from global variables, locking directories, and examining file information blocks while modifying path strings.
- `lock_directory_entries`: Locks a directory using a global variable as the path, processes directory entries by modifying path strings, and performs lock operations on each entry.
- `process_directory_entries`: Iterates through directory entries using file system calls, modifies path strings by inserting forward slashes, and performs lock operations on files.
- `copy_and_lock`: Copies data between memory locations, performs a lock operation on a global variable, and handles conditional logic based on the lock result.
- `frag_move_movea_jsr_bra`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.
- `frag_move_movea_jsr_bsr_movem_cmpi_beq`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then compares the memory just below a0 (moving a0 down) with 10, then branches if the last result was zero, then adds 1 to a0, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_movea_jsr_tst_bne_adda_mo`: Short code fragment that clears a fixed memory address, then copies 400 to d1, then copies 1005 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then branches if the last result was not zero, then adds 4 to a7, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_file_operations`: Sets up file handles for reading and writes the first byte of data to a global variable, then checks for errors and closes files appropriately.
- `read_with_check`: Reads data from a file handle into memory, checks for specific conditions, and handles error cases by setting flags or calling other routines before returning.
- `frag_move_jsr_cmpi_bne_bsr_adda_movem_b`: Short code fragment that copies 32768 to d3, then calls another routine, then compares d0 with an address, then branches if the last result was not zero, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_tst_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was zero.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then returns.
- `construct_path_strings`: Builds two path strings by copying characters from a source location, inserting directory separators, and null-terminating the strings before calling a file rename operation.
- `frag_movem_bsr_bra`: Short code fragment that restores saved registers from the stack, then calls another routine, then jumps to another point in the code.
- `initialize_installer`: Sets up graphics context and displays installation completion message, then closes various system libraries and returns.
- `setup_display_elements`: Initializes graphics and window parameters for display, sets up color pens, and prepares text elements for user interface components.
- `create_directory_chain`: Builds a directory path string by copying characters from a source buffer and appending forward slashes, then attempts to create the directory using a library call.
- `process_error_handling`: Handles error conditions by checking a flag and performing cleanup operations including closing libraries and displaying error messages before returning.
- `handle_installation_error`: Processes error handling during installation by checking a condition, displaying an error message, and closing system libraries before returning.
- `compare_string_sequences`: Compares characters from two string sequences, advancing through both strings until a mismatch is found or the end of one is reached.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at a0 (advancing a0) with 10, then branches if the last result was not zero, then returns.
- `frag_lea_tst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `find_terminator_in_string`: Copies characters from one buffer to another while searching for specific terminator bytes, returns FF if terminator not found within 100 iterations, otherwise returns zero.
- `load_icon_and_draw`: Loads an icon using a library function, stores the result in a global variable, then calls additional library functions to draw and process the loaded icon.
- `draw_text_with_pen`: Sets up graphics context for drawing text by calling a routine with specific parameters, then performs a drawing operation using predefined values and coordinates.
- `setup_graphics_context`: Initializes graphics drawing parameters by setting up pointers to system structures, then calls a graphics routine to prepare for text rendering with specific pen settings.

### Cls

- `open_dos_library_2`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Border

- `process_hunk_relocation`: Processes Amiga hunk relocation data, allocating memory blocks and copying data based on relocation entries.
- `process_linked_list_entry`: Traverses elements of a linked list structure to find maximum values and performs conditional operations based on comparison results, ultimately writing data to a buffer location.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decode_and_shift_data`: Processes data by shifting bits right, accumulating values, and copying bytes between memory locations based on loop counters and conditional branches.
- `frag_lsr_beq_rts_move_roxr_2`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_accumulate_bits_2`: Shifts data right while accumulating bits from the least significant end, using a loop that processes multiple iterations based on counter d0.
- `read_and_trap`: Loads a word value from memory at a specific offset relative to a register, then executes a trap instruction followed by an OR operation with another register's contents.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:GRA.EXE

- `initialize_graphics_and_interrupts`: Sets up graphics hardware registers including DMA and interrupt control, enables specific interrupts, and configures video display parameters.
- `set_vector_base`: Copies the value of the address register a0 into the vector base register vbr and returns from the routine using the return from exception instruction.
- `setup_graphics_registers`: Initializes graphics hardware registers including DMA and interrupt control, then returns immediately without additional processing.
- `frag_move_bmi_movea_jmp_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was negative, then copies d0 to a0, then jumps to the address in a0, then returns.
- `initialize_rendering_state`: Sets up rendering-related variables and hardware registers including interrupt control, coprocessor pointers, and various table entries.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `process_system_messages`: Waits for messages from a system port, processes received messages by checking specific bit flags, and updates global variables based on message content before returning.
- `frag_moveq_bra`: Short code fragment that loads 255 into d7, then jumps to another point in the code.
- `process_installation_steps`: Executes a series of library calls with conditional branches, looping through operations until specific conditions are met before returning.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `compare_string_segments`: Compares character sequences from two memory locations up to eleven characters, with case-insensitive matching by adding a space to one of the characters during comparison.
- `frag_movea_bra`: Short code fragment that copies a location in the code to a1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies a location in the code to a1, then jumps to another point in the code.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `initialize_device_port`: Sets up system port structures for device communication by calling functions to add ports and open devices, then stores results in global variables for later use.
- `frag_movea_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then returns.
- `frag_movea_lea_move_jsr_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then copies 14 to the memory at an offset from a1, then calls another routine, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then returns.
- `load_and_process_device_name`: Attempts to load device names using a library function with specific parameters, storing the result in a global variable if the first attempt fails and the second succeeds.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `construct_path_strings_2`: Builds two path strings by copying characters from a source location, inserting directory separators, and null-terminating the strings before calling another routine to process them.
- `copy_pattern_data`: Copies byte pattern data from a lookup table to memory locations based on input bytes and a counter, then increments pointers and decrements a loop counter.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 526 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 526 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `fill_memory_pattern_1`: Writes a sequence of 8-bit values to memory locations in a loop, each value being derived from a 32-bit address calculation with incrementing offsets.
- `fill_memory_pattern_2`: Writes a sequence of 8-bit values to memory locations in a loop, each value being derived from a 32-bit address calculation with different incrementing offsets than the previous routine.
- `update_color_components`: Processes color data in a structured format by performing bitwise operations and arithmetic adjustments on multiple word values, updating color component values in memory locations.
- `frag_lea_moveq_clr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then clears the memory at a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `update_pixel_data_positive`: Reads from hardware registers and processes pixel data by performing bitwise operations on word values in two memory locations, updating the first location with combined results.
- `update_pixel_data_negative`: Reads from hardware registers and processes pixel data by performing bitwise operations on word values in a memory location, decrementing specific bits before storing results.
- `copy_and_shift_data`: Copies data bytes between memory locations with shifting operations and conditional increments, performing multiple iterations to populate several destination buffers with transformed source data.
- `read_keyboard_input`: Reads a byte from the keyboard serial register, compares it to a specific value, and stores the byte in a global variable if the comparison succeeds.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_bsr_tst_beq_clr_move_bra`: Short code fragment that calls another routine, then tests d1, then branches if the last result was zero, then clears a fixed memory address, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_bne_move_bclr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then compares d0 with 185, then branches if the last result was not zero, then copies 1 to a fixed memory address, then clears bit 6 of a fixed memory address, then returns.
- `frag_cmpi_bne_move_bclr_rts`: Short code fragment that compares d0 with 217, then branches if the last result was not zero, then copies 2 to a fixed memory address, then clears bit 6 of a fixed memory address, then returns.
- `frag_cmpi_bne_move_bclr_rts_2`: Short code fragment that compares d0 with 189, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then clears bit 6 of a fixed memory address, then returns.
- `update_monster_input`: Reads joystick input from a hardware register, updates global coordinates based on button states, adjusts movement counters, and performs boundary checks on two global variables.
- `frag_btst_beq_addq_subq_bra`: Short code fragment that tests bit 9 of d1, then branches if the last result was zero, then adds 4 to a fixed memory address, then subtracts 4 from a fixed memory address, then jumps to another point in the code.
- `update_monster_position`: Updates monster coordinates based on direction flags and performs boundary checks on two global variables, then increments frame counters and handles audio DMA configuration.
- `manage_frame_counter`: Increments and masks a counter value, clears another counter, then calls multiple routines based on conditional checks before returning.
- `frag_move_bsr_movem_rte`: Short code fragment that copies 64 to a fixed memory address, then copies 8 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `setup_blitter_dma`: Waits for a specific bit in a hardware register to clear, then sets up multiple blitter registers with predefined values including memory addresses and control parameters for graphics operations.
- `fill_pattern_table`: Populates a pattern table with data from a source buffer using bit-block transfers, writing to multiple offsets within the table structure.
- `process_collision_data`: Processes collision detection data by calculating transformed coordinates and storing valid results into a global buffer based on comparison with boundary values.
- `sort_collision_pairs`: Sorts pairs of collision data elements in ascending order using a bubble sort-like algorithm until no more swaps occur.
- `validate_version`: Compares a global variable with the constant 24896 and branches to an error handler if they do not match.
- `draw_vertical_segments_2`: Calculates and draws vertical line segments by loading coordinates from memory tables, comparing values, and calling a drawing routine with calculated parameters.
- `draw_vertical_segments`: Calculates and draws vertical line segments by loading coordinates from memory tables, comparing values, and calling a drawing routine with saved registers.
- `validate_and_process_data`: Compares memory data against predefined constants and stores addresses in global variables when matches are found, then calls processing routines.
- `draw_line_segment`: Calculates and draws vertical line segments between two points using fixed-point arithmetic, writing pixel data to a framebuffer based on calculated offsets and step values.
- `frag_move_ori_rts`: Short code fragment that copies an address to the memory at an offset from a0, then merges 188 into the memory at an offset from a0, then returns.
- `frag_ori_move_jsr_movea_bra`: Short code fragment that merges 122 into d4, then merges 40 into the memory at a0 (advancing a0), then merges 0 into d4, then copies 65537 to d1, then calls another routine, then copies d0 to the stack, then copies the top of the stack to a2, then jumps to another point in the code.
- `decode_bits_and_copy`: Extracts bits from a data stream using a global table for lookup and performs bit manipulation operations, then copies decoded data to a destination buffer.
- `decode_bits_2`: Extracts bits from a data stream and performs bit manipulation operations on them, using a global table for lookup and shifting values based on extracted bits.
- `decode_bits`: Extracts bits from a data stream and performs bit manipulation operations on them.
- `shift_and_copy`: Shifts data based on register values and copies bytes from one memory location to another in a loop, decrementing a counter each iteration.
- `initialize_flags`: Sets a global variable to a specific 32-bit value and then inverts all bits of that variable.
- `initialize_coordinates`: Initializes coordinate pairs by setting up initial values and performing iterative calculations with shifting and division operations, storing results in a global variable table.
- `update_texture_map`: Processes texture coordinates and updates a mapping table by calculating interpolated values from input data and storing them at specific offsets.
- `transform_coordinates`: Applies matrix transformations to coordinate pairs and stores the results in a destination buffer, performing multiplication, addition, and division operations.
- `initialize_color_palette`: Sets up color palette entries by writing values to hardware registers and memory locations, configuring display colors through bit manipulation.
- `setup_rendering_data`: Sets up rendering data by clearing memory regions, performing bit field modifications, copying data between memory locations, and initializing flag bits in a structured manner.
- `modify_bit_fields`: Modifies specific bit fields within multiple memory locations based on input flags and parameters, clearing and setting bits according to calculated masks.
- `set_flag_bits_2`: Sets specific flag bits in a data structure at fixed offsets using bit field operations to mark individual flags as active through multiple iterations.
- `set_flag_bits`: Sets individual bits in a data structure at fixed offsets, using bit field operations to mark specific flags as active.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `populate_data_structure`: Fills a data structure with sequential values by copying address components and incrementing pointers, storing both high and low bytes of addresses.
- `initialize_graphics_data`: Writes structured graphics parameters to a global table, including color values, coordinates, and offsets, then populates additional data segments with calculated values based on loop counters and bit manipulations.
- `initialize_pattern_table`: Populates a pattern table with word values derived from bit operations on input data, iterating through multiple data sources and storing results in a structured format.
- `process_pixel_data_1`: Processes pixel data from five different source buffers using bitwise operations to generate lookup table indices, then stores resulting word values at increasing memory addresses.
- `unpack_pixel_data`: Reads pixel data from five source buffers and unpacks it into a destination buffer using a lookup table indexed by bit combinations.
- `process_pixel_data_3`: Processes pixel data from four different source buffers using bitwise operations to generate lookup table indices, then stores resulting word values at increasing memory addresses.
- `process_pixel_data_4`: Processes pixel data from four different source buffers including offset accesses, uses bitwise operations to generate lookup table indices, and stores results at multiple memory locations with address adjustments.
- `shift_and_lookup`: Shifts bits from five source pointers in parallel and performs a table lookup using the shifted values as an index, writing results to a destination pointer.
- `update_audio_dma`: Initializes audio DMA registers with specific values and configures sound parameters, then performs position-based collision detection with a table of coordinates, updating flags and positions based on comparison results.
- `frag_addq_dbra_rts`: Short code fragment that adds 6 to a0, then loops back while counting down d6, then loops back while counting down d7, then returns.
- `validate_position_bounds`: Validates position coordinates against boundary thresholds and updates global variables when conditions are met, with conditional execution paths that may modify position values and flags.
- `frag_addq_dbra_rts_2`: Short code fragment that adds 6 to a0, then loops back while counting down d6, then loops back while counting down d7, then returns.
- `update_position_and_flags`: Updates position values in a structure and modifies flags based on comparison results, with conditional execution paths that may set global variables or return early.
- `frag_add_subq_bne_move_rts`: Short code fragment that adds d2 to the memory at a0, then adds d3 to the memory at an offset from a0, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then returns.
- `check_collision_bounds`: Evaluates coordinate thresholds against global variables to determine collision boundaries, updating position data based on comparison results.
- `frag_addq_dbra_move_rts`: Short code fragment that adds 6 to a1, then loops back while counting down d7, then copies a fixed memory address to a fixed memory address (4 times in a row), then returns.
- `update_collision_data`: Updates collision data by comparing coordinate values against thresholds, modifying global variables when conditions are met, and returning to previous state when validation fails.
- `frag_subi_cmp_ble_addi_bge_move_bra`: Short code fragment that subtracts 360 from d1, then compares d3 with d1, then branches if the comparison was less or equal, then adds 720 to d1, then compares d3 with d1, then branches if the comparison was greater or equal, then copies a fixed memory address to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `validate_collision_data`: Validates collision data by comparing coordinate values against thresholds, updating global variables when conditions are met and returning early if validation fails.
- `frag_addq_dbra_rts_3`: Short code fragment that adds 6 to a1, then loops back while counting down d7, then returns.
- `copy_word_pairs_to_globals`: Copies two word pairs from one set of stored values into another set and returns.
- `process_monster_collision`: Processes collision detection for monster objects by calculating adjusted coordinates, checking boundaries against a table of values, and triggering an audio event when conditions are met.
- `trigger_audio_event`: Triggers an audio event by configuring DMA registers with specific values, setting up audio channel parameters, and updating global variables related to sound playback.
- `frag_move_addq_dbra_rts`: Short code fragment that copies d2 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then adds 6 to a0, then loops back while counting down d7, then returns.
- `update_counter_and_store_value`: Increments a counter value, masks it to 5 bits, then uses the result to calculate and store a word value in a global structure at a fixed offset.
- `copy_data_with_division`: Copies data from one memory location to another using division operations to determine source address offsets, performing 32 iterations of memory copying with specific address calculations.
- `update_counter`: Checks a global counter and updates another global variable when the counter is zero and different from a third global variable.
- `set_flag_and_fill`: Tests a global variable for zero and another for non-zero, sets a flag to -1 if the second is zero, then clears and fills a table with specific patterns based on the second variable's value.
- `fill_table_with_values`: Fills a table with alternating positive and negative values derived from a calculation loop, writing 62 words total to the table in sequence.
- `update_state_machine`: Updates state variables based on a global condition value, performing bitwise operations on memory locations and calling additional routines.
- `initialize_rendering_buffers`: Initializes multiple rendering buffer pointers based on a global state value, setting up data structures for different rendering modes.
- `initialize_graphics`: Sets up graphics registers and copies data from one memory location to another using a loop that processes 640 words.
- `initialize_monster_state`: Initializes global variables related to monster state and graphics settings, then enters a loop that updates counters and performs conditional adjustments to position and timing values based on frame counts.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_moveq_move_lea_jsr_rte`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies a fixed memory address to d0, then loads the address of a fixed memory address into a5, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `update_position`: Updates three position components by adding input values, clamps them against a maximum threshold, and ensures they don't go below zero.
- `transform_coordinates_2`: Processes three pairs of coordinates through matrix multiplication and division operations, storing the results in a destination buffer.
- `sort_and_store`: Reads coordinate pairs from a source table, performs arithmetic operations on them, and stores intermediate results in another table.
- `calculate_triangle_deltas_2`: Calculates triangle deltas for rasterization by computing differences between coordinates and performing multiplication operations, storing intermediate results in global variables.
- `calculate_triangle_deltas`: Computes delta values for triangle rasterization based on input coordinates and stores intermediate results in global variables.
- `update_collision_mask`: Updates bit masks for collision detection by setting or clearing bits in memory based on calculated offsets and values derived from input coordinates, then advances pointers and continues processing.
- `update_collision_mask_2`: Processes collision data by updating bit masks in memory based on input coordinates and dimensions, then advances pointers and handles iteration counts.
- `update_collision_mask_3`: Updates a collision mask grid by setting bits based on input coordinates and dimensions, then advances pointers and handles loop control.
- `normalize_coordinates`: Processes three coordinate values from a structure, calculates absolute differences with a reference value, clamps results to 255, performs bit shifting and masking operations on each component, then stores the processed values into multiple global variables.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 6 of a fixed memory address (2 times in a row), then branches if the last result was not zero, then copies a location in the code to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `decrement_nibbles`: Iterates through 16 word values starting at a specific memory location, extracts individual nibbles from each word, decrements them by one, two, or four units respectively, combines the results back into a single word, and stores it back to memory.
- `frag_cmpi_bne_dbra_lea_rts`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then compares a fixed memory address with 254, then branches if the last result was not zero, then loops back while counting down d7, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then returns.
- `populate_structure_data`: Copies 4-byte values from a source location to multiple destinations in a structure, performs bit manipulation on the copied data, and then writes fixed values to another part of the same structure.
- `copy_input_data`: Copies 900 16-bit values from a source table to a global variable block, updating memory locations in sequence.
- `update_monster_state`: Updates internal state variables based on a global control value, performs conditional operations including memory copying via another routine, and manipulates hardware registers related to system interrupts and custom chip settings.
- `frag_moveq_move_adda_dbra_rts`: Short code fragment that loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1, then adds 36 to a1, then loops back while counting down d7, then returns.
- `fill_memory_blocks`: Writes 4-byte values to memory locations in a loop, performs bit manipulation operations on the source data during each iteration, and then writes fixed values to additional memory locations.
- `transform_vertex_data`: Processes vertex coordinate data from two memory regions, applies mathematical transformations using lookup table values, adds offset values to transformed coordinates, and stores the results in a destination buffer.
- `initialize_monster_graphics`: Initializes global variables related to monster state and graphics settings, then enters a loop that updates counters and performs conditions based on hardware register values.
- `frag_movem_moveq_lea_jsr_move_rte`: Short code fragment that saves registers on the stack, then loads 64 into d0, then loads the address of a fixed memory address into a5, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `initialize_table_entries`: Populates an array of pointers with addresses from a code segment, then writes fixed memory addresses to subsequent entries in the same array.
- `initialize_interrupt_handler`: Loads interrupt handler address into a global variable and configures a timer register, then branches to the next routine.
- `frag_lea_move_beq_adda_bra`: Short code fragment that loads the address of a location in the code into a1, then copies a1 to the memory at a0, then loads the address of a location in the code into a1, then loads the address of the memory at an offset from a1 into a0, then copies the memory at a1 to d0, then branches if the last result was zero, then adds d0 to a1, then jumps to another point in the code.
- `build_data_structure`: Calculates memory offsets based on word values from an input array, stores these calculated addresses in a data structure, and initializes another array with sequential offset values.
- `setup_audio_parameters`: Processes a lookup table index to locate specific memory addresses, updates audio channel parameters, sets up hardware registers for sound output, and configures interrupt control registers.
- `update_counter_sequence`: Updates a counter with an increment value, stores a byte from a register at a memory location, and manages conditional execution based on comparison results.
- `update_audio_channels`: Updates audio channel volumes for four sound channels based on global variables and performs multiple subroutine calls to manage audio timing and counter states.
- `execute_audio_sequence`: Clears a word value at a specific memory location, calls another routine four times with different parameters, and then jumps to an address stored in memory.
- `frag_tst_bne_move_bpl_clr_bra`: Short code fragment that tests the memory at a6, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then tests d1, then branches if the last result was not negative, then clears the memory at a6, then jumps to another point in the code.
- `process_enemy_data`: Reads enemy parameters from a table using an index, performs bit manipulation on status bytes, and stores computed values to a structure at a6.
- `process_audio_parameters_4`: Processes audio parameters by adding values to registers, storing results in memory locations, and performing conditional jumps based on bit tests and comparisons.
- `setup_audio_parameters_3`: Initializes audio DMA channels and sets up audio parameters from a table, then configures multiple audio registers with values from the table.
- `configure_interrupts`: Configures CIAB interrupt registers and sets up interrupt handling by writing specific values to hardware registers and initializing timer settings.
- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then copies a location in the code to a fixed memory address, then returns from the exception.
- `configure_audio_channels`: Reads from a hardware status register, copies audio parameter values from a code segment to hardware registers, configures interrupt settings for audio playback, and returns from the routine.
- `update_counter_with_delay`: Updates a counter with a delay value and manages a countdown timer, setting bits in a structure based on the counter's state.
- `process_direction_lookup`: Processes a direction value through bitwise operations and table lookups, then stores the result in a global variable at offset 6 of the structure in a6.
- `update_audio_parameters`: Copies a word value from one location to another and returns immediately without performing any other operations.
- `process_audio_parameters`: Processes audio frequency parameters by comparing values against a lookup table, adjusting counters based on comparisons, and storing results in structure fields.
- `adjust_audio_frequency`: Adjusts audio frequency parameters based on input values, performs comparisons and calculations, then stores the result in a target location.
- `adjust_direction_value`: Processes a direction value using bitwise operations and table lookups, then stores the result in a global variable at offset 6 of the structure in a5.
- `handle_input_state`: Handles input state processing by performing bitwise operations on joystick data, managing timers, updating position values, and controlling DMA channel settings.
- `update_pointer_with_overflow`: Increments a byte value using a lookup table and handles overflow by resetting the byte and updating a pointer to the next element in a list.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 2 into d4, then copies a fixed memory address to d3, then compares d3 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d4, then returns.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `populate_table_entries`: Populates an array of pointers with addresses from a sequence of data locations, advancing through each location by 48 bytes per entry.
- `setup_interrupt_handlers`: Saves all general-purpose registers and address registers to the stack, loads several pointer values from program memory, performs conditional branching based on a byte value, and sets up interrupt handling by writing specific values to hardware registers.
- `load_pointer_table`: Loads a pointer table address into a global variable and sets up a loop to process entries, with a conditional branch based on a loaded value.
- `initialize_data_structure`: Initializes a data structure by calculating offsets and setting up values in arrays, then configures a series of short values in another array.
- `setup_audio_and_dma`: Configures audio registers and DMA settings, clears various memory locations, and sets up hardware registers for sound playback.
- `update_counter_sequence_2`: Updates a counter with an increment value, stores a byte from a register at a memory location, and manages conditional execution based on comparison results.
- `update_audio_channels_2`: Updates audio channel volumes for four sound channels based on global variables and performs multiple subroutine calls to manage audio timing and counter states, similar to routine R1.
- `process_audio_samples`: Processes audio sample data by reading from a table, performing calculations, and calling another routine multiple times to handle different audio channels.
- `frag_tst_bne_move_bpl_clr_bra_2`: Short code fragment that tests the memory at a6, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then tests d1, then branches if the last result was not negative, then clears the memory at a6, then jumps to another point in the code.
- `handle_player_update`: Processes player-related data by reading from tables using an index, performs arithmetic operations on position values, and stores updated coordinates to a structure.
- `update_position_and_dma`: Updates position values and configures DMA settings based on input state and joystick data, then stores the updated values to a memory structure.
- `setup_audio_dma`: Configures audio DMA channels by setting up channel pointers and lengths, then updates a counter and manages audio volume settings based on conditional logic.
- `configure_interrupts_2`: Configures CIAB interrupt registers and sets up interrupt handling by writing specific values to hardware registers and initializing timer settings.
- `frag_tst_move_rte_2`: Short code fragment that tests a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then copies a location in the code to a fixed memory address, then returns from the exception.
- `configure_audio_registers`: Sets up audio hardware registers with values from a data table, clears specific control registers, and configures interrupt settings for audio playback.
- `update_counter_with_delay_2`: Updates a counter with a delay value and manages a countdown timer, setting bits in a structure based on the counter's state, similar to routine R1 but with different constants.
- `process_entity_state`: Reads a byte value from a structure, applies bitwise operations, uses the result as an index into a table, and jumps to the address found in the table.
- `update_position_2`: Reads a 16-bit value from a structure and stores it at offset 6 of another structure, then returns.
- `process_audio_parameters_2`: Processes audio frequency parameters by comparing values against a lookup table, adjusting counters based on comparisons, and storing results in structure fields, identical to routine R2.
- `update_counter_2`: Updates a counter based on a byte value and direction flag, clamping it to a maximum value, then performs a bitwise operation with another byte and stores the result in a global variable.
- `update_position_delta`: Calculates a position delta using a lookup table value, applies a multiplier from a global variable, shifts the result right by seven bits, and stores the final value in a structure at offset 6.
- `handle_input_state_2`: Handles input state processing by performing bitwise operations on joystick data, managing timers, updating position values, and controlling DMA channel settings, similar to routine R3.
- `update_pointer_with_overflow_2`: Increments a byte value using a lookup table and handles overflow by resetting the byte and updating a pointer to the next element in a list, similar to routine R2 but with different data.
- `frag_moveq_move_cmp_beq_dbra_rts_2`: Short code fragment that loads 2 into d4, then copies a fixed memory address to d3, then compares d3 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d4, then returns.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `populate_table_entries_2`: Populates an array of pointers with addresses from a sequence of data locations, advancing through each location by 48 bytes per entry, similar to routine R3 but with different data.
- `initialize_audio_dma`: Initializes audio DMA channels by setting up channel pointers and configuring audio volume levels, then clears specific DMA control registers and sets a timer value.
- `update_audio_system`: Initializes audio system registers by loading values from tables and writing them to hardware registers.
- `update_audio_structure`: Initializes or clears a structure, reads data from tables based on index values, performs arithmetic operations, and stores computed results in the structure.
- `handle_audio_input`: Processes audio input by performing bitwise operations on register values, comparing against constants, and managing memory writes to audio hardware registers.
- `setup_audio_dma_2`: Initializes audio DMA channels by writing register values from a table and setting up channel pointers, then configures audio volume levels based on global state.
- `initialize_audio_interrupts`: Sets up audio interrupt handling by configuring hardware registers and initializing global variables related to audio timing and status, then enables specific interrupt sources.
- `frag_tst_move_rte_3`: Short code fragment that tests a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then copies a location in the code to a fixed memory address, then returns from the exception.
- `setup_audio_parameters_2`: Writes multiple longwords and words from a table to memory locations, initializes a global variable with a byte value, sets a specific hardware register, and configures audio channel parameters.
- `process_lookup_table`: Processes a lookup table entry using bitwise operations on input data, performs conditional jumps based on the result, and calls another routine before returning.
- `update_counter_value_2`: Processes a counter value based on input data and performs conditional operations on the counter, then stores the result in a global variable.
- `compute_directional_value`: Computes a value by dividing a global variable modulo 3, then selects from a table at offset 44 of the structure in a6 or uses shifted/masked bits from offset 3, and stores the result as a word at offset 6 of the structure in a5.
- `process_audio_parameters_3`: Processes audio frequency parameters by comparing values against a lookup table, adjusting counters based on comparisons, and storing results in structure fields, identical to routines R2 and R5.
- `update_counter_3`: Updates a counter value based on input data and performs conditional operations on the counter.
- `update_counter_value`: Processes a counter value based on input data and performs conditional operations on the counter, then stores the result in a global variable at offset 6 of the structure in a5.
- `frag_moveq_move_subq_lsl_clr_st_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then shifts d0 left by 2, then copies d0 to the memory at an offset from a2, then clears the memory at an offset from a2, then sets the memory at an offset from a2 to all ones, then returns.
- `update_counter_limit`: Loads a byte from a structure, compares it with a global variable, and stores the smaller value into two locations within the same structure.
- `handle_input_state_3`: Handles input state processing by reading joystick data, performing conditional operations, clearing and setting flags in a structure, and calling another routine before returning.
- `process_input_state`: Processes input state data from a global variable, performs bitwise operations on registers and memory locations, and updates game object properties based on conditional checks.
- `manage_countdown_timer_state`: Masks the byte at offset 3 of the structure in a6 with d5 to produce an event code; when nonzero it either initializes a countdown byte at offset 34 or decrements it, and on reaching zero stores a value from offset 33 into a buffer at negative offset 16 from a2 followed by a flag byte.
- `update_counter_value_3`: Reads a global variable, checks if it's zero, and if so, increments a byte value from a structure and stores the result in another structure.
- `update_pointer_with_overflow_3`: Increments a byte value using a lookup table entry and updates a pointer to the next element in a list when the high bit is set, otherwise clears the byte and resets the pointer.
- `frag_moveq_move_cmp_beq_dbra_rts_3`: Short code fragment that loads 2 into d4, then copies a fixed memory address to d3, then compares d3 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d4, then returns.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:PPShow

- `load_and_process_hunk`: Loads memory blocks using a hunk-based allocation system, processes relocation data, and manages memory pointers for executable code segments.
- `walk_linked_list_and_process`: Walks through a linked list of entries to find the maximum value stored in a field, then processes the data based on conditions and writes header information using system calls.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `decode_audio_data`: Processes audio data by reading bits from a buffer, performing bit shifts and conditional operations, and writing decoded bytes to a destination buffer.
- `frag_lsr_beq_rts_move_roxr_3`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_process`: Processes bit shifting operations using registers and performs conditional logic based on shift results.
- `process_audio_data`: Processes audio data by reading from memory locations, setting flags, making system calls, and performing bitwise operations to manipulate audio parameters.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_15`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_system_libraries`: Closes two system libraries using function calls and stores their handles in global variables.
- `process_signature_data`: Copies three bytes from a source pointer to a destination buffer, then performs byte order conversion and compares the result against specific string signatures to determine execution flow.
- `open_system_libraries`: Attempts to open two system libraries using function calls and stores their handles in global variables.
- `setup_rendering_node`: Initializes a rendering node structure by setting up linked list pointers, configuring node properties, and managing message port operations for system communication.
- `allocate_memory_block`: Attempts to allocate memory using the system allocator, initializes the allocated block with specific data signatures, and handles error conditions by closing libraries if allocation fails.
- `traverse_linked_list`: Traverses a linked list by following pointers from a starting address until finding an element with a specific value at offset 96, then frees memory using the exec.FreeMem function and updates the previous node's pointer.
- `find_and_validate_resource`: Searches for a resource in memory by traversing linked list entries, validates its format and version, and returns a pointer to the valid resource or null if not found.
- `copy_structured_data`: Copies several fields from a source structure to a destination buffer using multiple library calls, including functions for memory allocation and data transfer operations.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_linked_list_nodes`: Iterates through a linked list to identify nodes containing specific two-byte signatures.
- `initialize_rendering_context`: Initializes rendering context by setting up linked list operations, copying transformation data, performing geometric calculations, and calling library functions for graphics operations.

### Border#unpacked

- `close_system_libraries_2`: Closes two system libraries using function calls and stores their handles in global variables.
- `process_signature`: Reads a 4-byte signature from a global variable, checks for specific values, and calls different routines based on the match.
- `check_task_and_open_libraries`: Checks a task status and opens two system libraries if the condition is met.
- `initialize_rendering_context_2`: Sets up rendering context by configuring linked list pointers and transformation data, then performs geometric calculations using a global variable.
- `allocate_memory_block_v2`: Attempts to allocate memory using the system allocator, initializes the allocated block with specific data signatures, and handles error conditions by closing libraries if allocation fails.
- `traverse_linked_list_2`: Traverses a linked list by following pointers from a starting address until finding an element with a specific value at offset 96, then frees memory using the exec.FreeMem function and updates the previous node's pointer.
- `find_memory_block`: Traverses a linked list of memory blocks, checking each block for specific signature values and returning a pointer to the first matching block or null if none found.
- `copy_structured_data_2`: Copies several fields from a source structure to a destination buffer using multiple library calls, including functions for memory allocation and data transfer operations.
- `call_library_vector_48_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_linked_list_nodes_2`: Iterates through a linked list to identify nodes containing specific two-byte signatures.
- `update_render_state`: Updates rendering state flags and performs linked list manipulation before calling library functions for window management and input handling.

### Monster (1995)(LK Avalon)(AGA)(Pl)[cr WT](Disk 2 of 2).adf:PPShow#unpacked

- `initialize_program`: Allocates memory for program structures, initializes data segments, sets up signal handling, and opens the Exec library.
- `cleanup_and_close_resources`: Performs cleanup operations by closing files, unlocking resources, freeing memory, and sending reply messages, then closes a library and frees additional memory blocks based on conditional checks.
- `parse_command_line`: Processes command line arguments to handle options like '-h' and '?' while managing file locking and output operations.
- `process_string_loop`: Loops through a string processing its contents and returns a value based on the processing results.
- `frag_movem_movea_adda_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a4 to a0, then adds 44 to a0, then copies a3 to a1, then loads 32 into d0, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_display`: Sets up screen and window structures with calculated dimensions and flags based on input parameters, then opens the screen and window using intuition library calls.
- `set_pointer`: Sets the pointer for a window using the intuition.SetPointer function with specified parameters including window, pointer image, and cursor coordinates.
- `validate_ilbm_header`: Validates ILBM file headers by checking magic numbers, parsing header information, and returning error codes based on comparison results from file validation.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a3 to the stack, then copies a0 to a3, then calls another routine, then copies a3 to a0, then calls another routine, then copies the top of the stack to a3, then returns.
- `close_window_and_screen`: Closes an open window and screen if they exist, frees allocated memory, and clears pointers in a structure to zero after performing these operations.
- `process_and_write_data`: Processes data by opening files, writing content, handling delays, closing files, and performing cleanup operations including freeing memory and closing libraries.
- `initialize_interrupt_handler_2`: Copies word-sized data from one memory location to another in a loop, sets up interrupt handler pointers for a system server, and registers the interrupt with the system.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `validate_and_process_string`: Validates a string by checking its contents against specific conditions, processes the string through multiple library calls, and returns a boolean result based on the validation outcome.
- `initialize_device_and_io`: Initializes device communication by opening a device connection, performing I/O operations with specific command parameters, and properly closing the device connection.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `parse_and_copy_data`: Parses structured data by checking magic numbers, extracts header information, and copies memory blocks using operating system calls based on different data types encountered.
- `copy_and_decompress_data`: Copies memory blocks and performs decompression operations on data streams using a complex algorithm with multiple conditional branches, handling various data formats and compression patterns.
- `process_and_sort_data_2`: Processes and sorts data arrays by performing bitwise operations, comparing values, and manipulating word values in memory locations based on conditional checks.
- `process_and_sort_data`: Processes and sorts data by manipulating word values in arrays, performing bitwise operations, making system calls, and handling conditional logic to manage data structures.
- `frag_tst_bne_subq`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `cleanup_message_port`: Frees memory associated with a message port, clears signal bits, removes the port from the system, and resets related global state variables.
- `clear_structure_and_free`: Sets the byte at offset 8 of the structure in a0 to 255 and the longwords at offsets 20 and 24 to all ones.
- `initialize_message_port`: Allocates a signal and a message port structure, sets its type, priority and name fields, and either registers the port with the system or initialises an empty message list; it returns zero when setup fails.
- `allocate_and_initialize_record`: Allocates a memory block of size specified in d0, initializes byte 8 with 5, byte 9 with 0, stores the input pointer a0 at offset 14, and the size at offset 18, then returns the allocated pointer.
