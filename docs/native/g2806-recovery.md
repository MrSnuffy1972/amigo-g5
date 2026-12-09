# Game 2806 (ballyhoo - release 97 (1986)(infocom)[serial 851218]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02806). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 438 of 438 named (39 author symbols), 438 of 438 described (225 by rule, 70 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 275 of 275 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5481 of 5481 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 131428 |
| code | 18180 |
| data | 23430 |
| padding | 2146 |
| unused | 726016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ballyhoo - Release 97 (1986)(Infocom)[serial 851218].adf:Ballyhoo | 86 | 5449 | 433 |
| Ballyhoo - Release 97 (1986)(Infocom)[serial 851218].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 4 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 81C2) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ballyhoo - Release 97 (1986)(Infocom)[serial 851218].adf:Ballyhoo

- `process_startup_command_tail`: Saves the argument count and pointer, retrieves the current task's CLI structure, and if present copies the command tail onto the stack with a space separator before calling a helper routine.
- `shutdown_and_reply_messages`: Calls a helper, then checks two message pointers in global variables and replies to each non-null one via the library reply function.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `setup_io_request`: Stores two parameters and a constant into global variables before calling an I/O routine.
- `frag_move_moveq_pea_jsr_addq_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 134 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `wait_for_message_return_byte`: Waits for a message port, fetches the message, saves its first byte, calls another routine, and returns that byte.
- `send_console_sequence_and_echo`: Builds a two-byte sequence on the stack with first byte 155 and second byte zero, writes it through a helper routine along with an incoming value, then reads back a value through another helper and writes that value out again using the same output routine.
- `process_input_stream`: Calls a routine to fetch a byte, compares it to a constant, and either increments a counter at an offset in a structure or writes the byte to a buffer at an offset in a structure and null-terminates the buffer if a specific condition is met.
- `frag_link_cmpi_bne_movea_move_jsr_addq`: Short code fragment that creates a stack frame in a6, then compares the memory at an offset from a6 with 2, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_pea_jsr_addq_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of the memory at an offset from a6 onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_move_ext_cmpi_bcc_asl_jmp`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then compares d0 with 5, then branches if the carry flag is clear, then shifts d0 left by 1, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_pea_bsr_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_bsr_addq_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_bsr_addq_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_bsr_addq_unlk_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `compute_grid_cell_counts`: Computes column and row counts from two sizes in the structure, each reduced by two margins and divided by a cell size.
- `query_console_window_size`: Sends two console cursor-position queries using escape sequences with codes 59 and 82, parses each reply at its separator character, then stores the two resulting numbers minus one in global variables as the window dimensions.
- `write_cursor_position_sequence`: Converts the current row and column, each plus one, into text in two 32-byte buffers and writes them into a cursor-position escape sequence, then sends that sequence to output.
- `advance_output_line`: Moves to the next output line: when the column is before the last column it writes a carriage return and line feed, otherwise it returns the column to the saved start, clears the row, and calls routines that handle the wrap.
- `frag_pea_bsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `scroll_lines_in_console_window`: Saves two global cursor-position words at offsets -106 and -102, then loops from a starting row (offset 10 of the frame) up to an ending row (offset 14), each iteration storing the current row into the first global word, clearing the second, calling another routine to refresh the display, and pushing a string pointer before calling yet another routine.
- `frag_move_bsr_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then calls another routine, then removes the stack frame held in a6, then returns.
- `clear_grid_region`: Resets the saved column and row to zero, calls two routines, moves the column to the last cell, and calls another routine.
- `frag_link_move_ext_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `echo_character_with_backspace_handling`: Writes one character.
- `frag_link_bsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then removes the stack frame held in a6, then returns.
- `render_padded_text_line_with_cursor`: Saves two global cursor-position words, resets them to zero, refreshes the display, writes a header string with a space separator, then computes remaining width by subtracting the text length and margin from a global width value.
- `write_more_prompt_and_clear`: Writes a six-character blank run from a data table, calls another routine, sends a prompt string through a helper, writes a second six-character blank run to clear the area, and sends one more string before returning.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_tst_beq_pea_jsr_addq_bra`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_unlk_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `skip_leading_spaces_in_path`: Links a frame, stores 158 as a pointer offset into a local variable, clears a counter word, then loads that pointer into a0 and reads the byte it points to.
- `parse_path_from_global_string`: Copies a frame argument string into a local buffer and then copies a global string into the same buffer using two calls to another routine.
- `parse_separator_from_global_string`: Searches a global string for a slash character (47), then a colon (58); if neither is found it copies the global string into a local buffer and repeats both searches there, and on success increments the pointer past the delimiter, writes a null byte at that position, and calls two routines to copy and process the resulting substring.
- `read_file_block_at_offset`: Seeks to the requested offset when the position differs from the last one, reads the requested byte count into the buffer, and records the new position and the status or I/O error code.
- `seek_file_to_end_position`: Calls the operating system seek function with mode minus one (end of file) using a file handle from offset 8 and an offset from offset 12 of the structure in a6, stores the returned position in a local variable, and if the result is minus one calls the I/O error routine.
- `write_bytes_from_structure_loop`: Pushes three fields from offsets 16, 20, and 8 of the structure in a6 onto the stack and calls an external write function.
- `frag_move_cmp_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies 999 to d0, then removes the stack frame held in a6, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_tst_bne_rts`: Short code fragment that copies 1006 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_pea_jsr_addq_tst_bne_rts_2`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_link_move_jsr_addq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_pea_jsr_addq_move_tst_beq_mov`: Short code fragment that creates a stack frame in a6, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `lock_file_and_set_flag`: Calls the library lock function with access mode -1 on a global filename string and stores the result in two local slots.
- `frag_move_unlk_rts`: Short code fragment that copies 1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `open_story_data_file`: Opens the data file whose name is held in a global string in the existing-file mode, stores its handle, and returns zero on success or the last I/O error code on failure.
- `frag_link_move_jsr_addq_moveq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_bne_moveq_move_bra`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `save_disk_object_to_file`: Stores the constant -an address into two word fields at offsets 58 and 62 of a disk-object structure pointed to by a global variable, then calls the library PutDiskObject with a global filename and that structure.
- `frag_clr_move_unlk_rts`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `write_with_elapsed_time_check`: Writes a buffer through the file write call and reads the system time before and after.
- `open_or_close_printer_handle`: With a zero argument it closes the stored handle if one is set and returns zero.
- `set_console_reset_state`: A zero argument clears the second flag and closes the first stage.
- `write_buffer_then_escape_sequence`: Writes the given buffer when the length is positive, and if that write returns zero, or the length is not positive, sends a two-byte escape sequence of escape followed by an uppercase E. It returns the result of the final write.
- `manage_memory_and_display`: Calculates available memory, manages a global memory limit, allocates a block, performs several string and memory operations, and updates console dimensions.
- `frag_link_moveq_move_pea_jsr_lea_unlk_r`: Short code fragment that creates a stack frame in a6, then loads 1 into d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `manage_window`: If a parameter is zero, it checks a global variable and calls a routine to close the window if the variable is non-zero; otherwise, it populates a stack-based structure and calls a routine to open a window, storing the result in a global variable.
- `initialize_system_resources`: Opens a library, retrieves preferences, opens a device, allocates a signal, finds a task, adds a port, copies data, and opens a disk object.
- `release_console_and_icon_resources`: Reverses the setup routine by releasing, in order, the disk icon, the icon library, the remembered allocations, the message port, the signal, the console device, and the library opened at setup.
- `open_optional_file_argument`: Sets a file index to minus one.
- `initialize_zmachine_story_file`: Reads the story file header, validates the Z-machine version (exits with an error if not version 3), computes dynamic memory area size from high-memory and static-memory bounds, allocates object table, dictionary, properties, and globals buffers, then parses the alphabet table and abbreviations to set up the interpreter state before entering the main loop.
- `initialize_scene_and_enter_main_loop`: Temporarily saves a word at offset 16 of a structure, calls a helper routine with zero and a value from local frame offset negative 8, then restores the saved word.
- `frag_ext_swap_lsr_rts`: Short code fragment that sign-extends d0, then swaps the halves of d0, then shifts d0 right by 7, then returns.
- `frag_bsr_lsr_rts`: Short code fragment that calls another routine, then shifts d0 right by 8, then shifts d0 right by 1, then returns.
- `frag_move_andi_beq_addi_rts`: Short code fragment that copies d0 to the stack, then masks the top of the stack with 511, then branches if the last result was zero, then masks d0 with 65024, then adds 512 to d0, then returns.
- `frag_move_asl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_move_asr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then shifts d0 right by 8, then copies d0 to the memory at a0, then returns.
- `advance_value_at_limit`: Compares the incoming 16-bit value with a limit stored in the frame, fetching a value through another routine on either side.
- `frag_bsr_asl_move_or_rts`: Short code fragment that calls another routine, then shifts d2 left by 8, then copies d2 to the stack, then calls another routine, then merges the top of the stack into d2, then returns.
- `read_next_byte_from_buffer`: Reads the next byte from a buffer whose base address is stored at offset -182 of the frame, using a word offset at offset -74 as an index.
- `frag_bsr_asl_move_or_rts_2`: Short code fragment that calls another routine, then shifts d0 left by 8, then copies d0 to the stack, then calls another routine, then merges the top of the stack into d0, then returns.
- `frag_subq_blt_beq_bsr_tst_bne_move_rts`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then branches if the last result was zero, then calls another routine, then tests d0, then branches if the last result was not zero, then copies the memory at a4 (advancing a4) to d0, then returns.
- `index_into_word_arrays`: If the index in d0 is zero it returns a word from a global variable.
- `frag_tst_bne_move_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then copies d1 to the memory at a4, then returns.
- `frag_cmpi_bge_movea_subq_add_suba_move`: Short code fragment that compares d0 with 16, then branches if the comparison was greater or equal, then copies the memory at an offset from a6 to a0, then subtracts 1 from d0, then adds d0 to d0, then subtracts d0 from a0, then copies d1 to the memory at a0, then returns.
- `frag_subi_movea_add_adda_move_bra`: Short code fragment that subtracts 16 from d0, then copies the memory at an offset from a6 to a0, then adds d0 to d0, then adds d0 to a0, then copies d1 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (andi.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies d0 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then copies d1 to the memory just below a4 (moving a4 down), then returns.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `decode_variable_length_value`: Reads one or two bytes via a helper routine, using bit 7 of the first byte as a continuation flag and bit 6 as a sign indicator; if sign-extended it ORs the top two bits into the value.
- `frag_subq_bne_bra`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subq_add_bra`: Short code fragment that subtracts 1 from d0, then adds d0 to the memory at an offset from a6, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lsr_andi_rts`: Short code fragment that copies d0 to d1, then shifts d0 right by 8, then shifts d0 right by 1, then masks d1 with 511, then returns.
- `frag_move_lsr_andi_add_rts`: Short code fragment that copies d0 to d1, then shifts d0 right by 8, then masks d1 with 255, then adds d1 to d1, then returns.
- `frag_move_lsr_andi_add_rts_2`: Short code fragment that copies d0 to d1, then shifts d0 right by 7, then masks d1 with 127, then adds d1 to d1 (2 times in a row), then returns.
- `frag_add_bra`: Short code fragment that adds d1 to d0, then jumps to another point in the code.
- `frag_sub_bra`: Short code fragment that subtracts d1 from d0, then jumps to another point in the code.
- `frag_muls_bra`: Short code fragment that multiplies d0 by d1 (signed), then jumps to another point in the code.
- `frag_ext_divs_bra`: Short code fragment that sign-extends d0, then divides d0 by d1 (signed), then jumps to another point in the code.
- `frag_ext_divs_swap_bra`: Short code fragment that sign-extends d0, then divides d0 by d1 (signed), then swaps the halves of d0, then jumps to another point in the code.
- `frag_move_swap_lsr_eor_bra`: Short code fragment that copies the memory at an offset from a6 to d1, then swaps the halves of d1, then copies the memory at an offset from a6 to d1, then copies d1 to the memory at an offset from a6, then swaps the halves of d1, then shifts d1 right by 1, then exclusive-ors d1 into the memory at an offset from a6, then copies the memory at an offset from a6 to d1, then jumps to another point in the code.
- `frag_andi_divu_swap_addq_move_bra`: Short code fragment that masks d1 with 32767, then divides d1 by d0 (unsigned), then swaps the halves of d1, then adds 1 to d1, then copies d1 to d0, then jumps to another point in the code.
- `frag_cmp_blt_bra`: Short code fragment that compares d0 with d1, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmp_bgt_bra`: Short code fragment that compares d0 with d1, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_not_and_beq_bra`: Short code fragment that inverts d0, then masks d1 with d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_or_bra`: Short code fragment that merges d1 into d0, then jumps to another point in the code.
- `frag_not_bra`: Short code fragment that inverts d0, then jumps to another point in the code.
- `frag_and_bra`: Short code fragment that masks d0 with d1, then jumps to another point in the code.
- `frag_nop_move_subq_cmp_beq_bne_bra`: Short code fragment that pauses for one no-operation step, then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d0, then subtracts 1 from d1, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_mulu_movea_adda_rts`: Short code fragment that multiplies d0 by 9 (unsigned), then copies the memory at an offset from a6 to a0, then adds d0 to a0, then adds 53 to a0, then returns.
- `frag_adda_moveq_bsr_movea_clr_move_add`: Short code fragment that adds 7 to a0, then loads 0 into d0, then calls another routine, then copies the memory at an offset from a6 to a0, then adds d0 to a0, then clears d0, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then adds d0 to a0, then returns.
- `frag_clr_move_asr_addq_adda_rts`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then shifts d0 right by 5, then adds 1 to d0, then adds d0 to a0, then returns.
- `swap_bytes_between_structures`: Calls two helper routines, then swaps the byte at offset 6 of the structure in a1 with the byte at offset 5 of the structure in a0, and stores the value from d1 into offset 4 of the structure in a0.
- `compare_and_store_matching_byte`: Copies d0 to d1, calls a helper routine, then reads byte at offset 4 of the structure in a1 into d0; if zero it exits early, otherwise masks d0 with 255 and calls the same helper again.
- `frag_andi_bsr_move_cmp_bne_clr_rts`: Short code fragment that masks d0 with 255, then calls another routine, then copies the memory at an offset from a0 to d0, then compares d1 with d0, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then returns.
- `frag_bsr_clr_move_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_bsr_clr_move_tst_bne_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a0 to d0, then copies d0 to the stack, then calls another routine, then tests the top of the stack, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_clr_move_tst_bne_bra_2`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a0 to d0, then copies d0 to the stack, then calls another routine, then tests the top of the stack, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_cmp_beq_bra`: Short code fragment that calls another routine, then compares d1 with the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_move_andi_cmp_bgt_blt_btst_bne`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then masks d0 with 31, then compares d0 with d1, then branches if the comparison was greater, then branches if the comparison was less, then tests bit 5 of the memory at a0 (advancing a0), then branches if the last result was not zero, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_subq_add_movea_adda_bsr_bra`: Short code fragment that subtracts 1 from d1, then adds d1 to d1, then copies the memory at an offset from a6 to a0, then adds d1 to a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_move_andi_cmp_bgt_beq_clr_lea`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then masks d0 with 31, then compares d0 with d1, then branches if the comparison was greater, then branches if the last result was zero, then clears d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 5 of the memory at a0 (advancing a0), then branches if the last result was not zero, then copies d2 to the memory at a0, then returns.
- `frag_move_bra`: Short code fragment that copies d2 to d0, then jumps to another point in the code.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine (2 times in a row), then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `check_property_index_bounds`: Calls a subroutine via bsr, then reads a byte from the buffer in a0, masks it with 31, and compares the result against d1.
- `frag_bsr_move_andi_bra`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then masks d0 with 31, then jumps to another point in the code.
- `frag_move_lsr_adda_not_andi_rts`: Short code fragment that copies d0 to the stack, then shifts d0 right by 3, then adds d0 to a0, then copies the top of the stack to d0, then inverts d0, then masks d0 with 7, then returns.
- `frag_bsr_move_btst_bne_bra`: Short code fragment that calls another routine, then copies d1 to d0, then calls another routine, then tests bit d0 of the memory at a0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_bset_rts`: Short code fragment that calls another routine, then copies d1 to d0, then calls another routine, then sets bit d0 of the memory at a0, then returns.
- `frag_bsr_move_bclr_rts`: Short code fragment that calls another routine, then copies d1 to d0, then calls another routine, then clears bit d0 of the memory at a0, then returns.
- `frag_asl_add_bsr_move_bra`: Short code fragment that shifts d1 left by 1, then adds d1 to d0, then calls another routine (2 times in a row), then copies d2 to d0, then jumps to another point in the code.
- `frag_add_bsr_move_bra`: Short code fragment that adds d1 to d0, then calls another routine (2 times in a row), then copies d2 to d0, then jumps to another point in the code.
- `frag_asl_add_movea_adda_move_bra`: Short code fragment that shifts d1 left by 1, then adds d1 to d0, then copies d0 to a0, then adds the memory at an offset from a6 to a0, then copies d2 to d0, then jumps to another point in the code.
- `frag_add_movea_move_rts`: Short code fragment that adds d1 to d0, then copies the memory at an offset from a6 to a0, then copies d2 to an indexed entry from a0, then returns.
- `frag_bsr_bra_3`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_move_andi_cmp_bgt_beq_clr_bra`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then masks d0 with 31, then compares d0 with d1, then branches if the comparison was greater, then branches if the last result was zero, then clears d0, then jumps to another point in the code.
- `frag_addq_move_sub_bra`: Short code fragment that adds 1 to a0, then copies a0 to d0, then subtracts the memory at an offset from a6 from d0, then jumps to another point in the code.
- `frag_movea_adda_clr_move_asr_addq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then adds d0 to a0, then clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 5, then adds 1 to d0, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to -(a4), then returns.
- `frag_move_bra_2`: Short code fragment that copies the memory at a4 (advancing a4) to d1, then jumps to another point in the code.
- `frag_move_bsr_addq_exg_bra`: Short code fragment that copies d0 to d1, then calls another routine, then adds 1 to d0, then exchanges d0 and d1, then jumps to another point in the code.
- `frag_move_bsr_subq_exg_bra`: Short code fragment that copies d0 to d1, then calls another routine, then subtracts 1 from d0, then exchanges d0 and d1, then jumps to another point in the code.
- `frag_move_bsr_addq_exg_cmp_bgt_bra`: Short code fragment that copies d1 to d2, then copies d0 to d1, then calls another routine, then adds 1 to d0, then exchanges d0 and d1, then compares d1 with d2, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_bsr_subq_exg_cmp_blt_bra`: Short code fragment that copies d1 to d2, then copies d0 to d1, then calls another routine, then subtracts 1 from d0, then exchanges d0 and d1, then compares d1 with d2, then branches if the comparison was less, then jumps to another point in the code.
- `parse_room_description_into_records`: Reads two offsets from a record header passed in a0, adds a base address from frame offset minus 90 of a6 to form pointers to a description buffer and an output area, then calls two subroutines.
- `filter_and_append_characters`: Reads bytes from the buffer pointed to by a2, checks each against a null-terminated table at a global pointer; if the byte matches an entry it skips it, otherwise it appends the byte to the output buffer in a3 and loops back until the input is exhausted.
- `frag_lea_cmpa_bne_bhi_move_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then compares a0 with a3, then branches if the last result was not zero, then compares a1 with the memory at an offset from a6, then branches if the comparison was higher (unsigned), then copies d0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `check_word_count_overflow`: Decrements a2 by 1, increments a byte at offset -134 of the frame pointer in a6, then compares that byte against a value stored through a pointer loaded from offset -136.
- `encode_word_pair_into_record`: Computes two byte differences from values at offsets -142 and -128 of the frame pointer in a6, stores them at offsets 2 and 3 of the record in a4, clears a byte at a3, then calls three subroutines to process data through pointers at offsets -118 and -124 of a6, advances a4 by 4, and branches back into the main loop.
- `store_parsed_word_count`: Writes the current word count into the second byte of the parse header that a global slot points to.
- `read_line_from_keyboard_input`: Saves registers a1 through a3, sets up pointers for buffer start, current position, and end, then loops calling another routine to read characters.
- `handle_typed_character_input`: Tests whether d1 is nonzero and d0 holds an uppercase letter (between 65 and 90), converts it to lowercase by adding 32, stores the byte into the buffer at a2, increments a character count at offset -222 of a6, and when the buffer reaches the limit in a3 reads further input handling carriage return and backspace to finalize or edit the entered text.
- `frag_move_bsr_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_bsr_sub_movem_rts`: Short code fragment that copies a1 to a0, then copies a2 to d0, then calls another routine (2 times in a row), then copies a2 to d0, then subtracts a1 from d0, then restores saved registers from the stack, then returns.
- `search_sorted_pair_table`: Saves registers, reads two words from frame offsets -36 and -34, normalizes them by shifting, then computes a pointer into a table at frame offset -40.
- `frag_adda_cmpa_bls_movea_bra`: Short code fragment that adds d1 to a2, then compares a2 with the memory at an offset from a6, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a6 to a2, then jumps to another point in the code.
- `frag_suba_cmp_bge_clr_movem_rts`: Short code fragment that subtracts d1 from a2, then compares d1 with the memory at an offset from a6, then branches if the comparison was greater or equal, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movea_move_rts_bsr`: Short code fragment that copies the memory at an offset from a6 to a0, then copies d0 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a6, then returns, then calls another routine.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then returns.
- `format_score_and_time_line`: Builds a status line in a 256-byte stack buffer, emitting the score and time fragments and a divided value when the counter is nonzero.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `format_integer_as_decimal_string`: Takes a 16-bit value in d0; if zero it outputs the character '0' via another routine.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_adda_addq_bra`: Short code fragment that calls another routine, then adds 7 to a0, then calls another routine, then adds 1 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_bra_8`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_addq_move_moveq_jsr_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then copies d0 to the stack, then loads 1 into d1, then copies d1 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_tst_beq_cmpi_bra`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_clr_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then jumps to another point in the code.
- `set_flag_and_store_coordinates`: Tests a word at frame offset -212; if it is already nonzero the routine skips initialization.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a6, then returns.
- `frag_bsr_sub_divu_neg_rts`: Short code fragment that calls another routine, then subtracts the memory at an offset from a6 from d0, then divides d0 by 6 (unsigned), then subtracts the memory at an offset from a6 from d0, then negates d0, then returns.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_nop_move_bne_clr_bra`: Short code fragment that pauses for one no-operation step, then copies the memory at a0 (advancing a0) to d2, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then clears d0, then jumps to another point in the code.
- `update_position_and_buffer`: Updates position coordinates stored at offsets from a6, copies values from a source pointer to a buffer pointed to by a4, and performs conditional operations based on counter values.
- `advance_packed_position_pointer`: Reads a long from a pointer stored at offset -78 of the frame, adds a base address from offset -70, and stores the result back.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_subq_add_bra_2`: Short code fragment that subtracts 2 from d0, then adds d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 2 to a4, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `process_story_command`: Processes a single command from an interactive fiction story file by reading variable-length values, dispatching on the opcode type (print, add/compare, jump, put property, etc.), and updating the program counter, data stack, and object properties stored in the interpreter state frame pointed to by a6.
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine (3 times in a row), then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `parse_story_verb_entry`: Reads variable-length encoded values from a story data buffer pointed to by offset -70 of a6, validates the verb ID against the value at offset -2, and on match stores an absolute address (computed from the buffer base plus a 32-bit offset) into offset -78 along with two 16-bit fields at offsets -74 and -72.
- `frag_bsr_moveq_bra_2`: Short code fragment that calls another routine, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_lea_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_bsr_lea_bra_2`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_clr_jsr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `process_interpreter_version_string`: Prints the interpreter version string from offset 185 of the data area, then conditionally prints a sub-version string from offset 212 if a flag at offset 2 is nonzero.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `dispatch_bytecoded_instructions`: Reads an opcode byte via a subroutine, then dispatches through jump tables based on its value range (below 128, 128-175, 176-191, or 192+).
- `frag_clr_lea_bra`: Short code fragment that clears d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `decode_token_stream_direct`: Decodes packed five-bit tokens from a stack buffer with the same dispatch as its sibling routines, but without the setup calls.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then loads 3 into d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_clr_bra`: Short code fragment that compares d0 with 97, then branches if the comparison was less, then compares d0 with 122, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_moveq_bra`: Short code fragment that compares d0 with 65, then branches if the comparison was less, then compares d0 with 90, then branches if the comparison was greater, then loads 1 into d0, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_cmp_beq_tst_bne_clr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then clears d0, then jumps to another point in the code.
- `frag_move_lea_sub_addq_cmpi_blt_subi_br`: Short code fragment that copies a0 to d0, then loads the address of a fixed memory address into a0, then subtracts a0 from d0, then adds 5 to d0, then compares d0 with 32, then branches if the comparison was less, then subtracts 26 from d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `encode_byte_to_bit_fields`: Reads a byte from the buffer in a1 into d1, then for each of up to 6 iterations calls two subroutines to classify the byte: if the first returns nonzero it pushes result plus 3 onto the stack and decrements a counter; otherwise it pushes a constant 6, then the byte shifted right by 5, then the byte masked with 31.
- `populate_table_with_bit_shifted_values`: Runs a loop to write the value five to a stack-based array, then performs a second loop that reads two 16-bit values from a stack-based array, shifts and combines them into a single 16-bit value, stores the result in a table at a2, and sets the high bit of the last entry in the table.
- `initialise_linked_record`: Calls a subroutine, then sets up a small record: it writes a self-referencing pointer, clears a counter word, stores two argument values and clears a flag byte.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `dispatch_character_output`: Tests a word at offset -150 of the frame and branches away if nonzero; otherwise, when d0 equals 9, pushes space (32) onto the stack and conditionally calls two other routines based on words at offsets -212 and -146 of the frame.
- `handle_keypress_in_record`: Tests a word at offset -160 from the frame; if zero it branches elsewhere.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (movea.l, clr.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a4 to the stack, then copies the memory at an offset from a6 to a4, then copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d0, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then copies the top of the stack to a4, then returns.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `handle_keypress_second_record`: Compares d0 with 13; if equal it loads a record pointer from offset -170 of the frame, calls another routine on it, resets the cursor at offset 6 to the start pointer and clears the count word at offset 10.
- `execute_repeated_subroutine_calls`: If a value in d0 is non-zero, it calculates a count by subtracting a pointer from the original value, then repeatedly calls another routine while decrementing that count until it reaches zero, finally calling a third routine; otherwise it returns immediately.
- `update_scaled_position_state`: Adds the upper bits of a packed word into a stored value and masks the lower bits.
- `find_or_allocate_table_entry`: Scans a table of four-word entries for a matching key and updates the entry's stored counter when the key changes.
- `find_least_used_table_entry`: Scans a table of four-word entries and finds the one with the smallest counter value.
- `frag_bsr_bne_rts_lea_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `allocate_memory_block_or_error`: Saves registers d1 through d7 and a1 through a5 on the stack, pushes d0 as an argument, and calls an allocation routine.
- `frag_movem_move_jsr_addq_rts_clr_lea_br`: Short code fragment that saves registers on the stack, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then returns, then clears d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_movem_ext_move_jsr_addq_rts`: Short code fragment that saves registers on the stack, then sign-extends d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_jsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then returns.
- `save_word_pair_and_call`: Saves its two word arguments into global cells, then calls a routine.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies d1 to the stack, then copies a1 to the stack, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 16 to a7, then restores saved registers from the stack, then returns.
- `read_input_recursively`: Calls another routine, checks if a word at offset -162 of a6 is non-zero and if d0 is not 8, then pushes d0 to the stack, calls another routine, and returns the result from the stack.
- `read_editing_key_code`: Sets two state words to one and reads keys until a carriage return or backspace arrives, skipping other control codes.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_move_jsr_addq_rts`: Short code fragment that saves registers on the stack, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then returns.
- `cycle_counter_at_difference`: Increments a frame counter and, when it equals the difference between two global words, calls two subroutines and resets the counter to two.
- `frag_clr_movem_move_jsr_addq_rts`: Short code fragment that clears the memory at an offset from a6, then saves registers on the stack, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then restores saved registers from the stack, then returns.
- `frag_tst_bne_movem_bsr_sub_ble_moveq`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then subtracts a0 from d0, then branches if the comparison was less or equal, then calls another routine, then loads 13 into d0, then calls another routine.
- `frag_movem_jsr_movea_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a6 to a0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_sub_ble_bsr_rts`: Short code fragment that subtracts a0 from d0, then branches if the comparison was less or equal, then calls another routine, then returns.
- `process_string_with_conditional_callback`: Iterates through a null-terminated string by passing each byte to a subroutine, then checks a 16-bit word at offset 160 before a6 and calls another subroutine if that word is non-zero.
- `print_error_with_optional_value`: If a0 is nonzero it prints that string via a character-output routine, then prints a fixed prefix string from a global table.
- `branch_on_record_flag_bit`: Tests bit zero of a flag byte in a record reached through the frame and calls one of two subroutines depending on the result.
- `frag_movem_ext_move_jsr_addq_tst_rts`: Short code fragment that saves registers on the stack, then sign-extends d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_clr_bsr_movea_bclr_lea_rts`: Short code fragment that saves registers on the stack, then clears d0, then calls another routine, then copies the memory at an offset from a6 to a0, then clears bit 0 of the memory at an offset from a0, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `call_helper_if_result_nonzero`: Calls one subroutine and, when its returned word is nonzero, calls a second subroutine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_jsr_tst_bne_move_clr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_clr_tst_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then clears the memory at an offset from a6, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 1 into d1, then calls another routine, then restores saved registers from the stack, then returns.
- `read_story_file_block_at_offset`: Saves registers d2 through d7 and a1 through a5, calls a helper routine twice with swapped values in d0 and d1 to prepare offset and size arguments, then pushes four arguments (buffer pointer in a0, two computed values, and a file handle from offset -252 of the frame) onto the stack and calls a file-read routine.
- `read_uppercase_letter_or_return`: Reads characters through a subroutine until it gets an uppercase letter or a carriage return, converting lowercase letters to uppercase before testing them.
- `check_first_answer_letter`: Reads a character and scans the buffer, skipping spaces, for the first character that is not a space.
- `call_then_handle_zero`: Saves registers on the stack, pushes the arguments one and zero, calls a routine, then restores the registers.
- `frag_movem_jsr_tst_bne_move_clr_bra`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then jumps to another point in the code.
- `frag_move_bsr_movem_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `open_file_and_check_result`: Saves registers d2-d7 and a1-a5 on the stack, then calls another routine twice to obtain two values.
- `frag_lea_bsr_move_movem_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_move_jsr_addq_tst_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_tst_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_clr_jsr_addq_tst_rts`: Short code fragment that saves registers on the stack, then clears the stack (2 times in a row), then calls another routine, then adds 8 to a7, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_tst_bne_move_clr_bra_2`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then jumps to another point in the code.
- `frag_lea_bsr_moveq_movem_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads 1 into d0, then restores saved registers from the stack, then returns.
- `read_swapped_block`: Calls a routine to swap halfwords twice, pushes several values including a pointer from a0 and a value from offset -256 of a6 onto the stack, calls a routine to read a block, and returns.
- `frag_clr_bra_3`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_moveq_movem_move_jsr_addq_rts`: Short code fragment that loads 1 into d0, then saves registers on the stack, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_tst_beq_lea_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_move_tst_bne_bsr_beq_bra`: Short code fragment that saves registers on the stack, then copies d0 to d1, then tests d1, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_beq_lea_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine (3 times in a row), then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `prompt_user_for_save_filename`: Saves registers d1 through d7 and a1 through a5, prints several prompt strings by calling output routines with addresses of message text, then calls a keyboard line-reading routine into a buffer at a global address with a maximum length of 25.
- `frag_clr_jsr_addq_movem_rts`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then calls another routine, then restores saved registers from the stack, then clears d0, then returns.
- `invoke_system_trap`: Stores its argument in a global cell and executes the trap instruction with number one.
- `execute_trap_two`: Moves a long value from the stack into a global variable, executes trap 2, and then restores the value to the stack before returning.
- `execute_trap_thirteen`: Moves a long value from the stack into a global variable, executes trap 13, and then restores the value to the stack before returning.
- `execute_trap_fourteen`: Moves a long value from the stack into a global variable, executes trap 14, and then restores the value to the stack before returning.
- `_GetDiskObject`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_PutDiskObject`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `_FreeDiskObject`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_AvailMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_SetSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `_AllocSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `_FreeSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `_AddPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_RemPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_GetMsg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `_WaitPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `_OpenLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `_CloseLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `_OpenDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `_CloseDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `_DoIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `_SendIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `_CloseWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_CurrentTime`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `_DisplayBeep`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `_GetPrefs`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `_OpenWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_AllocRemember`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `_FreeRemember`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `_Open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `_Close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `_Read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `_Output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `_Seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `_DeleteFile`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `_Rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `_Lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `_UnLock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `_IoErr`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `copy_string_until_terminator`: Copies bytes from the source string into the destination, including the terminating zero byte, and returns the destination pointer.
- `copy_bytes_up_to_null_or_limit`: Loads a destination pointer from offset 8 of the frame and tests the count at offset 16; if positive it loops, copying bytes one at a time from the source at offset 12 to the advancing destination, incrementing both pointers each iteration.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `format_unsigned_decimal_string`: Formats a number as decimal digits into a caller buffer, extracting each digit by repeated division by ten and writing at most the requested number of characters.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_length_limit`: Calls another routine to get a string length, then advances the source pointer from offset 8 of the frame by that amount.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `count_string_bytes`: Scans forward from a pointer byte by byte until it reaches a zero byte, counting the bytes examined, and returns that count as the length of the string.
- `parse_signed_decimal_number`: Parses an optional plus or minus sign followed by decimal digits from a string, storing the signed value through a pointer.
- `find_char_in_string`: Scans a zero-terminated string for the given character and returns a pointer to its first match, or null if it is absent.
- `frag_link_moveq_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `scan_buffer_for_matching_byte`: Clears a local variable at offset minus 4, loads a buffer pointer from offset 8 of the frame, and checks whether the byte at that pointer is zero.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `visit_global_table_indices`: Loops twenty times calling one routine to get an index and passing the global table address offset by that index to a second routine.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_remaining_count_to_output_buffer`: Loads a source descriptor from offset 12 of the frame, copies its remaining-count field at offset 4 into the structure it points to, then reloads the descriptor.
- `frag_movea_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `split_arguments_and_open_streams`: Splits the argument string in place into up to 32 words, storing a pointer to each word and clearing the separators, then opens the input and output handles through DOS calls and records them.
- `compute_binary_weighted_sum`: Takes two integer inputs and returns an integer result.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers in d0 and d1 using multiple 16-bit multiplication steps to produce a 32-bit result.
- `scan_table_for_nonzero_byte`: Sets up a stack frame of 8 bytes, initialises a local long to zero, then loops: loads the pointer from that local, compares it against 480, and if below reads byte at offset 16 into d0.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `open_file_with_mode_string`: Creates a stack frame, checks if a flag byte at offset 16 of the object in argument 3 is set and calls a cleanup routine if so.
- `open_file_with_mode_flags`: Parses a mode character ('w', 'r', or 'a') and an optional '+' flag from the argument string, then calls the file-open routine with the appropriate access-mode bits (read, write, append, protect) and protection value.
- `open_file_read_write_mode`: Reads the return address from the stack, ORs it with 1 and then with 256 to build an access-mode word, pushes that mode along with a protection value of 420 and a file handle from offset 8 of a6 onto the stack, and calls a file-opening routine.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_readonly_mode`: Loads a value from offset -12 of a6 into d1, ORs it with zero (preserving it), pushes that value and a file handle from offset 8 of a6 onto the stack, and calls a file-opening routine.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_read_write_newfile`: Loads a value from offset -12 of a6 into d1, ORs it with 1, then with 256 and 512 to form the access-mode word for read-write-newfile creation.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_initialize_record_slot`: Calls another routine with the value at offset -8 of the frame and index 6, adds a large constant to the result to form a pointer, then tests a byte at offset 1 of that pointer.
- `clear_stream_record_fields`: Loads a record pointer from offset 16 of the frame, clears the long at offset 12, stores the low byte of the argument at offset -8 into byte offset 17, copies the value at offset 12 to offset 0, zeroes the longs at offsets 4 and 8, stores the low byte of the argument at offset -4 into byte offset 16, and returns the record pointer in d0.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `find_first_available_file_slot`: Loops from a local counter starting at zero up to a global limit, calling another routine with index 6 each iteration and adding a large constant to the result to form a pointer.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `open_file_with_access_flags`: Calls a multiplication routine with the value at offset -4 of the frame and 6, adds a fixed base to the result to form a pointer stored at offset -12.
- `set_access_flags_open_file`: Stores 128 as the initial access mode byte through a pointer at offset -12 of a6, then reads two bits from offset 12 of a6 to select among four cases: mode 2 ORs in 96 with an optional bit 3 flag, mode 1 ORs in 32 with the same optional flag, mode 0 ORs in 64, and any other value clears the mode byte and returns negative one.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `open_file_with_optional_mode`: Tests bit 1 of the word at offset 10 of the frame; if clear it branches away.
- `open_file_with_mode`: Stores mode 1005 (read-write) on the stack, pushes the filename argument from offset 8 of the frame, calls _Open, and stores the returned handle into the record at offset 2.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_open_file_entry`: Tests whether the index at offset 16 is negative; if not, it pushes the argument from offset 8 and calls a helper to look up the file handle.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_by_name`: Pushes the filename argument from offset 8 onto the stack and calls _DeleteFile.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_to_target`: Pushes two arguments from offsets 8 and 12 of the frame onto the stack and calls _Rename.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `read_pending_input_byte`: Calls another routine, then checks a global variable; if that variable is zero it calls an internal helper.
- `frag_moveq_move_pea_jsr_lea_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_beq_move_clr_andi_unlk_rt`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a6, then masks d0 with 255, then removes the stack frame held in a6, then returns.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `write_byte_to_default_file`: Writes its byte argument to the file handle, opening the default file first if the handle is unset, and returns the byte.
- `frag_link_tst_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `read_file_into_buffer`: Calls the signal check, opens the file handle if its global variable is zero, reads up to 255 bytes into the buffer passed in the argument, treats a negative result as zero, writes a zero byte at the end of the data read, and returns the buffer pointer.
- `write_string_to_file`: Calls the signal check, opens the file handle if its global variable is zero, computes the length of the string passed as the argument, and writes that many bytes from it to the file handle.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_movea_move_andi_tst_beq_moveq`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then masks d0 with 48, then tests d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_byte_from_stream_buffer`: Loads a stream structure pointer from offset 8 of the frame, checks whether the field at offset 18 is nonzero or bit 2 of the flags byte at offset 16 is set, and exits if either condition holds.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_byte_from_buffer_with_refill`: Sets bit 0 in the flags byte at offset 16 of the structure pointed to by offset 8 of the frame, then calls another routine with parameters from offsets 12, 17, and 18 of that structure.
- `decrement_buffer_remaining_and_read_byte`: Loads a buffer structure from offset 8 of the frame, decrements the remaining-count field at offset 4 by one, and branches away if the result is negative.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `write_byte_with_retry`: Writes a byte from its first argument into a buffer tracked by a state byte and a count field, updating the buffer position and counter.
- `allocate_stream_buffer`: Returns minus one when the stream is already flagged.
- `frag_link_move_asl_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then shifts d0 left by 3, then removes the stack frame held in a6, then returns.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `find_node_by_distance`: Walks a linked list of nodes from a global head, moving by the requested distance and updating a global counter.
- `frag_link_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `insert_or_update_list_node`: Inserts a node into a list anchored by a global variable at a position derived from a global counter, or updates an existing node.
- `check_signal_and_dispatch`: Calls another routine and, if the result masked with 12288 is non-zero, checks a global variable and calls another routine with either 67 or 68, then calls another routine with 10, and finally loops from 0 up to a global count to call another routine with each index.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.

### Ballyhoo - Release 97 (1986)(Infocom)[serial 851218].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
