# Game 1406 (defender (1994)(ratsoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01406). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 20 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 536 of 536 named (50 author symbols), 536 of 536 described (86 by rule, 162 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1508 of 1508 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12503 of 12503 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 271552 |
| code | 51812 |
| data | 96986 |
| padding | 5122 |
| unused | 475648 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Defender (1994)(Ratsoft).adf:Defender | 6 | 5015 | 51 |
| More | 19 | 2321 | 79 |
| Assign | 2 | 435 | 7 |
| EndCLI | 2 | 208 | 3 |
| Echo | 2 | 241 | 10 |
| LoadWB | 12 | 536 | 30 |
| Ram-Handler | 2 | 1805 | 26 |
| ramdrive.device | 3 | 436 | 37 |
| mathtrans.library | 18 | 848 | 106 |
| icon.library | 10 | 1421 | 110 |
| diskfont.library | 15 | 1040 | 76 |
| Defender (1994)(Ratsoft).adf:bootblock | 1 | 18 | 1 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Defender (1994)(Ratsoft).adf:Defender

- `initialize_game_loop`: The routine clears a global flag, calls another routine via a table, checks a field in the returned pointer and conditionally calls two more table routines to set the flag.
- `start`: Opens the DOS library, opens and reads the score file named in the text, decodes the loaded data with an XOR key, then runs the per-frame routines for titles, shots, map, bobs, scan, audio and score display.
- `titles_etc`: Draws the title screen by programming the blitter for graphic blits and calling text and control routines.
- `p7_j4`: Walks a table of packed nibbles, accumulating them into two counters and calling text and life or smart-item routines as the values change.
- `textype`: Walks a list of 16-bit indices until a sentinel, and for each index copies eight font bytes into three bitplane buffers, advancing a running offset.
- `audio`: Updates the audio DMA control and channel registers, decrements per-channel counters and loads the next sound sample into a channel when its current one has finished or a higher-priority request exists.
- `audio_j7`: Clears the current sound request, records the last sound from a channel table, and then passes control to the sound-channel service routine.
- `next_wave`: Counts down a wave timer and, when it expires, reads the next level table byte, writes a new enemy list entry, sets its flag and initialises its fields from a counter.
- `drawbobs`: Walks a linked list of bob descriptors, programming the blitter's source, destination and mask registers for each entry, waiting for the blitter to be idle, starting the blit and marking the entry as done.
- `drawscan`: Waits for the blitter to be free and writes control words and pointers into a blitter control block to set up a scanline copy, with a second blit configured from a table entry when a flag applies.
- `drawicons`: Walks the enemy list and, for each active entry, computes its screen offset, picks shifted icon bytes from tables and ORs them into bitplane buffers while setting collision bytes.
- `drawmap`: Computes a vertical scroll offset from the map's horizontal position and, when the space flag is clear, programs the blitter and copies fifteen map entries, calculating source and destination addresses from map tables for each.
- `your_shots`: Scans the laser list for free slots and, when a fire control bit is set, starts a new shot at the ship's position and sets the shot sound.
- `you`: Updates the ship's vertical position, velocity and thrust from the control flags, clamps the values, computes a map offset and image index, writes thrust to an audio register and stores the ship's coordinates through a pointer.
- `control1`: Reads a 16-bit input word through a pointer and decodes it into a control value and facing direction.
- `control2`: Tests a table of key press bytes and sets a control bit for each pressed key, and calls a routine to update the smart counter when a smart key is pressed.
- `rez`: Increments a per-entry counter and, when a specific mode value and a free enemy slot line up, fills that slot's position and sprite fields and claims it.
- `drawbits`: Loops over a few rows and, for each one, ORs masked bit patterns read from a table into three bit-plane buffers at a computed screen offset.
- `stars`: Walks forty star slots, moving each one by a scroll delta and respawning it from a running counter when it expires or leaves the visible range.
- `addlife`: Waits for the blitter to go idle, then if the lives count is below six it programs a blitter copy with masks and pointers, taking the source from a table indexed by the play-off value and the lives count.
- `addsmart`: Waits for the blitter to be idle and returns if the smart-bomb count is above five.
- `takelife`: When the lives count is between one and five, waits for the blitter twice, programs a blitter operation with masks and pointers, and sets the size register to start the transfer.
- `takesmart`: When the smart-bomb count is between one and five, waits for the blitter to be idle, programs its control, mask and pointer registers, then starts a blit whose source comes from a table indexed by the play-off value and the smart count.
- `score_draw`: Calls the same redraw routine once for each score threshold the score has passed, and again when the score differs from its saved backup copy.
- `dwarem`: Copies eight rows of glyph bytes from a table into two bit-plane buffers for a pair of digit values, writing the second digit only when a flag byte is zero.
- `new_vblank`: Reads the interrupt request and enable registers, ANDs them together, and calls the copper interrupt handler when its bit is set.
- `vblint`: Sets the global flag word to 32 to mark that a vertical blank has happened.
- `copint`: Runs once per frame when the frame-done flag is set: it switches screens, applies the scroll value and cycles an animation counter, then draws icons.
- `keyboardint`: Reads a keyboard byte from the serial data register when a flag is set, decodes the key number and its press or release bit, and records it in the last-key variable and the key state table.
- `key_j1`: Clears the last-key variable and one key-state byte, then waits for the keyboard handshake flag and sets the handshake value to acknowledge it.
- `enemy`: Iterates through a list of enemy structures to update their positions and handle state changes.
- `scores`: Adds an amount to the score held as packed decimal digits, applying decimal correction to each byte.
- `set_bomb`: When a bomb slot is free, the frame parity matches and the source is within a horizontal window of the map position, it writes the bomb's horizontal position and a start height into that slot.
- `bombs`: Walks the bomb slots each frame, counting down each bomb's timer and freeing expired ones.
- `set_shot`: If a shot slot is free and the target lies within the visible window, it plays a shot sound, writes the shot's position and then a velocity derived from the ship's speed and facing.
- `shots`: Walks the shot slots, advancing each shot by its velocity and freeing it when it leaves the visible range or hits the top or bottom edge.
- `change_screens`: Toggles between two screen buffers: it saves the current plane pointers, loads the other buffer's pointer values, and points the active planes at it.
- `clear_screen`: Waits for the blitter to go idle, then programs it with full-screen size and masks and no source channel, writing to the buffer named by the first plane pointer.
- `initialise`: Runs the start-up sequence in order: saves the system registers, shuts down the operating system, installs the vertical blank handler, sets up interrupts, sets the initial screen pointers and builds the copper list.
- `setscreen`: Stores fixed low and high word values into three plane pointer variables and three alternate pointer variables, setting the starting screen buffer addresses.
- `newcopper`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `change_vblank`: Stores the address of the new vertical blank handler in a global variable and writes an interrupt-enable value that turns on the master interrupt bit along with the vertical blank, copper and ports bits.
- `setints`: Stores the address of the keyboard handler, then writes interrupt and timer register values for the first CIA chip.
- `close_down`: Disables interrupts and DMA by calling the system kill routine, then calls the revive routine to put the saved system state back.
- `save_registers`: Opens the graphics library and saves the current view and copper list pointers.
- `kill_system`: Writes a value with every bit set except the enable flag to the DMA control and interrupt enable registers, turning off all DMA channels and interrupts.
- `revive_system`: Disables everything, then restores the saved copper pointer, vertical blank and level-two interrupt vectors, and the saved DMA and interrupt enable values with the enable flag set.
- `closegraphics`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `opengraphics`: Repeatedly calls the library-open routine through a stored pointer until it returns a non-zero base address, then keeps that address in a global variable.
- `opendos`: Repeatedly calls the library-open routine through a stored pointer until it returns a non-zero base address, then keeps that address for the DOS library in a global variable.
- `closedos`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.

### More

- `start_program_parse_arguments`: Program entry point: it opens the DOS library, allocates a state record, and splits the command-line text into words.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `load_and_initialize_file_data`: Parses a file header to populate a structure with metadata and then loads associated data into memory.
- `iterate_table_with_function`: Iterates through a table of four values, passing a pointer from a structure and each value from the table to another routine.
- `validate_input_buffer`: Calls another routine twice with arguments derived from an input pointer and then scans a range of bytes to check if they fall within certain allowed ranges.
- `dispatch_pager_key_command`: Waits for a key with a timeout, skips escape sequences, and dispatches the key code through a large switch.
- `process_pager_output`: Checks if a long value at offset 60 of the structure in a2 is non-zero, then calls a routine to output with flags and another to read a chunk and count lines.
- `run_pager_navigation_action`: Calls a few library routines with the pager state and then runs a stored routine through a pointer.
- `initialize_entity_state`: Sets a 32-bit field at offset 60 and a 16-bit field at offset 94 of a structure to specific values, calls another routine with a pointer from offset 52, calls itself recursively if offset 116 is not 4096 and offset 120 is non-zero, and enters a loop that calls another routine while certain conditions regarding offset 60, offset 8 of a pointed-to structure, and offset 94 are met.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the input pointer, stores the second result into a field of the pointed-to structure, and if a flag field at offset 4 is zero it increments a short located at an offset from a pointer stored in the structure.
- `parse_buffer_content`: Uses another routine to check a buffer, updates a size field, and scans for a newline or form-feed character while potentially modifying a flag or string content.
- `process_entity_list`: Determines a loop limit based on fields in a passed structure and iterates to call another routine using a pointer to a table and a global variable; it also recursively calls itself, calls another routine with a pointer to a stack buffer, and calls a library routine to reschedule.
- `handle_search_loop`: Uses a flag in an argument block to select a global variable and repeatedly calls another routine, updating a counter and looping while a search result is zero.
- `initialize_handler`: Calls another routine with zero, then with a parameter, then with a pointer from offset 16 of a structure, a global variable, and a parameter, conditionally calls another routine with the same arguments but without the parameter, calls another routine with two arguments, calls another routine with a constant, calls another routine with a parameter, and returns the result of the call involving two arguments.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at an offset from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: The routine calls a drawing routine using a pointer and a certain value, then calls another routine using a value or offset from a pointer-based structure.
- `draw_text_window_range`: The routine calls a drawing routine with a fixed or zeroed argument, then calls another routine with a decremented value derived from a pointer-based structure.
- `draw_text_line`: Uses a handler pointer to call drawing primitives while iterating over a text buffer, tracking line count and stopping if a certain character or flag is encountered.
- `dispatch_recursive_pointer`: The routine calls another routine with a single argument, then calls another routine using a pointer from a structure and a global variable.
- `set_flag_and_forward`: Checks a field in a passed structure, optionally sets a flag in a remote structure, and calls another routine using a global variable.
- `dispatch_by_flag`: Selects two pointers based on a flag in a parameter block and calls another routine using either a global variable or a table entry.
- `dispatch_handler_by_flag`: Reads a flag from a parameter block and calls another routine with either three references to a global variable or a value from a table entry.
- `clamp_negative_result`: The routine calls another routine twice with the same first argument and different third arguments, then clamps a negative return value to zero before returning it.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: If a field at offset 120 is non-zero and a field at offset 116 is not 4096, it calls itself recursively with a pointer into the structure and a size from offset 120.
- `update_scroll_window`: Calculates a target position based on provided offsets and compares it against the current window bounds.
- `read_line_from_buffer`: Reads characters one at a time through a source call into the destination until a newline or 127 characters are read.
- `copy_null_terminated_string`: Copies bytes from a source string to a destination one at a time, including the terminating zero byte.
- `convert_string_to_uppercase`: Walks a null-terminated string and changes each letter from a to z into its capital by subtracting the case offset.
- `parse_signed_decimal`: Reads an optional plus or minus sign, then accumulates decimal digits from the string into an integer.
- `call_library_function_with_mask`: Checks if a pointer in a structure or table is non-null, then calls a library function using a base address from a global variable and a provided mask.
- `process_message`: Recursively processes a structure by invoking itself on various fields and string arguments, conditionally updates fields at offsets 8, 6, and 7, and performs a loop based on a return value.
- `build_message_buffer`: The routine obtains a pointer from another routine and then calls another routine with that pointer, a constant, a stack-allocated buffer containing the input parameter, and a size of one.
- `copy_entity_data`: The routine obtains a handle from another routine and, if valid, reads a value from that handle, passes it to another routine together with a small stack buffer, and copies two fields from the handle into the caller-provided structure.
- `initialize_object_from_template`: Obtains a template identifier, allocates an object, links its fields to a template and source block, and copies words from a source address into the new object.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_abs`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `forward_with_stack_pointer`: Forwards its two arguments to a second routine together with a pointer to a fixed stack slot.
- `extract_byte_from_call`: Calls another routine with a pointer to a small stack buffer and a constant, returning a byte from that buffer if the call returns certain a value, otherwise returning negative one.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `modular_inverse_32bit`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `stub_self_call_recursion`: Only calls itself and returns, so it does no real work and is best treated as a stub or decoded padding.
- `call_helper_return_register`: Pushes a data register onto the stack, shifts two data registers for a helper, calls that helper, moves the helper's result into a data register, restores the saved register, and returns.
- `negate_result_on_flag`: Handles the signs of two values, calls a helper, and negates the result when the flag the helper leaves in an address register is nonzero before returning.
- `call_and_negate_on_flag_2`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `call_library_entry_from_table`: Calls a library routine through a function pointer stored at a fixed offset in the global table, then returns.
- `store_byte_at_pointer`: Stores the low byte of the data register at the address held in the pointer register, then returns.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two null-terminated strings byte by byte, skipping the check if the first string contains a newline character.
- `initialise_list_header_node`: Sets the first word of a block to point four bytes past its own start, clears the second word, and points the third word back at the block.

### Assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_table_block_and_call`: When the destination pointer on the stack is non-null, copies sixteen 32-bit words from a fixed table in the data area into it.
- `update_entity_metadata_and_indices`: Updates an entity's index and pointer offsets within a structure, clears specific status flags, and calls several routines to synchronize entity data and handle potential index shifts or invalidation within a table.
- `synchronize_entity_indices_and_shift`: Updates an entity's index within a table and performs a loop to shift subsequent entries to fill gaps, while calling several routines to update entity states and properties.
- `update_entity_index_and_handle_removal`: Retrieves an index from a table, calls another routine, and if the index is zero, checks entity properties to either update a pointer in a structure or perform a removal sequence that involves setting a value to twenty at a specific offset and calling another routine.
- `reorganize_entity_table_and_update_state`: Synchronizes two indices within a table, performs a loop to shift subsequent entries to fill a gap, and calls several routines to update entity properties and state based on specific offset values.
- `update_assignment_state`: Manipulates several values in structures pointed to by a0 and a1 using offsets, calls a routine multiple times with different parameters, and ends with an indirect jump.

### EndCLI

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_startup_block_and_call`: When the destination pointer on the stack is non-null, copies sixteen 32-bit words from a fixed table into it.
- `modify_cli_state`: Performs bitwise operations on a word in a2, updates a value in a1, calls a routine multiple times with various parameters, and decrements a value in a structure pointed to by a0 before an indirect jump.

### Echo

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_stack_data`: Copies a block of sixteen bytes from a memory location to a destination on the stack before calling another routine.
- `update_entity_range_and_sync_indices_2`: Calculates a new range for an entity by calling another routine with constant 244, updates the entity's index and range metadata, and then performs a conditional loop to synchronize indices based on the calculated range.
- `update_entity_range_and_sync_indices`: Updates an entity's index and range metadata by calling two routines with constant values 340 and 344, then calculates a new range based on a byte read from a table and performs a loop to synchronize indices through repeated calls to another routine.
- `copy_longword_and_branch`: Copies a longword from an offset of 336 in a structure to an offset of 328 in the same structure, then performs a relative branch to an address stored in a register.
- `update_entity_index_range`: Sets a value of 1 at offset 328 of a structure, then checks a table using an index derived from the structure's first long word.
- `shift_long_word_in_structure`: Copies a long word from offset 336 of a structure to offset 332 of the same structure, then branches to another routine.
- `rotate_and_fetch_table_byte`: Rotates three long values within a structure, performs a comparison, and if the condition is met, calculates an index into a table using a value from the structure and a shifted register, fetches a byte from that table, and calls another routine with the byte in d1.
- `execute_conditional_echo_2`: Shifts a long value in d1 left by 2 bits, checks a long value at offset 4 plus the shifted d1 in a0, and if non-zero, loads 10 into d1, 352 into d0, loads a pointer from offset 224 of a2 into a4, and calls another routine before branching to another location.
- `execute_conditional_echo`: Checks a long value at offset 584 of a2, and if non-zero, calls a routine three times with different constant values in d0 and a4 before an indirect jump.

### LoadWB

- `start_program_parse_arguments_2`: Program entry point: it opens the DOS library, allocates a state record, and splits the command-line text into words.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: XOR-decodes a global string with one key applied twice, allocates a 160-byte block, and uses icon, intuition, and workbench library calls to start a tool.
- `compare_null_terminated_strings`: Compares two null-terminated strings byte by byte and returns minus one when the first is lower, one when it is higher, and zero when they match.
- `build_linked_list_from_table`: Walks a table of entries, allocating an 8-byte node for each one and copying in a value obtained through a library call.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_132`: Calls a library function at a fixed negative offset from the library base held in a global variable, then returns.
- `call_library_function_offset_8a`: Calls a function located at a specific offset within a library structure.
- `call_indirect_function`: Fetches a function pointer from a location relative to a global variable and executes it.
- `call_indirect_function_2`: Fetches a function pointer from an offset within a global structure and executes it.
- `execute_indirect_function`: Fetches a function pointer from an offset within a global structure and executes it.
- `call_indirect_function_3`: Fetches a function pointer from a location within a global data structure and executes it.
- `call_offset_handler_1`: Calls a routine through a pointer stored at a specific offset from a global variable.
- `call_offset_handler_2`: Calls a routine through a pointer stored at a different offset from a global variable.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_offset_handler_3`: Calls a routine through a pointer stored at a third offset from a global variable.
- `call_offset_handler_4`: Calls a routine through a pointer stored at a fourth offset from a global variable.
- `reschedule_current_task`: Calls the operating system's reschedule function through the exec library base and returns.
- `dispatch_task_scheduler`: Calls the operating system's dispatch function through the exec library base and returns.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `allocate_memory_block`: Calls the operating system's memory allocation function through the exec library base and returns.
- `forward_with_stack_pointer_2`: Forwards its two arguments to a second routine together with a pointer to a fixed stack slot, then returns.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_to_pointer`: Stores a byte from a register through a pointer.
- `match_reference_string`: Compares a string pointed to by a2 against a global string, potentially calling a routine to write padding if a specific character is found at offset 20.
- `write_dot_padding_suffix`: Writes a dot followed by four spaces into five consecutive bytes of the buffer at a fixed offset.
- `match_reference_prefix`: Advances through the buffer while its bytes match the reference string, stopping at the end of the reference or at the first mismatch.
- `stub_return_only`: Contains only a return instruction, with no calls, memory access or hardware use, so it does no work.

### Ram-Handler

- `copy_block_then_jump_target`: Program entry: copies a block of memory through the exec library's copy routine, then makes an indirect call to a jump target that the decompiler could not resolve.
- `copy_table_entry_to_node`: Copies four longwords from a table indexed by the value in d1 (shifted left by 2) into offsets 12, 16, 20 and 24 of the structure in a1, then uses the value stored at offset 12 as a second index to fetch one more longword into offset 28.
- `advance_linked_list_node`: Loops by reading the next pointer at offset 24 of the structure in a1, indexing into a table via a0 with that value shifted left by 2, adding an entry from offset 4 of the indexed slot to the accumulator at offset 28 (adjusted by plus 1 then minus 8), and storing the updated node as the new current.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `update_node_boundary_fields_2`: Reads the index from offset 24 of the structure in a1, shifts it left by 2, adds the longword at offset 4 of the table entry to the value at offset 20, then subtracts 7.
- `update_node_boundary_fields`: Reads the index from offset 0 of the structure in a1, shifts it left by 2, and stores the value at offset 24 into offset 20 of the indexed table entry via a0.
- `initialize_structure_and_allocate`: Computes two derived values by adding constants 20 and 56 to a1 then shifting right by 2, storing them at offsets 16 and 52 of the structure.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_two_linked_resources`: Calls through a5 twice with d0 set to 124: first using offsets 52 and 88 of the structure in a1 (storing the result back into offset 88), then using offset 52 again.
- `allocate_secondary_resource`: Stores a global value from offset 608 of a2 into offset 100 of the structure in a1, loads offsets 10, 12 and 92 into d3, d2 and d1 respectively, sets d0 to 124, adjusts a4 by negative 1788, and calls through a5.
- `validate_and_allocate_secondary`: Compares values at offsets 88 and 92 of the structure in a1; if equal it sets offset 112 to minus 1 (bitwise NOT of zero).
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 253 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_then_free_resources`: Loads offset 16 of the structure in a1 into d1, sets d0 to 124, adjusts a4 by negative 1472, and calls through a5.
- `check_equality_and_allocate`: Compares the longword at offset 92 of the structure in a1 with the value at offset 100; if they differ it branches onward.
- `link_table_entries_bidirectionally`: Calls through a5 with d0 set to 124 using data from offsets 52 and 88 of the structure in a1, then copies longwords between two table entries indexed by offsets 100 and 92 (shifted left by 2) to establish bidirectional links at offsets 0, 4 and 12.
- `allocate_and_link_table_entry`: Calls another routine with d0 set to 124 using data from offset 104 of the structure and a table at offset 1684 from a4, then calls again with offset 604 from a2 plus 6.
- `copy_type_and_byte_fields`: Takes an index in d1, shifts it left by 2, and copies the longword at offset 20 of the indexed table entry via a0 into offset 4 of the structure in a1.
- `frag_moveq_movea_jsr_move_tst_bne_jmp`: Short code fragment that loads 12 into d1, then loads 36 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies 221 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `process_and_relink_table_entries`: Calls another routine with d0 set to 36 using offsets from a1 and a2, updates a global index at offset 628 by storing the structure's offset 16 into the indexed table entry, then calls again with offset 604 plus 9.
- `lookup_and_store_table_field`: Takes an index in d1, shifts it left by 2, copies the longword at offset 20 of the indexed table entry via a0 into offset 4 of the structure in a1.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `search_and_allocate_free_entry`: Calls another routine with d0 set to 28 using data from offset 12 of the structure.
- `call_with_computed_index`: Copies d2 into d3 and d1 into d2, computes an index by adding 8 to a1 then shifting right by 2, calls another routine with d0 set to 68 using that index and a4 pointing to offset minus 8 from a2, then returns the value at offset 0 of the structure in a1.

### ramdrive.device

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `create_ramdrive_unit`: Opens the exec and DOS libraries, locates the device structure and sets up a new unit.
- `create_ramdrive_unit_from_params`: Copies a parameter block from the request into the global buffer, then sets up a unit the same way as the main routine.
- `copy_params_and_init_unit`: Copies a block of bytes from the source to the destination, then sets up a unit in the same way as the other setup routines.
- `initialize_ramdrive_device`: Stores pointers to the device's internal buffers and control fields and links the device into a global list.
- `call_library_vector_210`: Calls a library function at a fixed negative offset twice in a row, then returns zero.
- `find_fitting_memory_node`: Disables interrupts with a nesting count, then walks a linked list of memory nodes for one whose attribute flags include the requested mask and whose size is large enough.
- `find_fitting_node_and_allocate`: Walks a linked list of memory nodes whose attribute flags include the requested mask, recording a size that fits the request.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_interrupt_nesting`: Decrements the interrupt-disable nesting count and re-enables interrupts when the count was already at its lowest level.
- `store_field_and_return_zero`: Stores the data-register value into a fixed field of the structure in the address register, then returns zero.
- `process_device_message`: Saves a2 and a6, loads the library base into a6, and calls the initialization routine.
- `return_minus_three_error`: Returns the constant minus three as an error code without doing any other work.
- `jump_to_tiny_moveq_rts_2`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `copy_buffer_and_decrement_counter`: Increments a 16-bit word at offset 50 of a structure pointed to by a value at offset 20 of a1, then copies a block of data from a source pointer to a destination pointer using a loop, and finally decrements a 16-bit counter at offset 34 of the structure pointed to by a value at offset 20 of a1.
- `copy_ramdrive_buffer_2`: Checks a bit in a structure, increments a 16-bit counter at offset 34 of a second structure, and performs a block copy of data from one memory area to another.
- `branch_to_offset_656`: Performs a short branch to a different location.
- `branch_to_offset_656_alt`: Performs a short branch to a different location.
- `jump_to_tiny_moveq_rts_2_2`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `jump_to_tiny_moveq_rts_2_3`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `jump_to_tiny_moveq_rts_2_4`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `branch_to_offset_650`: Performs a short branch to a different location.
- `jump_to_tiny_moveq_rts_2_5`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `copy_ramdrive_buffer_3`: Checks a bit in a structure, increments a 16-bit counter at offset 34 of a second structure, and performs a block copy of data from one memory area to another.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 253 into d0, then returns.
- `set_structure_member`: Stores the value one into a 32-bit word at offset 32 of the structure pointed to by a1.
- `update_structure_member`: Loads a long value from offset 24 of the structure in a1 into d0, and if non-zero, branches to another routine; otherwise, it clears d0 and stores it at offset 32 of the structure in a1 before returning.
- `increment_counter_and_load_pointers`: Increments a 16-bit word at offset 34 of a structure pointed to by a value at offset 20 of a1.
- `decrement_structure_word`: Decrements a 16-bit word at offset 34 of the structure pointed to by a6 and returns.
- `copy_ramdrive_buffer`: Checks a bit in a structure, increments a 16-bit counter at offset 34 of a second structure, and performs a block copy of data from one memory location to another using a loop.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 28 into d0, then returns.
- `increment_global_byte`: Loads a pointer from address 4, increments a byte at offset 359 of the pointed-to structure, and branches to another location.
- `remove_unit_and_free_memory`: Decrements the unit's use count and, when it drops below zero and the unit is still linked, unlinks it from the device list and the global list.
- `unlink_unit_and_append_colon`: Copies a stored value into the output location and removes a unit from the global list, then calls a library routine for it.
- `terminate_string_with_colon`: Copies a longword from the entry pointed to by a3 into the location pointed to by a1, then stores the result of calling a library function at offset 554 of the library base in a6.

### mathtrans.library

- `halt_execution`: This library routine is empty due to an unimplemented instruction.
- `store_argument_in_global`: Copies the address-register argument into a global variable slot and returns.
- `expunge_library_when_unused`: If the library's open count is zero, unlinks it from the library list and frees its memory through a library call, then returns a saved value.
- `set_expunge_pending_flag`: Sets the expunge-pending flag bit in the library structure and returns zero.
- `open_and_count_library_use`: Unless the library is marked for expunge, increments its open count and, on the first open, loads the companion mathffp.library through a library routine.
- `return_failure_minus_one`: Returns minus one, the library's failure result, and does nothing else.
- `decrement_counter_and_call`: Library code that decrements a 16-bit counter at offset 32 of the structure at a6, calls another routine if the counter reaches zero and bit 3 of the flag byte at offset 14 is set, and calls another routine with a global value when the counter is zero.
- `forward_call_no_arguments`: Calls another routine with no arguments and returns, as a thin wrapper.
- `compute_float_mantissa_bits`: Builds the mantissa bits of a floating-point value held in the data register through a loop of up to 23 shift-and-subtract steps.
- `adjust_bitfield_value`: Library code that sets the bit selected by register D1 in D0, then repeatedly shifts a running difference with a doubling accumulator until a termination condition is met.
- `call_and_set_status_bits`: Calls a library routine, then clears bit 3 and sets bit 1 in its result before returning it.
- `call_jump_table_entries`: Calls a series of function pointers located at fixed offsets from a register-derived base in an alternating pattern, then calls a third entry once and calls the second entry once more.
- `run_float_op_sign_branch`: Runs a series of floating-point primitives through library offsets, with the path chosen by comparison results and an extra step when the input is negative.
- `run_float_op_three_branch`: Runs floating-point primitives through library offsets along one of three paths, chosen by comparison results and the sign of the input.
- `dispatch_float_sign_zero_path`: Checks a zero-test value and the sign of the input, then runs the matching sequence of floating-point primitives through library offsets.
- `dispatch_float_primitive_by_sign`: Runs one of a few floating-point primitive sequences chosen by a zero test and the sign of the input, then returns the status with bits masked off.
- `dispatch_float_sign_only`: Runs one floating-point primitive chosen by the sign of the input and a zero-test value, then returns the status with bits masked off.
- `run_float_primitive_masked_status`: Calls one floating-point primitive through the library base, then returns the status with bits masked off.
- `run_float_primitive_pair_masked`: Calls one floating-point primitive twice through the library base, then returns the status with bits masked off.
- `mask_return_value`: The library code calls a function through a pointer stored in a global variable twice, then calls another routine and returns its result with certain bits cleared.
- `invoke_indirect_pointer`: This library code calls a routine through a double pointer stored in a global variable.
- `call_library_vector_528`: Library stub: loads a library base from a global variable and calls the library function at offset minus 528 of that base, returning its result to the caller.
- `execute_indirect_call`: This library routine fetches a function pointer from a location determined by an offset from a global variable and executes it.
- `compute_float_quotient_bits`: Works on the exponent and mantissa bits of a floating-point value, checking for an out-of-range case first.
- `compute_shift_subtract_quotient`: Runs a shift-and-subtract loop of up to 24 steps over the input value to build its quotient bits.
- `execute_loop_with_branching`: The library code executes a loop that performs bit-shifting and decrementing, potentially calling other routines if a counter reaches a certain value.
- `compute_trig_angle_iteration`: Reduces an angle held in the data register by repeatedly adding or subtracting a fixed constant, then runs a 23-step shift-and-add iteration over a table of constants.
- `compute_trig_angle_range_checked`: Returns early for angles outside a set range, otherwise reduces the angle and runs the same 23-step iteration as its neighbours.
- `reduce_angle_and_accumulate`: Reduces the angle the same way as its neighbouring routines, then accumulates table constants over 23 steps.
- `compute_trig_angle_sign_check`: Returns early for small angles, reduces the angle and runs the 23-step iteration, then takes one of several output paths based on the sign and value of a stack argument.
- `compute_trig_angle_single_output`: Reduces the angle the same way as its neighbours, runs the 23-step iteration, then makes one output library call.
- `compute_trig_angle_signed_output`: Reduces the angle, runs the 23-step iteration, and outputs through library calls.
- `iterate_trig_constants_output`: Runs a 23-step shift-and-add iteration whose constants come from a register, then outputs the result through library calls.
- `run_trig_iteration_output`: Runs the 23-step shift-and-add iteration on the input angle and outputs the result through library calls.
- `run_table_shift_loop_output`: Runs a shift-and-add loop over a table for a count argument, then outputs the result through library calls.
- `stub_empty_return`: Does nothing and returns, so it is an empty routine.
- `recursive_call_wrapper`: The routine contains no instructions and immediately returns.
- `call_two_routines_in_sequence`: Calls two routines one after the other with no arguments, then returns.
- `normalise_float_value_bits`: Normalises a 32-bit value by shifting it left until its top bit is set, adjusting a 16-bit exponent from a fixed base.
- `normalise_shifted_value_bits`: Normalises a value held in the data register by shifting it left until its top bit is set, adjusting a 16-bit exponent from a fixed base.
- `return_without_effect`: Library code calls a routine and then calls it again if a certain condition is met.
- `call_other_routine_conditionally`: Library code invokes another routine and then, based on a boolean flag that remains false, invokes three additional routines in sequence.
- `call_routines_with_incremented_byte`: When the input byte is non-zero and incrementing it does not overflow, calls one routine, then calls two routines with the incremented byte and one more routine.
- `empty_stub_2`: This library code is empty.
- `return_immediately`: This routine is empty and performs no operations before returning to its caller.
- `execute_empty_stub`: This library routine is empty.
- `empty_stub_3`: The library code contains five instructions and performs no observable work; it ends immediately.
- `empty_routine`: The library code consists of four 68000 instructions and performs no observable work, immediately returning to its caller.
- `pack_float_exponent_and_sign`: Returns at once for a zero input.
- `call_four_routines_in_sequence`: Calls four routines one after another with no arguments, then returns.
- `accumulate_signed_table_sum`: Walks a table of 32-bit values for a count, adding each value when the accumulator is negative and subtracting it otherwise.
- `accumulate_table_until_negative`: Adds the first table entry to an accumulator, then subtracts successive entries while the accumulator stays non-negative.
- `encode_float_mantissa_exponent`: Returns early through a routine for a zero input.
- `return_void_2`: This is an empty routine that performs no operations and immediately returns.
- `encode_float_mantissa_scaled`: Calls two routines, then computes the mantissa with a shift-and-subtract loop of up to 22 steps.
- `complex_loop_with_branching`: The library code executes a loop involving bit-shifting and conditional jumps, potentially calling other routines and performing arithmetic on a value.
- `call_three_routines_in_sequence`: Calls three routines in succession, then returns.
- `round_and_pack_float_value`: For a non-negative input it calls two routines, works out a rounding decision from the exponent bits, and packs the result with its sign through further routine calls.
- `pack_float_after_calls`: Calls two routines, returns early for a zero input, then computes a shifted mantissa from the exponent bits and packs the value through routine calls, using the sign to fix up the result.
- `stub_empty_return_2`: Performs no operation and returns, so it is an empty library stub.
- `frag_swap_ror_eori_add_bvs_addq_rts`: Short code fragment that swaps the halves of d7, then rotates d7 right by 7, then exclusive-ors 128 into d7, then adds d7 to d7, then branches if the overflow flag is set, then adds 5 to d7, then branches if the overflow flag is set, then exclusive-ors 128 into d7, then rotates d7 right by 1, then returns.
- `return_immediately_4`: This library routine is empty and performs no operations before returning to the caller.
- `return_from_subroutine`: The routine executes a single return instruction to exit the current procedure.
- `empty_library_stub`: The library routine is empty.
- `return_from_subroutine_2`: This library routine is empty and performs no operations before returning.
- `stub_empty_return_3`: Does nothing and returns; the decompiled body is empty, so it is an empty library stub.
- `invoke_callback_and_return`: Calls the routine whose address is in the address register, then returns the data-register value it was given, unchanged.
- `call_indirect_return_d0`: The library code receives a function pointer in A0 and a value in D0, calls the routine pointed to, and then returns the value that was in D0 on entry.
- `forward_call_return_input`: Calls another routine with no arguments and then returns the data-register value it was given, unchanged.
- `load_address_and_call`: Loads a long word from offset 310 into a0 and calls an indirect routine.
- `load_address_and_call_library`: Loads a long word from offset 318 into a0 and calls a library slot routine.
- `load_address_and_concatenate`: Loads a long word from offset 326 into a0 and calls a routine that concatenates results.
- `load_address_and_invoke_indirect`: Loads a long word from offset 334 into a0 and calls an indirect routine at an offset.
- `load_address_and_execute_indirect`: Loads a long word from offset 342 into a0 and calls an indirect routine via an offset.
- `load_address_and_invoke_callback`: Loads a long word from offset 350 into a0 and calls an indirect callback routine.
- `load_address_and_concatenate_results`: Loads a long word from offset 358 into a0 and calls a routine that concatenates results.
- `load_address_and_concatenate_callback`: Loads a long word from offset 366 into a0 and calls a routine that concatenates results.
- `load_address_and_return_concat`: Loads a long word from offset 374 into a0 and calls a routine that returns a concatenated value.
- `invoke_callback_and_return_2`: This library routine calls the routine whose address is in the address register, then returns the data-register value it was given, unchanged.
- `execute_callback_and_return`: Invokes a routine via a pointer stored in an address register and returns the original value held in a data register.
- `execute_callback_and_return_2`: Calls a routine via a pointer stored in an address register and returns the original value of a data register unchanged.
- `invoke_callback_and_return_3`: This library routine calls a subroutine through a pointer in an address register and returns the original data register value unchanged.
- `execute_callback_and_return_3`: Executes a routine via a pointer stored in an address register and returns the original value of a data register unchanged.
- `execute_callback_and_return_4`: Invokes a callback routine via a pointer and returns the original data register value unchanged.
- `call_then_store_long`: Calls another routine, then stores the 32-bit data-register value into the memory address held in the data register pointer argument.
- `execute_callback_and_return_5`: Calls a routine via a pointer and returns the original value held in a data register.
- `forward_library_call_d0`: Entry stub that calls one other routine in this shared library and returns the D0 value that call produced unchanged.
- `execute_indirect_callback`: Calls a routine through a pointer provided in an address register and returns the original value of a data register unchanged.
- `execute_callback_and_return_6`: Executes a routine via a pointer provided in an address register and returns the original value of a data register unchanged.
- `execute_callback_and_return_7`: Executes a routine via a pointer and returns the original value held in a data register.
- `execute_callback_and_return_8`: Invokes a routine via a pointer and returns the original value held in a data register.
- `call_indirect_handler`: This library routine calls a function pointer provided in a register and returns the value held in that register.
- `execute_indirect_callback_2`: Calls a routine via a pointer retrieved from a data structure and returns the original value of a data register.
- `invoke_callback`: This library routine calls a subroutine via an address in an address register and returns the original value of a data register.
- `call_library_slot_return_d0`: Loads a global base pointer, adds a fixed negative offset to it to pick an entry in a table of library routines, calls that entry and returns D0.
- `call_indirect_with_offset_2`: This library routine calls a subroutine using an address calculated by adding an offset in an address register to a global pointer.
- `call_library_slot_return_d0d1`: Loads a global base pointer, adds a fixed negative offset to it to pick an entry in a table of library routines, calls that entry and returns the D0 and D1 pair as one 64-bit value.
- `invoke_callback_and_concat`: This library routine invokes a routine via a pointer stored in a global variable and returns the concatenation of two registers.
- `invoke_indirect_offset_routine`: This library code calls a routine via a pointer stored in a global variable plus an offset held in register A0.
- `execute_indirect_offset_call`: Calls a routine located at an offset from a global pointer and returns the result in a register.
- `invoke_indirect_callback`: Fetches a function pointer from a global variable with a fixed offset and executes it.
- `invoke_callback_and_concatenate_results`: Executes a routine via a pointer retrieved from a global variable and returns the concatenation of the resulting two 32-bit registers.
- `invoke_callback_and_concatenate`: Executes a routine via a pointer stored in a global variable and returns the concatenation of the resulting two 32-bit registers.
- `invoke_callback_and_return_concat`: The library code invokes another routine via a pointer stored in a global variable and then returns the concatenation of the two input values.
- `call_indirect_with_offset`: Calls a routine whose address is a global pointer plus the offset held in register A0, then returns the D0 value.
- `normalize_fixed_point_value`: The library code normalizes a signed 32-bit fixed-point value in D6 by swapping its high and low words, adjusting a shift count based on sign and magnitude, then left-shifting the value while decrementing the count until the count reaches zero or the value overflows, returning early on overflow.

### icon.library

- `return_minus_one_status`: Entry point of the library file that loads minus one into D0 and returns, doing no other work.
- `increment_count_clear_flag`: Adds one to a 16-bit counter at a fixed offset from the structure pointer in A6, then clears bit 3 of a flags byte at another offset in the same structure.
- `decrement_count_release_if_flagged`: Subtracts one from a 16-bit count in the structure.
- `unlink_node_or_mark_pending`: Tests a 16-bit field in the structure.
- `set_flag_bit_return_zero`: Sets bit 3 of a flags byte in the structure addressed by A6 and returns zero in D0.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `store_result_or_alert`: Stores two input values in the structure and calls a library routine whose result it keeps in the structure.
- `copy_two_longs_to_globals`: Copies two 32-bit values from fixed offsets of a structure addressed by A2 into two global variables.
- `call_library_handler`: This library routine simply calls another routine and then returns.
- `call_icon_data_copy`: This library routine unconditionally calls a helper routine to copy icon data to the stack and then returns.
- `call_icon_init_routine`: This library routine invokes a single initialization function to set up icon data structures and then returns.
- `forward_library_call_void`: Calls one other routine in this library and then returns.
- `call_handler_pointer`: This library routine fetches a function pointer from a data structure and executes it.
- `call_incrementing_handler`: This library routine calls another routine with an incremented second parameter and then returns.
- `call_library_helper`: Library code that calls another routine to allocate memory and initialize a structure, then returns.
- `invoke_icon_initialization`: This library routine calls a single initialization function to set up icon data structures and then returns.
- `dispatch_library_handler`: This library routine retrieves a handler pointer from a data structure and calls it.
- `invoke_handler_via_recursion`: This library routine calls another routine that performs a recursive call with an incremented parameter until a termination condition is met.
- `call_other_routine_2`: This library code calls another routine and then returns.
- `call_other_routine_3`: The routine calls another routine and then returns.
- `call_parse_copy_prefix_name`: This library routine calls another routine and then returns.
- `store_value_in_returned_record`: Calls a routine through a table in the structure given as its first argument, passing that argument, then stores its second argument as a 32-bit value at a fixed offset in the pointer that call returns.
- `load_header_into_record`: Obtains a record from one routine and reads a second routine's output into a stack buffer.
- `copy_buffer_fields_into_record`: Copies ten longwords from a buffer addressed through A6 into the record in A2, then copies several more fields from the same buffer into fixed positions in the record.
- `return_zero_stub`: Does no work and returns zero in D0.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `read_icon_header_and_sections`: Reads the structure of an icon file: it builds a path using the .info suffix, checks a 16-bit magic word and a version of one, then loads the optional sections and per-entry data into newly allocated memory.
- `read_icon_sections_from_registers`: Performs the same magic and version check and section loading as the full icon reader, but takes its record, callback and output pointers from address registers instead of arguments.
- `load_remaining_icon_sections`: Continues the icon loading sequence: it stores two values from a read into the record, then loads optional pointer tables or further blocks depending on which fields are set.
- `load_pointer_table_entries`: Loops over a count kept in the caller's frame, reading one 32-bit entry per pass through a routine and storing each result in a pointer array.
- `forward_call_return_zero`: Calls one other library routine, discards its result and returns zero.
- `empty_routine_2`: The routine contains four instructions and performs no observable work; it ends immediately with a return.
- `emit_icon_sections_with_lengths`: Allocates a 260-byte work buffer and writes an icon's optional sections in order, computing a length word and writing it just before each block.
- `emit_icon_sections_from_registers`: Writes the same section sequence as the buffer-based writer, but takes its inputs from address registers and allocates no work buffer.
- `emit_optional_sections_with_lengths`: Writes the optional sections of an icon, each block preceded by a computed length, including a null-terminated table of pointers.
- `emit_table_entries_then_block`: Walks a pointer table in the structure, writing the length and value of each entry through two routines, then writes the optional secondary entry.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `process_linked_list_nodes`: Walks a linked list from the node after the header until it returns to the header sentinel, passing each node to another routine.
- `iterate_linked_list_nodes`: The routine traverses a linked list structure by following pointers stored at an offset from the current node.
- `increment_param_and_recurse`: Library code that calls another routine with the same first argument and the second argument increased by a constant, then returns.
- `allocate_and_init_record`: Allocates a 168-byte memory block, calls one routine on one of its sub-fields and then another routine to set up the block.
- `initialize_table_slot`: The library routine calls another routine and then returns a constant value of zero.
- `return_zero_constant_2`: This library routine returns a constant value of zero to its caller.
- `store_pair_in_table_slot`: Takes one slot from a counter, growing the table through a routine when no slots remain, then writes two 32-bit values into the next eight-byte entry of the table.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `allocate_and_init_block`: Allocates a 94-byte block and calls one routine on a sub-field, then another routine to set the block up.
- `return_without_work`: Contains no work and returns immediately without any result.
- `call_library_routine_and_return_zero`: Library code that calls another routine and then returns zero.
- `perform_incremental_recursion`: Library code that performs a recursive call with an incremented parameter until the callee stops the recursion.
- `find_text_after_equals_sign`: Scans a null-terminated list of entries, testing each one with a routine, and returns a pointer to the text after an equals sign in the entry that passes.
- `find_text_after_equals_sign_2`: Scans a null-terminated list of entries, testing each one with a routine, and returns a pointer to the text after an equals sign in the entry that passes.
- `find_equals_sign_offset`: Library code that iterates through a list of pointers to find an entry containing an equals sign and returns a pointer to the character immediately following it.
- `search_field_by_length`: The library routine iterates through a sequence of fields to find one that matches a specific length and satisfies a secondary condition via another routine.
- `find_matching_separated_field`: Walks the fields of a string separated by a fixed separator character, comparing each field's length with a reference length and then testing the field with a routine.
- `compare_separated_fields`: The library routine compares fields within a string by iterating through them and checking for specific length and content matches.
- `match_field_length_loop`: The library routine performs a loop to check field lengths against a target value using a series of library calls.
- `match_separated_field_length`: Library code that iterates through fields in a string to check if any field matches a specific length and is followed by a null terminator.
- `parse_copy_prefix_name`: Reads a name that may begin with a copy prefix and takes the copy number from the digits after it.
- `parse_decimal_copy_number`: Checks a three-character prefix, then reads a decimal copy number from the text after it.
- `parse_decimal_until_marker`: Reads decimal digits from the text until a non-digit is reached, then checks the four characters that follow for a marker.
- `parse_decimal_copy_count`: Accumulates decimal digits from the text into a count, stopping at the first non-digit, then checks the marker text that follows.
- `convert_decimal_digit_char`: Returns the numeric value of a character when it is an ASCII decimal digit, and minus one for any other character.
- `return_minus_one_status_2`: Entry point that loads minus one into D0 and returns, doing no other work.
- `call_library_slot_void`: Calls an entry in a library table through a fixed offset from a global base pointer and returns no value.
- `jump_to_library_function`: Library code that retrieves a function pointer from a table and jumps to it.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `allocate_block_with_count_ten`: Allocates a 96-byte block, sets a 16-bit field inside it, stores ten in a 16-bit value through the caller's pointer, and then calls a routine to initialise the block.
- `return_zero`: This library code returns zero.
- `verify_call_result_equals_count`: Calls one library routine with three arguments and returns its result when that result equals the last argument; otherwise it returns zero.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `validate_parameter_match`: The library routine calls another routine with three parameters and checks if the returned value matches a fourth parameter, returning zero if they differ.
- `return_immediately_2`: This library code returns immediately without performing any operations.
- `divide_long_by_word`: Divides the 32-bit dividend in D1 by the divisor in D2 and returns the remainder and quotient as a 64-bit pair.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers_2`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_call_to_helper`: Pushes d2 to the stack, moves d1 to d2 and d0 to d1, calls a helper routine, restores d2, and returns.
- `call_helper_return_register_2`: Pushes a data register onto the stack, shifts two data registers for a helper, calls that helper, moves the helper's result into a data register, restores the saved register, and returns.
- `negate_result_on_flag_2`: Normalizes the signs of two longwords, calls divide_long_by_word, and negates the resulting word in d2 if the quotient returned in a0 is non-zero before returning.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `call_format_library_routine`: Calls a routine through a fixed offset from a global base pointer and returns no value.
- `store_byte_at_pointer_2`: Writes the low byte of D0 to the memory location addressed by A3 and returns.
- `count_c_string_length`: Counts the characters before the zero terminator of a string and returns the count.
- `find_char_in_c_string`: Scans a zero-terminated string for a given character and returns a pointer to its first occurrence, or zero when the terminator comes first.
- `return_zero_2`: Library code that returns zero.
- `copy_c_string`: Copies bytes from the source string to the destination, including the zero terminator, and returns no value.
- `append_c_string`: Moves to the end of the destination string, then copies the source string onto it including its zero terminator.
- `strings_differ_within_limit`: Compares two strings up to a length limit and returns one at the first differing character.
- `return_one_stub`: Does no work and returns one in D0.
- `walk_string_within_limit`: Advances through a string, counting down a limit, until the zero terminator or the limit is reached.
- `perform_empty_call`: Library code that calls another routine and returns.
- `copy_c_string_padded`: Copies up to a given number of characters from the source string to the destination, stopping after the zero terminator, then pads the rest of the limit with zero bytes.
- `return_immediately_3`: Library code that returns immediately.
- `init_empty_list_header`: Sets up a list header inside the block it is given.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `process_linked_entries_checked`: Walks a linked list of entries, reading each entry's header through one routine and then processing its data block through another, with the size taken from a byte field.
- `walk_entries_until_failure`: Repeatedly runs two routines on each entry of a linked list, moving on through the link field.
- `return_zero_constant`: This library routine returns a constant zero value to the caller.
- `build_entry_from_stream`: Allocates a 20-byte entry and fills it through two routines: one reads the entry's header, and the other reads a value and stores it in the entry's field at offset 10 before checking it.
- `return_negative_one`: This library code returns a value of all ones.
- `build_entry_list_from_count`: Builds a chain of entries, one per pass, until the requested count runs out.
- `build_entry_chain_to_end`: Builds a chain of entries using the same steps as the counted builder, stopping when an entry's link field is zero.
- `build_entry_chain_loop`: Builds a chain of entries from a sequence of reads, linking each new entry to the previous one, and stops when an entry's link field is zero.
- `return_all_ones`: This routine returns a value consisting of all bits set to one.

### diskfont.library

- `allocate_store_and_finish`: Calls a library routine to allocate a block and, when one is obtained, stores the argument at offset 34 of the block and calls a second library routine on it.
- `check_and_set_font_handle`: The routine is library code that calls a routine via a table entry using the library base.
- `open_two_libraries_init_list`: Opens two system libraries whose names the text references.
- `close_library_free_structure`: Closes a system library through a library routine, then frees the structure through the memory-free routine, and returns zero.
- `release_idle_font_entries`: Walks a linked list of entries, unlinking each entry whose use count has dropped to zero, unloading its segment through a DOS routine, and reducing the structure's count for each one.
- `close_libraries_free_when_idle`: When no entries remain in use, closes two libraries, frees the structure and returns a saved value.
- `set_flag_bit_return_zero_2`: Sets the top bit of a flags byte in the structure and returns zero.
- `return_void`: This routine is empty and performs no operations before returning.
- `clear_flag_increment_count`: Clears the top bit of a flags byte in the structure and increments a 16-bit count at another offset in it.
- `decrement_count_finish_if_flagged`: Decrements the 16-bit count in the structure.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `collect_font_names_into_buffer`: Fills a buffer with font entries: first from an in-memory list of names and attributes, then, when the file flag is set, from entries read off disk that carry a fixed header marker.
- `copy_font_directory_entries`: Iterates through a linked list of directory entries to calculate string lengths and copy file names and associated metadata into a destination buffer.
- `parse_font_directory_entries`: Iterates through a linked list of directory entries to extract file names and associated attributes.
- `scan_fonts_directory_into_buffer`: Locks and examines the FONTS: directory on disk, copying each entry's name character by character into the output buffer along with its attributes.
- `collect_font_files_from_directory`: Walks a directory listing, selecting names that contain a dot and end with the font suffix and whose header marker matches.
- `store_font_directory_entries`: Copies the names of matching font entries from a directory listing into the output buffer and records their attributes.
- `read_font_file_entries`: Reads a font file through a read routine into a block, copying name characters and the attributes of matching entries into the output buffer.
- `scan_font_directory_with_cleanup`: Walks a directory with examine-next and read calls, copying names and attributes of matching font entries into the output buffer.
- `return_zero_stub_2`: Library code that returns zero and performs no operations on registers, memory, or hardware.
- `score_font_match_distance`: Compares two font descriptors by a size difference and by seven flag bits in each attribute byte, subtracting a weight from a running score for every mismatched flag.
- `score_font_flag_mismatch`: Starts from a size-based value and subtracts a weight for each mismatched bit across seven flag positions in two attribute bytes.
- `score_font_flag_mismatch_2`: Starts from a value taken from the flags of the descriptor and subtracts a weight for each mismatched bit across the flag positions in two attribute bytes.
- `calculate_mismatched_bit_weight`: Library code that subtracts values from a starting total based on bitwise comparisons between two attribute bytes across seven positions.
- `return_fixed_sentinel_value`: Returns the constant minus 32767 in D0 and reads no inputs.
- `select_best_scoring_font_entry`: Looks for an in-memory font matching the requested descriptor.
- `select_best_scoring_font_entry_2`: Locks the FONTS: directory and reads its font file entries, repeatedly choosing the candidate that scores best against the request and adding it to the font list.
- `select_best_scoring_font_entry_3`: Reads candidate font entries from disk and repeatedly chooses the one that scores best against the request, adding each chosen entry to the font list.
- `add_best_scoring_font_entries`: Repeatedly picks the highest-scoring candidate, adds it to the font list and moves on until no candidates remain.
- `load_and_register_font_entries`: Walks candidate font entries, choosing the best-scoring one on each pass, loading its segment with a DOS routine and registering it through the list-add and font-add routines.
- `unload_and_add_best_entries`: Repeatedly picks the highest-scoring candidate, unloads the segment of the previously chosen entry through a DOS routine, and adds the new entry to the font list.
- `add_best_entries_release_locks`: Repeatedly picks the highest-scoring candidate and adds it to the font list.
- `build_font_file_table`: Locks a directory named by the request and counts its entries that carry the .font suffix.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `free_stack_slot_block`: Passes the value stored four bytes below its argument, together with that slot's address, to a memory-free routine.
- `forbid_task_switching`: Calls the system routine that disables task switching and returns no value.
- `permit_task_switching`: Calls the system routine that re-enables task switching and returns no value.
- `allocate_memory_via_library`: Calls the system memory-allocation routine through a fixed offset from a global base pointer.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `copy_null_terminated_string_2`: Library code that copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `seek_terminator_then_call`: Advances to the zero terminator of the string and passes that position, with the second argument, to another routine.
- `seek_terminator_then_call_2`: Advances to the zero terminator of the string in A0 and passes that pointer to another routine.
- `count_c_string_length_2`: Counts the characters before the zero terminator of a string and returns the count.
- `accumulate_length_until_zero`: Adds one to the value in D0 for each byte read from the string, including the zero terminator, and returns that total.
- `compare_c_strings`: Compares two zero-terminated strings byte by byte.
- `compare_c_strings_reversed`: Compares two zero-terminated strings byte by byte.
- `compare_two_strings`: Library code that compares two zero-terminated strings byte by byte and returns a result based on their equality or lexicographical order.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `find_character_in_string`: Library code that scans a null-terminated string for a specific character and returns a pointer to its first occurrence or zero if not found.
- `find_char_in_c_string_2`: Scans forward from the pointer in A0 for the character in D0 and returns a pointer to the first match.
- `find_char_after_first_byte`: Starts one byte past the pointer it is given and scans forward for the character in D0.
- `find_last_char_in_string`: Finds the last occurrence of a character in a string by measuring its length and scanning backward from the end.
- `find_last_char_in_string_2`: Scans backward from the pointer in A0 toward a lower bound for the character in D2.
- `find_last_char_in_string_3`: Steps backward from the pointer in A0, checking each position against the character in D2.
- `skip_past_path_separator`: Returns the position just after the first slash or colon in the string, or the original pointer when neither occurs.
- `increment_value_in_d0`: Adds one to the value in D0 and returns it.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_unknown_handler`: The routine is library code that invokes another unnamed function and returns.
- `call_external_handler`: The routine is library code that calls another unnamed routine and returns.
- `call_other_routine`: The routine is library code that calls another routine and then returns.
- `call_another_routine`: The routine is library code that acts as a thin wrapper which immediately invokes another routine and then returns without performing any additional operations.

### Defender (1994)(Ratsoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
