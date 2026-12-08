# Game 830 (populous (1989)(electronic arts)[m dave soft]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00830). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901184 top-level bytes in 34 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 356 raw-word lines |
| Functions named and described | pass, 637 of 637 named (0 author symbols), 637 of 637 described (141 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1218 of 1218 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 20344 of 21140 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 619427 |
| code | 69536 |
| data | 172884 |
| padding | 9641 |
| unused | 29696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| endcli | 2 | 182 | 3 |
| loadwb | 12 | 536 | 30 |
| wait | 2 | 392 | 12 |
| Disk-Validator | 1 | 386 | 1 |
| Populous (1989)(Electronic Arts)[m Dave Soft].adf:populous | 3 | 4432 | 139 |
| Populous (1989)(Electronic Arts)[m Dave Soft].adf:populous.prg | 3 | 9671 | 95 |
| icon.library | 10 | 1424 | 113 |
| translator.library | 2 | 490 | 50 |
| info.library | 25 | 3000 | 181 |
| version.library | 2 | 41 | 7 |
| Populous (1989)(Electronic Arts)[m Dave Soft].adf:bootblock | 1 | 264 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- populous (1989)(electronic arts)[m dave soft]/Populous (1989)(Electronic Arts)[m Dave Soft].adf: file !ANC!ANC!ANC! (header 28080 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- populous (1989)(electronic arts)[m dave soft]/Populous (1989)(Electronic Arts)[m Dave Soft].adf: blocks 989-1043 (bytes 506368-534528) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.14)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `disable_audio_dma_and_clear_flag` (populous): Loads the base of the sound state area into a3, clears the byte at offset 766, then writes 15 to DMACON and 255 to ADKCON to disable audio DMA and clear interrupt control. Kind: disk hardware/sync check. Pass path: the branch following the call that does not lead to a crash or infinite loop (typically the instruction immediately following the call site).

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `return_d1_in_d0_then_branch`: Moves d1 into d0 as the return value and branches to another routine, so it returns the caller's d1 unchanged.

### endcli

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch`: Moves the longword in d1 into d0 and branches to another routine, so d0 carries d1 as the value passed onward.
- `allocate_and_initialize_buffers`: Sets bits in a word at the address in a2, then makes a series of calls through a5 to allocate or query buffers, storing returned pointers into fields at offsets 48 and 52 of the structure in a1.

### loadwb

- `loadwb_startup_and_command_parse`: Program entry that opens dos.library, allocates a task structure, parses the command line into argument pointers, opens the named file and starts the main routine.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: XOR-decodes a global string with one key applied twice, allocates a 160-byte block, and uses icon, intuition, and workbench library calls to start a tool.
- `compare_null_terminated_strings`: Compares two null-terminated strings byte by byte and returns minus one when the first is lower, one when it is higher, and zero when they match.
- `build_linked_list_from_table`: Walks a table of pointer and value pairs, allocating a fixed-size node for each entry through a memory allocation call and storing the looked-up value in it.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `check_workbench_version_string`: Compares the byte at offset 20 of the structure in a2 against the character '2', then compares the structure bytes against a version string; if the string ends, writes a dot and four spaces at offset 17 of a2.
- `write_dot_and_spaces_to_name`: Writes a dot followed by four space characters into bytes at offsets 17 through 21 of the structure pointed to by a2, then branches onward.
- `compare_name_against_version_string`: Loads a2 into a0 and a program-counter-relative string into a1, then compares bytes from a0 and a1 until a mismatch or the string terminator, branching accordingly.
- `jump_to_pc_relative_target_restore_a0_a1`: Loads a2 with a program-counter-relative address, pops a0 and a1 from the stack, pushes the value at address zero, then returns to the loaded target.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_function_with_three_stack_args`: Saves d2 and d3, loads two arguments from the stack, pushes a pointer to the third stack argument plus both arguments, calls a target, then cleans the stack and restores d2 and d3.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_to_a3_postincrement`: Writes the low byte of d0 to the memory pointed to by a3, then increments a3 by one and returns to the caller.

### wait

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch_into_wait`: Moves d1 into d0 and branches backward into the wait routine's code, transferring control rather than returning to the caller.
- `parse_structured_record_fields`: Clears three fields at offsets 208, 212 and 216 of the structure in a1, then calls a routine via an indirect pointer in a5 to obtain a data table in a0 and a record index in a1.
- `parse_digit_characters_into_value`: Reads byte entries from a table indexed through a0, validates each as an ASCII digit between 48 and 57, converts it by subtracting 48, and accumulates the result into a field at offset 216 of the structure in a1.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_fragment_grid_bounds`: Reads the value at offset 216 of the structure in a1, halves it, and calls two library routines (at offsets 18 and 16 from a5) with constants 30 and 60 to compute grid dimensions.
- `initialize_fragment_entry`: Reads a pointer from a table indexed by the structure's first field into offset 220, clears offsets 224 and 228, then calls a routine with function code 244 and stores the result at offset 232.
- `validate_digit_pair_at_cursor`: Reads two bytes from a data table indexed by a cursor value stored at offset 220 of the structure in a1, checks that both are ASCII digits (between 48 and 57), and if either is not a digit calls a handler routine via a function pointer with command code 3 and advances the cursor by one.
- `parse_fragment_coordinates`: Reads four BCD-encoded bytes from a data table indexed by a counter at offset 220 of the structure in a1, converts each by subtracting 48, and stores them as coordinates at offsets 236, 224, 228, and 212.
- `iterate_rows_with_display_calls`: Sets a row limit to 60 and a column counter starting at 1, then loops calling two routines via a5 pointer for each column up to the limit.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Disk-Validator

- `disk_validator_entry_setup`: Program entry that writes a version digit into a buffer, clears a board row, and calls library routines through a5 to set up the disk validator display.

### Populous (1989)(Electronic Arts)[m Dave Soft].adf:populous

- `jump_to_main_startup`: Single jump instruction that transfers execution to the main startup code located further ahead in the program.
- `initialize_demo_resources`: The routine stores handles obtained from library calls into global variables and initializes several fields of a structure using values derived from a register.
- `call_first_io_request_handler`: Opens a stack frame, loads the global IO pointer from a4-relative memory, pushes the longword at offset 38 of that structure and calls the handler, then discards the argument and returns.
- `manage_interrupt_flag`: This routine performs several indirect calls through a global variable table with constant arguments and writes a constant to a global variable.
- `initialize_process_structure`: Library code that loads data from a global variable, calls library routines to create a process and load a segment, writes several fields into a structure, and starts the process.
- `setup_memory_table`: Library code that allocates a block, stores the address in a global variable, fills an array with incremental offsets, calls another routine, and copies values between global variables.
- `set_sound_mode_399_and_call`: Stores the word value 399 at offset -32196 from a4 and then calls the routine at pc-relative offset 53ee before returning.
- `free_pointer_table_buffer`: Pushes the longword pointer stored at offset -32116 from a4 and the size 1152, calls the memory free routine, then cleans the stack and returns.
- `close_two_audio_channels`: Pushes two audio channel pointers from offsets in a4 onto the stack and calls the close routine for each, then returns.
- `set_audio_channel_volume`: Reads a 16-bit volume argument from the stack, sign-extends it to a long, and passes it with an audio channel pointer from a4 to a setup routine.
- `invoke_audio_update`: Sets up a stack frame and calls the audio update routine at a fixed relative address, then releases the frame and returns.
- `wait_for_bit_and_call`: The routine stores a parameter into a global variable and loops until a bit in the global variable is set, combining values from the parameter and the global variable.
- `swap_two_globals_and_call_compare`: Swaps the two longwords at a4-relative offsets, then pushes minus one and both swapped values on the stack and calls the routine at 776 before restoring the stack.
- `initialize_graphics_resources`: The routine stores values obtained from other routines into fields of a structure, checks return values and conditionally calls another routine.
- `wait_for_menu_choice_then_show_error`: Calls the menu selection routine repeatedly until it returns 1, 2 or 3, then displays a message using the string and file pointers from the a4 base and returns.
- `load_pic_and_wait_sync`: It then sets a global flag based on comparisons of global shorts and returns the flag.
- `initialize_game_state`: The routine installs two function pointers in a global table, writes three short constants into globals, clears a short array pointed to by a global until a zero terminator, then zero-initialises a 16-entry structure array by copying a short from another global array and setting fixed fields.
- `update_two_player_cursor_positions`: Decrements the two cursor height counters, redraws each cursor at its new row, and updates the score digits and animation frames for all sixteen player slots.
- `branch_to_earlier_code`: Unconditionally branches backward to an earlier address in the same routine; it is a single branch instruction with no other effect.
- `draw_and_animate_landscape_panel`: Draws the landscape panel rows and columns using the graphics routine, fills the height table with random values, and returns one when the game should continue.
- `fill_short_arrays_modulo`: This routine loops a number of times given by a parameter and stores computed short values into two arrays referenced via a pointer.
- `update_short_arrays`: The routine loops over a count derived from its argument, reads and updates two short arrays referenced via a global variable, and returns the first updated value.
- `process_demo_pic_sequence`: This routine performs a sequence of library and helper calls, conditionally processes input and updates tables using global variables, and manipulates several global flags and pointers.
- `initialize_dma_list_entries`: The routine initializes a DMA list structure in memory with constant words and copies data from parameters into the list using loops.
- `open_and_load_land_file`: Opens a file with mode 1005, loads 32000 bytes into the current land buffer, sets up the display, closes the file and returns zero, or minus one if opening failed.
- `load_font_land_and_sprite_files`: Opens and loads three files into memory buffers, copying data to the font, land and sprite areas, calling a display setup between the first and second loads, and closing each file.
- `conditional_load_with_params`: The routine calls another routine with a parameter and a constant, and if the result is non-zero it calls another routine with the result and the two parameters, then calls another routine with the result and a global variable, and finally calls another routine with the result.
- `rotate_and_combine_word_table`: The routine conditionally rotates a 16-bit word table by a nibble-derived amount and combines the rotated words with a destination word buffer using bitwise AND and OR. It iterates over a small fixed count, updating four interleaved word planes in the destination buffer with the rotated source words.
- `apply_rotated_mask_to_map_tiles`: The routine conditionally processes a block of map tiles using a mask table indexed by an input value.
- `call_blit_with_three_args`: Saves registers, loads a0, d0, d1 and d2 from the stack frame arguments, calls the blit routine, restores registers and returns.
- `apply_tile_mask_table`: The routine indexes a table with a global variable and a register value and uses the entry to mask and combine words at offsets derived from two registers.
- `reorder_struct_fields`: Iterates over a global variable table and reorders fields within each entry by copying and shifting words and bytes.
- `shift_byte_buffer`: Loops over a fixed-size byte buffer at a constant address and left-shifts each byte by three bits.
- `nested_tile_mask_loops`: The routine performs nested loops over a range of indices, calling another routine that indexes a table with a global variable and a register value and uses the entry to mask and combine words at offsets derived from it.
- `concatenate_registers`: The routine calls another routine and returns a 32-bit value formed by concatenating the contents of two data registers.
- `set_text_pointer_to_start`: Stores the address of the start of the text buffer into the global text cursor and returns to the caller.
- `initialize_buffer_from_string`: It updates a global pointer based on the string.
- `zero_filled_data_area`: This single zero word decodes as an empty instruction that does nothing; the bytes are zero-filled data referenced by address, not executable code.
- `populous_data_table_at_1fa2`: Bytes here are data words decoded as code, not executable instructions; other code refers to this table by address and it changes no registers.
- `populous_data_table_at_25e2`: This range holds data words that decode as no-op ori instructions; it is a table referenced by address, not working code.
- `branch_to_2c36_trampoline`: Executes a single unconditional branch instruction that transfers control forward to the code at the target address, touching no registers or memory.
- `zero_filled_data_word_at_2c2e`: A single zero word that decodes as ori.b #0,d0; it is zero-filled data referenced by address, not executable code.
- `zero_filled_data_word_at_2c32`: Another single zero word decoding as ori.b #0,d0; this is zero-filled data pointed to by other code, not a real routine.
- `initialize_populous_dispatch`: This routine opens libraries and files, allocates memory, and writes to hardware interrupt registers.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_a0_offset_byte_and_return`: Clears the byte at offset 916 from a0, then restores all registers from the stack, releases the a5 frame and returns.
- `initialize_dispatch_and_free`: The routine clears global flags, builds dispatch tables, writes constants to global variables, performs an indirect call, and returns a combined value from registers.
- `compare_d0_to_ten_then_branch`: Compares the low byte of d0 with ten; if not equal it branches ahead, otherwise it calls the setup routine and jumps to the clear-and-return code.
- `map_byte_one_to_zero_and_call`: Compares the low byte of d0 with 1; if equal, sets d0 to 0, calls the routine at 12188, then branches to 11724, otherwise branches to 11882.
- `map_byte_two_to_one_and_branch`: Compares the low byte of d0 with 2; if equal, sets d0 to 1 and branches to 11724, otherwise branches to 11898.
- `map_byte_three_to_two_and_branch`: Compares the low byte of d0 with 3; if equal, sets d0 to 2 and branches to 11724, otherwise branches to 11914.
- `check_d0_for_four_then_set_three`: Compares the low byte of d0 with 4; if not equal it branches away, otherwise it sets d0 to 3 and jumps to another routine.
- `branch_to_shared_return_path`: Unconditionally branches to the shared routine that clears a byte at offset 884 from a0 and returns.
- `vertical_blank_interrupt_handler`: Saves all registers, reads CIA and interrupt registers to test the vertical blank bit, acknowledges it, sets a flag, samples the parallel port bit into a variable and calls a subroutine before restoring registers.
- `level3_interrupt_return_stub`: Executes the 68000 rte instruction to return from an interrupt, restoring the saved status register and program counter from the supervisor stack.
- `init_interrupts`: Initializes interrupt handling by clearing a control register, setting an interrupt control byte, writing a routine address to a global location, enabling specific interrupts, and setting a byte in memory to ff.
- `handle_input_and_interrupts`: Reads interrupt status from hardware registers, clears specific interrupt bits, reads input data from memory, checks for certain bit conditions, and branches to other routines based on those conditions before returning.
- `update_flags_and_shift`: Stores a byte from a memory location, sets a flag bit, updates multiple memory locations with specific values, performs a bitwise rotation on the stored byte, and writes the result to another memory location.
- `zero_filled_data_area_2`: This single zero word decodes as ori.b with immediate zero to d0; the bytes are zero-filled data referenced by address, not executable code.
- `build_dispatch_tables`: The routine builds dispatch tables by reading values from a global variable area and writing computed pointers and constants into memory, then initializes additional tables and global variables.
- `disable_audio_dma_and_clear_flag`: Loads the base of the sound state area into a3, clears the byte at offset 766, then writes 15 to DMACON and 255 to ADKCON to disable audio DMA and clear interrupt control.
- `start_audio_channel_playback`: Checks the sound-enabled flag, selects channel 3, and if the channel is idle programs its AUD pointer and length registers from the sample descriptor before advancing the sequencer.
- `combine_word_planes`: Iterates over a block of words and combines each word with entries from a global table using bitwise AND, OR and NOT operations.
- `blit_masked_tile_rows_to_bitplanes_2`: Copies 160 words from a source buffer plus a mask table into four bitplane rows of a destination, combining each word with the mask and the source offset to update the screen.
- `store_stack_word_and_call`: Copies a 16-bit argument from the stack into a global variable, calls another routine, and returns the data and address registers exactly as that routine leaves them.
- `call_other_routine`: The routine calls another routine and then returns.
- `update_global_pseudorandom`: The routine updates a global variable with a linear congruential calculation and masks the result.
- `update_god_state_entry_2`: The routine checks a global variable and, if set, updates several global variables with scaled values derived from a global variable and a table, then calls another routine and updates a global variable based on a computed byte.
- `read_joy0dat_and_update_state`: The routine reads the mouse port movement from JOY0DAT, stores a byte from a global variable through a pointer and updates several global variables, then calls another routine.
- `install_vertical_blank_interrupt_vector`: Saves the current interrupt enable state and level 3 vector, then points the level 3 autovector at the game's handler and enables vertical blank and port interrupts.
- `disable_interrupts_restore_vector`: If the saved interrupt vector at absolute long 5494 is nonzero, disables all interrupts via INTENA, clears INTREQ, installs that vector at CPU vector 27, then re-enables interrupts with the saved mask from 5490 and clears the saved vector; returns the mask in d0.
- `zero_filled_data_area_3`: Three zero words that decode as ori.b #0,d0; this range is a zero-filled data area referenced by address, not executable code.
- `build_dma_list`: Initializes a DMA list structure in memory with constant words and copies data from parameters into the list using loops.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `set_copper_list_and_wait_vblank`: Stores the caller's return address at absolute address 1280, writes that address plus four to the COP1LCH copper pointer, then polls INTREQR bit 5 until the vertical blank interrupt flag is set.
- `acknowledge_vblank_interrupt`: Writes 32 to INTREQ to clear the vertical blank interrupt, then polls INTREQR bit 5 until that interrupt request flag becomes set again.
- `patch_dma_entry`: Searches a short array for a marker value and then copies a number of shorts from a source pointer into the array starting after the marker.
- `copy_sprite_frame_to_two_buffers`: Indexes a table by the first argument times 160, then copies 16 longwords from that entry into two destination buffers offset by 4 and 72 bytes, writing a leading 128 and trailing zero longwords.
- `initialize_struct_from_args_2`: The routine is 26 instructions long, is entered via a call and a pointer in data, is called by one unnamed routine, and calls a routine that clears two words in a structure pointed to by a1 and copies the high word of an argument and the low word of the same argument.
- `initialize_struct_from_args`: The routine clears two words in a structure pointed to by a1, then copies the high word of an argument and the low word of the same argument into four locations of a structure pointed to by a0.
- `update_byte_buffer_from_params`: The routine indexes a table with a parameter to obtain a byte buffer pointer, then writes several bytes into that buffer derived from the two parameters and a global variable, including conditional flag bits.
- `read_keyboard_serial`: Reads the CIAA serial data register, tracks key press and release state, and stores the decoded key code into two keyboard buffers when a new press is detected.
- `copy_8000_bytes_between_buffers`: Copies 8000 bytes from the source pointer at offset 8 of the frame to the destination pointer at offset 12, advancing both pointers, then restores a0-a1 and returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `decrement_nibble_counters`: The routine copies a block of words from a source pointer to a stack buffer and repeatedly decrements each nibble of the words until all nibbles are zero, waiting for a hardware register bit and calling another routine each iteration.
- `get_random_then_call_with_two_args`: Calls a routine that returns a value in d0, stores it in a local, then calls another routine with the two longword arguments from the frame and returns its result.
- `call_6ba2_then_optional_5420`: Pushes the longword argument from the stack frame, calls the routine at 6ba2, drops the argument, and if the global at a4 offset is nonzero calls the routine at 5420 before returning.
- `store_offset_and_extract_bits`: The routine calls another routine, adds a constant to the result and stores it into a global variable, then returns the high 15 bits of that stored value.
- `store_high_word_to_global`: The routine stores the high word of its parameter into a global variable and returns.
- `set_a4_to_upper_memory_limit`: Loads the immediate long value 32766 into address register a4 and returns to the caller.
- `initialize_window_resources`: The routine obtains a handle from another routine using a value from a global variable, stores it in a global variable and initializes several fields of the pointed structure, then sets up a table entry and calls other routines to process a resource.
- `copy_d0_to_d5`: Moves the long value in data register d0 into data register d5, then falls through into the following routine.
- `parse_quoted_tokens_into_string_array`: Allocates a buffer, copies a token string, splits it into whitespace-separated tokens honoring double quotes, allocates a pointer array and stores each token's address, returning via a4 globals.
- `load_immediate_7fff_into_d0`: Moves d0 to itself, loads the immediate value 32767 into d0, then branches away to another routine.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `bounded_strncpy_pad_nul`: Copies bytes from a1 to a0 until a zero byte or d1 count is reached, then fills the remaining count with zero bytes and returns a0 in d0.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `open_window_and_load_icon_resources`: Opens a window via library calls, loads icon data from the window's resource list, stores icon pointers and counts at offsets in a2, then closes the window.
- `copy_d0_to_d5_2`: Copies the longword in d0 into d5, then falls through into the following routine.
- `call_hook_then_dispatch_word_arg`: Opens an a5 frame, calls the function pointer stored at offset -3480 from a4 if nonzero, then pushes the word argument at 8(a5) and calls the next routine.
- `process_global_flags_and_cleanup`: The routine checks several global variables for non-zero and conditionally calls other routines or indirect functions obtained from a global variable.
- `pop_d4_unlink_and_return`: Pops d4 from the stack, releases the a5 frame and returns to the caller.
- `free_slot_by_index_with_bounds_check`: Looks up a six-byte slot by index, validates it against bounds, frees its pointer via a helper, clears the slot and returns zero or minus one on error.
- `jump_to_slot_free_entry`: Jumps directly to the slot-freeing routine, passing control without setting up a new stack frame.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_load_seg`: Wrapper that calls the dos library function LoadSeg and returns its result to the caller.
- `jump_via_a4_table_offset_1e`: Loads a pointer from the a4-relative table at offset minus three thousand four hundred eighteen, then jumps to the code pointer at offset minus thirty within that structure.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `jump_via_a4_table_offset_19e`: Loads a pointer from the a4-relative table at offset minus three thousand five hundred eighteen, then jumps to the code pointer at offset minus four hundred fourteen within that structure.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `jump_via_a4_table_offset_c6`: Loads a pointer from the a4-relative table at offset minus three thousand five hundred eighteen, then jumps to the code pointer at offset minus one hundred ninety-eight within that structure.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_294`: Loads a pointer from the a4-relative table at offset minus 294 and jumps through the entry at minus 294, transferring control indirectly.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_132`: Loads a pointer from the a4-relative table at offset minus 294 and jumps through the entry at minus 132, transferring control indirectly.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_210`: Loads a pointer from the a4-relative table at offset minus 294 and jumps through the entry at minus 210, transferring control indirectly.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `jump_to_6c9c_via_pc`: Performs an unconditional jump to the instruction at the given program counter offset, transferring control without saving a return address.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_366_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_300`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_78_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.

### Populous (1989)(Electronic Arts)[m Dave Soft].adf:populous.prg

- `save_registers_and_install_trap_handler`: Branches forward, then saves all registers to a buffer pointed to by a6, stores the stack pointer and a handler address, and executes an illegal instruction.
- `save_context_and_relocate_vectors`: Stores d0 and the user stack pointer, saves all registers into the a6 buffer, sets a new trap vector, then executes many no-ops.
- `relocate_overlay_blocks_by_offset`: Walks a table of block descriptors, adds a base offset to each stored pointer entry, then copies thirteen words from the routine area to the hardware register block.
- `apply_relocation_table_to_overlay`: Computes the overlay end from the size and base globals, then for each descriptor adds the relocated base to the indexed pointer entries in the target block.
- `branch_to_overlay_copy_tail`: Unconditionally branches forward to the tail of the overlay relocation code, skipping the descriptor loop and continuing at the copy stage.
- `index_pointer_table_by_d0`: Uses d0 as a count to walk a table of longword pointers starting at the address loaded relative to pc, advancing a0 by four bytes per entry, then returns the selected pointer in a0.
- `relocate_vector_table_and_jump`: Copies thirteen words from a pc-relative source into the vector area at a fixed low address, sets up stack and registers, then branches to the relocated code.
- `copy_words_then_clear_remainder_rte`: Copies longwords from a0 to a1 until a1 reaches a2, zero-fills up to a0, saves d0-d7 to low memory and returns from exception with rte.
- `populous_sprite_offset_table`: The bytes are data, not executable code: a table of small offset values decoded as ori.b instructions, referenced by a program counter relative address and used by two callers.
- `initialize_hardware_interrupts_and`: Writes immediate byte values into memory through an indexed address, then calls routines that set up hardware interrupt enable registers and open two serial communication units by building I/O request blocks with code pointers and buffers.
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
- `update_city_building_state`: Updates a city building entry (46-byte record indexed by a parameter) by checking population thresholds against nearby buildings, then writes a state type byte, encoded coordinate bytes derived from a target value split into 6-bit fields, and an active flag into the record.
- `frag_move_andi_lsr_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 255, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then copies 8 to d1, then shifts d0 right by d1, then copies d0 to a fixed memory address, then copies 0 to d0, then copies 10 to a fixed memory address, then returns.
- `initialize_dma_control_block_2`: The routine writes a fixed sequence of long words to a block pointed to by a0, then fills a short table with a repeating pattern derived from parameters.
- `initialize_dma_control_block`: The routine writes a fixed sequence of long words to a block pointed to by a0, then fills a short table with a repeating pattern derived from a1 and d1, and finally writes sentinel values and stores a constant into a global variable.
- `write_dma_control`: The routine writes to DMACON with bit 15 set to enable DMA channels and then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `wait_for_copper_interrupt`: The routine stores a parameter-derived value into a global variable and then loops, recombining the parameter and the global variable and masking the result, until the global variable has bit five set.
- `request_and_wait_interrupt_bit`: Writes the bit five value to the interrupt request register and polls the read-back register until that bit reads as set, then returns the masked bit.
- `copy_data_with_bounds_check`: Copies word values from one buffer to another while checking for a specific boundary condition, then fills the remaining space with a fixed value.
- `initialize_data_structure`: Copies 16 longwords from a source table to two destination locations with specific offsets, using a loop counter initialized from a parameter.
- `update_struct_from_args`: Initializes a structure by clearing two words, then copies parts of an argument value to specific offsets in the structure based on a parameter.
- `initialize_struct_from_args_3`: The routine clears two words in a structure pointed to by a1, then copies the high word of an argument and the low word of the same argument into four locations of a structure pointed to by a0.
- `copy_struct_fields_loop`: The routine computes source and destination pointers from parameters, then loops a number of times copying several fields from the source structure to the destination structure at fixed offsets, advancing both pointers each iteration.
- `update_byte_buffer`: Indexes a table with a parameter to obtain a buffer pointer, then writes several bytes into that buffer derived from parameters and a global variable, including conditional flag bits.
- `allocate_and_init_manx_runtime`: Allocates a runtime block, writes the MANX signature, sets up stack and heap fields, opens the runtime library and calls the exit handler.
- `parse_command_line`: The routine reads a command string from a global variable, allocates a temporary buffer and copies the string into it, then tokenises the buffer into words handling quoted strings and whitespace, storing the token pointers in a newly allocated table.
- `copy_string_with_limit_2`: The routine copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter in the third argument reaches -1.
- `copy_string_with_padding`: Copies bytes from a source buffer to a destination buffer up to a given count, stopping early if a null byte is encountered.
- `release_window_object`: The routine stores a window object reference in a global variable and then opens a window using the WINDOW text and icon.library.
- `release_all_window_resources`: Iterates over all entries in a table of six-byte records by calling another routine for each index, then frees the entire table via a memory-free helper.
- `free_single_table_entry`: Computes a pointer into a table of six-byte entries from an index argument and a base pointer in a global variable, then validates the index against bounds.
- `call_library_vector_36_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_30_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_60_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `frag_jmp_move_movea`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `call_library_vector_108_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_414_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_198_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_210_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_552_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_378_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_384_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.

### icon.library

- `icon_library_return_minus_one`: Library code that loads the value minus one into d0 and returns immediately, giving the caller a failure or sentinel result.
- `icon_library_open_increment_and_clear_bit`: Library code that increments the word at offset 32 of the library base in a6, clears bit 3 of the byte at offset 14, and returns the base in d0.
- `decrement_open_count_and_close_if_zero`: Decrements the word at offset 32 of the library base in a6; if it reaches zero and bit 3 of the byte at offset 14 is set, calls the close routine at offset 256, then returns zero in d0.
- `close_library_and_unlink_from_list`: If the word at offset 32 of the a6 base is zero, unlinks the library node from its list, calls the expunge vector at offset 34 with d0 set from offsets 16 and 18, and returns the saved value.
- `set_close_flag_and_return_zero`: Sets bit 3 of the byte at offset 14 of the library base in a6, marking it for delayed close, and returns zero in d0.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `open_dos_library_and_store_base`: Saves a2, stores the caller's a0 and a6 into the new structure at offsets 42 and 34, opens dos.library via exec, stores the base at offset 38, and alerts on failure.
- `copy_structure_fields_to_globals`: Copies the longwords at offsets 34 and 38 of the a2 structure into two absolute global locations, returns a2 in d0 and pops a2 from the stack.
- `zero_filled_data_area_4`: A single zero word that decodes as ori.b #0,d0; this is zero-filled data referenced by address, not executable code.
- `zero_filled_data_word`: Contains a single zero word that decodes as an ori.b immediate instruction; this is zero-filled data referenced by address, not executable code.
- `save_a0_a6_call_vector`: Pushes a0 and a6 onto the stack, calls the routine at address zero, then discards both saved registers and returns to the caller.
- `save_a0_a1_call_vector`: Pushes a0 and a1 plus a6 onto the stack, calls the routine at address a8, then removes the saved registers and returns.
- `save_a0_a2_and_a6_call_library`: Pushes registers a0 through a2 and a6 onto the stack, calls a library routine, then discards the saved registers and returns.
- `save_a0_a1_and_a6_call_library`: Pushes registers a0, a1 and a6 onto the stack, calls a library routine, then discards the saved registers and returns.
- `save_a0_and_a6_call_library`: Pushes register a0 and a6 onto the stack, calls a library routine, then discards the saved registers and returns.
- `icon_library_call_with_a0_a6_saved`: Pushes a0 and a6 onto the stack, calls the library routine at offset 692, then discards both saved registers and returns.
- `icon_library_call_with_a6_saved`: Pushes a6 onto the stack, calls the library routine at offset 6a8, then discards the saved register and returns.
- `icon_library_call_with_a0_a2_a6_saved`: Pushes a0 through a2 and a6 onto the stack, calls the library routine at offset 71c, then releases the saved registers and returns.
- `icon_lib_call_768_with_a0_a6`: Pushes a0 and a6 onto the stack, calls the library routine at offset 768, then discards both saved registers and returns.
- `icon_lib_call_7fc_with_a0_a6`: Pushes a0 and a6 onto the stack, calls the library routine at offset 7fc, then discards both saved registers and returns.
- `icon_lib_call_818_with_a0_a1`: Pushes a0 and a1 onto the stack, calls the library routine at offset 818, then discards both saved registers and returns.
- `icon_library_call_jsr_864`: Saves a0 and a1 on the stack, calls the library routine at offset 864, then discards the saved registers and returns.
- `icon_library_call_jsr_8d6`: Pushes a0 and a1 onto the stack, invokes the library routine at offset 8d6, cleans the stack by adding eight and returns.
- `icon_library_set_field_94`: Opens the library base from the caller frame, calls its offset minus 294 vector, stores the second argument at offset 148 of the returned pointer, and returns.
- `zero_filled_data_area_5`: The single word decodes as ori.b #0,d0, so this range is zero-filled data that other code refers to by address, not executable code.
- `allocate_and_init_icon_object`: Calls library routines to allocate an icon object for two arguments, then fills its fields from a stack buffer and links it into a parent list, returning the object or zero.
- `copy_stack_buffer_into_icon_object`: Copies eleven longs from the stack frame into the icon object at a2, stores several scalar fields, and links the object into its parent list before returning.
- `icon_library_return_zero_restore_regs`: Library routine that sets d0 to zero as its return value, restores d2-d4 and a2 from the stack frame, releases the a6 frame and returns.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `icon_library_open_icon_by_name`: Library routine formats a name into a local buffer, looks up the icon by tag, and on success fills the caller's icon structure from the returned data.
- `icon_parse_header_and_allocate_arrays`: Calls a hook, checks the icon header magic and version, clears two fields in the icon structure, then allocates and stores the image and select-mask arrays via library allocation calls.
- `icon_parse_image_and_mask_arrays`: Resolves the icon's image and select-mask data through a library call, stores them in the icon structure, then allocates and fills the image and mask arrays from the header.
- `icon_copy_image_array_words`: Loops over the icon image array, allocating each word through the library and storing it, then optionally allocates the mask array and calls a cleanup routine.
- `set_d4_zero_and_branch_to_epilogue`: Loads immediate zero into data register d4 and branches unconditionally to the shared epilogue at the start of the following routine.
- `return_d4_as_d0_and_restore_registers`: Moves d4 into d0 as the return value, restores d2-d5 and a2-a5 from the stack frame, releases a6 and returns to the caller.
- `icon_library_open_icon_by_name_2`: Library code that links a frame, saves registers, allocates a lock, opens the icon by name, reads its fields and copies name, tool types and other strings into the lock, then frees resources and returns a status.
- `icon_put_chunk_with_optional_children`: Saves d6, calls library helpers to write a chunk header and size, then conditionally writes child chunks from fields at offsets 26, 66, 22 and 26 of the a2 structure, returning status in d4.
- `icon_put_chunk_children_and_strings`: Calls helpers to write chunks from fields 22 and 26 of a2, then writes a length-prefixed string from field 50 and iterates the pointer list at field 54, returning status in d4.
- `icon_skip_string_list_and_write_chunk`: Advances a3 past the zero-terminated pointer list at field 54, counting four bytes per entry, then calls the a4 writer to emit the list chunk and reloads a3 from field 54.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `push_a2_load_caller_arg_into_a0`: Pushes a2 onto the stack, loads the longword at offset 12 from the stack into a0, sets a2 to two bytes past that pointer, then branches onward.
- `iterate_linked_list_nodes`: The routine traverses a linked list structure by following pointers stored at an offset from the current node.
- `call_icon_open_with_offset`: Loads the first stack argument into d0 and the second into a0, then calls the library routine at offset 1622 with a pointer to a0 plus 140 and d0 pushed, cleaning the stack afterward.
- `allocate_and_init_icon_node`: Saves d2-d3/a2, allocates 65536 bytes, then initializes fields at offsets 142 and 140 of the new block via library calls, freeing the block and returning zero if initialization fails.
- `finish_icon_node_init`: Pushes a2, the field at offset 140 of a2, and d2, calls the library routine at offset 1820, cleans 16 bytes of stack, and returns a2 in d0 on success.
- `icon_lib_return_zero_pop_regs`: Sets d0 to zero as the return value, restores d2 and d3 and a2 from the stack, then returns to the caller in icon.library.
- `icon_lib_decrement_count_and_store_pair`: Decrements the word at a2, and if it reaches zero calls a library routine; on success stores d0 and d2 into the table pointed to by a2's field.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `allocate_and_init_icon_node_2`: Saves d2-d4/a2, allocates a 94-byte block via library call, initializes the node at offset 78, then links it to the two input pointers and returns the block or zero.
- `branch_to_cleanup_exit`: Executes a single unconditional branch to the shared cleanup exit, transferring control without touching any registers or memory.
- `free_icon_node_and_return_zero`: Pushes the node size and d4, calls the free routine, clears d4 to zero, restores d2-d4/a2 and returns zero in d0.
- `call_icon_helper_with_offset_4e`: Saves d2, loads two arguments from the stack, adds 78 to the second argument, pushes both arguments and calls a library routine, then restores d2 and returns.
- `call_function_and_test_result`: Saves d2-d4 and a2-a3, loads a pointer and a value from the stack, pushes the value, calls a routine, stores the result in d3 and the pointer in d4, then branches based on the result.
- `scan_for_byte_3d_after_call`: Saves d3, d2 and a3, calls a routine, tests its result, and if zero advances a3 by d3 and checks for byte 61, returning the pointer if found.
- `pop_next_a2_pointer_to_d0`: Loads the longword pointed to by a2 into a3 and d0, advances a2 by four, and if the value is zero sets d0 to zero before restoring d2-d4/a2-a3 and returning.
- `call_indirect_with_stack_arg_save_d5`: Saves d2-d5, loads two stack arguments into d2 and d3, pushes d3, calls the routine at address zero, stores the result in d5, discards the argument and branches onward.
- `call_with_sevenc_and_d2_difference`: Pushes the constant at address 7c and d2, calls the routine at address 10, saves the result in d4, discards both arguments, and if nonzero returns d4 minus d2 in d0.
- `find_next_icon_block`: Calls two library routines to compare d0 with d5 and test a block; returns 1 in d0 when the match succeeds, otherwise falls through to the shared exit.
- `advance_d2_past_d4_block`: Tests d4; if nonzero copies d4 into d2 and increments d2 by one, then branches to the shared exit path.
- `return_zero_restore_d2_d5`: Clears d2, tests it, sets d0 to zero and restores d2 through d5 from the stack before returning to the caller.
- `parse_icon_header_and_append`: Saves registers, clears byte 30 of the first argument, calls library helpers to parse a five-byte header and a thirty-byte block from the second argument, then appends the parsed data to the first argument and returns it.
- `append_three_byte_block_to_icon`: Advances a4 by five, calls a library helper with a three-byte block and a twenty-eight-byte block, and on success sets d3 to one and advances a4 by three before branching onward.
- `set_d3_zero_and_branch`: Sets d3 to zero and branches forward to another part of the icon library code, returning no value itself.
- `parse_decimal_number_from_string`: Accumulates digits from the string at a4 into d3 as a decimal value, calls the digit converter for each character, then formats and stores the result via library calls before returning a2.
- `convert_ascii_digit_to_value`: Loads the character argument from the stack into d1, checks it lies between ASCII zero and nine, and returns its numeric value in d0 or falls through otherwise.
- `return_minus_one_constant`: Loads minus one into d0 and returns immediately, serving as the failure or invalid-digit result for the digit converter.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `icon_create_list_with_ten_entries`: Saves d2 and a2, allocates a small block, stores the value ten at offset fourteen and at the caller's word pointer, then links the block into a list and returns success.
- `icon_return_zero_restore_registers`: Sets d0 to zero as the return value, restores d2 and a2 from the stack and returns to the caller.
- `call_icon_vector_30_compare_result`: Loads two arguments from the stack, pushes a third stack argument plus both onto the stack, calls the library vector at offset 48, compares the returned d0 with the saved argument and returns zero on mismatch.
- `return_d1_in_d0`: Copies d1 into d0 and returns immediately, so the caller receives the value of d1 as the result.
- `call_icon_vector_4c_compare_result`: Loads two arguments from the stack, pushes a third stack argument plus both onto the stack, calls the library vector at offset 76, compares the returned d0 with the saved argument and returns zero on mismatch.
- `return_d1_in_d0_2`: Copies the longword in d1 to d0 as the return value and returns to the caller; library code.
- `unsigned_32bit_divide_d1_by_d2`: Divides the longword in d1 by d2, using a shift-subtract loop when d2 exceeds 65535, and returns quotient in d0 and remainder in d1.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_call_to_helper`: Calls one helper and returns, with no other work.
- `shift_and_divide`: Moves data between registers, calls a 32-bit unsigned division routine, and returns the result in a data register.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `format_string_via_rawdofmt`: Loads the format string and argument pointer from the stack, then calls exec RawDoFmt through the library base in a6 to format output.
- `store_d0_byte_to_a3_postincrement`: Writes the low byte of d0 to the address in a3 and advances a3 by one byte, then returns to the caller.
- `strlen_count_until_null`: Loads the string pointer from the stack into a0, scans bytes until a null terminator using dbeq with d0 counting down from 255, then returns the inverted count in d0.
- `strchr_find_byte_in_string`: Loads a string pointer and a target byte from the stack, scans bytes until null or a match, and returns the pointer to the matching byte or zero in d0.
- `return_zero_branch_to_shared_exit`: Sets d0 to zero and branches to the shared exit path of the string search routine, returning a null result to the caller.
- `copy_string_until_nul`: Loads two pointers from the stack, copies bytes from the source to the destination one at a time, and returns after writing the terminating zero byte.
- `skip_string_to_terminator`: Loads two pointers from the stack, advances the first pointer past bytes until a zero byte is found, steps back one, then branches to shared code.
- `compare_strings_with_length_limit`: Loads two pointers and a length from the stack, compares bytes one by one, returns zero on a full match or when both end, otherwise nonzero.
- `return_one_or_minus_one_flag`: Loads 1 into d0, then branches conditionally to a shared exit; the fall-through loads -1 into d0 and returns, giving a signed flag in d0.
- `scan_bytes_until_zero_or_count`: Loads a0 and a1 from the stack arguments, loads a count from the stack into d0, then scans bytes at a0 until a zero byte or the count runs out.
- `decrement_a0_and_call_shared_exit`: Subtracts one from address register a0, branches to a shared subroutine, then returns to the caller.
- `copy_bytes_until_nul_or_count`: Decrements d0 and, while it stays non-negative, copies bytes from (a1) to (a0) until a zero byte is copied, then pads remaining count with zero bytes in (a0).
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `init_self_referential_list_header`: Loads the pointer argument from the stack into a0, stores a0 at (a0), adds four to that stored value, clears the next field and points the third field back at a0.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `icon_tail_call_with_saved_regs`: Saves d2, d3 and a2 on the stack, loads three arguments from the caller's stack into d2, d3 and a2, then branches to another library routine.
- `icon_validate_chain_nodes`: Walks a linked list through a2, calling a library check on each node and its offset field, returning 1 if the chain ends cleanly or 0 on a failed check.
- `icon_return_zero_restore_regs`: Sets d0 to zero as the return value, restores d2, d3 and a2 from the stack and returns to the caller.
- `create_icon_from_image_spec`: Saves d2-d5/a2, reads four stack arguments, allocates a 20-byte icon, fills it from the image spec via library calls, and returns the icon pointer or -1.
- `return_minus_one_restore_regs`: Loads -1 into d0 as the failure return value, restores d2-d5 and a2 from the stack, and returns to the caller.
- `load_three_args_and_branch`: Saves d2-d6/a2, loads three stack arguments into d2, d3 and d4, clears d6, then branches into the shared icon creation code.
- `icon_alloc_icon_header_and_chain`: Pushes size 65536 and a small immediate, saves d3 and d2, calls an allocation routine, stores the result at offset 56 of the stack frame, then unwinds and branches based on d6 and a saved value.
- `icon_build_icon_from_definition`: Copies a definition pointer into a2, calls allocation and conversion routines using d2-d4, stores the resulting icon pointer, walks a linked list of definitions and returns d6 or -1 on failure.
- `icon_return_failure_minus_one`: Loads -1 into d0 as the failure return value, restores d2 through d6 and a2 from the stack, and returns to the caller.

### translator.library

- `open_translator_library`: Saves d3/a2/a6, reads exec base from address 4, calls AddLibrary with version 42 and name pointers, then stores exec base and a0 into the new library base and calls MakeLibrary, returning -1 on success or 0 on failure.
- `open_translator_library_gate`: Tests the word at offset 32 of a6; if zero, increments it and clears bit 5 of the byte at offset 14 of a6, then returns a6 in d0.
- `close_translator_library_gate`: Returns zero in d0, decrements the word at offset 32 of a6, and if it reaches zero with bit 5 of the byte at offset 14 set, calls the routine at offset 112 with a1 saved.
- `check_translator_open_flag`: Saves d3, a3 and a6, sets a3 to the library base, loads the global a6, tests the word at offset 32 of the base and sets bit 5 of byte 14 if nonzero, then returns zero in d0.
- `unlink_node_and_call_library`: Removes the node from its doubly linked list by rewiring the surrounding links, then calls a function through the Amiga library base and returns a value stored in the node.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `parse_translator_format_string`: Saves registers, fills a stack buffer with spaces, sets up a parse frame from a0 and a1, then scans the format string for hash and space characters, calling helper routines to process each field.
- `copy_d0_to_d1_and_branch`: Copies the word in d0 into d1, then branches to another routine in the library; it does not return to its caller itself.
- `clear_d1_call_cleanup_and_return_d1`: Sets d1 to zero, calls a library routine, clears the byte before a1, computes a1 minus the value at offset eight of a5 into d0, restores registers d2-d7 and a2-a6, then returns d1 sign-extended in d0.
- `walk_a5_list_and_dispatch`: Loads the pointer at offset zero of a5 into a6, checks it for null, advances a6 through the list, calls two library routines, and branches based on the returned condition codes.
- `translator_library_init_and_dispatch`: Loads the library base from offset four of a5, dereferences it into a6, points a6 at an offset table, calls two library routines, then tests d7 and branches based on its sign.
- `translator_parse_sequence_with_cleanup`: Calls a routine and branches if nonzero, saves a2 and a3 on the stack, calls three more routines checking each result, then restores a2, discards a3 and returns.
- `translator_pop_regs_and_check_delimiter`: Pops a3 and a2 from the stack, reads a byte from a6 into d7, compares it against two delimiter values and branches accordingly, otherwise jumps to another routine.
- `returns_without_data_access`: The decompiled body consists only of a return and shows no reads or writes to any global variable, table or structure in the library.
- `match_bracketed_tag_text`: Skips forward to an opening bracket character, then compares the characters that follow against a reference string until a closing bracket.
- `backward_match_until_class_bit`: Decrements the swapped d6 index, and while non-negative reads the byte at a6 plus d6, looks up its class word at a4, and compares it against bytes read backward from a2 until a class bit is set or a mismatch, then returns.
- `set_condition_codes_and_return`: Library routine that loads the condition code register with the immediate value 4 and returns immediately to its caller.
- `check_translator_flag_via_subroutine`: Library routine that sets d7 to 1, calls a subroutine, branches if the result is nonzero, otherwise clears the condition codes and returns.
- `scan_translation_string_until_match`: Library routine that reads bytes from a6 indexed by d6, advances d6, stops at an equals sign, tests a4 table bits, and compares each byte against the caller's string.
- `set_d7_ff_call_check_and_clear_ccr`: Sets d7 to minus one, calls the routine at offset 398, branches back if its result is nonzero, otherwise clears the condition codes and returns.
- `scan_back_for_backslash_or_backtick`: Copies d6 to d7, decrements then increments d7, reads a byte from a6 indexed by d7 into d0, and compares it against backslash and backtick, returning when d7 reaches zero.
- `compute_offset_from_a1_and_a5_base`: Subtracts the longword at offset 8 of a5 from a1 into d0, adds d7, compares with d2, and if less masks d6 to a word, adds it to a6 and pushes d7 before branching.
- `copy_counted_bytes_with_flag`: Copies a counted run of bytes from the source to the destination buffer, then sets the continuation flag bit and clears it again if the next source byte is a backtick.
- `truncate_text_at_break`: Walks backwards from the current position through a text buffer until it reaches a break character, then writes a zero byte there to end the string.
- `dispatch_by_character_index`: Searches the a3 character table for d5, computes an index from the match position, loads a code pointer from the a3 table at that index and jumps to it.
- `test_d7_sign_and_predecrement_a2`: Tests the sign of the word in d7 and branches if negative; otherwise loads the byte before a2 into d1 and decrements a2, then branches onward.
- `fetch_byte_index_table_word`: Loads the byte at a2 into d1 and increments a2, zero-extends it into d4, doubles it, then reads the word from the table at a4 indexed by d4 into d4 and returns.
- `call_fetch_then_test_d4_bit6`: Calls the byte-fetch routine, then tests bit 6 of d4 and returns, leaving the result flags for the caller.
- `wait_until_d4_bit5_clear`: Calls a library subroutine, then repeatedly tests bit 5 of d4 and calls the subroutine again while that bit stays set; finally sets the condition codes to indicate failure and returns.
- `check_d4_bit3_then_bit5`: Calls a library subroutine, tests bit 3 of d4 and returns early if clear, otherwise tests bit 5 of d4 and returns with the resulting condition codes.
- `wait_for_d4_bit5_or_char_49_45`: Calls a library subroutine, loops while bit 5 of d4 is set, then compares the returned d1 byte against the characters 49 and 45, setting condition codes to failure and returning.
- `set_condition_codes_and_return_2`: Loads the condition code register with the immediate value 8 and returns immediately to the caller; it is an empty library stub that only sets flags.
- `parse_translator_escape_sequence`: Repeatedly calls the character fetch routine and compares the returned byte in d1 against letters E, S, D, R, L, Y, N, G, testing bit 7 of d4 to validate an escape sequence in translator library code.
- `match_ngs_escape_sequence`: Calls the character fetch routine three times, checking d1 for N then G then S while testing bit 7 of d4, and sets condition codes to 4 before returning when the sequence matches.
- `set_condition_codes_and_return_3`: Loads the condition code register with the immediate value 8, setting the overflow flag, then returns to the caller.
- `call_helper_then_test_bit4_of_d4`: Calls a shared library helper, then tests bit 4 of register d4, setting the zero flag accordingly, and returns.
- `call_helper_then_test_bit2_of_d4`: Calls a shared library helper, then tests bit 2 of register d4, setting the zero flag accordingly, and returns.
- `test_d4_bit5_after_library_call`: Calls the shared library routine at offset 958, then tests bit 5 of d4 and returns, leaving the zero flag set from that bit test.
- `test_d4_bit8_after_library_call`: Calls the shared library routine at offset 958, then tests bit 8 of d4 and returns, leaving the zero flag set from that bit test.
- `test_d4_bit5_and_add_d7_to_a2`: Calls the shared library routine at offset 958, tests bit 5 of d4, and if set adds d7 to a2 and sets the condition codes to 8 before returning.
- `test_d4_bit1_after_call`: Calls the shared subroutine at offset 958, tests bit 1 of d4, and returns to the caller without branching.
- `loop_call_until_d4_bit1_clear`: Calls the shared subroutine, tests bit 1 of d4, and repeats the call while that bit is set; otherwise adds d7 to a2, sets the condition codes and returns.
- `test_d4_bit7_after_call`: Calls the shared subroutine, tests bit 7 of d4, and if clear sets the condition codes via move to ccr before returning.
- `set_condition_codes_and_return_4`: Loads the condition code register with the value 4 and returns immediately to the caller; it is a tiny library stub that only sets flags.
- `translate_input_to_uppercase_buffer`: Reads bytes from the a0 input pointer, maps lowercase to uppercase and control characters to spaces, stores results into the a5 buffer, tracks a countdown at offset 130, and handles double-hash sequences, returning status in d0 and d1.
- `backup_input_and_pad_buffer`: Steps the a0 input pointer back twice, writes a space just before the a2 buffer position, decrements the d3 counter twice, and returns to the caller.
- `return_minus_three_in_d1`: Loads the immediate value minus three into data register d1 and returns immediately to the caller; library code with no other effect.
- `write_two_spaces_via_a2`: Stores the space character into the two bytes pointed to by address register a2, advancing a2 past both, then returns to the caller.
- `expand_escape_sequences_in_buffer`: Scans the buffer at offset 16 of a5 up to a1, checks character class bits in the a4 table, and inserts a byte after matching two-byte codes from the a2 table, updating the a5 pointer.
- `shift_string_right_insert_byte`: Copies bytes backwards from a1 down to a0, shifting the string right by one, writes byte 52 at the new start, then stores a1+1 into a5 offset 16 and restores registers.

### info.library

- `illegal_instruction_trap_stub`: Executes an illegal instruction opcode, which triggers the 68000 illegal instruction exception; it is a single-instruction trap stub with no return.
- `store_a6_d0_and_a0_globals`: Saves a6 and d0 into absolute longword globals, copies d0 into a1, stores a0 at offset 34 of that pointer and into another global, then returns.
- `info_library_call_vector_zero`: Pushes a6 onto the stack, calls the library jump-table entry at offset zero, then discards the pushed register and returns to the caller.
- `info_library_call_vector_120`: Pushes a6 onto the stack, calls the library jump-table entry at offset 120, then removes the pushed register and returns to the caller.
- `info_library_call_vector_18`: Pushes a6 onto the stack, calls the library jump-table entry at offset 18, then discards the pushed register without an explicit return here.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `info_library_call_5e2_with_saved_regs`: Pushes a1 and a6 onto the stack, calls the library routine at offset 5e2, then discards both saved registers and returns to the caller.
- `clear_bit3_in_flags_and_increment_count`: Loads the caller's pointer from the stack, clears bit 3 of the byte at offset 14, increments the word at offset 32, returns the pointer in d0.
- `info_library_test_count_and_set_flag`: Saves d2 and a2, loads the node pointer from the stack, calls a library routine, tests the word at offset 32 and sets bit 3 of the byte at offset 14 if nonzero, then calls another routine and returns zero in d0.
- `call_library_functions_with_offset_args`: This library routine retrieves a library base from a global variable and calls two library functions using offsets and calculated arguments.
- `info_library_decrement_and_dispatch`: Loads the caller's pointer from the stack, decrements the word at offset 32, and if it reaches zero with bit 3 of offset 14 set, pushes the pointer and calls a routine before branching past.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `recursively_call_pointers`: The routine checks several global pointers and arguments, then calls itself recursively if a pointer is non-zero.
- `allocate_info_library_structures`: Saves a2-a4, calls the allocator with size and flags, stores the returned block pointer in a global, and returns zero on failure.
- `initialize_info_library_struct`: Initializes a structure or table by calculating and storing several offsets or pointers derived from a base address.
- `open_info_library_resources`: Saves a2-a3, opens the library file by name, stores the handle in a global, and returns an error code if any of the four resource opens fail.
- `open_icon_library_store_base`: Pushes a zero longword and the library name pointer, calls the open-library vector in a2, stores the returned base at offset 80 in absolute memory, then pops the arguments and branches based on the result.
- `open_intuition_library_store_base`: Pushes a zero longword and the intuition library name pointer, calls the open-library vector in a2, stores the returned base at offset 72 in absolute memory, pops arguments, and on failure pushes zero arguments and a small word before branching.
- `open_graphics_library_store_base`: Pushes a zero longword and the graphics library name pointer, calls the open-library vector in a2, stores the returned base at offset 76 in absolute memory, and on failure calls the a3 vector with arguments 5, 0 and 0 before returning zero.
- `return_one_pop_a2_a3`: Sets d0 to 1 as the return value, then pops a2 and a3 from the stack and returns to the caller.
- `push_a2_check_library_base_flag`: Pushes a2 onto the stack, loads a1 with the library base offset, tests the longword there and branches away if it is nonzero, otherwise branches elsewhere.
- `load_node_and_check_type_byte`: Loads a0 from the pointer at a1, compares the byte at offset 61 of that structure with 7, and branches away if unequal, otherwise branches elsewhere.
- `load_node_and_check_offset_a4`: Loads the pointer at a1 into a0, loads the longword at offset 56 of that node into a2, tests the longword at offset 164, and if nonzero reloads a0 and returns the longword at offset 164 in d0.
- `check_node_type_3d_and_load_1ba`: Loads the pointer at a1 into a0, compares the byte at offset 61 with one, and if equal follows the pointer at offset 76 and returns the longword at offset 442 in d0.
- `return_a2_or_follow_offset_4c`: Moves a2 into d0, and if a2 is nonzero loads the pointer at offset 76 of a2 into a0 before branching onward; otherwise returns zero.
- `return_zero_library_stub`: Library routine that sets d0 to zero as its return value, pops a2 from the stack and returns to the caller.
- `info_library_open_disk_info`: Library code that calls an internal setup routine, allocates a structure, stores the result at offset 152, checks a flag at offset 61 and branches to the disk.info path.
- `check_library_status_and_set_flag`: Checks a boolean flag and a function return value to decide whether to update a global flag and retrieve a value from a nested pointer.
- `allocate_info_library_buffers`: Sets up an a6 stack frame, saves d2-d4/a2-a5, loads two arguments into d3 and d2, loads three global pointers into a3/a4/d4, then calls the allocator with size a fixed address and stores the result in a global.
- `allocate_second_info_buffer`: Pushes size a fixed address and a fixed block size, passes d3 to the allocator, stores the returned pointer through a4, cleans the stack and branches based on the result.
- `check_info_header_and_call`: Loads the pointer stored at d4 into a1, dereferences it into a0, checks byte 61 for value 1, then pushes a global and d2 and calls another routine, testing the result.
- `flush_d2_buffer_and_return`: Tests d2; if zero returns immediately, otherwise pushes the a4 pointer and d2, calls the library routine at offset 48, masks d0 to a word, pops eight bytes and branches based on the result.
- `allocate_info_buffer_and_set_size`: Calls library routines to allocate a buffer, increments a counter at offset 100 of the a3 structure, clamps it to 256, then allocates a second buffer and stores it at offset 96, returning success or zero.
- `copy_library_strings_and_data`: This library routine copies a string using a library function and then copies certain dwords or even dwords from one structure to another.
- `info_library_open_init`: Sets up an a6 stack frame, saves d2 and a2-a4, clears several library globals, stores the caller's argument in a global, then calls the open routine and branches on its result.
- `info_library_alloc_open_buffer`: Pushes size and tag arguments, calls the library allocator with a stack buffer pointer, stores the result in a global, cleans the stack and branches on failure.
- `info_library_free_open_buffer`: Calls the library free routine on the stack buffer, tests the result, cleans the stack and branches to the error path if it failed.
- `allocate_memory_into_a3_and_d2`: Calls a library routine, stores the returned pointer in a3 and copies it to d2, branching if it is non-zero and otherwise jumping to the caller's failure path.
- `allocate_forty_four_bytes_store_in_a4`: Pushes a size of 68 bytes, calls an allocation routine, stores the result at the address in a4, pops the argument, and branches on failure to a cleanup path.
- `dispatch_info_library_message`: Pushes caller arguments, calls comparison and setup routines, checks a global flag, then invokes the callback pointer in a2 with a status and buffer.
- `open_info_library_and_verify`: Calls a library open routine with a name pointer, stores the result in d2, and if non-zero calls a verify routine with that handle and a stack argument, returning the result.
- `validate_library_parameters`: As part of library code, this routine checks a global variable, calls a library function via a global base, and executes a parameter-validated routine.
- `call_library_vector_132_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_246_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `call_library_vector_294_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_372_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_378_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_42_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_96_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_366_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_396`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_library_vector_462_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_234_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_270_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `invoke_library_functions`: Library code that calls two different library functions using a base address from a global variable and a pointer passed via a stack-allocated structure.
- `dispatch_info_node_type_jump_table`: Saves a2-a3, loads the node pointer and a value from the stack, reads the node type word at offset 38, and jumps through a table for types 0 to 17.
- `return_one_restore_a2_a3`: Sets d0 to 1 as the return value, restores a2 and a3 from the stack, and returns to the caller.
- `toggle_info_flag_by_node_type`: Saves a2, loads the library base and node pointer, maps node type 6 to 19 to a bit mask, XORs it into the flag at offset 112, then calls another routine.
- `frag_ori_moveq_bra`: Short code fragment that merges 32 into the memory at a4 (advancing a4), then merges 40 into the memory just below a4 (moving a4 down), then merges 56 into a fixed memory address (2 times in a row), then merges 44 into a fixed memory address, then merges 8 into an indexed entry from a4, then loads 4 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 16 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 32 into d0, then jumps to another point in the code.
- `xor_store_and_call_template`: Library code that exclusive-ORs d0 with d1, stores the result at offset 112 of a global structure, and calls another routine with a longword read from offset 44 of the structure in a1, then returns.
- `info_library_open_and_validate`: Library open routine that allocates a stack frame, calls several library helpers to set up and check the info device, validates the result and returns a boolean in d0.
- `check_info_state_and_branch`: Loads the pointer at a3 into a0, compares the byte at offset 61 with 1, and branches to one of two targets depending on the result.
- `process_string_and_attributes`: This library routine copies a string, calls a library function, and performs several conditional checks involving pointer offsets and string copies, potentially updating a local variable with a value from a structure.
- `set_four_info_attributes_with_default`: Calls a helper four times with the same file handle and attribute pointers, passing -1 as value, and returns 1 if all succeed or 0 otherwise.
- `set_second_info_attribute_default`: Pushes -1 and the second attribute pointer with the saved file handle in d2, calls the helper via a2, and compares the result against -1.
- `call_info_vector_with_minus_one`: Pushes -1, the longword at absolute address 316 and d2 onto the stack, calls the function pointer in a2, compares the result with -1, discards twelve stack bytes and branches based on the comparison.
- `call_info_vector_second_entry`: Pushes -1, the longword at absolute address 320 and d2 onto the stack, calls the function pointer in a2, compares the result with -1, discards twelve stack bytes and returns zero when unequal.
- `call_absolute_vector_return_one`: Pushes d2, calls the routine at absolute address 276, sets d0 to one, discards four stack bytes, restores d2, d3 and a2 from the stack and returns.
- `initialize_info_library_tables`: Loads a pointer from offset 80 of the input structure, calls a routine with it, then repeatedly calls another routine many times with the input pointer paired with different constant arguments, passing a global variable to some of those calls, and returns.
- `execute_list_of_library_calls`: This library routine calls another routine multiple times with a fixed first parameter and varying other constant arguments.
- `initialize_display_palette_entries`: Loads a pointer from the input structure into d2, then calls another routine seven times passing that pointer with a fixed set of integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `register_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `set_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of six integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `info_library_check_version_and_set_error`: Saves d2/a2-a3, loads the library base and a value from the stack, reads a byte at offset 61 of the library structure, and branches based on whether it equals four, setting d1 to 131 otherwise.
- `check_info_list_head_and_report`: Loads the info structure pointer from a3, compares its list head plus four against the head, and on mismatch pushes error arguments and calls the library error reporter.
- `execute_multiple_library_calls`: Library code that calls a library function or routine multiple times using a pointer from a structure.
- `create_info_list_from_template`: Allocates a block of size 65536 with tag fourteen, stores it at offset 234 of the global info structure, and returns zero if allocation failed.
- `init_info_node_list_and_clear_field`: Reads the node pointer from the structure at a3, advances its field at offset 234 by four, stores that pointer at offsets 0 and 8, clears offset 242, then walks the list at global offset 92 until empty.
- `allocate_info_node_block`: Pushes size 65536, a small immediate and d2, calls the allocator, stores the returned pointer in a2 and d3, pops the arguments and branches depending on the result.
- `build_info_nodes_from_table`: Allocates a 65536-byte block, stores it at offset 10 of a2, calls two library routines with the table entry and block, advances a4 by four, and repeats until the table entry is zero, then stores the head pointer at offset 238.
- `check_head_node_and_notify`: Compares the list head node's first and second fields against the stored tail pointer; if equal it calls the notify routine with the object's fields, otherwise it advances the tail pointer and calls the notify routine.
- `update_pointer_from_structure`: Library code that calls a routine with a pointer from a structure, then updates that structure member with a value from another pointer.
- `check_second_node_and_notify`: Compares the list head node's second field and a pointer four bytes past the head against the stored tail pointer; if equal it calls the notify routine with the object's fields, otherwise it advances the tail pointer and calls the notify routine.
- `update_pointer_dereference`: Library code that calls a routine and then replaces a structure member with a value retrieved by dereferencing a pointer.
- `modify_global_state_and_execute`: Library code that sets a global variable, checks a condition, calls several library functions, and updates a global pointer.
- `pop_info_node_and_relink_neighbour`: Sets a flag in the library base, checks the node list, calls two library routines, then chooses the previous or next node depending on whether the current node is the list tail and calls the notify routine with the chosen node.
- `advance_info_list_head_and_notify`: Reads the current list head from the library base, calls the notify routine on it, then if the next pointer equals the head plus four, reloads the head and stores it back before calling the update routine with a2.
- `release_info_node_and_free_resources`: Calls the library cleanup entry, pushes the node field at offset 46 and calls the free entry, then pushes the field at offset 62 and calls the release entry before restoring registers and returning.
- `save_registers_and_test_node_flag`: Saves d2 through d6 and a2 through a5 on the stack, loads the constant 100 into d3 and 88 into a4, then tests the longword at offset 242 of the node pointed to by a1 and branches accordingly.
- `compare_node_list_pointer_to_first_entry`: Loads the node list pointer from d3, follows two pointer fields to reach a list head, compares its address plus four against the first entry pointer, and clears a field in the a4 structure if they differ.
- `push_global_and_node_field_then_call`: Saves the global longword at address 272, pushes a field from the node structure reached via d3, calls a subroutine, sets d4 to one, loads the first list entry into a3 and branches on.
- `count_nodes_alloc_info_table`: Walks the a3 linked list counting nodes in d4, allocates a table of d4 times four bytes via library call, stores the pointer at offset 92 of the a4 structure and returns success or zero.
- `info_lib_alloc_first_entry_buffer`: Pushes d4, calls a library routine with the info base offset 140 and a field at offset 92, clears d4, loads the list head from offset 234 into a3, then branches to the shared allocation loop.
- `info_lib_alloc_entry_buffer_loop`: Calls a routine on the node field at offset 10, defaults the size to 4, allocates that many bytes, stores the pointer in the table indexed by d4, and loops until allocation fails.
- `info_lib_copy_entry_and_advance`: Copies the current table entry and node field via two library calls, increments d4, advances a3 to the next node, and returns 1 when the list end is reached, otherwise jumps back to the allocation loop.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `call_library_vector_180`: Library stub: loads a library base from a global variable and calls the library function at offset minus 180 of that base, returning its result to the caller.
- `call_library_vector_186`: Library stub: loads a library base from a global variable and calls the library function at offset minus 186 of that base, returning its result to the caller.
- `dispatch_info_panel_by_mode`: Saves registers, loads the info structure pointer, reads the mode byte at offset 61 and jumps through a table for modes 1 to 6, otherwise falls through to the exit path.
- `register_info_table_entries_2`: Registers multiple information table entries by calling library functions with various string parameters and data values, then performs conditional checks on a global variable.
- `frag_movea_bra`: Short code fragment that copies 96 to a0, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies 106 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies 118 to a0, then jumps to another point in the code.
- `frag_movea_move_pea_bra`: Short code fragment that copies 130 to a0, then copies a0 to the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `show_tool_information`: Displays tool-related information including comments and drawer details by calling several drawing routines and pushing text strings to the stack.
- `display_memory_stats`: Shows memory usage statistics including block counts and sizes, calling multiple drawing functions and accessing global data structures.
- `show_project_details`: Displays project information including default tool settings and memory details by calling various drawing routines and accessing global variables.
- `display_tool_information`: Displays tool-related information including comments and drawer details by calling several drawing routines and pushing text strings to the display.
- `frag_pea_move_jsr_lea_movem_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a7 into a7, then restores saved registers from the stack, then returns.
- `allocate_info_panel_bitmaps`: Calls the graphics allocator four times for panel bitmaps, stores the results in globals, and returns zero if any allocation failed.
- `open_four_info_resources_and_check`: Calls the library open function four times with tag values 2c, 24, 74 and 74, stores each returned handle in globals and a4, then tests all four for zero and branches to failure or success.
- `dispatch_on_info_byte_3d`: Loads the info base pointer from absolute address 58, reads byte at offset 3d into d0, bounds-checks it between 1 and 5, then jumps through a word table indexed by d0.
- `restore_registers_unlink_and_return`: Restores d2, d3, a2, a3 and a4 from the stack frame at offset -2c from a6, releases the a6 frame link and returns to the caller.
- `check_info_flag_and_clear_byte`: Saves d2-d3, loads the argument from the stack into d2, tests a longword flag in the info base; if zero it loads a pointer from a global and clears one byte there, then branches onward.
- `call_info_open_and_compare_result`: Pushes info base fields and a string, calls a library routine, then calls another with -1 and the info pointer, compares the result to -1 and returns zero if equal.
- `restore_d2_d3_and_return`: Pops d2 and d3 from the stack and returns to the caller, restoring the saved registers only.
- `open_four_info_streams`: Saves d2-d3/a2, reads the argument into d2, and unless a status byte equals 4, writes stream mode words 118, 125, 119 and 119 into four library stream structures before calling a routine with each stream and -1.
- `open_second_info_stream`: Pushes -1, the second library stream pointer and d2, calls the routine in a2, then compares the result with -1 and branches to the shared failure or success exit.
- `open_third_info_stream`: Pushes -1, the third library stream pointer and d2, calls the routine in a2, then compares the result with -1 and branches to the shared failure or success exit.
- `call_a2_with_ff_and_compare_result`: Pushes -1, the longword at absolute address 344 and d2 onto the stack, calls the routine in a2, then compares the returned d0 with -1 and returns zero if equal.
- `return_one_restore_d2_d3_a2`: Sets d0 to 1 as the return value, restores d2, d3 and a2 from the stack and returns to the caller.
- `poll_info_library_retry_loop`: Saves d2-d4 and a2, reads a shift count from the library structure, then repeatedly calls the poll and process routines, retrying until the process call succeeds.
- `return_zero_and_restore_registers`: Sets d0 to zero as the return value, then restores d2 through d4 and a2 from the stack and returns to the caller.
- `dispatch_info_library_node_by_type`: Reads the type field at offset 20 of the node in a2, compares it against 4, 64 and 512, and branches to the matching handler or the default path.
- `call_handler_with_d2_and_a2_saved`: Pushes d2 and a2 onto the stack, calls the handler at address a4, then discards the two saved registers and branches onward.
- `push_a2_call_d4_return_zero`: Pushes a2 onto the stack, calls the routine at offset d4, sets d0 to zero as the return value, then branches onward without restoring a2.
- `call_b8_and_d4_return_one`: Pushes d3, calls the routine at offset b8, discards that argument, pushes a2, calls the routine at offset d4, sets d0 to one, then restores d2-d3/a2 and returns.
- `execute_multiple_callbacks`: Library code that calls another routine or a global function pointer multiple times based on a condition checked against a global variable, then calls another routine with a specific pointer and constant, and finally calls another routine with a certain pointer and a constant.
- `setup_string_template`: Library code calculates a bitmask from a value in a table and calls a string-formatting routine multiple times with different bit-masked arguments and a global pointer.
- `build_info_string_with_flag_offsets`: Sets up a small stack buffer and constants, then calls the formatting routine with two or three arguments depending on whether the flag parameter is zero.
- `format_string_arguments`: prepares a pointer-based argument list or a temporary buffer for a string-formatting routine that uses a pattern or template string and multiple string arguments.
- `load_first_arg_and_zero_d1_a1`: Loads the longword at offset four from the stack into d0, sets d1 to zero, copies d1 into a1, then branches to another routine.
- `scan_string_for_terminator`: Advances a1 by one byte and tests the byte at a1 plus d0 until a zero byte is found, then returns the resulting a1 in d0.
- `copy_string_until_nul_2`: Copies bytes from the source pointer in a1 to the destination pointer in a0, incrementing both, until a zero byte is copied, then returns.
- `load_two_args_and_zero_d1_tailcall`: Loads a0 from the first stack argument, a1 from the second, d0 from the third, sets d1 to zero, then branches to another routine.
- `copy_bytes_until_count_reached`: Copies bytes from the address in a0 to the address in a1, incrementing both pointers and d1 until d1 reaches d0, then returns.
- `load_two_args_tailcall_copy`: Loads a0 from the first stack argument and a1 from the second, then branches to the byte-copy routine without returning here.
- `compare_strings`: Library code that compares two null-terminated strings and returns true if they are equal.
- `strlen_from_stack_argument`: Reads a pointer from the stack, scans bytes until a null terminator, and returns the count including the terminator in d0.
- `execute_library_operations`: Library code that calls several other library functions, including a routine that initializes a structure array and routines that use conditional logic or call library vectors.
- `call_string_formatter`: Library code that calls another routine using a pointer to a global variable and a local buffer.
- `info_library_load_indexed_byte`: Saves d2 and a2-a3, loads a pointer and index from the stack, computes a byte address by shifting the index left twice, sign-extends the byte into d1, sets d2 and a2 to one, then branches onward.
- `info_library_shift_bytes_and_terminate`: Copies bytes from a2 plus a3 into a2 minus one plus d0 while incrementing a2 until it exceeds d1, then writes a zero terminator at d1 plus d0 and restores registers.
- `init_info_window_and_open`: Fills two caller-supplied structures with window geometry and defaults, opens the info window via the library open call, and returns true on success or false if opening failed.
- `close_info_window_return_true`: Pushes a zero and the window pointer from offset 62 of a3, calls the close routine, then returns 1 after restoring d2-d3 and a2-a3.
- `execute_library_calls`: Library code that calls a library function or another routine multiple times using a pointer retrieved from a structure member.
- `format_string_via_rawdofmt_2`: Saves a2-a4 and a6, loads the format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec.RawDoFmt through a6, then restores registers and returns.
- `store_byte_to_a3_and_advance`: Writes the low byte of d0 to the memory pointed to by a3 and increments a3 by one, then returns to the caller.
- `call_library_vector_36_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.

### version.library

- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `store_a6_and_a0_into_library_base`: Copies d0 into a1, then stores a6 at offset 34 and a0 at offset 38 of that structure, and returns.
- `version_lib_increment_open_count`: Increments the 16-bit open counter at offset 32 of the library base in a6, clears bit 3 of the byte at offset 42, and returns the base pointer in d0.
- `version_lib_decrement_open_count`: Sets d0 to zero, decrements the 16-bit open counter at offset 32 of the a6 library base, and if it reaches zero with bit 3 of offset 42 set, calls the close routine.
- `version_lib_open_begin`: Saves d2 and a5-a6 on the stack, builds an a5 frame, loads the library base from offset 34 into a6, and if the open counter at offset 32 is zero sets bit 3 of offset 42 before returning zero in d0.
- `get_library_value`: Reads a 32-bit value from offset 60 of the structure pointed to by register a5 into register d2, then calls two library functions via pointers at offsets -252 and -210 of register a6, then returns that value.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.

### Populous (1989)(Electronic Arts)[m Dave Soft].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `bootblock_data_bytes_not_code`: These three words are data bytes in the bootblock, not executable code; the ori.b instructions are meaningless immediates and no branch or call occurs here.
- `bootblock_data_table_not_code`: These bytes are a data table in the bootblock, not executable code; the ori.b and bit instructions are meaningless immediates with no branch or call.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
