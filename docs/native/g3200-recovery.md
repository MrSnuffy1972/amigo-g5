# Game 3200 (contact (1990)(double density)[m bootblock]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03200). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918720 top-level bytes in 100 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 196 raw-word lines |
| Functions named and described | pass, 191 of 191 named (0 author symbols), 191 of 191 described (80 by rule, 88 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2535 of 2535 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5426 of 5426 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 382615 |
| code | 17454 |
| data | 146246 |
| padding | 36533 |
| unused | 335872 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Contact (1990)(Double Density)[m Bootblock].adf:cascade | 2 | 208 | 7 |
| Disk-Validator | 1 | 386 | 1 |
| Contact (1990)(Double Density)[m Bootblock].adf:D&Z | 2 | 1626 | 61 |
| 10 | 1 | 191 | 2 |
| diskfont.library | 15 | 1040 | 61 |
| Contact (1990)(Double Density)[m Bootblock].adf:bootblock | 1 | 157 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 502 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 367 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| Contact (1990)(Double Density)[m Bootblock].adf:cascade#unpacked | 1 | 900 | 26 |

## Cases handled

- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 494 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 31 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 273 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- contact (1990)(double density)[m bootblock]/Contact (1990)(Double Density)[m Bootblock].adf:cascade: crunched executable decrunched by XFDMaster (PowerPacker 2.3 (xfd), 36216 -> 57252 bytes), 25 of 25 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: runtime segment an address (play-rs-m1500-unpk00) +3A, runtime segment an address (play-rs-m1500-unpk00) +50, runtime segment an address (play-rs-m1500-unpk00) +14
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 8 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 2 immediate+displacement, 1 jump target, 1 immediate+address
- contact (1990)(double density)[m bootblock]/Contact (1990)(Double Density)[m Bootblock].adf:cascade: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_movea_jsr_move_ori_rts` (runtime segment an address): Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies 135 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then merges 49152 into a fixed memory address, then copies a fixed memory address to a fixed memory address, then merges 33024 into a fixed memory address, then returns. Kind: hardware-based disk integrity/sync check. Pass path: execution continues to the next instruction (lea.l an address.l, a1).
- `forbid_and_mask_interrupts` (cascade#unpacked): Calls a routine via a pointer in a6, then writes 135 to a fixed address, stores a global pointer, and merges 49152 and 33024 into fixed memory addresses via bitwise OR. Kind: disk hardware/timing check. Pass path: the code following the register masking (loading data from _DAT_0000006c).

## Functions


### Contact (1990)(Double Density)[m Bootblock].adf:cascade

- `load_amiga_hunk_segments`: Allocates memory for segments based on a list of sizes and then processes a series of hunk types, including copying data for certain types and performing relocations for others.
- `frag_tst_beq_addq_moveq_rts`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `calculate_list_length`: Checks a pointer at an offset from a register, decrements a counter, and if the pointer is not null, traverses the list by doubling the address stored at the pointer before returning.
- `decompress_back_reference_stream`: Decodes a packed byte stream by reading control values that either copy literal bytes or repeat earlier output with a length and offset from the stream.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_subq_lsr_roxl_bne_move_dbra`: Short code fragment that loads 0 into d1, then subtracts 1 from d0, then shifts d5 right by 1, then rotates d1 left through the extend flag by 1, then subtracts 1 from d7, then branches if the last result was not zero, then copies 32 to d7, then copies the memory just below a0 (moving a0 down) to d5, then loops back while counting down d0, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (movep.w, ext.w, or.b) and then falls through into the code that follows, with no return of its own.

### Disk-Validator

- `update_display_and_process_bitmask`: Formats a character and a numeric digit into a table based on a value in a global structure, clears a range of memory using a loop, and performs bitwise operations to populate a structure with bit-shifted values and bitmasks.

### Contact (1990)(Double Density)[m Bootblock].adf:D&Z

- `initialize_system_resources`: Opens several system libraries and attempts to open a screen and window, allocating three separate memory blocks if successful.
- `validate_segment_parameters`: Loads two 16-bit values from a structure into a global table and calls one of three different routines based on specific range comparisons of those values.
- `frag_lsr_subi_bsr_addq_rts`: Short code fragment that shifts d2 right by 4, then subtracts 88 from d3, then shifts d3 right by 4, then calls another routine (3 times in a row), then adds 1 to a fixed memory address, then returns.
- `initialize_control_parameters`: Sets a 16-bit value to 8 in a global variable, calls three other routines, and then checks if a value in d6 is 104 or 105; if it is 105, it calls another routine and clears a byte in a global variable, otherwise it returns.
- `frag_bsr_bset_rts`: Short code fragment that calls another routine, then sets bit 1 of a fixed memory address, then returns.
- `process_joystick_input`: Iterates a loop 999 times, checking bits in a hardware register and calling another routine based on the resulting value and specific bit patterns.
- `compare_and_update_bounding_boxes`: Saves four 16-bit values from registers into a table, calls another routine, and then compares the retrieved values to determine if specific coordinate ranges overlap or meet certain conditions.
- `frag_lsl_addi_rts`: Short code fragment that shifts d2 left by 4, then shifts d3 left by 4, then adds 88 to d3, then shifts d4 left by 4, then adds 15 to d4, then shifts d5 left by 4, then adds 103 to d5, then returns.
- `call_scroll_raster`: Wrapper that calls the graphics library function ScrollRaster and returns its result to the caller.
- `shift_memory_left`: Copies bytes from a source table to a destination offset within the same table, shifting data left by one byte, and clears the final byte if a loop completes.
- `shift_memory_right`: Copies bytes from a source table to a destination offset within the same table, shifting data right by one byte, and clears the final byte if a loop completes.
- `shift_memory_right_ten`: Copies bytes from a source table to a destination offset within the same table, shifting data right by ten bytes, and clears the final byte if a loop completes.
- `shift_memory_left_ten`: Copies bytes from a source table to a destination offset within the same table, shifting data left by ten bytes, and clears the final byte if a loop completes.
- `verify_and_increment_data`: Checks a bit in a status byte and, if set, increments several counters and performs a byte-by-byte comparison of two memory buffers for a length of forty-nine bytes.
- `update_status_byte`: Calls two different routines using pointers to specific memory locations, and if a global variable is zero, sets a byte at offset 6 of a structure to 17.
- `execute_timed_loop`: Calls two routines, writes 30 to a 16-bit global variable, writes 1 to an 8-bit global variable, clears a 16-bit global variable, calls a library function, calls another routine, and then enters a loop that repeats 100 times, incrementing the 16-bit global variable each iteration, before clearing that variable and calling a final routine.
- `copy_and_verify_data`: Compares a 16-bit value at an offset of a global variable to 12848; if they match, it stores a pointer to a table in another global variable, calls two routines, copies three 32-bit words from the table to a destination, and then enters a loop that calls other routines until d5 is 8 and d6 is 104 or 105.
- `handle_intuition_requests`: Calls a routine using a pointer from a global variable, and if the result is negative, it calls another routine, clears several global variables, and returns; otherwise, it calls a routine to handle a gadget, enters a loop that calls other routines based on a value in a global variable, and eventually calls a routine to end the request.
- `search_and_copy_table`: Searches a table for a byte matching a masked value from another table, and if found, copies a sequence of words from a source to several global variables and sets a pointer.
- `update_selection_list_elements`: Updates a selection list by calculating an index based on a value from a structure, modifies several global variables, and calls another routine to refresh the display.
- `copy_and_format_string`: Calculates a loop count based on a division of the difference between two values, copies bytes from a source table to a destination buffer using nested loops, and then copies a string from a global variable to that buffer while calling another routine.
- `update_segment_metadata_and_wait`: Updates two 16-bit values and a byte in a structure, copies a longword to a new location, and enters a loop that waits for the vertical blanking period and calls several routines until specific values are met in two registers.
- `calculate_timer_interval`: Reads three bytes from CIA registers to form a 24-bit value, divides it by 50, and if the result differs from a global variable, updates that variable and calls another routine.
- `decrement_and_update_counter`: Increments a global 16-bit value, decrements another global 16-bit value if it is not zero, and if it is zero, increments a third global value, sets a byte in a global variable to 17, and calls two other routines.
- `format_and_calculate_score`: Clears several global variables, copies a string and a sequence of words into memory, calls another routine, and performs a series of multiplications and divisions to store a calculated value in two global variables.
- `frag_movea_move_moveq_bset_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d1, then loads 0 into d0, then sets bit d1 of d0, then calls another routine, then returns.
- `process_message_queue`: Enters a loop that retrieves messages from a queue using a library call and replies to each message using another library call until the queue is empty.
- `find_string_length`: Searches for a null terminator starting from offset 49 of a table and stores the resulting index and a derived value into two global variables.
- `frag_movea_moveq_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then loads 0 into d0, then loads 0 into d1, then calls another routine (2 times in a row), then returns.
- `call_load_r_g_b4`: Library stub: loads its arguments and the graphics library base, calls LoadRGB4 and returns its result to the caller.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `update_list_elements`: Calls another routine, modifies three global variables, and then enters a loop that calls another routine sixteen times while incrementing a pointer and updating a global variable.
- `frag_movea_clr_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a0, then clears d0, then clears d1, then calls another routine, then returns.
- `frag_move_rts`: Short code fragment that copies 6144 to a fixed memory address, then copies 0 to a fixed memory address, then copies 60 to a fixed memory address, then copies 6550 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then returns.
- `frag_clr_bsr_cmpi_bcc_mulu_add_bra_rts`: Short code fragment that clears d1, then calls another routine, then compares d2 with 10, then branches if the carry flag is clear, then multiplies d1 by 10 (unsigned), then adds d2 to d1, then jumps to another point in the code, then returns.
- `frag_clr_move_subi_rts`: Short code fragment that clears d2, then copies the memory at a0 (advancing a0) to d2, then subtracts 48 from d2, then returns.
- `frag_divu_bsr_rts`: Short code fragment that divides d0 by 1000 (unsigned), then calls another routine, then divides d0 by 100 (unsigned), then calls another routine, then divides d0 by 10 (unsigned), then calls another routine (2 times in a row), then returns.
- `write_and_divide_bytes`: Writes a series of bytes to the memory location pointed to by a0, performing a 16-bit division on d0 using specific constant divisors before calling another routine multiple times.
- `frag_addi_move_clr_swap_rts`: Short code fragment that adds 48 to d0, then copies d0 to the memory at a0 (advancing a0), then clears d0, then swaps the halves of d0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address (3 times in a row), then returns.
- `process_conditional_reads`: Performs a series of conditional reads from a table based on values in d0, calling other routines for each successful check, and finally sets or clears bit 1 of a global variable.
- `swap_table_values`: Swaps the 16-bit values stored at two global memory locations and calls another routine.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `frag_movea_move_clr_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then clears d3, then calls another routine, then returns.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_write_2`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `execute_blitter_transfer`: Calls two routines, configures the blitter with a destination address, pattern, and size derived from memory locations and arithmetic, then calls two more routines before returning.
- `loop_blitter_transfers`: Executes a loop four times, setting blitter parameters and performing transfers to incrementing memory locations using a pointer from a table.
- `loop_blitter_transfers_alt`: Executes a loop four times, setting blitter parameters with a specific mode and size, and performing transfers to incrementing memory locations using a pointer from a table.
- `handle_system_errors`: Performs a series of blitter transfers in a loop and then executes multiple conditional branches that call various library routines to handle errors or clean up resources.
- `update_audio_and_tables`: Searches through a data block, and if a condition is met, fills a table with calculated addresses, clears a series of 32-bit values, and resets the four audio volume registers.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels`: Increments a counter in a global variable and, if it exceeds three, resets it and updates four audio channel registers with values from a structure.
- `update_sprite_and_audio_parameters`: Updates sprite coordinates and frame data by modifying values in a structure based on a nibble extracted from a byte, then performs complex audio register updates by calculating values from a table and calling another routine four times to configure hardware registers and DMA.
- `update_sprite_attributes`: Reads a value from a memory location to determine an index, then fetches sprite coordinate and frame data from a table to update a sprite structure.

### 10

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `execute_callback_and_store_pointer`: Calls a function via a pointer at an offset from a structure in a6, and if the result is non-zero, stores the value of a0 into a structure at offset 34 of the returned pointer before calling another function via a pointer at an offset from a6.

### diskfont.library

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `initialize_font_handle_structure`: Attempts to open two library resources via offsets in a base pointer; if both succeed, it initializes a linked list structure at an offset within the provided pointer, otherwise it calls cleanup routines and returns zero.
- `unlink_and_unload_segments`: Iterates through a linked list of structures, unlinking nodes and calling a routine to unload segments if a 16-bit value at offset 84 is less than 1.
- `update_linked_list_node`: As library code, it checks two 16-bit values at offsets 56 and 64 of a structure in a6; if both conditions are met, it calls two functions via pointers at offsets from a6, calls a third function via a pointer at an offset from a6, and then swaps two pointers in a structure to perform a linked list insertion, otherwise it sets bit 7 of a byte at offset 14 of the structure in a6 and returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_bne_btst_beq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_scaled_offset`: Library code that computes an integer from two structures using subtraction, scaling, and a loop that subtracts values from a global table based on byte comparisons, then returns the result.
- `load_and_install_disk_font`: The routine opens a disk font file, reads its header, allocates memory for the font data, loads the segment, and installs the font into the graphics system by adding it to the font list.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_3`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_addq_tst_bne_move_jsr_rts`: Short code fragment that adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_cmp_beq_bge_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was zero, then copies the memory just below a1 (moving a1 down) to d0, then compares d0 with the memory at a0, then branches if the comparison was greater or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_move_bne_moveq_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 to d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `find_last_occurrence_in_string`: The routine receives a pointer to a zero-terminated string and a byte value, determines the string length via a library call, then walks backwards from the end to find the last occurrence of the byte and returns its pointer.
- `find_delimiter_and_advance_pointer`: The routine searches a string for delimiters and advances the pointer past the first found delimiter, returning the adjusted pointer.
- `parse_font_resource_data_3`: Iterates through a linked list of font resource entries to populate a metadata structure, copying string data into a buffer and setting type, offset, and flag fields.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to a1, then loads 1 into d4, then jumps to another point in the code.
- `count_and_copy_font_metadata`: Iterates through a null-terminated string to count its length, then checks if the length plus ten is within a specified limit.
- `parse_font_resource_data_2`: Iterates through a data block to populate a structure with font metadata, including a type field, a pointer, and bitwise-modified flags.
- `parse_font_resource_data`: Opens a file, reads a string, and if a specific condition is met, iterates through a data block to copy structured font information into a destination table.
- `count_null_terminated_string`: Increments a counter in d4 while iterating through a null-terminated string in a1.
- `copy_font_data_and_read_disk`: Copies a sequence of bytes from a source buffer to a destination buffer using a loop, then calls a routine to read data from the disk and checks if the read operation was successful and if a specific word at a negative offset from a pointer equals 61440.
- `parse_font_resource_data_loop`: Iterates through a data block to populate a structure with font metadata, including a type field, a pointer, and bitwise-modified flags.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `build_disk_font_table`: Allocates memory for a font table and populates it by iterating through a list of font entries, copying specific byte values from the source entries into the new table structure.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `frag_movea_move_jsr_addq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory just below a0 (moving a0 down) to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Contact (1990)(Double Density)[m Bootblock].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `build_copper_gradient_list`: Writes a copper list into memory as two blocks of fifteen entries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_and_wait_vblank`: Clears two large memory blocks, performs a scaling calculation on a table of values, configures the interrupt and DMA control registers, initializes two copper lists, and enters a loop that waits for the vertical beam position to match a specific coordinate before performing several routine calls and toggling DMA channels until a disk status bit is set.
- `update_sprite_positions_and_counters`: Writes eight 32-bit values to the hardware sprite position registers and increments a large series of byte-sized counters located in a data table by various small integer amounts.
- `configure_blt_dma_2`: Sets several hardware registers for the Blitter and DMA controller, stores a routine address in a global variable, and then returns using an exception return.
- `frag_move_clr_rte`: Short code fragment that copies the status register to the stack, then copies 64 to a fixed memory address, then copies 16383 to a fixed memory address, then copies 49152 to a fixed memory address, then clears a fixed memory address, then copies the top of the stack to the status register, then returns from the exception.
- `configure_blitter_hardware`: Sets the interrupt request register to 64, calculates a value by adding 14490 to a value from a global variable, and writes several values to the blitter and custom hardware registers before storing a routine address in a global variable and returning via an exception return.
- `process_data_table_2`: Loops through a table to divide each 16-bit word by 128 and store the result, then performs a second loop to clear every third word in the table until a specific marker is found.
- `calculate_coordinate_transform_2`: Updates two global variables by performing complex arithmetic involving multiple multiplications, subtractions, and divisions using values from two tables and a third table for scaling.
- `compare_table_values`: Configures several hardware registers via a pointer in a6, reads two bytes from a table, performs bitwise shifts and comparisons on values retrieved from another table using those bytes, and calls another routine if the values are not equal.
- `update_blitter_parameters_2`: Calculates a value based on the difference between two inputs, performs a bitwise XOR on a memory location using a value from a table, and updates several Blitter registers and a structure in a6.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (cmp.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_blitter_context`: Clears a 16-bit word at offset 102 of a structure, sets a 32-bit value at offset 68 to all ones, copies a 32-bit value from a global variable to offset 84, sets offset 64 to one million, stores the address of this routine into a global variable, and writes three 16-bit values to offsets 156, 154, and 88 of the structure before returning.
- `setup_blitter_dma`: Checks a byte in a global variable; if it is zero, it sets several DMA and Blitter registers, stores a routine address in a global variable, and returns via an exception; otherwise, it decrements the global variable and branches to another routine.
- `frag_movea_jsr_move_ori_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies 135 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then merges 49152 into a fixed memory address, then copies a fixed memory address to a fixed memory address, then merges 33024 into a fixed memory address, then returns.
- `initialize_graphics_system_2`: Configures interrupt and DMA control registers, opens a library, sets a coprocessor pointer, and then calls a routine to clear a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_bytes_with_stride`: Copies eight bytes from a source pointed to by a2 to a destination calculated from a global variable and a base address, incrementing the global variable by one and using a stride of 42 bytes between destination writes, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_subi_lsl_lea_adda_bsr_bra`: Short code fragment that subtracts 65 from d0, then shifts d0 left by 3, then loads the address of a fixed memory address into a2, then adds d0 to a2, then calls another routine, then jumps to another point in the code.
- `initialize_structure_data`: Sets several fields in a structure pointed to by a6, then enters a loop that iterates 88 times to read values from a table and update the structure with calculated offsets and bit-shifted values.
- `frag_clr_sub_move_rts`: Short code fragment that clears d0, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address, then returns.
- `copy_and_transfer_data`: Copies 58 words from a source to a global variable, stores the first word of that global variable into another location, and then copies 22 longwords from the global variable to a different destination.
- `copy_and_transfer_data_variant`: Copies 58 words from a source to a global variable, stores the first word of that global variable into another location, and then copies 21 longwords from the global variable to a different destination.
- `update_audio_and_sprite_data_3`: Checks a byte from a table to decide whether to initialize DMA and update four audio period registers from a table, or to update a value in a structure and call another routine.
- `update_audio_and_sprite_data`: Checks a global flag to either initialize DMA and update four audio period registers from a table or, otherwise, iterates through a list of four data structures to update sprite attributes and hardware registers including audio period and blitter data.
- `update_blitter_sprite_data`: Iterates through a list of data structures to update sprite positions and attributes using the Blitter and custom hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### Contact (1990)(Double Density)[m Bootblock].adf:cascade#unpacked

- `initialize_system_and_main_loop`: Clears two memory blocks, performs a mathematical transformation on a table of values, and configures hardware registers including DMA and interrupts.
- `update_sprite_positions_and_increment`: Updates eight sprite pointer registers with values from a table and increments a series of byte-sized counters located in two parallel memory blocks by various small integer amounts.
- `configure_blt_dma`: Sets Blitter control registers, configa, and Blitter mode, waits for DMA to be disabled, and then stores a new Blitter function pointer into a global variable before returning via RTE.
- `frag_move_clr_rte_2`: Short code fragment that copies the status register to the stack, then copies 64 to a fixed memory address, then copies 16383 to a fixed memory address, then copies 49152 to a fixed memory address, then clears a fixed memory address, then copies the top of the stack to the status register, then returns from the exception.
- `configure_blitter_dma_2`: Sets several hardware registers and a global variable using values from a table and a routine, then returns via an exception return.
- `process_data_table`: Iterates through a table, dividing each word by 128 after a left shift, and then performs a second pass to clear every third word if a specific marker is found.
- `calculate_coordinate_transform`: Updates two global words and then enters a loop that performs complex fixed-point multiplication and division using values from two tables to write new coordinates to a third table.
- `update_blitter_parameters_3`: Updates several hardware registers via a structure in a6, then reads two bytes from a table to use as indices into another table, performs arithmetic on the retrieved values, and calls another routine if a comparison fails before checking for an end marker byte.
- `update_blitter_parameters`: Calculates a value based on the difference between two inputs, performs an XOR operation on a memory location, and updates a structure with various calculated widths and offsets while waiting for DMA to clear.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `setup_blitter_parameters`: Clears a 16-bit value at offset 102 of a structure in a6, writes 32-bit values to offsets 68, 84, and 64 of the structure, stores a value from a table into offset 84, writes a routine address into a global variable, and writes 16-bit values to offsets 156, 154, and 88 of the structure before returning.
- `configure_blitter_dma`: Checks a byte at a global address and, if it is zero, writes specific values to several hardware registers and a memory location, then returns via an exception return.
- `frag_subq_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then copies the top of the stack to the status register, then jumps to another point in the code.
- `forbid_and_mask_interrupts`: Calls a routine via a pointer in a6, then writes 135 to a fixed address, stores a global pointer, and merges 49152 and 33024 into fixed memory addresses via bitwise OR.
- `initialize_graphics_system`: Configures interrupt and DMA control registers, opens a library, sets coprocessor pointers, and clears a memory location.
- `frag_moveq_lea_adda_addq_move_dbra_rts`: Short code fragment that loads 7 into d7, then loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then adds 1 to a fixed memory address, then copies the memory at a2 (advancing a2) to the memory at a1, then adds 42 to a1, then loops back while counting down d7, then returns.
- `parse_command_stream`: Reads bytes from a buffer in a4 and either increments a global word by specific amounts, performs a comparison against a table, or calls another routine based on the byte value.
- `execute_blitter_list`: Sets Blitter parameters, iterates through a list of values to calculate offsets, and performs multiple DMA transfers to update memory with calculated values.
- `process_byte_stream`: Iterates through a buffer to find a non-zero byte, then either copies a sequence of bytes from a table to a fixed memory location or performs a lookup and copy from a table.
- `frag_clr_sub_move_rts_2`: Short code fragment that clears d0, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address, then returns.
- `copy_data_blocks`: Copies 58 words from one memory location to another, stores the original first word into a global variable, and then copies 22 words from the source to a different destination using a stride of 4 bytes.
- `copy_and_update_data_tables`: Copies fifty-eight words from one table to another, stores the first word of the source table into a global variable, and then copies twenty-one longwords from the source table to a different destination table.
- `update_audio_and_sprite_data_alt`: Checks a byte from a table to decide whether to initialize DMA and update an audio period register, or to update a value in a structure and call another routine.
- `update_audio_and_sprite_data_2`: If a global flag is zero, it initializes DMA and updates the audio period register by iterating through a table to fetch and modify values based on bitwise flags.
- `update_sprite_and_blitter_data`: Iterates through a list of data structures to update sprite vertical positions and Blitter source addresses using values from a table.
