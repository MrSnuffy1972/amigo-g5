# Game 5202 (Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05202). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 423 of 423 named (39 author symbols), 423 of 423 described (194 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 220 of 220 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5878 of 5878 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 110806 |
| code | 19692 |
| data | 23913 |
| padding | 1317 |
| unused | 745472 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:Planetfall | 86 | 5198 | 384 |
| Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:    | 1 | 640 | 34 |
| Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 4 |

## Cases handled

- Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00]/Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf: file s/startup-sequence (header 11 bytes, blocks hold 18): its blocks are judged as raw blocks outside the filesystem
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 81C2) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00]/Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf: blocks 884-884 (bytes 452608-453120) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.88)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:Planetfall

- `process_cli_startup`: Serves as the program entry point: saves registers and the AmigaOS library base, then checks whether a CLI process port exists.
- `free_messages_and_restore_frame`: Calls another routine, then checks a global message pointer; if present it replies to two optional message ports via the library, calls Forbid and ReplyMsg on the main message, frees linked memory blocks, restores the stack frame from a saved pointer in a global, and returns.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `setup_io_request`: Stores two parameters and a constant into global variables before calling an I/O routine.
- `frag_move_moveq_pea_jsr_addq_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 134 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `wait_for_message_return_byte`: Waits for a message port, fetches the message, saves its first byte, calls another routine, and returns that byte.
- `send_console_sequence_and_echo`: Writes a two-byte sequence whose first byte is 155 and whose second byte is zero through another routine with the incoming value.
- `process_input_stream`: Calls a routine to fetch a byte, compares it to a constant, and either increments a counter at an offset in a structure or writes the byte to a buffer at an offset in a structure and null-terminates the buffer if a specific condition is met.
- `frag_link_cmpi_bne_movea_move_jsr_addq`: Short code fragment that creates a stack frame in a6, then compares the memory at an offset from a6 with 2, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_pea_jsr_addq_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of the memory at an offset from a6 onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_move_ext_cmpi_bcc_asl_jmp_unl`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then compares d0 with 5, then branches if the carry flag is clear, then shifts d0 left by 1, then jumps to another point in the code, then removes the stack frame held in a6, then returns.
- `compute_grid_cell_counts`: Computes column and row counts from two sizes in the structure, each reduced by two margins and divided by a cell size.
- `query_console_window_size`: Sends two console cursor-position queries and parses each reply at its separator, then stores the two numbers minus one in global variables as the window size.
- `write_cursor_position_sequence`: Converts the current row and column, each plus one, into text in two 32-byte buffers and writes them into a cursor-position escape sequence, then sends that sequence to output.
- `advance_output_line`: Moves to the next output line: when the column is before the last column it writes a carriage return and line feed, otherwise it returns the column to the saved start, clears the row, and calls routines that handle the wrap.
- `frag_pea_bsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `iterate_rows_with_cursor_reset`: Queries the console window size, then loops from a starting row value up to a limit stored at offset 14 of the stack frame, writing each row index into a global cursor-row variable and clearing the column variable at each iteration.
- `frag_move_bsr_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then calls another routine, then removes the stack frame held in a6, then returns.
- `clear_grid_region`: Resets the saved column and row to zero, calls two routines, moves the column to the last cell, and calls another routine.
- `frag_link_move_ext_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `echo_character_with_backspace_handling`: Writes one character.
- `frag_link_bsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then removes the stack frame held in a6, then returns.
- `manage_console_display`: Resets two global words to zero, calls several routines to query and write cursor positions, calculates a value based on global variables and stack values to either fill a local buffer with spaces or clear global words, and finally restores the original global values.
- `write_more_prompt_and_clear`: Writes a six-character blank run from a data table, calls another routine, sends a prompt string through a helper, writes a second six-character blank run to clear the area, and sends one more string before returning.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_tst_beq_pea_jsr_addq_bra`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_unlk_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `skip_leading_spaces_in_string`: Allocates a frame, stores a pointer value at offset -72 from a6, clears the word at offset -78, then enters a loop that reads bytes from the pointed-to string and increments the pointer while each byte equals space (32), setting a word at offset -78 to 1 when a non-space character is found.
- `parse_and_trim_global_string`: Copies a source pointer from the frame into a local buffer, then copies that buffer back into a global string after searching it for a slash or colon separator.
- `parse_separator_from_global_string`: Searches a global string for a slash character (47), then a colon (58); if neither is found it copies the global string into a local buffer and repeats both searches there, and on success increments the pointer past the delimiter, writes a null byte at that position, and calls two routines to copy and process the resulting substring.
- `read_file_block_at_offset`: Seeks to the requested offset when the position differs from the last one, reads the requested byte count into the buffer, and records the new position and the status or I/O error code.
- `seek_file_to_end_position`: Calls the Seek library function with mode -1 (end-of-file relative) using a file handle and offset passed through the stack frame at offsets 8 and 12, then stores the resulting position into a local variable.
- `write_bytes_in_loop_until_wrap`: Pushes three values from offsets of the stack frame onto the stack, calls a routine at a fixed address, then stores the returned value into a local variable.
- `frag_move_cmp_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies 999 to d0, then removes the stack frame held in a6, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_tst_bne_rts`: Short code fragment that copies 1006 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_pea_jsr_addq_tst_bne_rts_2`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_link_move_jsr_addq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_pea_jsr_addq_move_tst_beq_mov`: Short code fragment that creates a stack frame in a6, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `lock_file_and_set_flag`: Calls Lock with access mode -1 on a global filename string, storing the resulting file handle in two local variables.
- `frag_move_unlk_rts`: Short code fragment that copies 1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `open_story_data_file`: Opens the data file whose name is held in a global string in the existing-file mode, stores its handle, and returns zero on success or the last I/O error code on failure.
- `frag_link_move_jsr_addq_moveq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_bne_moveq_move_bra`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `write_disk_object_to_file`: Sets two 32-bit fields at offsets 58 and 62 of a global structure pointed to by a4 to the value a fixed address, then calls PutDiskObject with a global filename and that structure.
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
- `initialize_zmachine_state_and_dispatch_2`: Validates that the Z-machine story file header indicates version 3, printing an error message if not.
- `initialize_zmachine_state_and_dispatch`: Saves a word at offset 16 of the structure pointed to by a frame variable, calls a routine with d0 cleared and d1 loaded from another frame slot, then restores the saved word.
- `frag_ext_swap_lsr_rts`: Short code fragment that sign-extends d0, then swaps the halves of d0, then shifts d0 right by 7, then returns.
- `frag_bsr_lsr_rts`: Short code fragment that calls another routine, then shifts d0 right by 8, then shifts d0 right by 1, then returns.
- `frag_move_andi_beq_addi_rts`: Short code fragment that copies d0 to the stack, then masks the top of the stack with 511, then branches if the last result was zero, then masks d0 with 65024, then adds 512 to d0, then returns.
- `frag_move_asl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_move_asr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then shifts d0 right by 8, then copies d0 to the memory at a0, then returns.
- `advance_value_at_limit`: Compares the incoming 16-bit value with a limit stored in the frame, fetching a value through another routine on either side.
- `frag_bsr_asl_move_or_rts`: Short code fragment that calls another routine, then shifts d2 left by 8, then copies d2 to the stack, then calls another routine, then merges the top of the stack into d2, then returns.
- `read_next_byte_from_buffer`: Reads the next byte from a buffer whose base address is stored in the frame, advances the buffer offset by one, and calls another routine when the offset passes 511.
- `frag_subq_blt_beq_bsr_tst_bne_move_rts`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then branches if the last result was zero, then calls another routine, then tests d0, then branches if the last result was not zero, then copies the memory at a4 (advancing a4) to d0, then returns.
- `index_word_from_two_tables`: If the index in d0 is zero, returns the 16-bit word at the address in a4.
- `frag_tst_bne_move_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then copies d1 to the memory at a4, then returns.
- `frag_cmpi_bge_movea_subq_add_suba_move`: Short code fragment that compares d0 with 16, then branches if the comparison was greater or equal, then copies the memory at an offset from a6 to a0, then subtracts 1 from d0, then adds d0 to d0, then subtracts d0 from a0, then copies d1 to the memory at a0, then returns.
- `frag_subi_movea_add_adda_move_bra`: Short code fragment that subtracts 16 from d0, then copies the memory at an offset from a6 to a0, then adds d0 to d0, then adds d0 to a0, then copies d1 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (andi.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies d0 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then copies d1 to the memory just below a4 (moving a4 down), then returns.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `decode_variable_length_integer`: Reads one or two bytes from the input buffer via a helper routine, using bit 7 of the first byte as a continuation flag and bit 6 to select single-byte versus double-byte encoding.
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
- `frag_mulu_movea_adda_rts`: Short code fragment that multiplies d0 by 9 (unsigned), then copies the memory at an offset from a6 to a0, then adds d0 to a0, then adds 53 to a0, then returns.
- `frag_adda_moveq_bsr_movea_clr_move_add`: Short code fragment that adds 7 to a0, then loads 0 into d0, then calls another routine, then copies the memory at an offset from a6 to a0, then adds d0 to a0, then clears d0, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then adds d0 to a0, then returns.
- `frag_clr_move_asr_addq_adda_rts`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then shifts d0 right by 5, then adds 1 to d0, then adds d0 to a0, then returns.
- `swap_byte_values`: Calls two routines, then swaps a byte from offset 6 of a pointer in a1 with a byte from offset 5 of a pointer in a0, and stores a byte from d1 into offset 4 of the pointer in a0.
- `swap_byte_values_conditionally`: Reads a byte from offset 4 of the structure in a1 and masks it to 8 bits, then reads a byte from offset 6 of the structure pointed to by a0.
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
- `check_property_index_bound`: Calls another routine, reads a byte from the pointer in a0, masks it with 31, and compares the result against d1.
- `frag_bsr_move_andi_bra`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then masks d0 with 31, then jumps to another point in the code.
- `frag_move_lsr_adda_not_andi_rts`: Short code fragment that copies d0 to the stack, then shifts d0 right by 3, then adds d0 to a0, then copies the top of the stack to d0, then inverts d0, then masks d0 with 7, then returns.
- `frag_bsr_move_btst_bne_bra`: Short code fragment that calls another routine, then copies d1 to d0, then calls another routine, then tests bit d0 of the memory at a0, then branches if the last result was not zero, then jumps to another point in the code.
- `read_line_with_backspace_handling`: Reads characters in a loop into a buffer starting at a0, storing each byte and advancing pointer a2.
- `read_characters_into_text_buffer`: Reads input characters in a loop, converting uppercase letters (range 65 to 90) to lowercase by adding 32 when a flag in d1 is nonzero, then stores each character at the pointer in a2 and increments a length counter at offset -222 of the frame.
- `frag_move_bsr_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_bsr_sub_movem_rts`: Short code fragment that copies a1 to a0, then copies a2 to d0, then calls another routine (2 times in a row), then copies a2 to d0, then subtracts a1 from d0, then restores saved registers from the stack, then returns.
- `search_sorted_table_entries`: Normalizes a count from a global variable by shifting until odd, computes a pointer into a table using offsets from globals, then iterates calling another routine to fetch two-word keys and compares them against bounds stored at the current entry.
- `frag_adda_cmpa_bls_movea_bra`: Short code fragment that adds d1 to a2, then compares a2 with the memory at an offset from a6, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a6 to a2, then jumps to another point in the code.
- `frag_suba_cmp_bge_clr_movem_rts`: Short code fragment that subtracts d1 from a2, then compares d1 with the memory at an offset from a6, then branches if the comparison was greater or equal, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movea_move_rts_bsr`: Short code fragment that copies the memory at an offset from a6 to a0, then copies d0 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a6, then returns, then calls another routine.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then returns.
- `format_score_and_time_line`: Builds a status line in a 256-byte stack buffer, emitting the score and time fragments and a divided value when the counter is nonzero.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `print_signed_integer_as_decimal`: If the 16-bit value in d0 is zero, outputs a single '0' character.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_adda_addq_bra`: Short code fragment that calls another routine, then adds 7 to a0, then calls another routine, then adds 1 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_addq_move_moveq_jsr_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then copies d0 to the stack, then loads 1 into d1, then copies d1 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_tst_beq_cmpi_bra`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_clr_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then jumps to another point in the code.
- `set_flag_and_store_coordinates`: Sets a global flag to one, stores word values from registers into global variables, and calls another routine to process the data.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a6, then returns.
- `frag_bsr_sub_divu_neg_rts`: Short code fragment that calls another routine, then subtracts the memory at an offset from a6 from d0, then divides d0 by 6 (unsigned), then subtracts the memory at an offset from a6 from d0, then negates d0, then returns.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `store_word_into_dynamic_array`: Advances a pointer stored in a global variable by 2 bytes, reads a long and two words from it into globals, adds a global offset to the long, then calls another routine with a copy of d0.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_subq_add_bra_2`: Short code fragment that subtracts 2 from d0, then adds d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 2 to a4, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `serialize_story_state_to_buffer`: Serializes the current story state into a linear buffer pointed to by a4, writing word fields from frame-local offsets (including a computed offset derived by subtracting a base pointer), then calls a write routine twice to flush chunks of 10 bytes and a final byte.
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine (3 times in a row), then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `parse_and_dispatch_zmachine_event`: Reads variable-length integers from the input stream via helper routines, validates them against a stored value at offset -2 of the frame, then extracts an absolute address and two 16-bit values from a packed record in a buffer pointed to by offset -70 of a6, storing them into local variables at offsets -78, -74, and -72.
- `frag_bsr_moveq_bra_2`: Short code fragment that calls another routine, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_lea_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_bsr_lea_bra_2`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_clr_jsr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `process_version_and_room_data`: Prints the interpreter version string, reads a variable-length integer flag and conditionally prints another value, then retrieves the current room's data via offset 26 of the object at frame offset -90 and calls a comparison routine to match it against expected values.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `dispatch_bytecoded_instruction`: Reads an opcode byte via a helper routine and dispatches based on its value range: bytes below 128 are handled inline, bytes in the 176-191 range use a four-entry jump table indexed by the low nibble with a sub-dispatch on bits 5 and 6, bytes at or above 192 use a sixteen-entry jump table indexed by the low nibble with a two-bit sub-parameter.
- `frag_clr_lea_bra`: Short code fragment that clears d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `decode_token_stream_direct`: Decodes packed five-bit tokens from a stack buffer with the same dispatch as its sibling routines, but without the setup calls.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then loads 3 into d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_clr_bra`: Short code fragment that compares d0 with 97, then branches if the comparison was less, then compares d0 with 122, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_moveq_bra`: Short code fragment that compares d0 with 65, then branches if the comparison was less, then compares d0 with 90, then branches if the comparison was greater, then loads 1 into d0, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_cmp_beq_tst_bne_clr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then clears d0, then jumps to another point in the code.
- `frag_move_lea_sub_addq_cmpi_blt_subi_br`: Short code fragment that copies a0 to d0, then loads the address of a fixed memory address into a0, then subtracts a0 from d0, then adds 5 to d0, then compares d0 with 32, then branches if the comparison was less, then subtracts 26 from d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `encode_bytes_into_stack_words`: Loops up to six times reading bytes from the buffer in a1, calling two subroutines to test each byte and derive encoded values (including an arithmetic-right-shift by 5 and a mask with 31), pushing each resulting word onto the stack.
- `populate_table_with_bit_shifted_values`: Runs a loop to write the value five to a stack-based array, then performs a second loop that reads two 16-bit values from a stack-based array, shifts and combines them into a single 16-bit value, stores the result in a table at a2, and sets the high bit of the last entry in the table.
- `initialise_linked_record`: Calls a subroutine, then sets up a small record: it writes a self-referencing pointer, clears a counter word, stores two argument values and clears a flag byte.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `dispatch_key_or_append_char`: Tests a word at offset -150 from a6 and branches to another routine if nonzero.
- `append_key_to_input_buffer`: Tests a word at offset -160 from a6 and branches if zero; otherwise checks whether d0 equals 13 (carriage return) to reset the buffer pointer in the record at offset -166(a6) to its start, or appends the character in d0 to the record's text buffer while updating a length counter.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (movea.l, clr.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a4 to the stack, then copies the memory at an offset from a6 to a4, then copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d0, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then copies the top of the stack to a4, then returns.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `append_key_to_second_buffer`: Checks whether d0 equals 13 (carriage return) to reset the buffer pointer in the record at offset -170(a6) to its start, or appends the character in d0 to that record's text buffer while updating a length counter.
- `execute_repeated_subroutine_calls`: If a value in d0 is non-zero, it calculates a count by subtracting a pointer from the original value, then repeatedly calls another routine while decrementing that count until it reaches zero, finally calling a third routine; otherwise it returns immediately.
- `update_scaled_position_state`: Adds the upper bits of a packed word into a stored value and masks the lower bits.
- `find_or_allocate_table_entry`: Scans a table of four-word entries for a matching key and updates the entry's stored counter when the key changes.
- `find_least_used_table_entry`: Scans a table of four-word entries and finds the one with the smallest counter value.
- `frag_bsr_bne_rts_lea_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `allocate_memory_block_safely`: Saves registers d1-d7 and a1-a5 on the stack, pushes d0 as an argument, calls another routine to allocate a memory block of that size, then discards four bytes from the stack.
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
- `print_error_with_optional_value`: If a string pointer in a0 is nonzero, prints it via a character-output routine; otherwise prints the "Internal Error" message.
- `branch_on_record_flag_bit`: Tests bit zero of a flag byte in a record reached through the frame and calls one of two subroutines depending on the result.
- `frag_movem_ext_move_jsr_addq_tst_rts`: Short code fragment that saves registers on the stack, then sign-extends d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_clr_bsr_movea_bclr_lea_rts`: Short code fragment that saves registers on the stack, then clears d0, then calls another routine, then copies the memory at an offset from a6 to a0, then clears bit 0 of the memory at an offset from a0, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `call_helper_if_result_nonzero`: Calls one subroutine and, when its returned word is nonzero, calls a second subroutine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_jsr_tst_bne_move_clr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_clr_tst_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then clears the memory at an offset from a6, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 1 into d1, then calls another routine, then restores saved registers from the stack, then returns.
- `read_story_file_block`: Saves registers d2-d7 and a1-a5, calls another routine twice with swaps of d1 and d0 between calls to obtain two values, then pushes the buffer pointer in a0, both values, and a global variable from offset -252 of a6 onto the stack.
- `read_uppercase_letter_or_return`: Reads characters through a subroutine until it gets an uppercase letter or a carriage return, converting lowercase letters to uppercase before testing them.
- `check_first_answer_letter`: Reads a character and scans the buffer, skipping spaces, for the first character that is not a space.
- `call_then_handle_zero`: Saves registers on the stack, pushes the arguments one and zero, calls a routine, then restores the registers.
- `frag_movem_jsr_tst_bne_move_clr_bra`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then jumps to another point in the code.
- `frag_move_bsr_movem_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `open_file_and_check_result`: Saves registers d2-d7 and a1-a5, calls another routine twice to obtain two values (exchanging d0 and d1 between calls), then pushes those values along with a global file handle at offset -256 from a6 onto the stack and calls an I/O routine.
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
- `prompt_for_save_filename`: Saves registers d1-d7 and a1-a5, then calls three subroutines in sequence with different string addresses loaded into a0.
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
- `copy_string_to_destination`: Copies a null-terminated string from the source pointer at offset 12 of the frame into the destination at offset 8, byte by byte including the terminator, advancing both pointers each iteration, and returns the original destination pointer in d0 when the null byte is encountered.
- `copy_limited_string_bytes`: Copies up to a count given at offset 16 of the frame from the source at offset 12 into the destination at offset 8, byte by byte, decrementing the counter each iteration and stopping early if a null byte is copied; writes a terminating null after the loop.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `format_unsigned_decimal_string`: Formats a number as decimal digits into a caller buffer, extracting each digit by repeated division by ten and writing at most the requested number of characters.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_bounded_string_bytes`: Calls a length routine on the first argument, advances the base pointer by that length, then loops copying bytes from the source at offset 12 of the frame into the buffer, decrementing the counter at offset 16 each iteration and stopping early if a null byte is copied or the counter reaches zero.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `count_string_bytes`: Scans forward from a pointer byte by byte until it reaches a zero byte, counting the bytes examined, and returns that count as the length of the string.
- `parse_signed_decimal_number`: Parses an optional plus or minus sign followed by decimal digits from a string, storing the signed value through a pointer.
- `find_char_in_string`: Scans a zero-terminated string for the given character and returns a pointer to its first match, or null if it is absent.
- `frag_link_moveq_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `skip_matching_separator_bytes`: Clears a local variable, then loops reading a byte from the pointer at offset 8 of the frame and comparing it to the byte at offset 15; if they match it stores the current pointer in the local variable, increments the pointer at offset 8, and repeats, otherwise it falls through to the shared epilogue.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `visit_global_table_indices`: Loops twenty times calling one routine to get an index and passing the global table address offset by that index to a second routine.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_field_and_store_pointer`: Loads a pointer from offset 12 of the frame in a6, dereferences it into a0, copies the longword at offset 4 of the source structure to offset 4 of the destination, then checks whether offset 4 of the original argument is nonzero; if zero it stores the first longword of the destination into the address found at offset 8 of the frame.
- `frag_movea_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `split_arguments_and_open_streams`: Splits the argument string in place into up to 32 words, storing a pointer to each word and clearing the separators, then opens the input and output handles through DOS calls and records them.
- `compute_binary_weighted_sum`: Takes two integer inputs and returns an integer result.
- `multiply_signed_integers`: Multiplies two signed 32-bit values in d0 and d1 using multiple 16-bit unsigned multiplications with swap and add steps to produce a 32-bit result; it negates each operand as needed, tracks the sign via an XOR into d4, and negates the final product if the signs differ before returning.
- `scan_table_for_nonzero_flag`: Sets up a stack frame of size 8, stores zero in a local variable used as an index, then loops by loading a pointer from that index, comparing it against 480, and branching out if the pointer exceeds that bound.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `open_file_with_mode_flags`: Sets up a stack frame, loads a pointer from offset 16 of the frame into a0, and tests byte 16 of that structure; if nonzero it pushes a0 and calls another routine.
- `open_file_by_access_mode`: Reads the first character of a mode string at offset 12 of the stack frame and checks for '+' as an append flag, then dispatches on 'w', 'r', or 'a' to call a file-open routine with computed access-mode flags (combining base value 32768 with mode-specific bits), storing the resulting file handle at offset -8 and a permission byte at offset -4 in the local frame.
- `open_file_with_read_write_flags`: Reads a value from offset 0 of the stack (the caller's argument), ORs it with constants 1 and 256 to form access-mode flags, pushes those flags along with the constant 420 and a file handle from offset 8 of a6 onto the stack, then calls an open routine.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_with_readonly_flags`: Clears d0, ORs a value from offset -12 of a6 with zero (effectively passing that value as flags), pushes the result and a file handle from offset 8 of a6 onto the stack, then calls an open routine.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_with_read_write_flags2`: Reads a value from offset -12 of a6, ORs it with constants 1, 256, and 512 to form access-mode flags, pushes those flags along with the constant 420 and a file handle from offset 8 of a6 onto the stack, then calls an open routine.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_initialize_stream_record`: Loads a value from offset -8 of a6, calls an allocation routine with type 6, then checks a byte at offset 1 of the returned block.
- `clear_stream_record_fields`: Clears the long word at offset 12 of the record pointed to by 16(a6), stores a byte from -8(a6) into offset 17, copies the cleared value at offset 12 into offset 0, zeroes offsets 4 and 8, stores a byte from -4(a6) into offset 16, and returns the record pointer in d0.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `find_free_slot_in_table`: Loops from index 0 up to a global limit, calling an allocation routine with type 6 each iteration and checking whether the byte at offset 0 of the returned block is zero.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `set_access_mode_and_open_2`: Looks up a table entry by calling another routine with index 6, XORs bit 15 of a global variable into the access mode field at offset 12 of the structure in a6, and stores the resulting pointer at offset -12.
- `set_access_mode_and_open`: Stores byte value 128 into the structure pointed to by offset -12 of a6, then extracts the two-bit access mode from offset 12 of a6 and branches accordingly: mode 2 sets bits 96 (plus optionally bit 3), mode 1 sets bits 32 (plus optionally bit 3), mode 0 sets bit 64, and any other value clears the byte and returns -1.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `open_file_with_mode_check`: Tests bit 1 of offset 14 from a6 and branches if clear.
- `open_file_with_mode_1005`: Calls _Open with the filename from 8(a6) and access mode 1005 (read), storing the resulting file handle at offset 2 of the structure pointed to by -12(a6).
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_file_handle_table`: Checks that the length parameter at 16(a6) is non-negative, then calls a subroutine to look up a file handle from a table using an index.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_with_error_handling`: Calls _DeleteFile with the filename from 8(a6).
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_with_error_handling`: Calls _Rename with the old filename from 8(a6) and new filename from 12(a6).
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `check_signal_and_read_byte`: Calls another routine, then tests a global long word; if zero it calls a second subroutine.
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
- `validate_stream_before_read`: Loads a structure pointer from offset 8 of a6, checks that the longword at offset 18 is zero and bit 2 of the byte at offset 16 is clear.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_from_stream_with_status_flags`: Sets bit 0 of the status byte at offset 16 of the structure pointed to by offset 8 from a6, saves the value at offset 18 as a length, then calls a read routine with parameters from offsets 12 and 17.
- `decrement_counter_and_read_byte`: Loads a pointer from offset 8 of the structure in a6, decrements the longword at offset 4 of that pointed-to object, and if the result is non-negative loads the pointer at offset 0, increments it by one, reads a byte from it into d0, and zeroes d0 before falling through.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `write_byte_with_retry`: Writes a byte from its first argument into a buffer tracked by a state byte and a count field, updating the buffer position and counter.
- `reset_target_flags`: Returns zero immediately when the structure already has a nonzero value at offset 18 and bit 3 of the byte at offset 16 is clear; otherwise it calls a helper with a global pointer, stores the result in offsets 0 and 12, records error twelve in a global variable and returns minus one on failure, or clears bits 4 and 5 of the byte at offset 16 and zeroes offsets 8 and 4 on success.
- `frag_link_move_asl_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then shifts d0 left by 3, then removes the stack frame held in a6, then returns.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `find_node_by_distance`: Walks a linked list of nodes from a global head, moving by the requested distance and updating a global counter.
- `frag_link_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `insert_or_update_list_node`: Inserts a node into a list anchored by a global variable at a position derived from a global counter, or updates an existing node.
- `check_signal_and_dispatch`: Calls another routine and, if the result masked with 12288 is non-zero, checks a global variable and calls another routine with either 67 or 68, then calls another routine with 10, and finally loops from 0 up to a global count to call another routine with each index.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.

### Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:   

- `allocate_memory_and_copy_code`: Loads the ExecBase pointer from absolute address 4, calls a checksum routine, then allocates 630 bytes with memory type 2 via AllocMem and stores the result into a global variable.
- `frag_bsr_bra_6`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `xor_table_with_mask`: Copies a block of words from a global data area into a destination buffer, XORing each word with a fixed constant as it goes.
- `allocate_memory_and_initialize`: Calls AllocAbs via ExecBase offset -204 twice: first for 3000 bytes at a code-relative address, then for 630 bytes from a global pointer.
- `initialize_linked_list_node`: Computes a base address by subtracting 34 from the current program counter, writes a word value of 19196 at that base, stores a long constant into the following four bytes, then sets offsets 2 and 26 to point back to the same base address.
- `compute_kicksum_and_fill_table`: Stores a pointer to a data block into the ExecBase kick-tag field at offset 550, calls SumKickData via ExecBase offset -612, and stores the result at offset 554.
- `install_setfunction_handler`: Loads the ExecBase pointer from absolute address 4, reads the longword at offset -454, and checks whether it falls within a range starting at a local code label and extending by 2876 bytes; if so, stores that value into a global variable.
- `frag_movea_cmpi_beq_move_cmp_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at a0 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then copies a location in the code to d0, then compares d0 with the memory at a0, then returns.
- `verify_checksum_of_data_tables`: Clears two longwords at offsets 42 and 46 of the structure in a6, sums 24 words starting at offset 34 to compute a negated check value stored back there, then sums 256 longwords from a table via PC-relative addressing and compares the total against a constant; if the sum does not match it branches to an error handler.
- `access_hardware_registers`: Accesses the CIAA or POT hardware registers.
- `poll_kickstart_and_sum_rom`: Calls a hardware-check sub-routine and branches away if it fails, then reads the byte at a fixed address and compares it to 37.
- `validate_and_dispatch_state`: Increments a global byte by 3, XORs it with the value at custom chip offset 7, then checks that a byte at offset 29 of the structure in a1 equals 2 and a longword at offset 44 equals a fixed address, branching away if either fails.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `allocate_audio_channel_state`: Reads CIAA_SDR and checks for specific values, then allocates two memory blocks of 2048 and 2000 bytes via library calls, storing them in a structure pointed to by a1 at offsets 40 and the global variable.
- `parse_command_words_from_buffer`: Iterates over 80 entries of 22 bytes each from a buffer, summing the first byte of each entry; if the total is between 7 and 1658 inclusive, it looks up a starting offset in a global table via a helper routine, then scans forward through the data to collect up to seven non-zero word indices into an output table, terminating the list with a zero sentinel.
- `frag_movea_move_mulu_adda_bra`: Short code fragment that copies d6 to a0, then copies d2 to d0, then multiplies d0 by 22 (unsigned), then adds d0 to a0, then jumps to another point in the code.
- `process_command_and_initialize`: Reads a length word from the buffer in d6, then iterates through up to seven bytes of data, storing sequential slot indices into a table at a4 and clearing each non-zero byte encountered, terminating when the index reaches 1760.
- `dispatch_serial_command`: Reads a command index of 55 from offset 220 of the structure pointed to by offset 40 of a1, calls two subroutines, then checks a field at offset 604 and a value at offset 496 before branching.
- `handle_serial_receive_byte`: Reads a byte count from offset 12 of a structure pointed to by offset 40 of a1, clears the next receive-buffer slot at offset 24, and checks for specific multi-byte sentinel patterns before shifting all buffered bytes up by seven positions and appending a new marker sequence.
- `initialize_audio_channel_state`: Allocates memory via a helper routine, clears 128 long-word entries at offset 0 of the structure pointed to by d7, then populates fields at offsets 312 through 508 with constants and values from a source table in a4, including an XOR of a constant with the vertical blank position register at a fixed address.
- `shift_and_store_register`: Shifts the data register value left by nine bits and stores the result in a field of a structure reached through an address register.
- `frag_clr_bsr_move_rts`: Short code fragment that clears the memory at an offset from a0, then calls another routine, then copies d0 to the memory at an offset from a0, then returns.
- `accumulate_pointer_values`: Walks 128 consecutive long words from a pointed-to block, subtracting each from an accumulator, and returns the total.
- `compare_string_with_case_insensitivity`: Compares a stored string inside a structure with a second buffer, converting lowercase letters to uppercase as it goes.
- `calculate_absolute_difference`: Subtracts a fixed constant from the byte in the data register and returns the absolute value of the result.
- `clear_bits_based_on_string_nulls`: Iterates through a string, and if a null terminator is found, clears a corresponding bit in a global bitmask, repeating this for a range of memory.
- `find_string_length_and_set_pointer`: Calculates the length of a string located via a pointer and stores the resulting address into a memory location relative to another pointer.
- `open_library_and_tail_call`: Loads a global base pointer, passes a string at offset 89 and a value to a helper routine via bsr, then opens a library using a name string at offset 586 of the base table.
- `frag_divu_bsr`: Short code fragment that divides d0 by 10000 (unsigned), then calls another routine, then divides d0 by 1000 (unsigned), then calls another routine, then divides d0 by 100 (unsigned), then calls another routine, then divides d0 by 10 (unsigned), then calls another routine.
- `convert_byte_to_ascii`: Adds the character code for zero to the low byte of the data register and stores the result at the address held in an address register.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Planetfall r37 (1987)(Infocom)[h BTTR][v Butonic v3.00].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
