# Game 1484 (defender (1994)(ratsoft)[t +10 apocalypse]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01484). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 22 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 541 of 541 named (0 author symbols), 541 of 541 described (109 by rule, 263 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 335 of 335 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14471 of 14471 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 271552 |
| code | 52210 |
| data | 83681 |
| padding | 5741 |
| unused | 487936 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Defender | 6 | 5018 | 51 |
| More | 19 | 2321 | 78 |
| Assign | 2 | 456 | 9 |
| EndCLI | 2 | 208 | 2 |
| Echo | 2 | 241 | 10 |
| LoadWB | 12 | 537 | 30 |
| Ram-Handler | 2 | 1805 | 26 |
| Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Apc-Trainer | 1 | 99 | 3 |
| ramdrive.device | 3 | 445 | 38 |
| mathtrans.library | 18 | 859 | 107 |
| icon.library | 10 | 1424 | 110 |
| diskfont.library | 15 | 1040 | 76 |
| Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:bootblock | 1 | 18 | 1 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4EB8) A7=an address (A7)=an address, slid to exec.library -an address): 490 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- defender (1994)(ratsoft)[t +10 apocalypse]/Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Apc-Trainer: TetraPack 2.2 (xfd) stream found by ancient scan (10952 -> 65536 bytes) but only 1 of 13 sampled windows are in reference RAM: not used

## Cracktros (kept, not protection)

- Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Apc-Trainer

## Copy protection found

- `finish_and_exit_program` (More): Calls a cleanup routine and another routine, then invokes an exit routine supplied through a register. Kind: sabotage path / exit routine. Pass path: not determined.

## Functions


### Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Defender

- `initialize_game_loop`: Clears a global flag, calls a routine via a table, checks a field in the returned pointer, and conditionally calls two more table routines to set the flag.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `decrypt_and_loop_game_logic`: Performs a XOR-based decryption on a block of memory and enters a main loop that manages game state through various conditional branches and function pointer calls.
- `program_blitter_operation_2`: Configures the blitter hardware registers to perform block transfers and updates various global state variables and counters.
- `p7_j4`: Walks a table of packed nibbles, accumulating them into two counters and calling text and life or smart-item routines as the values change.
- `textype`: Walks a list of 16-bit indices until a sentinel, and for each index copies eight font bytes into three bitplane buffers, advancing a running offset.
- `audio`: Updates the audio DMA control and channel registers, decrements per-channel counters and loads the next sound sample into a channel when its current one has finished or a higher-priority request exists.
- `manage_audio_sample_buffer`: Iterates through a table of audio data to decrement sample counters and manage a software sound queue.
- `next_wave`: Updates a global timer and, upon expiration, reads an enemy type from a level table using a position index.
- `drawbobs`: The routine walks a linked list of bob descriptors stored in a global table.
- `drawscan`: The routine waits for a hardware flag, then writes several control words and pointers into a blitter control block to configure a scanline copy.
- `drawicons`: Walks the enemy list and, for each active entry, computes its screen offset, picks shifted icon bytes from tables and ORs them into bitplane buffers while setting collision bytes.
- `drawmap`: Computes a vertical scroll offset from the map's horizontal position and, when the space flag is clear, programs the blitter and copies fifteen map entries, calculating source and destination addresses from map tables for each.
- `update_sprite_animation_table`: Iterates through a table of entries to update sprite frame indices and calculate animation offsets.
- `you`: Updates the ship's vertical position, velocity and thrust from the control flags, clamps the values, computes a map offset and image index, writes thrust to an audio register and stores the ship's coordinates through a pointer.
- `control1`: Reads a 16-bit input word through a pointer and decodes it into a control value and facing direction.
- `control2`: Tests a table of key press bytes and sets a control bit for each pressed key, and calls a routine to update the smart counter when a smart key is pressed.
- `rez`: Increments a per-entry counter and, when a specific mode value and a free enemy slot line up, fills that slot's position and sprite fields and claims it.
- `drawbits`: Loops over a few rows and, for each one, ORs masked bit patterns read from a table into three bit-plane buffers at a computed screen offset.
- `update_particle_effects`: Iterates through a table of active entities to update their positions and handle lifecycle management.
- `addlife`: Waits for the blitter to go idle, then if the lives count is below six it programs a blitter copy with masks and pointers, taking the source from a table indexed by the play-off value and the lives count.
- `program_blitter_operation`: Waits for a hardware flag to clear and, if a global variable is below a certain limit, programs several blitter registers to perform a block transfer.
- `takelife`: When the lives count is between one and five, waits for the blitter twice, programs a blitter operation with masks and pointers, and sets the size register to start the transfer.
- `program_blitter_mask`: If a global variable is between one and five, waits for the blitter to be idle and programs the blitter control and mask registers.
- `score_draw`: Checks a global variable against itself and calls another routine if they differ.
- `dwarem`: Copies eight rows of glyph bytes from a table into two bit-plane buffers for a pair of digit values, writing the second digit only when a flag byte is zero.
- `new_vblank`: Reads the interrupt request and enable registers, ANDs them together, and calls the copper interrupt handler when its bit is set.
- `acknowledge_vblank_interrupt`: Writes the vertical blank bit to the interrupt request register to clear that pending interrupt.
- `copint`: Runs once per frame when the frame-done flag is set: it switches screens, applies the scroll value and cycles an animation counter, then draws icons.
- `handle_keyboard_serial_byte`: When a pending bit is set, reads one keyboard serial byte from the CIA-A data register, stores its state as zero or all-ones in a table, and waits for the handshake bit before resetting.
- `update_object_table_by_type`: Walks a table of object entries until an end marker, dispatching on each entry's type code with special cases for a few types, advances horizontal positions with masks, and reloads spawn timers when an entry is consumed.
- `add_packed_decimal_score`: Adds packed decimal digits into a multi-byte score one byte at a time, applying decimal adjustment after each step and carrying between bytes.
- `set_bomb`: When a bomb slot is free, the frame parity matches and the source is within a horizontal window of the map position, it writes the bomb's horizontal position and a start height into that slot.
- `update_and_draw_entries`: Walks a fixed set of entries, decrements each timer and frees expired ones, then for live entries in view ORs shifted masks into two plane buffers and raises a hit flag when a position falls in a range.
- `set_shot`: If a shot slot is free and the target lies within the visible window, it plays a shot sound, writes the shot's position and then a velocity derived from the ship's speed and facing.
- `advance_and_draw_projectiles`: Walks the projectile list, advances each position, frees entries that leave the view, raises a hit flag on a range match, and ORs pixel masks into one of two plane buffers chosen by a global.
- `change_screens`: Toggles between two screen buffers: it saves the current plane pointers, loads the other buffer's pointer values, and points the active planes at it.
- `clear_screen`: Waits for the blitter to go idle, then programs it with full-screen size and masks and no source channel, writing to the buffer named by the first plane pointer.
- `run_six_setup_steps`: Calls six routine routines in sequence, one of which points the copper at its list, with no logic of its own.
- `setscreen`: Stores fixed low and high word values into three plane pointer variables and three alternate pointer variables, setting the starting screen buffer addresses.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `install_interrupt_handler`: Stores a handler address in an interrupt vector global, then writes an enable mask to the interrupt enable register to turn on the copper, vertical blank and ports interrupts.
- `configure_cia_serial_interrupt`: Stores a handler address, enables the CIA-A serial interrupt, sets a timer count, clears the serial output mode bit, then masks a byte in a global.
- `call_subroutines`: Calls two other routines in succession.
- `save_registers`: Opens the graphics library and saves the current view and copper list pointers.
- `disable_all_dma_and_interrupts`: Writes the all-clear mask to the DMA control and interrupt enable registers, turning off every DMA channel and interrupt source.
- `revive_system`: Disables everything, then restores the saved copper pointer, vertical blank and level-two interrupt vectors, and the saved DMA and interrupt enable values with the enable flag set.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `poll_until_nonzero_result`: Calls a routine through a function pointer held in a global until it returns a nonzero value, then stores that value in a global.
- `poll_alternate_result_until_nonzero`: Calls a routine through a function pointer held in a global until it returns a nonzero value, storing that result in a second global.
- `call_stored_routine_pointer`: Calls a routine through a function pointer held in a global, once, and returns.

### More

- `allocate_linked_command_record`: Allocates a record through a library call, stores two arguments into it and links it into a list, then reads two library values.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `load_and_initialize_file_data`: Parses a file header to populate a structure with metadata and then loads associated data into memory.
- `iterate_table_with_function`: Iterates through a table of four values, passing a pointer from a structure and each value from the table to another routine.
- `validate_input_buffer`: Calls another routine twice with arguments derived from an input pointer and then scans a range of bytes to check if they fall within certain allowed ranges.
- `dispatch_pager_key_command`: Waits for an input character while watching for a break signal, maps some key codes to zero, and dispatches the remaining codes to pager command handlers, returning a status value.
- `process_pager_output`: Checks if a long value at offset 60 of the structure in a2 is non-zero, then calls a routine to output with flags and another to read a chunk and count lines.
- `finish_and_exit_program`: Calls a cleanup routine and another routine, then invokes an exit routine supplied through a register.
- `initialize_entity_state`: Sets a 32-bit field at offset 60 and a 16-bit field at offset 94 of a structure to specific values, calls another routine with a pointer from offset 52, calls itself recursively if offset 116 is not 4096 and offset 120 is non-zero, and enters a loop that calls another routine while certain conditions regarding offset 60, offset 8 of a pointed-to structure, and offset 94 are met.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the input pointer, stores the second result into a field of the pointed-to structure, and if a flag field at offset 4 is zero it increments a short located at an offset from a pointer stored in the structure.
- `parse_buffer_content`: Uses another routine to check a buffer, updates a size field, and scans for a newline or form-feed character while potentially modifying a flag or string content.
- `process_entity_list`: Determines a loop limit based on fields in a passed structure and iterates to call another routine using a pointer to a table and a global variable; it also recursively calls itself, calls another routine with a pointer to a stack buffer, and calls a library routine to reschedule.
- `handle_search_loop`: Uses a flag in an argument block to select a global variable and repeatedly calls another routine, updating a counter and looping while a search result is zero.
- `initialize_handler`: Calls another routine with zero, then with a parameter, then with a pointer from offset 16 of a structure, a global variable, and a parameter, conditionally calls another routine with the same arguments but without the parameter, calls another routine with two arguments, calls another routine with a constant, calls another routine with a parameter, and returns the result of the call involving two arguments.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at an offset from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: The routine calls a drawing routine using a pointer and a certain value, then calls another routine using a value or offset from a pointer-based structure.
- `draw_text_window_range`: The routine calls a drawing routine with a fixed or zeroed argument, then calls another routine with a decremented value derived from a pointer-based structure.
- `print_text_lines_to_limit`: Walks a text buffer up to a limit of 128 characters, counting lines and calling output routines for each segment, and stops at a terminating character or when the line count is reached.
- `dispatch_recursive_pointer`: The routine calls another routine with a single argument, then calls another routine using a pointer from a structure and a global variable.
- `set_flag_and_forward`: Checks a field in a passed structure, optionally sets a flag in a remote structure, and calls another routine using a global variable.
- `dispatch_by_flag`: Selects two pointers based on a flag in a parameter block and calls another routine using either a global variable or a table entry.
- `dispatch_handler_by_flag`: Reads a flag from a parameter block and calls another routine with either three references to a global variable or a value from a table entry.
- `clamp_negative_result`: The routine calls another routine twice with the same first argument and different third arguments, then clamps a negative return value to zero before returning it.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: If a field at offset 120 is non-zero and a field at offset 116 is not 4096, it calls itself recursively with a pointer into the structure and a size from offset 120.
- `update_scroll_window`: Calculates a target position based on provided offsets and compares it against the current window bounds.
- `read_line_from_buffer`: Repeatedly calls another routine to read bytes from a source buffer into a destination buffer, stopping at a newline or a fixed limit, and appends a null terminator.
- `copy_null_terminated_string`: Copies bytes from a source string into a destination, including the terminating zero byte.
- `convert_string_to_uppercase`: Iterates through a null-terminated string and converts any lowercase ASCII letters to uppercase by subtracting a constant.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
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
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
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
- `forward_call_with_stack_slot`: Calls a routine with its two parameters plus the address of a stack argument slot.
- `extract_byte_from_call`: Calls another routine with a pointer to a small stack buffer and a constant, returning a byte from that buffer if the call returns certain a value, otherwise returning negative one.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `modular_inverse_32bit`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers_2`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `stub_bad_instruction_data`: Decoded from data rather than real code: the routine calls itself without any condition and is not a working routine.
- `call_helper_return_register`: Pushes a data register onto the stack, shifts two data registers for a helper, calls that helper, moves the helper's result into a data register, restores the saved register, and returns.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_stored_library_vector`: Calls a library function whose address is read from a fixed offset in a global base pointer, with no arguments.
- `store_byte_through_pointer`: Writes the low byte of the input register to the memory address held in the address register.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two null-terminated strings byte by byte, skipping the check if the first string contains a newline character.
- `initialize_list_header`: Sets up an empty list header in a structure by pointing its first word to itself, clearing the next word and setting the tail pointer to the header itself.

### Assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longwords_and_call`: If a destination pointer is given, copies sixteen longwords from a fixed offset of a base into it, then calls a stored handler.
- `update_entity_metadata_and_indices`: Updates an entity's index and pointer offsets within a structure, clears specific status flags, and calls several routines to synchronize entity data and handle potential index shifts or invalidation within a table.
- `synchronize_entity_indices_and_shift`: Updates an entity's index within a table and performs a loop to shift subsequent entries to fill gaps, while calling several routines to update entity states and properties.
- `update_entity_index_and_handle_removal`: Retrieves an index from a table, calls another routine, and if the index is zero, checks entity properties to either update a pointer in a structure or perform a removal sequence that involves setting a value to twenty at a specific offset and calling another routine.
- `reorganize_entity_table_and_update_state`: Synchronizes two indices within a table, performs a loop to shift subsequent entries to fill a gap, and calls several routines to update entity properties and state based on specific offset values.
- `update_assignment_state`: Manipulates several values in structures pointed to by a0 and a1 using offsets, calls a routine multiple times with different parameters, and ends with an indirect jump.
- `try_alloc_then_release_object`: Calls a dispatch routine (function code 20) with parameters from offsets 32, 4 and 20 of the structure in a1, storing the returned value at offset 8.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### EndCLI

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_data_and_call_function`: Copies sixteen bytes from a memory location to a stack-based destination and then calls a function pointer.

### Echo

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_stack_data`: Copies a sequence of longwords from a source pointer to a destination pointer on the stack and then calls another routine.
- `update_entity_range_and_sync_indices_2`: Calculates a new range for an entity by calling another routine with constant 244, updates the entity's index and range metadata, and then performs a conditional loop to synchronize indices based on the calculated range.
- `update_entity_range_and_sync_indices`: Updates an entity's index and range metadata by calling two routines with constant values 340 and 344, then calculates a new range based on a byte read from a table and performs a loop to synchronize indices through repeated calls to another routine.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_index_range`: Sets a value of 1 at offset 328 of a structure, then checks a table using an index derived from the structure's first long word.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `rotate_and_fetch_table_byte`: Rotates three long values within a structure, performs a comparison, and if the condition is met, calculates an index into a table using a value from the structure and a shifted register, fetches a byte from that table, and calls another routine with the byte in d1.
- `execute_conditional_echo_2`: Shifts a long value in d1 left by 2 bits, checks a long value at offset 4 plus the shifted d1 in a0, and if non-zero, loads 10 into d1, 352 into d0, loads a pointer from offset 224 of a2 into a4, and calls another routine before branching to another location.
- `execute_conditional_echo`: Checks a long value at offset 584 of a2, and if non-zero, calls a routine three times with different constant values in d0 and a4 before an indirect jump.

### LoadWB

- `run_command_line_as_process`: Allocates a context record, then either takes the current shell buffer or the command line, splits it into arguments at spaces and tabs, and calls library routines to run the command.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: XOR-decodes a global string with one key applied twice, allocates a 160-byte block, and uses icon, intuition, and workbench library calls to start a tool.
- `compare_null_terminated_strings`: Compares two null-terminated strings byte by byte and returns minus one when the first is lower, one when it is higher, and zero when they match.
- `build_linked_list_from_table`: Walks a table of pointer and value pairs, allocating a fixed-size node for each entry through a memory allocation call and storing the looked-up value in it.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_function_1`: Calls a function pointer retrieved from a global table to execute a library routine.
- `call_library_function_via_offset`: Fetches a function pointer from a global table using a specific offset and executes it.
- `execute_indirect_function_pointer_2`: Fetches a function pointer from a location relative to a global variable and executes it.
- `call_library_function_via_offset_2`: Fetches a function pointer from a global table using a specific offset and executes it.
- `call_offset_function_pointer`: Fetches a function pointer from a global table using a specific offset and executes it.
- `call_library_function`: Fetches a function pointer from an offset within a global structure and executes it.
- `call_library_function_2`: Fetches a function pointer from an offset within a library base address and executes it.
- `call_indirect_pointer`: Calls a routine through a pointer stored at an offset from a global variable.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_indirect_pointer_2`: Calls a routine through a pointer stored at a different offset from a global variable.
- `invoke_library_vector_624`: Calls a library function at a fixed offset from the base held in a global variable, with no arguments, and returns.
- `pad_matching_name_buffer`: Compares a global string with a fixed-position buffer and, if the global string matches its start, writes a dot and four spaces into the buffer at a fixed offset.
- `write_dot_and_spaces_suffix`: Writes a dot followed by four spaces into a buffer at a fixed offset.
- `match_global_prefix`: Compares a global string with the start of a buffer, stopping at the end of the global string or the first mismatch.
- `empty_routine_4`: The routine contains four instructions and performs no observable operation; it ends with a return.
- `call_reschedule_2`: Calls a function pointer retrieved from a global table to trigger a system reschedule.
- `call_dispatch_2`: Calls a function pointer retrieved from a global table to perform a dispatch operation.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Calls a function pointer retrieved from a global table to allocate memory.
- `call_other_routine_with_stack`: The routine calls another routine, passing the two incoming parameters and a pointer to a local stack slot.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_at_address`: This routine stores a byte from a register into the memory location pointed to by another register.

### Ram-Handler

- `execute_jump_table`: Calls a routine through a pointer found in a jump table and then executes an indirect jump.
- `copy_indexed_structure_fields`: Shifts a value in d4 left by 2, copies three longwords from a table into a structure at offsets 12, 20, and 24, then copies a longword from the table into offset 24 of the structure using a second shifted index, clears offsets 28 and 32 of the structure, and branches to another routine.
- `update_structure_loop`: Copies a value from a table into a structure field, performs arithmetic on a second field, and loops while a comparison between a structure field and another field remains unequal.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `update_indexed_value`: Copies a longword from offset 24 of a structure into d1, shifts it left by 2, adds a longword from a table at that index and the value at offset 4 of a0 to d2, increments d2, subtracts 8 from d2, and stores d2 at offset 36 of the structure.
- `copy_indexed_data`: Copies a longword from a structure to a table at an offset determined by a shifted value, calculates a new value using a subtraction and addition, and stores it in another table location.
- `calculate_and_store_offsets`: Stores two calculated values into a structure at offsets 16 and 52, calls another routine with a constant in d0, and then stores the result of that routine into offset 88 of the structure.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `execute_dual_calls`: Loads values from offsets 82, 4, and 88 of a1 into d3, d2, and d1, sets d0 to 124, loads a pointer into a4, and calls another routine.
- `call_and_modify_field`: Copies a longword from offset 640 of a2 into offset 100 of a1, then loads values from offsets 16, 12, and 92 of a1 into d3, d2, and d1 respectively.
- `compare_and_modify_flags`: Compares two structure fields, calls a routine if they are equal, and performs bitwise operations to update a field at offset 108 based on the results of several conditional checks and routine calls.
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 253 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `perform_conditional_calls`: Loads the longword at offset 16 of a1 into d1, sets d0 to 124, loads a pointer into a4, and calls another routine.
- `compare_and_call_routine`: Compares the longword at offset 92 of a1 with the longword at offset 100 of a1; if they are not equal, it branches to another routine.
- `update_structure_from_table`: Calls another routine and then performs a series of longword transfers between a table pointed to by a0 and a structure pointed to by a1.
- `process_complex_state`: Performs multiple routine calls to update various structure fields, checks specific bit patterns in a table, and modifies a global value at offset 616 based on the results of indexed table lookups and arithmetic.
- `update_byte_from_table`: Copies a longword from a table to a structure field, reads a byte from another table using a shifted index, and stores that byte into offset 8 of the structure.
- `frag_moveq_movea_jsr_move_tst_bne_jmp`: Short code fragment that loads 12 into d1, then loads 36 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies 221 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `manage_extended_data`: Executes a sequence of routine calls to update structure fields, performs table lookups to check specific byte values, and modifies indexed table entries based on several conditional branches and arithmetic results.
- `transfer_indexed_value`: Copies a value from a table to a structure field, calls a routine with a constant in d0, and then stores the returned value into offset 8 of the structure.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `synchronize_multiple_tables`: Calls a routine to load a value, performs multiple conditional checks against table entries, and updates various structure fields and global values through a series of indexed lookups and routine calls.
- `call_with_offset_pointer`: Moves values between registers, calculates an address by adding a constant to a pointer and shifting it, calls a routine using a pointer from a global structure, and then loads a value from the structure into d1.

### Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:Apc-Trainer

- `set_background_color_entry`: Writes to the background colour register and calls four routines.
- `store_low_byte_and_halve`: Stores the low byte of a value read from memory into a destination word, then returns the value shifted right by one with its top bit set.
- `shift_bits_from_stream`: Shifts a bit buffer right one bit per iteration for a count, refilling the buffer through a routine whenever it becomes zero.

### ramdrive.device

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_beq_movea_lea_move_jsr_movem_rts`: Short code fragment that branches if the last result was zero, then copies the top of the stack to a0, then loads the address of a location in the code into a1, then copies d2 to the memory at an offset from a1, then calls another routine, then restores saved registers from the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `find_device_entry_by_name`: Looks up a device entry in a linked list by comparing a name string, then copies the matched entry's name and up to sixteen longword fields into shared storage.
- `copy_device_entry_fields`: Copies a name string from a record into a shared buffer, then copies up to sixteen longwords from the record's list into a second buffer.
- `allocate_ramdisk_buffers`: Copies a block of longwords, computes the disk size from block bounds, allocates a memory buffer for it and stores pointers to it, clearing them when allocation fails.
- `initialize_ramdrive_device`: Initializes a device structure by storing pointers to internal buffers and control fields, then links it into a global list.
- `repeat_library_vector_call_twice`: Calls a library function at a fixed offset from a base register twice, then returns zero.
- `disable_interrupts_and_find_entry`: Writes the interrupt-enable clear mask, increments a nesting counter and walks a linked list until it reaches an entry that meets its condition.
- `release_interrupt_nesting`: Decrements a nesting counter and re-enables interrupts with the enable mask when it reaches zero; a routine is called first when a flag is set.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_interrupt_nesting`: Decrements a nesting counter and, when it drops below one, writes the enable mask to the interrupt register to re-enable interrupts.
- `store_value_in_device_field`: Stores its argument into a fixed field of the structure in the address register and returns zero.
- `process_device_message`: Saves a2 and a6, loads the library base into a6, and calls the initialization routine.
- `return_error_code_minus_three`: Returns the constant minus three as an error result.
- `jump_to_tiny_moveq_rts_2`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `jump_to_tiny_moveq_rts_2_2`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `jump_to_tiny_moveq_rts_2_3`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `jump_to_tiny_moveq_rts_2_4`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `jump_to_tiny_moveq_rts_2_5`: Jump stub: passes control straight on to tiny_moveq_rts_2.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 253 into d0, then returns.
- `frag_moveq_move_rts`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a1, then loads 0 into d0, then returns.
- `frag_move_bne_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then branches if the last result was not zero, then loads 0 into d0, then copies d0 to the memory at an offset from a1, then returns.
- `increment_counter_and_load_pointers`: Increments a 16-bit word at offset 34 of a structure pointed to by a value at offset 20 of a1.
- `frag_subq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then loads 29 into d0, then returns.
- `copy_ramdrive_buffer`: Checks a bit in a structure, increments a 16-bit counter at offset 34 of a second structure, and performs a block copy of data from one memory location to another using a loop.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 28 into d0, then returns.
- `frag_movea_addq_bra`: Short code fragment that copies a fixed memory address to a0, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `process_request_queue_entry`: Increments an activity counter, decrements a countdown field in the request and, when it goes negative with a link present, processes the request through routine calls.
- `unlink_device_unit`: Copies a field to the output pointer, removes the given unit from a singly linked list of units, then calls a library function.
- `terminate_string_with_colon`: Copies a longword from the entry pointed to by a3 into the location pointed to by a1, then stores the result of calling a library function at offset 554 of the library base in a6.

### mathtrans.library

- `return_empty_routine`: This routine is empty and performs no operations.
- `store_argument_in_global`: Stores its register input into a global variable and returns.
- `remove_node_and_release_block`: If the node's pending flag is clear, unlinks it from its list and calls a library release function, returning that result; otherwise marks the node pending and returns zero.
- `mark_node_pending_removal`: Sets a pending-removal bit in a node's flag byte and returns zero.
- `acquire_node_use`: Increments a node's use count unless it is pending removal, initialises its values on first use, and returns the node; returns minus one when it is pending removal.
- `return_minus_one_error`: Returns minus one as a fixed failure result.
- `decrement_counter_and_call`: Library code that decrements a 16-bit counter at offset 32 of the structure at a6, calls another routine if the counter reaches zero and bit 3 of the flag byte at offset 14 is set, and calls another routine with a global value when the counter is zero.
- `forward_to_math_routine`: Calls one math routine through a library vector and returns.
- `process_single_float_mantissa_loop`: Returns early for zero and forwards negative inputs to a routine; otherwise it runs a loop of twenty-three steps over a mantissa-sized value, the width of a single-precision fraction.
- `adjust_bitfield_value`: Library code that sets the bit selected by register D1 in D0, then repeatedly shifts a running difference with a doubling accumulator until a termination condition is met.
- `adjust_status_word_flags`: Calls a library routine and adjusts its status word by clearing one flag bit and setting another, then returns the result.
- `call_jump_table_entries`: Calls a series of function pointers located at fixed offsets from a register-derived base in an alternating pattern, then calls a third entry once and calls the second entry once more.
- `check_operand_flags_and_dispatch`: Calls two library routines that set comparison flags and, when both flags match the expected pattern, calls a further routine and returns its result.
- `check_second_flags_and_dispatch`: Calls two library routines that set comparison flags and, when both flags match the expected pattern, calls a further routine and returns its result, using the second flag variable.
- `finish_math_operation_with_flags`: Calls a library routine to test flags, conditionally calls two more routines, then checks an operand value before returning a result.
- `dispatch_by_sign_and_zero`: Chooses between library routine sequences based on whether an operand is zero and on its sign, then returns the routine result.
- `dispatch_by_sign_then_finish`: Chooses a library routine sequence from the sign and zero state of an operand, calls the chosen sequence, then calls a finishing routine and returns its result.
- `finish_math_result_clear_flags`: Calls a library routine, then returns its result with two status bits cleared.
- `finish_math_result_twice`: Calls the same library routine twice, then returns its result with two status bits cleared.
- `mask_return_value`: The library code calls a function through a pointer stored in a global variable twice, then calls another routine and returns its result with certain bits cleared.
- `execute_indirect_function_2`: Fetches a function pointer from a global table and executes it.
- `call_library_vector_528`: Library stub: loads a library base from a global variable and calls the library function at offset minus 528 of that base, returning its result to the caller.
- `execute_indirect_function_3`: Fetches a function pointer from a location calculated by adding an offset to a global variable and then calls that function.
- `clamp_operand_exponent_range`: Clears the sign bit of an operand and, when its exponent-like byte is above a bound, sets a flag and calls a routine.
- `shift_subtract_quotient_loop`: Shifts an operand by a masked count and subtracts shifted values in a loop limited to twenty-four steps, building a quotient.
- `execute_loop_with_branching`: The library code executes a loop that performs bit-shifting and decrementing, potentially calling other routines if a counter reaches a certain value.
- `classify_byte_operand_range`: Tests a byte operand against doubled-value bounds, returns early outside the top range, otherwise calls three routines and masks the low byte of the operand.
- `classify_signed_byte_band`: Returns early for a signed byte outside a band, otherwise tests its doubled value against bounds and calls routines.
- `classify_negative_byte_bound`: Tests a signed byte against doubled-value bounds, returns early outside the range and otherwise calls routines for the band.
- `classify_unsigned_byte_bound`: Returns early for an unsigned byte below a bound, otherwise tests its doubled value against an upper limit and calls routines.
- `classify_signed_byte_with_calls`: Returns early for a byte outside the sign-dependent band, otherwise tests its doubled value and calls routines for the matching range.
- `normalize_byte_operand_flags`: Calls three routines, then masks the operand's low byte and sets its sign flag from the result of a routine call.
- `compute_scaled_remainder_loop`: Adjusts a sum by a shifted divisor in a loop controlled by a signed count, then returns the adjusted value.
- `select_fixed_constant_by_sign`: Selects one of two large fixed-point constants according to the sign of its operand, adds a scaled operand and runs a shift loop over the result.
- `accumulate_fixed_point_terms`: Loops over a table of terms, accumulating scaled sums into three accumulators and calling routines for each step.
- `stub_empty_return`: Does nothing and returns; it is an empty stub with no observable operation.
- `stub_bad_instruction_data_2`: Decoded from data rather than real code: it makes a self-call to its own entry point with no condition, so it is not a working routine.
- `chain_two_routine_calls`: Calls two routines in sequence without any logic of its own.
- `convert_integer_to_float_format`: Converts a signed integer to the packed float form by normalising its magnitude through shifts and selecting an exponent code from its sign.
- `normalize_mantissa_by_doubling`: Returns early when its exponent-like byte is at its limit, otherwise normalises the mantissa by repeated doubling and records the result.
- `return_without_effect`: Library code calls a routine and then calls it again if a certain condition is met.
- `call_other_routine_conditionally`: Library code invokes another routine and then, based on a boolean flag that remains false, invokes three additional routines in sequence.
- `call_routines_with_incremented_count`: When its input is nonzero and no overflow occurs, calls two routines with the count incremented by one and then a third routine.
- `empty_routine_5`: This library code routine is empty.
- `return_from_subroutine_2`: This is an empty routine that performs no operations before returning.
- `return_from_subroutine_3`: This library routine performs a sequence of instructions that results in an immediate return to the caller.
- `empty_stub_2`: The library code contains five instructions and performs no observable work; it ends immediately.
- `empty_routine_6`: The library code consists of four 68000 instructions and performs no observable work, immediately returning to its caller.
- `pack_float_with_shift`: Returns for zero input, otherwise computes a shift from the low exponent byte, shifts the mantissa and stores a packed word in the result, calling routines along the way.
- `run_four_routine_sequence`: Calls four routines in sequence without any logic of its own.
- `sum_alternating_table_entries`: Walks a table, adding each entry while the accumulator is negative and subtracting it otherwise, until the count runs out.
- `accumulate_table_with_subtraction`: Walks a table, adding and subtracting entries according to the sign of a running accumulator, and returns when the table is exhausted.
- `dispatch_operand_sign_routines`: Tests a byte operand for zero and sign, calls routines accordingly, then returns.
- `return_from_subroutine_5`: This routine performs a single instruction to return control to the caller.
- `pack_operand_after_routines`: Calls four routines, then when a flag is set shifts a mantissa-sized value over a loop to pack the result.
- `complex_loop_with_branching`: The library code executes a loop involving bit-shifting and conditional jumps, potentially calling other routines and performing arithmetic on a value.
- `call_routine_three_times`: Calls the same routine three times in succession, then returns.
- `classify_operand_sign_and_range`: Calls routines depending on the sign of a byte operand and, for a nonzero value in range, calls further routines and sets a flag.
- `normalize_operand_after_calls`: Calls two routines, returns if the operand is zero, otherwise calls a routine and computes a shift from the exponent byte to normalise the operand.
- `empty_library_stub`: The library code contains no instructions and performs no operation.
- `return_immediately_2`: Library code that performs no operations and returns to the caller.
- `return_immediately`: This routine is empty and performs no operations before returning to its caller.
- `execute_short_routine`: Library code executes a short sequence of instructions and calls another routine.
- `return_from_subroutine_4`: The routine is empty and performs no operations before returning.
- `execute_intermediate_routine`: Library code executes a sequence of five instructions and calls another routine.
- `execute_minimal_routine`: Library code executes a two-instruction sequence and calls another routine.
- `call_pointer_and_return_input`: Calls the routine whose address is in the address register and returns the value that was in the data register on entry.
- `call_indirect_return_d0`: The library code receives a function pointer in A0 and a value in D0, calls the routine pointed to, and then returns the value that was in D0 on entry.
- `call_routine_and_return_input`: Calls one routine, then returns the value that was in the data register on entry.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_9`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `call_pointer_and_return_input_2`: This library code calls the routine whose address is in the address register and returns the value that was in the data register on entry.
- `execute_indirect_call`: Calls a routine via a pointer stored in a data structure and returns the resulting value in a data register.
- `pass_through_register_value`: This routine calls another routine and returns the original value held in a data register.
- `pass_through_register_value_2`: This routine acts as a transparent wrapper that immediately calls another routine and returns the original input value held in a data register.
- `classify_negative_byte`: Library code calls a routine via a pointer and then tests a signed byte against doubled-value bounds.
- `classify_signed_band`: Library code calls a routine via a pointer and then performs a signed byte band classification.
- `call_routine_then_store_value`: Calls a routine, then stores the data register's longword into the memory address held in the second data register.
- `call_routine_sequence`: Library code calls a routine via a pointer and then executes three subsequent routines if a flag is clear.
- `search_pattern_in_text`: Library code calls a routine via a pointer and then searches for a pattern within a text string.
- `call_routines_incremented`: Library code calls a routine via a pointer and then calls two routines with an incremented count followed by a third routine.
- `pack_float_value`: Library code calls a routine via a pointer and then computes a packed word from a floating point value using a shift.
- `read_single_character_2`: Library code calls a routine via a pointer and then attempts to read a single character into a stack buffer.
- `call_routine_thrice`: Library code calls a routine via a pointer and then calls that same routine three times in succession.
- `call_indirect_and_return_d0`: The library routine calls a function via a pointer in a register and returns the value that was in a data register.
- `forward_call_with_stack`: Library code calls a routine via a pointer and then performs a call using two parameters and a stack argument slot.
- `call_and_return_register`: This library code calls a routine through a pointer and returns the value that was in the data register upon entry.
- `call_indirect_with_offset_and_return_d0`: The library routine calls a routine at an address calculated by adding an offset to a pointer stored in a global variable and returns the value in a data register.
- `execute_indirect_offset_call`: Calls another routine by adding a negative offset to a pointer retrieved from a global variable.
- `execute_callback_and_concatenate`: Invokes a routine via a pointer retrieved from a global variable and returns the concatenation of the resulting data registers.
- `invoke_callback_and_concatenate`: Library code invokes another routine via a pointer stored in a global variable and returns the concatenation of two 32-bit values.
- `call_indirect_and_return`: Library code calls a routine at an address calculated by adding an offset to a pointer stored in a global variable and returns a 32-bit value.
- `call_indirect_with_offset_2`: Library code executes a routine at an address derived from a global pointer and an offset, returning a 32-bit value.
- `invoke_callback_and_concatenate_alt`: Library code performs an indirect call using a global pointer and returns the combined result of two 32-bit registers.
- `invoke_callback_and_concatenate_v2`: Library code calls a subroutine through a pointer in a global variable and returns the concatenation of two 32-bit values.
- `invoke_callback_and_concatenate_v3`: Library code executes a routine via a pointer stored in a global variable and returns the concatenation of two 32-bit values.
- `invoke_callback_and_return_concat`: Library code invokes another routine via a pointer stored in a global variable and then returns the concatenation of the two input values.
- `call_indirect_with_offset`: The library code calls a routine at an address calculated by adding an offset in A0 to a pointer stored in a global variable, then returns the value in D0.
- `normalize_fixed_point_value`: The library code normalizes a signed 32-bit fixed-point value in D6 by swapping its high and low words, adjusting a shift count based on sign and magnitude, then left-shifting the value while decrementing the count until the count reaches zero or the value overflows, returning early on overflow.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### icon.library

- `return_error_code`: Library code that returns a constant value.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `update_icon_state`: This library code checks a value in a structure; if zero, it manipulates a linked list of pointers, otherwise it sets a specific bit in a byte.
- `set_bit_in_byte`: Library code that sets a specific bit in a byte at an offset from a base pointer and returns zero.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `update_library_state`: This library code copies two 32-bit values from a table into global variables, or calls a routine and updates globals if the return value is non-zero.
- `copy_two_pointers_from_table`: This library routine copies two 32-bit values from an address derived from a register into two global variables.
- `empty_routine`: Library code that is empty.
- `return_from_library_call`: This routine performs a simple return to the caller.
- `call_library_handler`: Library code that simply calls another routine and then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls copy_icon_data_to_stack, then loads the address of the memory at an offset from a7 into a7, then returns.
- `trigger_icon_resource_update`: This library routine serves as a wrapper that invokes a single function to update icon resource pointers and then returns.
- `call_icon_data_copy`: This library routine unconditionally calls a helper routine to copy icon data to the stack and then returns.
- `call_library_handler_2`: This library routine simply calls another routine and then returns.
- `increment_and_call_handler`: This library routine increments a parameter and calls another routine with the updated value before returning.
- `call_conditional_callbacks`: This library routine calls another routine and then executes a series of conditional callbacks based on the results of that call.
- `call_icon_init_routine`: This library routine invokes a single initialization function to set up icon data structures and then returns.
- `call_library_handler_3`: This library routine calls another routine and then returns.
- `invoke_handler_pointer`: This library routine retrieves a function pointer from a data structure and executes it.
- `call_other_routine_2`: This routine calls another routine and then returns.
- `call_search_string_offset`: This routine calls another routine and then returns.
- `call_numeric_parser`: This library routine calls another routine and then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `execute_nested_calls`: Library code that performs a series of conditional calls to other routines based on returned values and modifies a local variable before returning.
- `update_icon_structure`: This library routine calls several subroutines to process data, copies ten longwords from a structure to the stack, and updates various fields within a structure based on the results.
- `copy_data_to_structure`: This library code copies a block of eleven words from one location to another and then performs several individual word transfers into a structure.
- `return_zero_stub_2`: The routine is an empty stub that immediately returns the constant zero.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `update_icon_resource_pointers`: Updates an icon structure by allocating and assigning new memory buffers for its image data, color palettes, or attribute lists.
- `update_icon_attribute_list`: Iterates through a linked list of icon attributes to update specific structure offsets based on returned values from a callback routine.
- `update_linked_list_nodes`: Library code that iterates through a linked list, calling a function pointer to update specific offsets within a structure based on the returned values.
- `execute_library_commands`: The library code executes a series of function calls from a list, updating a pointer and a value in a structure based on the results.
- `call_and_return_zero`: This library code calls another routine and then returns the constant zero.
- `empty_routine_2`: The routine contains four instructions and performs no observable work; it ends immediately with a return.
- `process_icon_metadata_structures_2`: Iterates through nested icon metadata structures, including single pointers and null-terminated tables of pointers, to update or validate their contents.
- `process_icon_metadata_structures`: Iterates through a series of nested icon metadata structures, including single pointers and null-terminated tables of pointers.
- `traverse_icon_structures`: Library code that recursively processes a linked list and a null-terminated table of pointers, invoking a callback for each entry.
- `process_icon_table`: This library routine walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `traverse_linked_list_2`: The library code traverses a linked list structure by following pointers stored at an offset from the current node.
- `iterate_linked_list_nodes`: The library code traverses a linked list structure by following pointers stored at an offset from the current node.
- `increment_param_and_recurse`: Library code that calls another routine with the same first argument and the second argument increased by a constant, then returns.
- `execute_conditional_callbacks`: Library code that performs a check and executes a series of function calls with varying parameters based on the results of previous calls.
- `clear_index_and_update_table`: Returns zero and then decrements a counter through a pointer before using that counter as an index to store two 32-bit values into a table.
- `return_zero_2`: The library code returns zero.
- `decrement_counter_and_store_pair_2`: The library code decrements a short counter through a pointer, then uses the counter value as an index into a table to store two 32-bit values.
- `decrement_counter_and_store_pair`: The library code decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `execute_library_logic`: This library routine performs a series of conditional calls and data processing steps involving multiple subroutines and returns a value derived from one of the calls.
- `call_library_routine_and_return_zero_2`: This library routine calls another routine and then returns zero.
- `call_library_routine_and_return_zero`: Library code that calls another routine and then returns zero.
- `incremental_recursive_call`: Library code that performs a recursive call with an incremented parameter until the callee stops the recursion.
- `find_string_assignment`: This library code iterates through a list of pointers to find a specific character within a string and returns a pointer to the character following an equals sign.
- `find_character_match`: This library routine compares sequences of bytes to find the position of a specific character.
- `find_equality_delimiter`: Library code that iterates through a list of pointers to find a specific character within a string.
- `search_string_offset`: This library code searches for a specific offset within a string and performs a comparison.
- `search_string_for_offset`: Library code that searches through a string to determine if a specific offset exists within the sequence.
- `search_linked_list`: As library code, this routine performs a search through a linked structure using arithmetic and conditional checks to find a specific element or return a status.
- `execute_loop_logic`: The library code performs a loop involving arithmetic operations and conditional calls to other routines.
- `verify_string_offset`: This library code searches through a string to determine if a specific offset exists within the sequence and returns a boolean result.
- `parse_numeric_string_3`: This library routine parses a string to extract a numeric value, performing memory comparisons and string manipulations before storing the result in a structure.
- `parse_numeric_string_2`: This library code converts a sequence of characters into a numeric value.
- `convert_numeric_string`: This library code converts a string of characters into a numeric value and performs a memory comparison.
- `parse_numeric_string`: Library code that converts a string of characters into a numeric value and performs a memory comparison.
- `offset_input_value`: The library code subtracts a constant from an input value if it falls within a specific range, otherwise returning negative one.
- `return_negative_one`: The library code returns a value representing negative one.
- `perform_32bit_math`: The library code performs complex 32-bit arithmetic involving bit rotation and division based on the input values.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `recursive_call`: The routine calls itself and then returns.
- `call_helper_return_register_2`: Pushes a data register onto the stack, shifts two data registers for a helper, calls that helper, moves the helper's result into a data register, restores the saved register, and returns.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_at_pointer`: Library code that stores a byte from a register into a memory location pointed to by a register.
- `call_indirect_pointer_3`: The library code calls a function pointer retrieved from an offset within a global variable.
- `invoke_indirect_function`: This library code retrieves a function pointer from a memory location and executes it.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `reschedule_library_call`: This library code calls a function and, if the result is non-zero, writes a constant to a memory location and triggers a system reschedule.
- `return_zero_stub`: Library code that returns the constant zero.
- `validate_parameter_match`: Library code that calls another routine and returns zero if the result does not match a passed parameter, otherwise returning the result.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `validate_library_return`: This library code calls another routine and returns zero if the returned value does not match a provided parameter.
- `return_void_stub`: Library code that performs no work and returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `find_character_in_string`: The library code searches for a specific character within a null-terminated string and returns a pointer to its location.
- `return_zero_3`: This library routine is empty and simply returns zero to the caller.
- `copy_c_string`: The library code copies bytes from a source pointer to a destination pointer until a zero byte is encountered, advancing both pointers each iteration.
- `copy_string_data`: The library code copies bytes from a source pointer to a destination pointer until a zero byte is encountered.
- `compare_memory_blocks`: Library code that compares two sequences of bytes and returns one if they match or zero if they do not.
- `return_one`: The library code returns one.
- `decrement_and_skip_string`: As library code, this routine iterates through a null-terminated string while decrementing a counter until the string ends or the counter reaches zero.
- `call_and_return`: Library code that calls another routine and then returns.
- `copy_and_terminate_string`: The library code copies a sequence of bytes from one location to another and then appends a null terminator.
- `empty_routine_3`: This library routine is empty.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `traverse_icon_list_recursively`: Recursively traverses a linked list structure by following pointers.
- `iterate_list_until_zero`: This library routine repeatedly calls another routine in a loop, traversing a structure through a pointer until a zero value is encountered.
- `return_zero`: This library routine performs no operations and returns zero to the caller.
- `calculate_complex_product`: This library code performs a series of nested function calls and multiplications to compute a value and store it in a structure.
- `return_negative_one_stub`: Library code that returns a value of all bits set.
- `validate_linked_list_nodes`: This library routine iterates through a linked list by repeatedly calling a function pointer and validating the returned values against specific offsets in a data structure.
- `traverse_linked_list`: This library code iterates through a list of pointers, performing checks and updating values in a loop until a condition is met or an error occurs.
- `validate_and_update_linked_list_node`: Iterates through a linked list by repeatedly calling a function pointer and validating the returned values against specific offsets in a data structure.
- `return_all_ones`: This routine returns a value consisting of all bits set to one.

### diskfont.library

- `dispatch_font_handle`: Library code that calls a function via a table offset and stores a value into a structure if the call succeeds.
- `check_and_set_font_handle`: As library code, this routine calls a function via a table entry using the library base, stores an argument into an offset within the returned handle if successful, and then calls another routine via a table entry.
- `release_library_resources_2`: Library code that calls two different routines to close a library and free memory.
- `release_library_resources`: This library code calls two different routines to close a library and free memory.
- `reclaim_unused_font_memory`: Iterates through a linked list of font structures to identify and free those with a reference count of zero.
- `manage_font_memory`: This library routine checks specific conditions in a structure to either update a linked list and free memory or set a bit in a byte and return zero.
- `set_high_bit`: Library code that sets the most significant bit of a byte at a specific offset from a pointer.
- `return_from_subroutine`: This routine is empty and performs no operations before returning.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `decrement_and_dispatch`: Library code that decrements a short integer at an offset and, if the result is zero and a specific bit is set, calls a function pointer located at another offset.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `populate_font_metadata_table`: Iterates through a linked list of font data structures to extract character names and bitmap information.
- `populate_font_buffer_from_list`: Iterates through a linked list of data structures to calculate string lengths and copy character data into a destination buffer.
- `process_font_string_data`: Iterates through a linked list of data structures to parse strings and copy character data into a destination buffer.
- `parse_font_metadata_stream_2`: Iterates through a data stream to extract character metadata and bitmap information.
- `parse_font_data_stream_2`: Iterates through a font data stream to extract character metadata and bitmap data.
- `populate_font_glyph_table`: Iterates through a font data stream to extract character metadata and bitmap data.
- `parse_font_data_stream`: Iterates through a data stream to identify specific font character markers and metadata.
- `parse_font_metadata_stream`: Iterates through a data stream to extract character metadata and bitmap information.
- `return_zero_stub_3`: Library code that returns zero and performs no operations on registers, memory, or hardware.
- `calculate_font_similarity_score`: Calculates a weighted score by comparing bit patterns between two data structures.
- `calculate_weighted_font_index_2`: As library code, this routine performs a weighted summation by iterating through a table of values using a bitwise loop to compare bytes.
- `compute_weighted_font_index`: Performs a weighted summation by iterating through a table of values using a bitwise loop.
- `calculate_weighted_font_index`: Iterates through a table of values using a bitwise loop to perform a weighted summation or reduction.
- `return_constant_value`: As part of library code, this routine returns a constant value without using any arguments or registers.
- `select_optimal_font_glyph`: Iterates through a collection of font glyphs to identify the one with the highest priority value.
- `update_font_glyph_metadata`: Iterates through a font resource buffer to find the glyph with the highest priority and updates its internal metadata, including size and status flags.
- `reallocate_font_resource_buffer`: Iterates through a list of font entries to find the one with the highest priority and reallocates its memory buffer to a new size.
- `select_optimal_font_resource_2`: Iterates through a list of font resource entries to find the entry with the highest priority or size value.
- `search_font_resource_list`: Iterates through a list of font resource entries to identify the optimal resource based on priority or size.
- `select_optimal_font_resource`: Iterates through a list of font resource entries to find the one with the highest priority or size value.
- `cleanup_font_resources`: Releases allocated memory, closes open files, and closes font handles while clearing specific entries in a data structure.
- `parse_disk_font_data`: Iterates through a font data structure to extract character metrics and control bytes.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font by allocating memory, filling a header, and copying font metric and control bytes from an input source into the table.
- `dispatch_font_request`: As part of library code, this routine reads a pointer and an argument from the stack and passes them to another routine.
- `call_exec_forbid`: As part of library code, this routine calls a function through a pointer stored in a global variable.
- `execute_indirect_function`: Fetches a function pointer from a location calculated by an offset from a global variable and executes it.
- `execute_indirect_function_pointer`: Fetches a function pointer from a location offset from a global variable and executes it.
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
- `skip_string_terminator`: This library routine increments a pointer until it reaches a zero byte and then calls another routine.
- `skip_to_string_terminator_and_call`: The library routine increments a pointer until it reaches the terminating zero byte of a zero-terminated string and then calls another routine with the pointer to that terminator.
- `count_null_terminated_bytes_2`: The library routine increments a counter while advancing a pointer and reading bytes until a zero byte is encountered.
- `count_null_terminated_bytes`: As part of library code, this routine increments a counter while advancing a pointer and reading bytes until a zero byte is encountered, returning the final count.
- `compare_string_bytes_2`: This library routine compares two strings byte by byte to determine their lexicographical order.
- `compare_string_consecutive_bytes`: The library routine compares consecutive bytes in a string and returns a constant value based on whether the first byte is less than the second byte.
- `compare_string_bytes`: This library routine compares two strings byte by byte and returns a value based on their lexicographical order.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `find_byte_in_string_2`: This library routine searches for a specific byte within a zero-terminated string and returns a pointer to its location or zero if not found.
- `search_string_for_byte`: This library routine iterates through a string to find a matching byte and returns the pointer to that byte or zero.
- `find_byte_in_string`: The library routine searches for a specific byte within a string and returns a pointer to its location or zero if not found.
- `search_backward_for_byte_3`: This library routine searches backwards through memory starting from a specified offset to find the first occurrence of a specific byte.
- `search_backward_for_byte`: The library routine decrements a pointer to search backwards through memory for a specific byte and returns the pointer to that byte if found.
- `search_backward_for_byte_2`: This library routine decrements a pointer to search backwards through memory for a specific byte until a limit is reached.
- `search_specific_bytes`: Library code that searches backwards through memory for two specific byte values.
- `increment_returned_value`: This library routine returns the value passed in D0 incremented by one.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.
- `call_other_routine`: The routine calls another routine and then returns.
- `call_another_routine`: This library code acts as a thin wrapper which immediately invokes another routine and then returns without performing any additional operations.

### Defender (1994)(Ratsoft)[t +10 Apocalypse].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
