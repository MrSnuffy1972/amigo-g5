# Game 3330 (deadline - an interlogic mystery - release 27 (1982)(infocom)[serial 831005]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03330). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 438 of 438 named (39 author symbols), 438 of 438 described (225 by rule, 65 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 275 of 275 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5489 of 5489 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 109782 |
| code | 18206 |
| data | 21300 |
| padding | 1832 |
| unused | 750080 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Deadline - An Interlogic Mystery - Release 27 (1982)(Infocom)[serial 831005].adf:Deadline | 86 | 5449 | 433 |
| Deadline - An Interlogic Mystery - Release 27 (1982)(Infocom)[serial 831005].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 4 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 81C2) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Deadline - An Interlogic Mystery - Release 27 (1982)(Infocom)[serial 831005].adf:Deadline

- `process_cli_startup_arguments`: Saves incoming argument count and pointer, stores the ExecBase pointer and stack pointer in globals, then queries the current task.
- `clean_up_and_reply_message`: Calls another routine, then checks a global message pointer; if non-null it replies to two optional message ports via the library vector at offset -36 in a6, calls exec.Forbid and exec.ReplyMsg on the message, frees linked memory blocks, restores the stack pointer from a global, pops saved registers, and returns.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `setup_io_request`: Stores two parameters and a constant into global variables before calling an I/O routine.
- `frag_move_moveq_pea_jsr_addq_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 134 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `wait_for_message_return_byte`: Waits for a message port, fetches the message, saves its first byte, calls another routine, and returns that byte.
- `send_console_sequence_and_echo`: Writes a two-byte sequence whose first byte is 155 and whose second byte is zero through another routine with the incoming value.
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
- `query_console_window_size`: Sends two console cursor-position queries and parses each reply at its separator, then stores the two numbers minus one in global variables as the window size.
- `write_cursor_position_sequence`: Converts the current row and column, each plus one, into text in two 32-byte buffers and writes them into a cursor-position escape sequence, then sends that sequence to output.
- `advance_output_line`: Moves to the next output line: when the column is before the last column it writes a carriage return and line feed, otherwise it returns the column to the saved start, clears the row, and calls routines that handle the wrap.
- `frag_pea_bsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `iterate_rows_with_cursor_update`: Saves two global cursor-position words, queries the console window size, then loops from a starting row value up to an ending row value stored at offset 14 on the stack.
- `frag_move_bsr_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then calls another routine, then removes the stack frame held in a6, then returns.
- `clear_grid_region`: Resets the saved column and row to zero, calls two routines, moves the column to the last cell, and calls another routine.
- `frag_link_move_ext_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `echo_character_with_backspace_handling`: Writes one character.
- `frag_link_bsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then removes the stack frame held in a6, then returns.
- `manage_console_display_with_padding`: Saves two global cursor-position words, resets both to zero, queries the console window size, and writes a line of text followed by spaces.
- `write_more_prompt_and_clear`: Writes six space characters from a global address through another routine, calls an intermediate routine, then pushes a pointer to a prompt string and calls another routine to output it.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_tst_beq_pea_jsr_addq_bra`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_unlk_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `skip_leading_spaces_in_string`: Allocates a frame, stores a pointer at offset -72, clears a word at offset -78, then loops reading bytes from the address held at offset -72.
- `parse_path_and_strip_trailing_spaces`: Copies a string from offset -72 of a6 into a local buffer, appends it to a global string, measures the length, then loops backward replacing trailing spaces with null bytes and decrementing the length; finally it searches for slash or colon separators in the global string and truncates at the first one found.
- `parse_path_separators`: Searches a global string for character 47 (slash), then for character 58 (colon); if neither is found it copies the global string into a local buffer and repeats the search there.
- `read_file_block_at_offset`: Seeks to the requested offset when the position differs from the last one, reads the requested byte count into the buffer, and records the new position and the status or I/O error code.
- `seek_and_write_file_data`: Seeks to the end of a file using a file handle and offset passed as arguments, then writes a buffer of a given length at that position via another write routine.
- `write_file_data_in_loop`: Pushes three values from offsets 16, 20, and 8 on the stack frame onto the stack, then calls a write routine.
- `frag_move_cmp_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies 999 to d0, then removes the stack frame held in a6, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_tst_bne_rts`: Short code fragment that copies 1006 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_pea_jsr_addq_tst_bne_rts_2`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_link_move_jsr_addq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_pea_jsr_addq_move_tst_beq_mov`: Short code fragment that creates a stack frame in a6, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `lock_file_and_clear_flag`: Calls _Lock with a global filename pointer and access mode -1 (exclusive).
- `frag_move_unlk_rts`: Short code fragment that copies 1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `open_story_data_file`: Opens the data file whose name is held in a global string in the existing-file mode, stores its handle, and returns zero on success or the last I/O error code on failure.
- `frag_link_move_jsr_addq_moveq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_bne_moveq_move_bra`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `save_disk_object_to_file`: Stores the constant -an address into two 32-bit fields at offsets 58 and 62 of a global structure pointed to by a pointer in d4.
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
- `initialize_z_machine_story`: Reads the story file header into a temporary 512-byte buffer, checks that the version byte equals 3 (printing an error message otherwise), then computes the high-score table and object-table sizes from header fields at offsets 4 and 26.
- `save_state_and_reinitialize`: Saves a word at offset 16 of the game-state structure, clears d0 and loads d1 from a local variable before calling a helper routine, then restores the saved word.
- `frag_ext_swap_lsr_rts`: Short code fragment that sign-extends d0, then swaps the halves of d0, then shifts d0 right by 7, then returns.
- `frag_bsr_lsr_rts`: Short code fragment that calls another routine, then shifts d0 right by 8, then shifts d0 right by 1, then returns.
- `frag_move_andi_beq_addi_rts`: Short code fragment that copies d0 to the stack, then masks the top of the stack with 511, then branches if the last result was zero, then masks d0 with 65024, then adds 512 to d0, then returns.
- `frag_move_asl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_move_asr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then shifts d0 right by 8, then copies d0 to the memory at a0, then returns.
- `advance_value_at_limit`: Compares the incoming 16-bit value with a limit stored in the frame, fetching a value through another routine on either side.
- `frag_bsr_asl_move_or_rts`: Short code fragment that calls another routine, then shifts d2 left by 8, then copies d2 to the stack, then calls another routine, then merges the top of the stack into d2, then returns.
- `read_next_byte_from_buffer`: Reads the next byte from a buffer whose base address is stored in the frame, advances the buffer offset by one, and calls another routine when the offset passes 511.
- `frag_bsr_asl_move_or_rts_2`: Short code fragment that calls another routine, then shifts d0 left by 8, then copies d0 to the stack, then calls another routine, then merges the top of the stack into d0, then returns.
- `frag_subq_blt_beq_bsr_tst_bne_move_rts`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then branches if the last result was zero, then calls another routine, then tests d0, then branches if the last result was not zero, then copies the memory at a4 (advancing a4) to d0, then returns.
- `index_into_two_word_tables`: If the index in d0 is zero, loads a 16-bit value from the address in a4 and returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then copies d1 to the memory at a4, then returns.
- `frag_cmpi_bge_movea_subq_add_suba_move`: Short code fragment that compares d0 with 16, then branches if the comparison was greater or equal, then copies the memory at an offset from a6 to a0, then subtracts 1 from d0, then adds d0 to d0, then subtracts d0 from a0, then copies d1 to the memory at a0, then returns.
- `frag_subi_movea_add_adda_move_bra`: Short code fragment that subtracts 16 from d0, then copies the memory at an offset from a6 to a0, then adds d0 to d0, then adds d0 to a0, then copies d1 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (andi.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies d0 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then copies d1 to the memory just below a4 (moving a4 down), then returns.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `decode_compressed_token`: Reads one or two bytes via a helper subroutine, using bit 7 of the first byte to select single-byte mode and bit 6 to decide whether a second byte is fetched; if bit 13 of the combined value is set it ORs in the upper two bits.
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
- `swap_byte_values`: Calls two routines, then swaps a byte from offset 6 of a pointer in a1 with a byte from offset 5 of a pointer in a0, and stores a byte from d1 into offset 4 of the pointer in a0.
- `swap_byte_values_conditionally`: Reads a word from d0 into d1, calls another routine to process it, then reads a byte at offset 6 of the structure pointed to by a0 and compares it with d1.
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
- `check_property_index_range`: Calls another routine, reads a byte from the buffer in a0, masks it with 31, and compares against d1.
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
- `parse_room_description_text`: Computes two absolute pointers from word offsets at bytes 2 and 4 of a header record relative to a global base address, then reads a byte count from the first byte of that record and clamps it against a limit stored in a global word.
- `filter_bytes_against_table`: Reads a byte from the pointer in a2 and compares it against each entry of a null-terminated table pointed to by a global variable at offset -28 relative to a6.
- `frag_lea_cmpa_bne_bhi_move_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then compares a0 with a3, then branches if the last result was not zero, then compares a1 with the memory at an offset from a6, then branches if the comparison was higher (unsigned), then copies d0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `validate_word_count_against_limit`: Decrements a2 by 1, increments a byte counter at frame offset -134, then compares that counter against the byte stored at the address in a0 (loaded from frame offset -136).
- `encode_deltas_and_call_helpers`: Computes two byte-sized delta values by subtracting global pointers at offsets -142 and -128 from a6 relative to a2, storing them at offsets 2 and 3 of the structure in a4.
- `store_parsed_word_count`: Writes the current word count into the second byte of the parse header that a global slot points to.
- `read_line_with_backspace_handling`: Reads characters in a loop via a subroutine, storing each into a buffer starting at a0; on carriage return it finalizes the line, on backspace it decrements the write pointer and character count if not at the start, and on other input it converts uppercase to lowercase when a flag is set before storing.
- `handle_typed_characters_lowercase`: Checks whether d0 holds an uppercase letter (between 65 and 90) and d1 is nonzero; if so it adds 32 to convert to lowercase, then stores the byte into the buffer at a2 and increments a word counter at offset -222 from a6.
- `frag_move_bsr_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_bsr_sub_movem_rts`: Short code fragment that copies a1 to a0, then copies a2 to d0, then calls another routine (2 times in a row), then copies a2 to d0, then subtracts a1 from d0, then restores saved registers from the stack, then returns.
- `compute_scaled_position_offset`: Reads two words from global variables at offsets -36 and -34 relative to a6, normalizes them by shifting right then left by 1 repeatedly until the first value reaches zero.
- `frag_adda_cmpa_bls_movea_bra`: Short code fragment that adds d1 to a2, then compares a2 with the memory at an offset from a6, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a6 to a2, then jumps to another point in the code.
- `frag_suba_cmp_bge_clr_movem_rts`: Short code fragment that subtracts d1 from a2, then compares d1 with the memory at an offset from a6, then branches if the comparison was greater or equal, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movea_move_rts_bsr`: Short code fragment that copies the memory at an offset from a6 to a0, then copies d0 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a6, then returns, then calls another routine.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then returns.
- `format_score_and_time_line`: Builds a status line in a 256-byte stack buffer, emitting the score and time fragments and a divided value when the counter is nonzero.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `print_signed_integer_as_decimal`: Converts a 16-bit signed integer in d0 to decimal digits; if zero it outputs a single '0' character, if negative it outputs a minus sign and negates the value, then repeatedly divides by 10 pushing remainders onto the stack and pops them adding 48 to produce ASCII digit characters via another routine.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_adda_addq_bra`: Short code fragment that calls another routine, then adds 7 to a0, then calls another routine, then adds 1 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then calls another routine, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_bra_8`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_addq_move_moveq_jsr_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then copies d0 to the stack, then loads 1 into d1, then copies d1 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_tst_beq_cmpi_bra`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_clr_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then jumps to another point in the code.
- `set_flag_and_store_coordinates`: Sets a global flag to one, stores word values from registers into global variables, and calls another routine to process the data.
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
- `store_word_into_computed_slot`: Advances a pointer stored at offset -4e of a6 by 2 bytes, reads a long from that pointer and adds it to the value at offset -46 of a6, then stores the result back.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_subq_add_bra_2`: Short code fragment that subtracts 2 from d0, then adds d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 2 to a4, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_finalize_saved_record`: Clears a word, calls two subroutines with early exit on non-zero results, then packs fields from offsets -72, -74, -78 and -70 of the frame pointer into a buffer at a4, adjusts the pointer by subtracting the source address, and calls a write routine twice (once for the packed record and once for data at offset -90).
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine (3 times in a row), then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `validate_room_and_build_message`: Validates the current room by checking its identifier word against a stored value, then reads an absolute address, two words, and a count from the room data block pointed to by offset -70 of a6.
- `frag_bsr_moveq_bra_2`: Short code fragment that calls another routine, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_lea_bra`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_bsr_lea_bra_2`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_clr_jsr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `process_commands_update_state`: Prints two status strings, optionally prints a third if a global flag at offset 2 of the data area is nonzero, then reads a command from the input stream and compares its arguments against expected values stored in a structure pointed to by a frame pointer.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `dispatch_byte_command`: Reads a command byte via a subroutine, then dispatches based on its value range using jump tables to execute sub-operations or recursive calls with arguments pushed onto the stack.
- `frag_clr_lea_bra`: Short code fragment that clears d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `decode_token_stream_direct`: Decodes packed five-bit tokens from a stack buffer with the same dispatch as its sibling routines, but without the setup calls.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then loads 3 into d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_clr_bra`: Short code fragment that compares d0 with 97, then branches if the comparison was less, then compares d0 with 122, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_moveq_bra`: Short code fragment that compares d0 with 65, then branches if the comparison was less, then compares d0 with 90, then branches if the comparison was greater, then loads 1 into d0, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_cmp_beq_tst_bne_clr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then clears d0, then jumps to another point in the code.
- `frag_move_lea_sub_addq_cmpi_blt_subi_br`: Short code fragment that copies a0 to d0, then loads the address of a fixed memory address into a0, then subtracts a0 from d0, then adds 5 to d0, then compares d0 with 32, then branches if the comparison was less, then subtracts 26 from d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `encode_byte_into_bit_fields`: Reads a byte from the buffer in a1 and, for each of six iterations, pushes up to four 16-bit values onto the stack: a result from one helper plus three, a constant or another helper result, a value shifted right by five, and a value masked with 31.
- `populate_table_with_bit_shifted_values`: Runs a loop to write the value five to a stack-based array, then performs a second loop that reads two 16-bit values from a stack-based array, shifts and combines them into a single 16-bit value, stores the result in a table at a2, and sets the high bit of the last entry in the table.
- `initialise_linked_record`: Calls a subroutine, then sets up a small record: it writes a self-referencing pointer, clears a counter word, stores two argument values and clears a flag byte.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `dispatch_typed_character_output`: Tests a word at offset -150 of the frame; if nonzero it branches to another routine.
- `reset_record_on_carriage_return`: Tests a word at offset -160 from a6; if zero it branches elsewhere.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (movea.l, clr.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a4 to the stack, then copies the memory at an offset from a6 to a4, then copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d0, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then copies the top of the stack to a4, then returns.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `reset_second_record_on_return_key`: Compares d0 with 13; if equal it loads a record pointer from offset -170 of a6, calls a helper with the value at offset six of that record, then copies the record's base pointer into offset six and clears the word at offset ten.
- `execute_repeated_subroutine_calls`: If a value in d0 is non-zero, it calculates a count by subtracting a pointer from the original value, then repeatedly calls another routine while decrementing that count until it reaches zero, finally calling a third routine; otherwise it returns immediately.
- `update_scaled_position_state`: Adds the upper bits of a packed word into a stored value and masks the lower bits.
- `find_or_allocate_table_entry`: Scans a table of four-word entries for a matching key and updates the entry's stored counter when the key changes.
- `find_least_used_table_entry`: Scans a table of four-word entries and finds the one with the smallest counter value.
- `frag_bsr_bne_rts_lea_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `allocate_memory_block_or_error`: Saves registers d1-d7 and a1-a5 on the stack, pushes d0 as an argument, calls an allocation routine, then restores the stack pointer.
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
- `print_error_with_optional_pointer`: If a0 is nonzero it prints the string at that address, then prints a colon character (35) followed by a signed 16-bit integer from d1, and if the saved pointer on the stack is nonzero it recursively processes that pointer as another string before jumping to the normal message exit.
- `branch_on_record_flag_bit`: Tests bit zero of a flag byte in a record reached through the frame and calls one of two subroutines depending on the result.
- `frag_movem_ext_move_jsr_addq_tst_rts`: Short code fragment that saves registers on the stack, then sign-extends d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_clr_bsr_movea_bclr_lea_rts`: Short code fragment that saves registers on the stack, then clears d0, then calls another routine, then copies the memory at an offset from a6 to a0, then clears bit 0 of the memory at an offset from a0, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `call_helper_if_result_nonzero`: Calls one subroutine and, when its returned word is nonzero, calls a second subroutine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_jsr_tst_bne_move_clr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_clr_tst_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then clears the memory at an offset from a6, then tests d0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 1 into d1, then calls another routine, then restores saved registers from the stack, then returns.
- `read_story_file_block_at_offset`: Saves registers d2-d7 and a1-a5, calls a helper twice to extract two values (swapping d0 and d1 between calls), then pushes four arguments onto the stack: the buffer pointer in a0, the two extracted values, and a file handle from frame offset -252.
- `read_uppercase_letter_or_return`: Reads characters through a subroutine until it gets an uppercase letter or a carriage return, converting lowercase letters to uppercase before testing them.
- `check_first_answer_letter`: Reads a character and scans the buffer, skipping spaces, for the first character that is not a space.
- `call_then_handle_zero`: Saves registers on the stack, pushes the arguments one and zero, calls a routine, then restores the registers.
- `frag_movem_jsr_tst_bne_move_clr_bra`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to the memory at an offset from a6, then clears d0, then jumps to another point in the code.
- `frag_move_bsr_movem_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `seek_write_and_handle_file_errors`: Saves registers d2 through d7 and a1 through a5, calls two subroutines to compute values, then calls an external seek-and-write routine with a file handle from offset -256 of a6; if the result is nonzero it compares against 999 and branches to one of two error-handling subroutines accordingly.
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
- `prompt_user_for_save_filename`: Saves registers d1-d7 and a1-a5, prints several prompt strings by loading their addresses and calling print routines, then calls a line-input routine with a buffer at a global address and maximum length 25.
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
- `copy_bytes_until_null_or_count`: Stores the destination pointer from offset 8 of the frame into a local variable, then loops while the count at offset 16 is positive.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `format_unsigned_decimal_string`: Formats a number as decimal digits into a caller buffer, extracting each digit by repeated division by ten and writing at most the requested number of characters.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_length_limit`: Calls another routine to obtain an offset, adds it to the base pointer at offset 8 of the frame to form a destination pointer stored locally.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `count_string_bytes`: Scans forward from a pointer byte by byte until it reaches a zero byte, counting the bytes examined, and returns that count as the length of the string.
- `parse_signed_decimal_number`: Parses an optional plus or minus sign followed by decimal digits from a string, storing the signed value through a pointer.
- `find_char_in_string`: Scans a zero-terminated string for the given character and returns a pointer to its first match, or null if it is absent.
- `frag_link_moveq_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `scan_string_for_matching_byte`: Sets up a stack frame, clears a local variable, then loads a pointer from offset 8 of the frame.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `visit_global_table_indices`: Loops twenty times calling one routine to get an index and passing the global table address offset by that index to a second routine.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_length_and_store_pointer`: Loads a pointer from offset 12 of the frame in a6 into a1, then copies the long at offset 4 of the structure pointed to by a1 into the structure pointed to by the first word at that address.
- `frag_movea_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `split_arguments_and_open_streams`: Splits the argument string in place into up to 32 words, storing a pointer to each word and clearing the separators, then opens the input and output handles through DOS calls and records them.
- `compute_binary_weighted_sum`: Takes two integer inputs and returns an integer result.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers in d0 and d1 using multiple 16-bit multiplication steps to produce a 32-bit result.
- `iterate_table_entries_checking_flag`: Sets up a frame, stores zero into a local variable, then enters a loop that loads a pointer from that variable, compares it against 480, and exits if the address is at or above that limit.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `open_file_by_access_mode_char`: Creates a stack frame, checks whether byte 16 of the object in frame offset 16 is nonzero (calling a cleanup routine if so), then reads the access-mode character at offset 1 of the command argument.
- `open_file_by_mode`: Reads the first byte at offset 12 of the frame as an access mode character ('w', 'r', or 'a') and checks whether the next command argument begins with a plus sign to select append behavior.
- `open_file_and_initialize_record`: Calls an open routine with a filename from offset 8 of a6, access mode combining the return address with flags 257 and 256, and a constant 420; if the result is -1 it returns zero, otherwise it calls another routine on the handle, sets a mode value based on a flag at offset -17 of a6, and stores fields into a record structure pointed to by offset 16.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_with_zero_flags`: Calls another routine passing the value at offset 8 of the frame and the value at offset -12 as arguments, then stores the result at offset -8.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_with_combined_flags`: Calls another routine passing the value at offset 8 of the frame, the value at offset -12 ORed with constants 1, 256 and 512, and the constant 418 as three arguments.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_link_record_entry`: Allocates memory of size 6 via an external call using the value at offset -8 of a6, then checks a byte at offset 1 of the result plus a global base address; if nonzero it sets bit 2 of a flag byte at offset -1 of a6 and stores a pointer derived from offset 16 of a6 plus 22 into offset 12 of the structure pointed to by offset 16.
- `clear_stream_record_fields`: Clears the long word at offset twelve of the record pointed to by a6 plus sixteen, stores a byte from the argument at offset -8 into offset seventeen of that record, copies the value at offset twelve into offset zero, zeroes offsets eight and four, stores a byte from the argument at offset -4 into offset sixteen, and returns the record pointer in d0.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `find_free_slot_in_table`: Loops from index 0 up to a global count, calling another routine each iteration to get an index into a table and checking whether the corresponding byte entry is zero; if all entries are nonzero it sets a global error code to 24 and returns -1.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `set_file_access_flags_and_open`: Calls a helper with the value at frame offset -4 and constant 6, adds a base address to the result, then XORs bit 15 of a global variable into the word at frame offset 12 and stores the pointer there.
- `set_access_mode_and_open_file`: Stores byte value 128 into the structure pointed to by offset -12 of the frame, then reads the two-bit field at offset 12 and branches based on its value: for 2 it ORs in bits 96, for 1 it ORs in bits 32, for 0 it ORs in bit 64, otherwise it clears the byte and returns -1.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `conditionally_delete_and_set_access_mode`: Tests bit 1 of a byte at offset 14 of a6; if set it pushes the value at offset 8 and calls an external routine to delete a file, then checks bits 8 and 9 of the long at offset 12 and stores the constant 1006 into offset -8 of a6 if either is set.
- `open_file_store_handle`: Calls Open with a filename pointer from the caller's stack and an access-mode constant of 1005, then stores the resulting file handle at offset 2 of a structure pointed to by a local variable.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_file_handle_or_fail`: Checks whether the value at offset sixteen of the frame is negative; if not, it pushes an argument and calls a helper routine to look up a file handle.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_check_error`: Calls a file deletion function with its argument, and if the result is zero (failure), retrieves the I/O error code into a global variable, sets another global to 2, and returns negative one; otherwise returns zero for success.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_with_error_handling`: Calls Rename with two pointer arguments from the stack; on success returns zero, otherwise retrieves the I/O error code into a global variable, sets another global to 5, and returns -1.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `poll_key_event_from_buffer`: Calls an external routine, then tests a global flag; if that flag is nonzero it skips a secondary call.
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
- `check_stream_and_return_error`: Loads a pointer from offset 8 of the frame in a6 into a0, then checks whether the long at offset 18 of that structure is zero and bit 2 of the byte at offset 16 is clear.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_buffered_data_with_status_flags`: Sets bit 0 of a status byte at offset 16 of a structure reached through offset 8 of a6, calls a read routine with parameters from that structure, then sets bit 5 if the result is negative or bit 4 if zero; on positive result it stores the count and copies a pointer, then decrements an internal counter and advances a buffer pointer or refills when exhausted.
- `decrement_counter_and_read_byte`: Loads a pointer from offset 8 of the frame in a6, decrements the long at offset 4 of that structure by one, and stores the result back.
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

### Deadline - An Interlogic Mystery - Release 27 (1982)(Infocom)[serial 831005].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
