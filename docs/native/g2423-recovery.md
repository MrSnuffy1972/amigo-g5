# Game 2423 (caesar deluxe (1993)(impressions)[cr atx](disk 1 of 2)[hd]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02423). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1809648 top-level bytes in 110 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 30 of 30 units identical (bytes and relocations), 15 raw-word lines |
| Functions named and described | pass, 640 of 640 named (1 author symbols), 640 of 640 described (157 by rule, 267 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1563 of 1563 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9452 of 9492 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 526837 |
| code | 34200 |
| data | 290069 |
| padding | 32334 |
| unused | 926208 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:installto | 2 | 477 | 2 |
| ram-handler | 2 | 10 | 1 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:assign | 2 | 375 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:echo | 2 | 161 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:Anthrox | 6 | 251 | 6 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:cd | 2 | 294 | 5 |
| installto | 2 | 477 | 2 |
| assign | 2 | 375 | 2 |
| echo | 2 | 161 | 2 |
| cd | 2 | 294 | 5 |
| install.exe | 3 | 1608 | 140 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:INSTALL.EXE | 3 | 1649 | 140 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:trainer | 3 | 182 | 9 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:play | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:assign | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:echo | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:lab | 1 | 2 | 1 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:skip | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:csr.exe | 8 | 228 | 17 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:failat | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:Anthrox | 6 | 250 | 17 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:cd | 2 | 294 | 5 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:endif | 1 | 2 | 1 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:caesar.boot | 1 | 31 | 1 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:if | 2 | 117 | 2 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:bootblock | 1 | 10 | 1 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1675 | 48 |
| Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:Anthrox#unpacked | 2 | 1675 | 109 |
| Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:Anthrox#unpacked | 2 | 1670 | 109 |

## Cases handled

- runtime segment an address: 1314 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- caesar deluxe (1993)(impressions)[cr atx](disk 1 of 2)[hd]/Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:Anthrox: crunched executable decrunched by XFDMaster (Imploder (xfd), 12208 -> 25784 bytes), 10 of 11 windows confirmed in reference RAM: recovered as a hunk executable
- caesar deluxe (1993)(impressions)[cr atx][a](disk 2 of 2)[fd]/Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:csr.exe: Imploder (xfd) stream found by ancient scan (113624 -> 261180 bytes) but only 0 of 114 sampled windows are in reference RAM: not used
- caesar deluxe (1993)(impressions)[cr atx][a](disk 2 of 2)[fd]/Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:Anthrox: crunched executable decrunched by XFDMaster (Imploder (xfd), 12208 -> 25784 bytes), 10 of 11 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 29 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 28 immediate, 1 address
- caesar deluxe (1993)(impressions)[cr atx][a](disk 2 of 2)[fd]/Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:csr.exe: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:trainer

## Copy protection found

- none found

## Functions


### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:installto

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: If the destination pointer is set, copies sixteen 32-bit values from a fixed table into it, then calls a stored routine pointer.

### ram-handler

- `copy_memory_then_jump_entry`: Program entry: calls the exec library CopyMem function through the library base, then makes an indirect jump through a jump table the decompiler could not recover, so control passes to a routine that cannot be identified from the evidence.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:assign

- `find_max_and_prepare_buffer_6`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_header_longs_then_call`: Copies sixteen 32-bit values from a fixed table at a structure offset into a destination when one is supplied, then calls a stored routine pointer.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:echo

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value in a field, then, if a condition is met, writes a small header of sixteen consecutive values into a buffer and stores a routine pointer.
- `copy_buffer_and_call`: Copies a fixed block of sixteen words from a source table into a destination buffer when the buffer pointer is valid, then jumps to a routine whose address was passed in.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:Anthrox

- `initialize_aga_patch`: Executes a loop of function calls and checks a structure value against a specific bitmask to update a global variable.
- `decrement_until_minus_one`: Decrements a local counter until it reaches minus one, then returns, acting as a short busy wait.
- `decode_packed_bitstream_entry`: Starts a decompression routine: it clears the instruction cache through the exec library, then decodes a packed stream by reading bits and copying groups of bytes, and calls a helper at the end when a size field is large enough.
- `decode_backward_copy_runs`: Decompresses a packed stream by reading bits, decoding run lengths and distances from the stream, and copying earlier output bytes backwards into place until the output counter is exhausted.
- `decode_backward_literal_runs`: Second variant of the backward decompressor, using byte-sized state: it reads bits and writes decoded bytes from the end of the output buffer backwards until the counter runs out.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:cd

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries to find the maximum value in a field, then writes a small header block containing that value and a sequence of incremented words.
- `copy_buffer_and_call_2`: Copies a fixed block of sixteen words from a source table into a destination buffer when that buffer is not null, then hands control to another routine.
- `initialize_graphics_context_2`: Loads several values from memory locations, performs multiple calls to a routine through a register, stores results, and handles conditional logic based on comparison outcomes.
- `initialize_graphics_context`: Loads several values from memory locations, performs multiple calls to a routine through a register, stores results, and handles conditional execution based on memory tests.
- `initialize_graphics`: Loads several values from memory locations relative to a2 register, performs multiple calls to a routine through a5 register, stores results in memory, and handles conditional logic based on comparisons between pointers and values.

### installto

- `find_max_and_prepare_buffer_7`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_words_then_call`: Copies a fixed number of words from a source table into a destination buffer when the destination is valid, then calls another routine.

### assign

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries to find the maximum value in a field, then, when a condition holds, writes a small header of sixteen consecutive values into a buffer and copies sixteen 32-bit values from a fixed table to a destination pointer before invoking a stored routine pointer.
- `copy_words_and_call`: Copies a fixed block of words from a source table into a destination buffer when the buffer pointer is valid, then invokes another routine.

### echo

- `find_max_and_prepare_buffer_8`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_words_then_call_2`: Copies a fixed number of words from a source table into a destination buffer when the buffer is not null, then calls another routine.

### cd

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries to find the maximum value in a field, then, if a condition is met, writes a small header of sixteen consecutive values into a buffer and copies sixteen 32-bit values from a fixed table into a destination pointer before invoking a stored routine pointer.
- `copy_words_then_call_3`: Copies a fixed number of 32-bit words from a source table into a destination buffer pointed to by a stack argument, stopping early if that argument is null, then invokes a routine whose address is held in a global.
- `initialize_graphics_context_3`: Loads several values from memory locations, performs multiple calls to a routine through a register, stores results, and handles conditional execution based on comparison outcomes.
- `load_and_process_data`: Loads data from memory locations relative to a2 register, performs multiple operations including calls to another routine through a5, and stores results in memory.
- `initialize_graphics_2`: Loads several values from memory locations relative to a2 register, performs multiple calls to a routine through a5 register, stores results in memory, and handles conditional logic based on comparisons between pointers and values.

### install.exe

- `setup_display_menu_loop_b`: Program entry point: it saves the library and interrupt state, writes display, sprite and DMA control registers, clears a block of variables and waits briefly, then reads key presses in a loop until Return ends the menu or Escape jumps to shutdown, after which the saved state is restored.
- `init_display_chips_menu_b`: Runs the same chip setup and key-driven menu loop as the program entry, reached through a handler pointer; the dos and exec library calls named in the evidence are made through the saved library base.
- `copy_entry_into_slot`: When the entry counter is below one, copies a fixed block of 48 bytes from a table into the slot selected by the current entry index and then advances that index.
- `scan_entries_restore_registers_b`: Walks the stored entries calling a check routine on each until one reports a match; if none matches it returns, otherwise it writes back saved display and DMA control values with the enable bit set and jumps through a stored routine pointer.
- `invoke_and_dispatch_routine`: Invokes a routine whose address is read from a table and stores the result in a global variable, then computes a pointer into a global table indexed by another global and sets up a few more globals before calling a second routine that branches based on a flag.
- `lock_caesar_dir_submit_request`: Carries the same slot submission body as the preceding routine, while the evidence also lists a directory lock and a change of current directory that refer to the caesar directory on the hard disk.
- `create_caesar_directory_b`: Creates the caesar directory on the hard disk through the dos library, keeps the returned lock, and releases that lock again.
- `handle_text_entry_key_b`: Appends the pressed character to a fixed-length name buffer and advances the cursor, holding it at the buffer end; on the backspace code it clears the previous position and steps the cursor back, never below the start, and returns the character read.
- `handle_text_entry_key`: Handles one key of text entry: a normal key is stored in the input buffer and the position advances up to a maximum.
- `apply_default_parameter_values_b`: Stores five default numeric settings, sixty, seventy, two hundred, eight and four, into global variables and then calls a helper to apply them.
- `call_seven_routines_in_order`: Calls seven helper routines one after another and returns, with no data handling of its own.
- `run_eight_setup_steps`: Calls eight routines in a fixed order with no logic of its own.
- `execute_setup_sequence`: Writes the value 777 to a hardware register at offset 180 of the custom chip memory, copies three long values from a table to another location, calls a text processing routine, formats two decimal numbers into fields, waits for a flag and then invokes a routine six times.
- `initialize_storage_fields`: Saves register contents to the stack, writes zero to a memory location at offset f6c, writes the value 1580 to a memory location at offset fac, writes zero to a memory location at offset fb4, copies a value from one memory location to another, calls another routine with a relative offset, compares a word value with one and branches if equal, then restores register contents from the stack and returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `call_seven_routines_in_order_2`: Calls seven helper routines one after another and returns, with no data handling of its own.
- `call_seven_routines_in_order_3`: Calls seven helper routines one after another and returns, with no data handling of its own.
- `wait_until_status_word_matches`: Repeatedly calls an unnamed routine while a global flag stays zero, and repeats this wait until a second global word holds the value thirteen.
- `call_two_unnamed_routines`: Calls two unnamed routines in sequence and returns.
- `chain_two_routine_calls`: Calls two unnamed routines back to back and returns.
- `call_unnamed_routine_twice`: Calls the same unnamed routine twice in succession and returns.
- `clear_table_entries`: Writes zero to each of 10,000 consecutive 32-bit longwords starting at the pointer it is given.
- `call_single_unnamed_routine`: Calls one unnamed routine and returns.
- `copy_memory_block`: Copies 10,000 consecutive 32-bit longwords from a source pointer to a destination pointer, advancing both pointers after each word.
- `stub_return_only`: Contains only a return and is not called from anywhere in the file.
- `clear_globals_and_memory_block`: Sets four global variables to zero, then zeroes a block of memory in ten passes that each clear three consecutive 32-bit longwords.
- `clear_table_entries_2`: Clears a block of four-byte entries in a table by writing zeros through a pointer in a loop.
- `clear_globals_and_memory_block_2`: Zeros four global variables, then loops nine times writing zeros to three consecutive 32-bit words through a pointer, clearing a contiguous block of memory.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then copies 0 to a fixed memory address, then returns.
- `frag_btst_bne_beq_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_btst_beq_bsr_dbra_rts`: Short code fragment that copies 8 to d2, then copies 100 to d0, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then calls busy_wait_countdown, then loops back while counting down d0, then loops back while counting down d2, then returns.
- `invoke_callback_and_store_result`: Calls a routine whose address is read from a global table at a fixed offset, and stores the return value in a global variable only when that value is non-zero.
- `open_read_close_file`: Opens a file through a dos library wrapper, then reads a value and stores it in a global variable and closes the file.
- `write_data_and_close_file`: Sets a global flag to one on first use, then opens a file and, when that succeeds, writes through a dos library wrapper and closes the file.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `invoke_table_routine_store_result`: Calls a routine chosen from a global table by a fixed offset and stores its return value in a global variable.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `lock_dos_path_handle`: Calls the dos Lock function through the library base to obtain a lock, stores the returned value in a global variable, then calls one unnamed routine.
- `scan_directory_entries`: Examines a directory entry, then repeatedly fetches the next entry and calls an unnamed routine on each one.
- `frag_move_bra`: Short code fragment that copies 3896 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 3902 to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 3908 to d1, then jumps to another point in the code.
- `process_directory_entries`: Initializes a counter and a long value, calls a routine through an address table, stores the result to a global variable, copies data into a slot, processes entries in a loop up to 200 times, and calls another routine with a fixed memory address.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls call_routine_six_times, then calls set_flag_and_return, then returns.
- `set_flag_and_return`: Sets a global flag to one and returns the value that was passed to it on the stack.
- `set_flag_and_return_3`: Sets a global flag variable to one and returns the value that was already in the return register without any further processing.
- `call_once_and_return_byte`: On its first use, sets a global flag to one and calls an unnamed routine, then returns the byte that routine produced.
- `set_flag_if_unset`: Sets a global flag to one only when it is still zero, then returns a value held in a register.
- `cache_first_routine_result`: It uses a global variable as a one-shot guard so the wrapped routine runs only on the first call.
- `guard_once_call_routine`: Uses a global variable as a one-shot guard so its body runs only the first time it is called.
- `set_flag_and_invoke_callback`: Sets a global flag to one only when it is still zero, then calls a routine whose address is read from a table and stores the return value in a global variable only when that routine reports success.
- `check_interrupt_enable_bit`: Writes a fixed control value to a hardware-mapped global, then reads the interrupt enable register and calls an unnamed routine only when one interrupt enable bit is set.
- `handle_custom_interrupt`: Saves register contents to the stack, loads addresses from custom hardware registers, performs bitwise operations on two values, checks if bit 5 is set in the result, and if so, writes 32 to another hardware register and calls a routine before returning from interrupt.
- `initialize_offset_fields`: Sets an initialised flag, stores a base value into one field of a structure, then stores four more values spaced 8000 apart from that base into the following fields.
- `tiny_ori_2`: Small routine of 1 instruction that merges 0 into d7.
- `update_bit_table_after_delay`: Saves a control variable, writes a short sequence of control values, and waits through a countdown loop of about a thousand passes.
- `update_bit_table_after_delay_2`: Saves a control variable, writes a short sequence of control values, and waits through a countdown loop of about a thousand passes.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `update_bit_table_after_delay_3`: Saves a control variable, writes a short sequence of control values, and waits through a countdown loop of about a thousand passes.
- `clear_table_byte_and_flag`: Clears one byte in a table addressed by a pointer plus an index, and zeroes a second variable.
- `wait_for_flag_then_dispatch`: Spins until a global variable becomes non-zero, then calls one of two unnamed routines depending on whether a pointer global holds the address of a global variable.
- `stub_infinite_loop`: Loops forever with no operations and never returns.
- `stub_infinite_loop_2`: The decompiled body is an empty infinite loop and no caller in the file reaches it.
- `set_global_pointers`: Stores the address of one global variable into three other global pointer variables and returns.
- `set_global_pointers_2`: Assigns the address of a global variable to three other global variables and returns without further processing.
- `nested_loop_calls`: Runs an outer loop of fifteen passes and an inner loop of thirty-two passes.
- `run_three_routines_in_order`: Calls three unnamed routines in order and returns, with no loop, condition or data access of its own.
- `store_low_register_words`: Calls three routines in turn and stores the low word of a data register left by each call into separate global variables.
- `copy_two_words`: It moves two words from one memory location to another, copying them through a temporary register.
- `extract_nibble_fields`: Reads a global value and splits its lowest three 4-bit fields into three separate global variables, one field per variable.
- `store_packed_table_entry`: Builds a 16-bit value from two global nibble fields and a fixed value, and stores it into a table entry at an index shifted left by one.
- `load_table_entry_word`: Reads a 16-bit value from a table at an index held in a global variable and stores it into another global variable.
- `copy_masked_palette_words`: Calls one unnamed routine, then copies 32 16-bit words from a source pointer into a global table, keeping only the low twelve bits of each word.
- `decode_packed_color_entries`: Calls one routine, then decodes the 32-entry packed color table held in a global variable.
- `busy_wait_delay_loop`: Burns time with a nested countdown: an outer loop of 2500 passes, each running a short two-pass inner loop.
- `call_routine_seven_times`: Calls one unnamed routine seven times in a row and returns.
- `call_routine_six_times`: Calls one unnamed routine six times in a row and returns.
- `call_until_zero_result`: Repeatedly calls an unnamed routine and keeps going until its 16-bit result is zero, then returns.
- `busy_wait_countdown`: Spins a 16-bit countdown of about fifteen thousand passes as a timing delay, then returns.
- `tiny_ori_3`: Small routine of 1 instruction that merges 1 into d1.
- `write_decimal_digits_to_buffer`: Writes the decimal digits of a 16-bit value into a text buffer, filling from the last position backwards as ASCII character codes, then calls two unnamed routines.
- `write_digits_and_call_once`: Writes the decimal digits of a 16-bit value into a text buffer from the end backwards as ASCII character codes, then makes a single call to an unnamed routine.
- `format_decimal_string`: Writes the decimal digits of a value held in a register into a byte buffer pointed to by a pointer, using a reverse index, then calls another routine twice and restores a global variable from a saved copy.
- `blank_leading_zeros`: Walks a text buffer from the start and replaces each leading zero with a space, for as long as the next character is also a decimal digit.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_bne_beq_addi_subi_bra`: Short code fragment that copies 0 to d6, then compares an indexed entry from a1 with 48, then branches if the last result was not zero, then compares an indexed entry from a1 with 0, then branches if the last result was zero, then copies 32 to an indexed entry from a1, then adds 1 to d6, then subtracts 6 from the memory at a1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_beq_bne_bsr_bra`: Short code fragment that copies 0 to d6, then compares an indexed entry from a1 with 0, then branches if the last result was zero, then compares an indexed entry from a1 with 32, then branches if the last result was not zero, then compares an indexed entry from a1 with 32, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_beq_addi_bra`: Short code fragment that copies d6 to the stack, then copies an indexed entry from a1 to an indexed entry from a1, then compares an indexed entry from a1 with 0, then branches if the last result was zero, then adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `write_letter_digits_to_buffer`: Writes a 16-bit value into a text buffer backwards, encoding each digit as a letter counted from A, with a lowercase a for trailing zeros.
- `write_nibbles_as_hex_text`: Writes the five low nibbles of a value into a buffer as characters from a sixteen-character digit table, then calls two routines.
- `write_two_zero_padded_groups`: Splits a 32-bit value at ten thousand, stores the quotient and remainder packed into one global, and writes each part as four zero-padded decimal digits into a text buffer.
- `format_number_into_fields`: Splits a 32-bit value into its upper and lower halves and writes the decimal digits of each into two separate fields of a text buffer, padding leading positions with zeros, then calls another routine.
- `write_letter_digits_high_word`: Writes digits taken from the upper 16 bits of a 32-bit value into a text buffer backwards as letters, filling unused positions with a lowercase a.
- `write_letters_from_high_word`: Writes the upper 16 bits of a 32-bit value into a text buffer backwards as letter digits, starting each run with a lowercase a.
- `write_padded_high_word_digits`: Writes the decimal digits of the upper 16 bits of a 32-bit value over a field of zero characters, then writes a stored remainder as four zero-padded digits into a second field.
- `write_padded_digits_second_field`: Writes the upper 16 bits of a 32-bit value as decimal characters into a second field of a text buffer, padded with zeros, then calls one unnamed routine.
- `walk_text_with_parameters`: Loads four 16-bit parameters from the block at the A1 register into globals, then walks a zero-terminated byte string that follows them.
- `compute_bitplane_offset_and_shift`: Converts an x position and a row value into a byte offset in a bitplane whose rows are 40 bytes long and whose words hold 16 pixels.
- `compute_bitplane_offset_and_shift_2`: Converts an x position and a row value into a byte offset in a bitplane whose rows are 40 bytes long and whose words hold 16 pixels.
- `compute_index_store_globals`: It computes an index from a global word and multiplies another global word by 40, then stores the index and a low nibble of the first word into two globals.
- `build_offset_store_globals`: It derives an index from a global word and scales a second global word by 40, then saves the index and the low nibble of the first word into two globals.
- `compute_row_offset_and_call`: Computes a byte offset from the position word and a row value times forty, stores the low four bits of the position word separately, and returns after the calculation.
- `dispatch_by_mode_flag`: Checks a flag in a table indexed by a value and, when it is set, stores a pointer and dispatches to one of two routines depending on a mode value.
- `apply_bit_mask_pattern`: Reads five source bytes and shifts each into a bit mask, then clears and sets bits in five groups of longwords in a destination table chosen by a mode value.
- `apply_mask_to_two_planes`: Processes five source bytes, building a bit mask from each and clearing then setting bits in two destination tables.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `iterate_cell_grid`: Walks a rectangular range of cells row by row and column by column, setting the cell position globals and calling a routine for each cell.
- `write_pixel_across_five_planes`: Computes the word address of a pixel from its x and y values, then clears the pixel's bit in five plane words spaced 8000 bytes apart.
- `clear_and_set_plane_bits`: It resolves a pointer into a large word array, clears bit 15 of five spaced entries, then sets that bit in some of them based on individual flags in a global byte.
- `mask_plane_entries_by_flags`: It resolves a pointer into a large word array, clears bit 15 of five spaced entries, then conditionally sets that bit in some entries according to flags in a global byte.
- `apply_bitmask_to_buffer_segments`: Calculates a pointer to a memory buffer based on several global values and applies a bitmask to five specific segments of that buffer.
- `decode_run_length_stream`: Decodes a run-length compressed stream whose header holds a big-endian length word and two fill bytes.
- `decode_run_length_buffer_2`: Decodes a run-length encoded byte stream from a source buffer into a destination buffer.
- `merge_run_length_stream`: Decodes a run-length stream like the plain decoder, but combines each output byte with the byte already in the destination using a bitwise OR. Decoding stops when the decoded count reaches the header length.
- `or_merge_run_length_stream`: OR-merges a run-length stream into the destination, combining each decoded byte with the byte already there using a bitwise OR. Control bytes repeat a stream byte, repeat a fill byte from a global variable, or copy literal bytes, and decoding stops at the header length.
- `write_merged_run_length`: It expands a run-length stream, ORing each decoded byte into the destination and stopping when the destination limit is reached.
- `emit_merged_run_length`: It expands a run-length stream, ORing each decoded byte into the destination until the destination limit is reached.
- `stub_return_only_2`: Returns immediately without any work.
- `decode_run_length_skip_zero`: Decodes a run-length stream into a destination but leaves the destination unchanged wherever the byte to write is zero.
- `decode_skip_zero_run_length`: It expands a run-length stream into a destination, writing each byte only when it is non-zero and stopping at the destination limit.
- `write_nonzero_run_length`: It expands a run-length stream into a destination, storing each decoded byte only when it is not zero and stopping at the destination limit.
- `decode_run_length_skip_zero_2`: It writes a repeated byte to a destination a variable number of times, using the low six bits of a source byte as a count and skipping writes where the value is zero, then continues decoding further run-length entries until a terminator is reached.
- `stub_return_only_3`: Returns immediately without any work and is not called from anywhere in the file.
- `decode_bitstream`: Reads bits from a buffer and writes decoded bytes to memory while managing a bit stream, with conditional loops based on bit values and a global bit counter.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `process_bit_data`: Loads immediate value 2 into d1, calls another routine, compares result with immediate value 2, branches if less, compares result with immediate value 3, branches if equal, loads immediate value 8 into d1, calls another routine, copies data from d2 to d3, loads immediate value 12 into d1, then branches.
- `decode_bits`: Calculates a bit count, calls a bit reader routine, updates a buffer pointer, copies bytes from one location to another, and performs loop control based on a counter value.
- `return_constant_one`: Sets a global variable to one and returns immediately.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `open_installer_console_window`: Opens a console window through the dos Open function using a raw window specification from the file, and stores the returned handle in a global variable.
- `poll_input_character`: Checks with the dos WaitForChar function whether input is ready, and if it is, reads one byte with dos Read into a global variable.
- `read_input_byte_flagged`: Sets the input flag, reads one byte from the input handle with the dos library, and clears the flag again unless the byte is nonzero and below 123.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:INSTALL.EXE

- `setup_custom_chip_registers`: Program entry that calls one library function and then stores a fixed sequence of values into custom chip registers for interrupt, DMA, display and sprite control.
- `run_installer_hardware_setup`: Looks up the current task through exec, sets up display, sprite, DMA and interrupt hardware registers, and runs a long sequence of calls.
- `copy_entry_into_slot_2`: When the entry counter is below one, copies a fixed block of 48 bytes from a table into the slot selected by the current entry index and then advances that index.
- `scan_entries_restore_hardware`: Calls an unnamed routine on each table entry in order until that routine sets a flag.
- `setup_and_call_routine`: It stores a pointer into a global variable, sets up several fields in a structure, and then calls another routine, repeating the setup and call when a flag does not equal one.
- `lock_caesar_dir_submit_request_2`: Carries the same slot submission body as the preceding routine, while the evidence also lists a directory lock and a change of current directory that refer to the caesar directory on the hard disk.
- `copy_slot_three_words`: Calls a helper, then copies three consecutive stored values from the slot address held in a global variable into three other globals, and calls several more helpers.
- `create_directory_then_unlock`: Creates a directory with the dos CreateDir function, stores the returned lock in a global variable, and then releases a lock with the dos UnLock function.
- `edit_input_line_buffer`: Edits a text input line.
- `edit_input_line_buffer_2`: Edits a text input line.
- `store_fixed_parameters_and_run`: Stores five fixed numeric values, 60, 70, 200, 8 and 4, into global variables and then calls one unnamed routine.
- `run_eight_helper_sequence`: Calls eight helper routines in order with no logic of its own, so it is a fixed sequence of initialisation calls.
- `run_eight_setup_steps_2`: Calls eight routines in a fixed order with no logic of its own.
- `call_seven_routines_in_order_4`: Calls seven helper routines one after another and returns, with no data handling of its own.
- `call_routines_in_sequence_2`: It invokes a sequence of seven other routines in order and then returns.
- `call_routines_in_sequence_3`: Invokes a pair of unnamed routines twice in succession and then returns without modifying any data.
- `read_input_until_return`: It repeatedly reads a validated input byte and loops until the byte equals the carriage return value, then returns.
- `call_two_unnamed_routines_2`: Calls two unnamed routines in sequence and returns.
- `call_two_routines`: It invokes two other routines in sequence and then returns, performing no other operations.
- `call_two_routines_2`: Invokes one unnamed routine and then a second unnamed routine before returning.
- `clear_table_entries_3`: It clears a table of 10,000 32-bit entries by writing zero to each entry via a pointer, decrementing a counter from 9,999 down to -1.
- `call_single_unnamed_routine_2`: Calls one unnamed routine and returns.
- `copy_memory_block_2`: It copies a block of 10,000 32-bit words from a source pointer to a destination pointer by repeatedly storing each source word to the destination and advancing both pointers.
- `empty_routine`: It is empty, performing no operations and returning immediately.
- `clear_struct_and_table`: It zeroes four global variables, then loops nine times writing zero to three consecutive 32-bit words through a pointer, advancing the pointer by three each iteration, and returns.
- `clear_memory_block`: It clears a contiguous block of memory by repeatedly storing zero through a pointer.
- `reset_cohort_state`: It zeroes four global variables and then iterates nine times, writing zeros to three consecutive 32-bit words through a pointer that advances each pass.
- `frag_move_cmpi_beq_rts_2`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then copies 0 to a fixed memory address, then returns.
- `frag_btst_bne_beq_rts_2`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_btst_beq_bsr_dbra_rts_2`: Short code fragment that copies 8 to d2, then copies 100 to d0, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then calls busy_wait_countdown, then loops back while counting down d0, then loops back while counting down d2, then returns.
- `invoke_callback_and_store_result_2`: Calls a routine whose address is read from a global table, and stores its non-zero return value in a global variable.
- `chain_calls_store_result`: Calls one unnamed routine, and when it returns non-zero calls a second routine and stores that result in a global variable if it is not minus one, then makes a third call.
- `chain_calls_with_init_flag`: On first use sets a global flag to one and calls an unnamed routine.
- `call_open_store_handle`: Calls the dos Open function through the library base and stores the returned handle in a global variable.
- `call_dos_read_wrapper`: Calls the dos Read function through the library base and returns, with no other work.
- `invoke_callback_store_result_2`: Reads a routine address from a global table using an offset, invokes it, stores the result in a global, and returns.
- `call_dos_write_wrapper`: Calls the dos Write function through the library base and returns, with no other work.
- `call_dos_close_wrapper`: Calls the dos Close function through the library base and returns, with no other work.
- `lock_dos_path_handle_2`: Calls the dos Lock function through the library base, stores the returned lock in a global variable, then calls one unnamed routine.
- `lock_dos_path_handle_3`: Calls the dos Lock function through the library base, stores the returned lock in a global variable, then calls one unnamed routine.
- `scan_entries_cycle_colors`: Examines the first entry of a directory, then calls an unnamed routine and fetches further entries with ExNext.
- `stub_return_only_4`: Returns immediately without any work.
- `scan_df0_directory_entries`: Locks the DF0: path, examines it, then calls the next-entry function up to 201 times with a helper call on each pass, and finally unlocks the directory.
- `frag_move_bra_4`: Short code fragment that copies 4266 to d1, then jumps to another point in the code.
- `scan_directory_entries_2`: Iterates through directory entries starting at offset 4272, copying each entry into a slot until 200 entries are processed or a null entry is encountered, then performs a final delay.
- `set_flag_and_return_2`: Sets a global flag to one and returns the value that was passed to it on the stack.
- `set_flag_and_return_4`: It sets a global flag to one and returns the value that was passed in the stack slot as its result.
- `run_once_wrapper`: Executes a one-time initialization exactly once by checking a global flag, then forwards to a helper routine and returns its value.
- `execute_single_time`: Guards a block of code so it runs only on the first entry using a global flag, then delegates to a helper routine and returns its result.
- `guard_one_shot`: Performs a guarded one-shot setup by setting a global flag before calling a helper routine and returning its value.
- `ensure_single_run`: Ensures a routine body runs a single time by testing and setting a global flag, then returns the helper routine's value.
- `invoke_callback_store_result`: Invokes a routine whose address is read from a global table and stores its non-zero return value into a global variable.
- `check_interrupt_bit_and_call`: It writes a value to a global variable, checks a bit in an interrupt register, and calls another routine when that bit is set before returning.
- `handle_custom_interrupt_2`: Saves register contents to the stack, loads addresses from custom hardware registers, performs bitwise operations on two values, checks if bit 5 is set in the result, and if so, writes 32 to another hardware register and calls a routine before returning from interrupt.
- `initialize_offset_fields_2`: Sets an initialised flag, stores a base value into one field of a structure, then stores four more values spaced 8000 apart from that base into the following fields.
- `disable_interrupts_set_flag`: Disables interrupts, spins a delay loop, then updates a global flag and a memory location based on a bit of the saved interrupt state before restoring interrupts.
- `save_interrupt_state`: Saves the interrupt enable state, runs a short delay loop, records the state in a global variable, and restores the previous interrupt setting.
- `block_interrupts_delay`: Turns interrupts off, executes a fixed delay loop, and then re-enables them using the previously captured interrupt flag.
- `pause_interrupts_loop`: Disables interrupts, performs a short busy-wait loop, and restores the interrupt state captured at entry.
- `reset_keyboard_controller`: It disables interrupts, zeroes a global flag and a delay loop, then configures the keyboard controller register and sets or clears a bit in a global byte based on a saved value.
- `clear_slot_and_set_flag`: Zeros a global flag, writes zero to a byte addressed by a pointer and index, clears a bit in a global variable, sets that global to a constant, and returns.
- `wait_for_nonzero_and_call`: It spins until a global variable is non-zero, then calls another routine unconditionally, and calls another routine once more depending on whether a global variable equals a constant, otherwise calling a different routine.
- `infinite_loop_stub`: It contains an infinite loop with no operations, so it never returns.
- `call_pointer_routine`: It loads a pointer from a global variable and then calls another routine before returning.
- `assign_global_pointers`: Assigns the address of a global variable to three other global variables and then returns.
- `set_global_pointers_3`: It stores the address of a global variable into three separate global variables and then returns without performing any other operations.
- `nested_loop_calls_2`: It runs two nested loops, decrementing a counter from a start value down to zero.
- `store_shorts_between_calls`: Stores three incoming short values into global variables, issuing one call between each of the two remaining stores.
- `store_low_register_words_2`: Calls three routines in turn and stores the low word of a data register left by each call into separate global variables.
- `copy_global_value`: It loads a value from a global variable into a register, stores that value into another global variable, and then returns.
- `extract_nibble_fields_2`: It reads a byte from a global variable and splits it into three 4-bit fields.
- `store_table_entry_2`: It computes an index from a global variable and stores a 16-bit value built from two global variables and the address of another routine into a table at that index.
- `store_table_entry`: Reads a 16-bit value from a table using an index derived from a global variable and stores it into a global variable.
- `decode_color_table_2`: It iterates over a table of 16-bit words, extracting the three 4-bit nibbles from each word and storing their sum into a global array.
- `decode_packed_color_entries_2`: Calls one routine, then decodes the 32-entry packed color table held in a global variable.
- `delay_loop`: It runs a nested counting loop that decrements a short from a starting value down to -1, with an inner loop that decrements a second short from 1 to -1 on each outer iteration.
- `call_routine_repeatedly`: It stores a counter, then repeatedly calls another routine while decrementing the counter until it reaches its limit.
- `run_repeated_delay`: It runs a counting loop that calls another routine five times with a delay loop between calls.
- `run_spin_delay_loop`: Runs a counting loop that decrements a short from a fixed starting value down to -1.
- `spin_delay_loop`: It decrements a short from a fixed starting value down to -1 in a single counting loop.
- `convert_to_decimal_string`: It converts a positive integer into its decimal digit characters, writing one character per iteration to consecutive bytes of a buffer.
- `write_decimal_digits_to_buffer_2`: It writes the decimal digits of a value held in a register into a buffer pointed to by a pointer, storing each digit as an ASCII character in reverse order.
- `extract_digits_to_buffer`: It writes decimal digits of a value held in a register into a byte buffer pointed to by a pointer in a register, using a loop that decrements a counter in a register.
- `format_decimal_string_2`: Writes the decimal digits of a value held in a register into a byte buffer pointed to by a pointer, using a reverse index, then calls another routine twice and restores a global variable from a saved copy.
- `blank_time_characters`: Walks a byte buffer replacing characters that form a time value with spaces.
- `empty_routine_2`: It is an empty routine that returns immediately without accessing memory, calling other routines, or modifying any data.
- `format_decimal_string_2_2`: Initializes a word register to zero, compares bytes at specific offsets in memory with the value 48, branches if not equal, compares another byte with zero and branches if equal, stores a space character at an offset, increments the counter, and then jumps back to an earlier instruction.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `process_string_characters`: Initializes a word register to zero, compares bytes at specific offsets in memory with zero and branches if equal, compares another byte with space character and branches if not equal, calls another routine, then jumps back to an earlier instruction.
- `frag_addi_bra_2`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_beq_addi_bra_2`: Short code fragment that copies d6 to the stack, then copies an indexed entry from a1 to an indexed entry from a1, then compares an indexed entry from a1 with 0, then branches if the last result was zero, then adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `store_digit_string_and_offset_2`: It converts a 32-bit value into its decimal digits, writing one ASCII character per iteration into a buffer while decrementing the destination index until it underflows.
- `write_nibbles_as_hex_text_2`: Writes the five low nibbles of a value into a buffer as characters from a sixteen-character digit table, then calls two routines.
- `split_and_store_halves`: Splits a 32-bit value into its high and low halves, writing each half as a two-digit decimal string into two separate buffers.
- `store_two_digit_strings_2`: It splits a 32-bit value into its high and low halves and writes each half as a two-digit decimal string into two separate buffers.
- `store_digit_string_and_offset`: Writes the digits of a 32-bit value into a buffer, then computes a bitplane offset and shift before returning.
- `store_uppercase_letters`: It writes uppercase letter characters to consecutive bytes of a buffer, then calls a routine that computes a bitplane offset and shift before returning.
- `store_two_digit_strings`: Writes the digits of a 32-bit value into a buffer, then processes a second value into another buffer before returning.
- `store_digit_string`: Writes the digits of a 32-bit value into a buffer, decrementing the destination index until it underflows.
- `walk_text_with_parameters_2`: Loads four 16-bit parameters from the block at the A1 register into globals, then walks a zero-terminated byte string that follows them.
- `compute_table_offset_store`: It computes an address from a shifted register value and a table index, stores it in a global variable, and stores a masked register value in another global variable.
- `split_value_into_globals`: Splits a 16-bit value into a high part shifted right by three and masked, multiplied by 40, and a low nibble, storing each result in a separate global variable.
- `compute_byte_offset`: Computes a byte offset from a global variable by shifting one value right and combining it with another, then stores the result through a pointer while saving a masked nibble of the source into a separate global.
- `split_and_store_value`: Extracts the low nibble of a global value and stores it as a byte through a pointer, then computes a table index from the same value and stores the resulting word at a second pointer.
- `compute_row_offset_and_call_2`: Computes a byte offset from the position word and a row value times forty, stores the low four bits of the position word separately, and returns after the calculation.
- `dispatch_by_mode_flag_2`: Checks a flag in a table indexed by a value and, when it is set, stores a pointer and dispatches to one of two routines depending on a mode value.
- `apply_bit_mask_pattern_2`: Reads five source bytes and shifts each into a bit mask, then clears and sets bits in five groups of longwords in a destination table chosen by a mode value.
- `apply_mask_to_two_planes_2`: Processes five source bytes, building a bit mask from each and clearing then setting bits in two destination tables.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `iterate_cell_grid_2`: Walks a rectangular range of cells row by row and column by column, setting the cell position globals and calling a routine for each cell.
- `clear_and_set_buffer_bits`: It computes a pointer from a table index and a base value, then clears a bit selected by a register in five words of that pointer's buffer.
- `apply_bit_mask_to_buffer`: Computes a bit mask from a shift amount and applies it to five words spread across a large buffer, clearing or setting each one depending on flag bits.
- `apply_bit_mask_to_regions`: Computes a bit mask from a byte and a bit position, then applies that mask to five separate 32KB regions of a large RAM table.
- `apply_bitmask_to_buffer_segments_2`: Calculates a pointer to a memory buffer based on several global values and applies a bitmask to five specific segments of that buffer.
- `unpack_compressed_stream`: Decodes a packed byte stream into an output buffer, handling literal runs, repeated-byte fills, and copied sequences until the target length is reached.
- `decode_run_length_buffer`: It decodes a run-length encoded byte stream from a source buffer pointed to by a0 into a destination buffer pointed to by a1.
- `expand_rle_into_buffer`: It reads a length and control bytes from an input buffer, expands repeated-byte runs into an output buffer, and honors the two-bit control codes to fill or copy data until the target count is reached.
- `expand_rle_runs`: It decodes a packed byte stream by expanding repeated-byte runs into an output buffer, reading control bytes and honoring their two-bit codes to fill or copy data until the target count is reached.
- `or_bit_ranges`: It ORs a run of bits from one byte array into another byte array, where the bit positions are expressed as a 24-bit offset.
- `copy_bit_run`: It ORs a run of bits from one byte string into another, where the run length and start bit are encoded in the source bytes.
- `return_stacked_value`: Returns a value held on the stack without performing any other operation.
- `unpack_masked_run_length_stream`: Decompresses a packed stream whose header gives the output length and a fill byte.
- `unpack_remaining_run_packets`: Continues the same unpacking loop through the run and literal packets that follow the first one, until the output length is reached.
- `decode_packed_run_fragment`: Holds a fragment of the same unpacker that handles a two-byte run packet, a fill-byte run and a literal copy.
- `decode_run_packets_until_limit`: Reads packets in the same format and writes their bytes to the destination until the output count reaches its limit.
- `stub_return_stack_argument`: Returns the value it was passed on the stack without changing it, and performs no other work.
- `process_bit_data_2`: Processes bit data by reading bits from a buffer, performing bit operations, and storing results in memory locations while managing a bit counter and a global variable.
- `frag_moveq_bra_2`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `decode_bit_stream`: Loads immediate value 2 into d1, calls another routine, compares result with immediate value 2, branches if less, compares result with immediate value 3, branches if equal, loads immediate value 8 into d1, calls another routine, copies data from d2 to d3, loads immediate value 12 into d1, then branches.
- `decode_bits_2`: Reads bits from a buffer and writes decoded bytes to memory while managing a bit stream, with conditional loops based on bit values and a global variable state.
- `initialize_return_value`: Sets the return value to 1 in the data register and exits immediately.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `open_dos_file_handle`: Opens a file through the DOS library's open function and stores the returned file handle for later reads.
- `poll_and_read_valid_byte`: Polls the DOS input for a waiting byte.
- `read_input_byte_flagged_2`: Sets the input flag, reads one byte from the input handle with the dos library, and clears the flag again unless the byte is nonzero and below 123.
- `close_dos_file_handle`: Closes the file handle through the DOS library's close function, with no other work of its own.
- `drain_pending_input_bytes`: Repeatedly polls the DOS input and reads each waiting byte, setting the valid flag each time, until no input is left.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:trainer

- `trainer_init_and_patch`: Opens graphics.library, saves its coplist pointers, disables DMA and interrupts, switches to a custom display configuration, decodes font glyphs, patches code bytes via self-modification, copies 230 bytes of data to chip memory at address 1280, then restores the original display configuration and returns.
- `decode_font_glyphs_from_table`: Reads bytes from the buffer in a2 and uses each as an index (after subtracting 32) into a font table at a PC-relative address, copying 8 bytes per glyph row into a destination buffer starting at a3 with a stride of 40 bytes.
- `frag_addi_cmpi_beq_move_dbra_bra`: Short code fragment that adds 273 to a fixed memory address, then compares a fixed memory address with 4095, then branches if the last result was zero, then copies 32768 to d0, then loops back while counting down d0, then jumps to another point in the code.
- `frag_subi_cmpi_beq_move_dbra_bra`: Short code fragment that subtracts 273 from a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then copies 32768 to d0, then loops back while counting down d0, then jumps to another point in the code.
- `clear_memory_and_patch_code_bytes`: Clears 10240 bytes starting from a fixed address using a dbra loop, then returns.
- `frag_move_adda_dbra_bra`: Short code fragment that copies 78 to the memory at an offset from a2, then copies 32 to the memory at an offset from a2, then copies 0 to the memory at a4 (advancing a4), then adds 37 to a2, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_adda_dbra_bra_2`: Short code fragment that copies 70 to the memory at an offset from a2 (2 times in a row), then copies 1 to the memory at a4 (advancing a4), then adds 37 to a2, then loops back while counting down d0, then jumps to another point in the code.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of the memory at an offset from a6, then branches if the last result was zero, then tests bit 0 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `patch_trapdoor_vectors_and_fill_memory`: Checks a global flag at an absolute address; if zero, it stores seven base addresses into consecutive global pointer slots and adds offsets to each.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:play

- `allocate_and_initialize_dos_packet`: Calls an allocation routine via function 12 through the vector in a5 to obtain memory, searches a linked list for the smallest fitting block by comparing sizes at offset 4 of each node against a target value of 149, then allocates additional chunks.
- `frag_move_bra_9`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:assign

- `allocate_and_initialize_dos_packet_2`: Calls an allocation routine via function 12 through the vector in a5 to obtain memory, searches a linked list for the smallest fitting block by comparing sizes at offset 4 of each node against a target value of 149, then allocates additional chunks.
- `frag_move_bra_10`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:echo

- `allocate_and_initialize_block`: Allocates a memory block by calling through a function pointer at offset 356 of the structure in a2, searches a linked list starting from an embedded node for a matching key value, then allocates additional blocks and fills them with a sentinel longword pattern.
- `frag_move_bra_11`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:skip

- `parse_and_validate_coplist`: Looks up a key value in a binary search tree rooted at a pointer stored at offset 356 of the structure in a2, then calls a handler function via register a5 with operation code 12 to retrieve a data block.
- `frag_move_bra_12`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:csr.exe

- `allocate_memory_and_free_original`: Saves all registers, calls a helper routine to allocate a chip-memory block of size 4, calls through the returned pointer, then allocates a block of size 6.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `accumulate_values_via_callback_loop`: Initializes a counter in d5 to zero, increments a count in d6, calls through a function pointer in a4 three times with different register setups (a0, a2, a3), advances a1 by an address bytes between the first two calls, loads a constant 3332 into d4 sign-extended, then calls a helper routine and branches if its result is non-negative; otherwise increments d5 and loops back until d5 reaches 4.
- `accumulate_values_through_callback`: Doubles d0 to test its sign, reads a count and a word into d6, calls the routine at address in a4, then loops over that count reading values via another subroutine and adding each value to a long-word element indexed by an offset accumulated from those reads, storing results through a pointer in a3.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_bitstream_with_length_prefix`: Saves registers, reads a word count and two bytes from a table pointed to by a4, then copies that many bytes from the stream at a0 into a buffer at a3 in a loop.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_two_bit_variable_length_field`: Initializes d0 to 2 and d7 to 0, then shifts d1 left repeatedly, refilling d1 from the byte stream at a0 when it reaches zero.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_variable_length_bitstream_header`: Reads a bit count from a PC-relative table indexed by d7, then enters a loop that shifts bits from the byte stream in a0 into d1 and d2 using addx to accumulate multi-byte values; after the first field it adds d6 to d2, zeroes d6 and a5, reads another bit count into d7, decodes further variable-length fields from the stream, and uses a PC-relative jump table indexed by d3 to load an address into a5.
- `decode_bitstream_into_buffer`: Reads a base address from a PC-relative table indexed by d3, then decodes a variable-length bitstream from the byte stream pointed to by a0 using a nibble-count and shift-accumulate loop.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:failat

- `allocate_and_init_display_resources`: Calls a dispatch function (via register a5 with function code 12) multiple times to allocate graphics resources, searches a linked list for a matching entry using value 149 as a key, builds a display structure by writing a coplist marker constant and copying resource pointers into it, then copies 16 longwords from a saved table at offset 536 into the new structure and frees the old one.
- `frag_move_bra_13`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:Anthrox

- `allocate_memory_and_hook_task`: Saves all registers, calls a helper to allocate chip memory of size 2, calls through the result, then allocates size 4.
- `frag_move_lea_movea_adda_dbra_addq_rts_2`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `initialize_two_item_table`: Calls a function pointer three times, advancing a1 by 11713 bytes between the first two calls, to populate a table with two entries.
- `accumulate_values_via_callback`: Doubles a value in d0 and if non-negative branches away; otherwise reads a count from a helper, then repeatedly calls a function pointer in a4 to obtain values, accumulating each into an offset within the buffer pointed by a1 (indexed by d2) until the count reaches zero.
- `frag_beq_movea_bsr_bra_2`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `copy_bytes_from_source_to_output`: Compares a2 with a6 and branches away if equal.
- `decode_bitpacked_compressed_stream`: Decodes a bit-packed compressed stream from an input buffer addressed by a0 into an output buffer addressed by a3.
- `decode_six_bit_variable_field`: Initializes d7 to 2 and shifts d1 left in a loop controlled by dbra, refilling d1 from the byte stream at a0 when it reaches zero.
- `frag_moveq_bra_6`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_two_bit_variable_length_field_2`: Initializes d0 to 2 and d7 to 0, copies d7 into d3, then shifts d1 left repeatedly, refilling d1 from the byte stream at a0 when it reaches zero.
- `frag_add_bne_move_addx_bra_2`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_bitstream_header_fields`: Reads a variable-length bit-packed header from the input buffer in a0, first extracting a two-bit field into d6 via a loop driven by a count table indexed by d7, then conditionally reading additional bit fields to compute values into d2 and load a pointer from a second lookup table into a5.
- `decode_compressed_bitstream`: Decodes a bit-packed compressed stream from the input buffer in a0 into the output buffer in a3, using a jump table indexed by d3 to select a decoding mode.
- `frag_move_movem_bra_2`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:cd

- `parse_and_build_display_list`: Parses a linked-list structure starting at offset 356 of the base pointer in a2 by searching for a key value of 149, then allocates and builds a display list buffer from data found at offsets 116 and 112.
- `frag_move_bra_14`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `issue_blit_commands_for_display_2`: Calls a blit function pointer in a5 multiple times with command code 720 to configure source and destination addresses from offsets within the structure, setting up display parameters through successive blitter operations.
- `issue_blit_commands_for_display`: Calls the blit function pointer in a5 several times with command code 720 to configure source and destination addresses from offsets within structures pointed to by a2 and a4.
- `issue_blt_commands_for_copper_list`: Sends a sequence of BltChunk-style commands through a function pointer in a5, each with size 720, configuring source and destination addresses from fields at offsets within structures pointed to by a2 and a0.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:endif

- `tiny_eor_rts_2`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:caesar.boot

- `ProgStart`: Opens graphics.library and intuition.library via Exec OpenLibrary, storing the handles in global variables.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:if

- `allocate_and_initialize_block_2`: Calls a routine via function pointer in a5 with command 12 to allocate memory blocks, searches a linked list for the smallest block fitting a given size, fills the allocated region with a pattern value and a header constant, then copies sixteen longwords from a saved source into a table at offset 536 of the structure in a2 using a loop.
- `frag_move_bra_15`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_graphics_copper_sequence`: Opens the graphics library, saves interrupt and DMA state, waits on the raster beam, clears sprite control registers and fills a table of sprite values, then runs sixty passes that wait for raster lines while stepping a counter and two pointers through fixed tables, and finally restores the saved interrupt and library state.
- `swap_buffer_pair_store_offset`: Calls four helpers, stores a value 350 bytes past the second saved buffer address into a shared pointer, then swaps the two saved buffer addresses.
- `load_three_table_bytes`: For a nonzero index above 16, reads three byte values at a four-byte stride into three variables.
- `swap_buffer_pair_back_offset`: Calls two helpers, stores a value two bytes before the second saved buffer address into a shared pointer, then swaps the two saved buffer addresses.
- `set_table_pointers`: Loads a word value from a program counter relative location, masks it with hexadecimal F, uses that as an index to fetch a 32-bit value from a table, adds another program counter relative address to that fetched value, and sets a register to point to the resulting address.
- `store_shifted_values_twice`: Calls a helper, stores the incoming value shifted right by three into one variable, calls the helper again, and stores the value shifted right by six into a second variable.
- `combine_and_mask_coordinate_pair`: Adds corresponding word values from two pairs, masks the results to clear low and high bits, and returns the modified values.
- `start_blitter_operation`: Calls a helper, then programs the blitter by setting the word masks, control register, destination modulo and destination address, and starts a fixed-size blit.
- `start_blitter_operation_2`: Programs the blitter control registers and starts an operation after waiting for the previous one to finish.
- `advance_interrupt_state_machine`: When a flag bit is set, reads a value through a helper and steps a small state machine: a waiting state counts down to zero, a counting state runs for 110 steps before moving to a final state, and the flag bit is then cleared.
- `start_blitter_operation_variant`: Calls a helper, then programs the blitter with the same word masks, control register, modulo and destination setup as the other blitter starts, but with a different fixed blit size, and starts it.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_blitter_idle`: Busy-waits while the blitter busy flag is set in the hardware status register, then returns.
- `reset_text_scan_state`: Resets the text scanning state: points the read position at a fixed data address, clears a column counter, sets a row counter to one and clears a flag byte.
- `parse_text_stream_character`: Reads one character of a text stream.
- `advance_text_stream_after_char`: Advances the column count first, starting a new row at 41 columns, then reads the next character with the same rules: zero bytes are skipped, code 1 restarts the stream, carriage returns start a new row, and other characters go to a helper.
- `start_text_row_then_parse`: Clears the column count and increments the row count, then reads the next character of the stream with the same rules: zero bytes are skipped, code 1 restarts the stream, and other characters go to a helper.
- `setup_blitter_aligned_copy`: Calls a helper, sets blitter source masks and modulo, and chooses the blitter control word and size depending on whether two address values are odd or even, offsetting the source and destination by fixed amounts in the odd case.
- `build_copper_colour_table_block`: Writes two fixed copper move pairs at fixed offsets from the block base, then copies 64 entries from a table of six-word records into two interleaved halves of the copper list.
- `build_copper_colour_table_second`: Calls a helper, then writes two fixed copper move pairs at a second pair of block offsets and copies 64 six-word table records into two interleaved halves of that copper list.
- `copy_copper_colour_table_block`: Writes two fixed copper move headers into the destination, then copies 64 six-word table records into two interleaved halves of the destination list through the given pointers.
- `set_copper_list_pointers`: Writes the low and high words of four copper list addresses, each offset from a base pointer by a fixed block offset, into the copper pointer locations, and then stores a fixed control word.
- `encode_sprite_position_words`: Halves a horizontal start value and a second value offset by 16, keeps the low bits of each, and merges in the high bits of a further value.
- `frag_negx_bchg_bset`: Short code fragment that negates d0 with the extend flag, then flips bit d0 of d6, then negates d0 with the extend flag, then sets bit d1 of the memory at an offset from a1, then flips bit d0 of d6.
- `set_table_end_pointer`: Stores the input address as the current table pointer and computes the end of that table, which starts with a count word followed by four-byte entries, and stores that end address too.
- `toggle_flag_after_helper`: Calls a helper routine, then flips the lowest bit of a stored flag value.
- `store_arguments_and_run_helpers`: Saves the incoming address and two register values into shared variables, then calls three helper routines in sequence.
- `wait_for_blitter_idle_2`: Waits in a loop until a status byte clears its busy flag before returning.
- `compute_blit_parameters`: Reads coordinate pairs from a table, calculates blit dimensions and modulo, then configures custom blitter registers with these values.
- `compute_blit_dimensions`: Calculates blit width and height from coordinate pairs, sets up blitter registers with modulo values and control words, then starts the blit operation.
- `project_points_scaled_to_screen`: Walks a table of points, scales each coordinate pair by a stored factor shifted right by ten bits, adds fixed centre offsets of 160 and 128, stores the results and calls a helper for each point.
- `process_indexed_point_pairs`: Walks a list of index pairs, looks up two words for each index in a table, and passes them with the paired value to a helper, once per pair.
- `set_default_bounds_rectangle`: Writes four fixed words, 160, 160, 128 and 128, into the bounds record, which resets the stored rectangle to a default extent.
- `expand_bounds_rectangle`: Widens a stored bounding box to include a new point, lowering the minimum and raising the maximum of each axis where needed.
- `setup_blitter_line_octant`: Sets up the blitter for a line between two points: computes the start address from the first point, the step counts from the coordinate differences, a line-octant code from their signs and comparisons, and the control word, then stores them for the blit.
- `build_linked_entry_table`: Builds a table of 30 linked entries in a memory block, zeroing each entry and recording its address in a pointer list, then sets the status flags to 15.
- `update_audio_channel_pointers`: Advances a frame counter and, when it reaches its limit, runs the audio helpers and loads the four audio channel start pointers from stored addresses, with short delays between writes.
- `clear_audio_channel_state`: Clears four audio state variables to zero and then sets a final control variable to 15, resetting the state of the four audio channels.
- `select_audio_channel_period`: Calls helpers, then looks up a value for the current channel state, choosing the table column from the frame count modulo three, and writes it to the audio channel register.
- `step_audio_channel_sequence`: Steps one audio channel through its sequence: when the current word is zero it loads the next word, then sets the channel sample address, length and volume from a per-instrument table, applying any effect in the word and switching the channel DMA on.
- `process_audio_channel_command`: Processes one tick of an audio channel command byte.
- `copy_record_word_field`: Copies one word from a fixed offset in a source record into a fixed offset in the destination record.
- `find_period_table_entry`: Searches a table of 37 word values for the first entry at least as large as the current masked period, steps back one entry when a flag bit is set, and stores the chosen value as the target, setting a direction flag when the target is below the current period.
- `apply_pitch_slide_step`: Moves a channel pitch value up or down by a step each tick until it reaches the target, then clears the slide count.
- `modulate_channel_period_wave`: Computes a modulation offset for an audio channel: it reads a waveform value from a table or a ramp, scales it by a depth nibble, adds it to the base period, and advances the phase.
- `dispatch_audio_effect_command`: Dispatches a channel effect nibble: some values store a byte as a position or volume, one sets a repeat counter, and one clamps the volume to 64.
- `store_channel_nibble_field`: Stores the low four bits of a byte from the channel record into a second field of that record.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### Caesar Deluxe (1993)(Impressions)[cr ATX](Disk 1 of 2)[HD].adf:Anthrox#unpacked

- `initialize_graphics_and_copper_lists`: Checks attention flags to decide whether to enter supervisor mode, opens a library, and disables interrupts and DMA. It then initializes several copper lists and sprite control registers, populates a table with encoded position words, and enters a loop that updates a value in a global variable based on a counter and the status of a joystick button.
- `swap_buffer_pair_store_offset_2`: Calls four helpers, stores a value 350 bytes past the second saved buffer address into a shared pointer, then swaps the two saved buffer addresses.
- `update_counter_and_dispatch`: Updates a global counter and dispatches to different code paths based on its value, including calling another routine and performing memory operations.
- `swap_buffer_pair_back_offset_2`: Calls two helpers, stores a value two bytes before the second saved buffer address into a shared pointer, then swaps the two saved buffer addresses.
- `set_table_pointers_2`: Loads a word value from a program counter relative location, masks it with hexadecimal F, uses that as an index to fetch a 32-bit value from a table, adds another program counter relative address to that fetched value, and sets a register to point to the resulting address.
- `store_scaled_position_pair`: Calls a helper, stores the incoming position shifted right by three bits into one shared variable, calls another helper, then stores the position shifted right by six bits into a second shared variable.
- `combine_and_mask_coordinate_pair_2`: Adds each of two word pairs to its partner and masks both results to clear the low bit and the top four bits, keeping the values even and within a limited range.
- `frag_movea_suba_bra`: Short code fragment that copies a location in the code to a0, then subtracts 4096 from a0, then jumps to another point in the code.
- `configure_blitter_registers`: Writes values to several blitter control and size registers and waits for the blitter to become idle.
- `handle_interrupt`: Saves all registers to the stack, reads an interrupt status word from a hardware register, checks if a specific bit is set, calls another routine, updates several memory locations with fixed values, and sets a global interrupt flag.
- `frag_bsr_movem_move_rte`: Short code fragment that calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `increment_and_check_loop_counter`: Increments a loop counter and checks if it has reached a specific value, setting a global flag when the threshold is met.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then calls another routine, then copies an address to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies 151 to the memory at an offset from a6, then returns.
- `frag_subq_bne_bra`: Short code fragment that subtracts 1 from the memory at a0, then branches if the last result was not zero, then jumps to another point in the code.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_blitter_idle_3`: Tests bit six twice from the custom status byte and repeats the second test while set, then returns when the blitter becomes idle.
- `reset_text_stream_state`: Resets a text stream: points the read position at a fixed start address, zeroes the column counter, sets the line counter to one and clears a byte in shared memory.
- `process_input_character`: Reads a byte from a memory location, checks if it's zero, one, or thirteen, and branches to different handlers based on the value.
- `frag_lea_move_addq_cmpi_beq_bra`: Short code fragment that loads the address of a location in the code into a1, then copies a0 to the memory at a1, then loads the address of a location in the code into a5, then adds 1 to the memory at a5, then compares the memory at a5 with 41, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_clr_addq_bra`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_lea_addq_tst_beq_move_rts`: Short code fragment that loads the address of a location in the code into a1, then adds 1 to a0, then tests the memory at a0, then branches if the last result was zero, then copies a0 to the memory at a1, then loads the address of a location in the code into a0, then copies 450 to the memory at a0, then returns.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a location in the code into a0, then adds 5916 to a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then loads the address of a location in the code into a0, then copies 450 to the memory at a0, then returns.
- `frag_lea_move_addq_rts`: Short code fragment that loads the address of a location in the code into a5, then copies 0 to the memory at a5, then adds 1 to the memory at an offset from a5, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `configure_blitter_registers_2`: Configures multiple blitter hardware registers with predefined values based on input parameters and performs conditional operations to set up blit parameters.
- `frag_move_btst_bne_rts`: Short code fragment that copies an address to the memory at an offset from a6, then tests bit 0 of d1, then branches if the last result was not zero, then copies 32768 to the memory at an offset from a6, then copies 1994 to the memory at an offset from a6, then copies 2050 to the memory at an offset from a6, then returns.
- `frag_lea_movea_adda_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1280 to a1, then jumps to another point in the code.
- `frag_lea_movea_adda_bsr`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1280 to a1, then calls another routine, then loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1792 to a1.
- `frag_move_addq_moveq_adda_dbra_rts`: Short code fragment that copies an address to the memory at a1, then copies an address to the memory at an offset from a1, then adds 4 to a1, then loads 63 into d7, then copies the memory at a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then adds 2 to a1, then adds 12 to a0, then loops back while counting down d7, then returns.
- `set_copper_list_pointers_2`: Stores the high and low words of four list addresses, each a shared base address plus a fixed offset, into shared pointer variables, and sets a control constant.
- `encode_sprite_position_words_2`: Encodes coordinate values into sprite control word entries by halving coordinates, adding fixed offsets, and merging bit fields from a second value.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `store_arguments_and_run_helpers_2`: Saves the incoming address and two register values into shared variables, then calls three helpers in order.
- `poll_memory_bit`: Polls a specific bit within a byte at an offset from a pointer until that bit is cleared.
- `setup_blitter_rect_copy`: Reads two corner coordinate pairs from shared storage, computes the blit width in words and the height in rows from their differences, sets a full-mask destination-only blit with a modulo from the width, and starts it using an address supplied by a helper.
- `setup_blit_registers`: Calculates blit dimensions from coordinate values, configures modulo and control words in custom registers, and sets up blitter size parameters for a graphics operation.
- `scale_and_store_coordinates`: It iterates through a list of values, scales each value by a factor derived from a global variable using a bit shift, and stores the results into a global structure.
- `iterate_distance_calculations`: Loops through a table of indices, fetches two 16-bit values from a global structure using each index multiplied by 4, and calls another routine to perform calculations with those values.
- `reset_default_clip_rect`: Stores four default bounds values, 160, 160, 128 and 128, into a shared rectangle record.
- `update_coordinate_bounds`: Compares input coordinates against stored bounds and updates the minimum and maximum values in a memory table when new extremes are found.
- `calculate_distance_metrics`: Performs arithmetic calculations using two input values to update several global variables and a value in a memory table based on the difference between the inputs.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `process_animation_data_2`: Processes animation parameters from a structure, updates multiple fields including position and graphics data based on a lookup table, then writes updated values to audio registers.
- `update_audio_registers_2`: Updates audio period registers for four sound channels based on coordinate data and bitwise operations, with conditional logic affecting different channel behaviors.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_registers`: Updates audio period registers for four sound channels based on coordinate data and bitwise operations, with conditional logic affecting different audio parameters depending on extracted nibble values.
- `update_audio_channels`: Updates audio channel registers with values from a table, then clears a global variable and performs a delay loop before returning.
- `process_animation_data`: Reads animation parameters from a structure, updates multiple fields including position and graphics data based on a lookup table, then writes updated values back to the structure.
- `update_input_state_2`: Reads input data from a structure, processes it using a lookup table, and updates various fields in the structure based on the processed value.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_input_state`: Reads input data from a structure, processes it using a lookup table, and updates various fields in the structure based on the processed value.
- `initialize_audio_channels`: Sets up audio channel registers by writing values from a table to DMA control and audio registers, then performs a delay loop before returning.
- `process_coordinate_input`: Reads a value from a structure, performs bitwise operations to extract a nibble, and based on the result, updates coordinates in memory while applying boundary checks and bit masking.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `normalize_coordinate_value`: Loads a byte from memory, divides it by three, swaps the bytes, compares the result with zero or two, and branches to different handlers based on the comparison results.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_and_copy_value`: Compares a value from a table with another value and copies a result if the condition is met, iterating through up to 36 entries.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `adjust_horizontal_position`: Checks a global flag, updates a value in memory by subtracting another value, applies bit masking and OR operations to limit the value within specific bounds, and stores the result.
- `adjust_vertical_position`: Checks a global flag, updates a value in memory by adding another value, applies bit masking and OR operations to limit the value within specific bounds, and stores the result.
- `update_coordinate`: Reads a value from a table using an index derived from a byte in the structure, compares it with a word value, and updates coordinates in memory based on the comparison results.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `adjust_position_2`: Adds or subtracts a byte value to/from a word at a specific offset in a structure, updates the word value, and clears it when certain conditions are met.
- `decrement_channel_period_and_lookup`: Subtracts the input value from the channel period and clamps it to the target when reached.
- `combine_coordinate_bits`: Processes bits from two memory locations, performs bitwise AND and OR operations, and stores the combined result back to a memory location.
- `process_coordinate_modifiers`: Processes coordinate modifiers by shifting bits, masking values, and performing arithmetic operations to calculate final coordinate values.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `calculate_coordinate_modifier`: Processes bits from multiple memory locations, performs bitwise AND and OR operations, calculates a value based on shifts and masks, and stores the final result with clamping.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `calculate_difference`: Reads a byte from a structure, masks its lower four bits, multiplies it by a value from another byte in the same structure, shifts the result right by six bits, and stores the final value in a global variable.
- `clamp_and_store_value`: Clamps the signed difference between d2 and d0 to a range between zero and sixty-four, stores the result as a word at offset 8 of a structure in a5, and updates a byte at offset 29 of a structure in a6 by adding the high nibble of the byte at offset 28 shifted right by two.
- `update_velocity`: Loads a byte from a structure, checks if it's zero, and if not, copies it to another location in the structure, shifts it left by seven bits, compares it with a value from the structure, and updates the structure based on the comparison result.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `adjust_position`: Reads a byte from a structure, extracts its upper four bits, checks if the value is zero, and if not, adds it to another byte in the same structure.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_lea_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then loads the address of a location in the code into a4, then copies d0 to the memory at a4, then loads the address of a location in the code into a4, then clears the memory at a4, then loads the address of a location in the code into a4, then sets the memory at a4 to all ones, then returns.
- `frag_moveq_move_cmp_bls_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `store_indexed_value`: Reads a byte from a structure, extracts its upper and lower nibbles, combines them into a word value, compares it with a limit, and if below the limit, stores that value in a global variable and sets another global variable to 255.
- `frag_move_beq_lea_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then loads the address of a location in the code into a4, then clears the memory at a4, then loads the address of a location in the code into a4, then copies d0 to the memory at a4, then returns.
- `process_input_byte`: Reads a byte from a structure, extracts its lower nibble, and uses it as an index to select and execute different handling routines based on the value.
- `frag_moveq_move_lea_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at a6, then copies the top of the stack to a6, then returns.
- `decode_input_byte`: Reads a byte from a structure, extracts its high nibble, and uses it as an index to jump to different handling routines.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `manage_counter_state`: Checks global flags and a counter value, decrements the counter if not zero, updates memory locations, and sets a global flag when the counter reaches zero.
- `frag_move_bra_8`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `decode_and_copy_title_data`: Reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table.
- `frag_lea_tst_bne_moveq_move_andi_bra`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at a4, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_lea_tst_bne_moveq_move_andi_bra_2`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at a4, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `check_and_increment_flag`: Loads a byte from a global variable, tests it, and if it's non-zero, jumps to an error handler; otherwise increments the byte and stores it back.
- `frag_lea_tst_bne_move_andi_lsl_or_beq`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at a4, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `process_movement`: Reads a nibble from a byte in a structure, uses it as an index into a global table, adds the result to another byte in the same structure, checks if the resulting byte has its high bit set, and if so, clears that byte, selects a pointer based on a comparison involving a word and two pointers in the structure, stores the chosen pointer back, and toggles the sign of the byte it points to.

### Caesar Deluxe (1993)(Impressions)[cr ATX][a](Disk 2 of 2)[FD].adf:Anthrox#unpacked

- `init_graphics_and_run_intro`: Opens graphics.library, saves the original coprocessor DMA registers, sets up blitter descriptor pointers and coordinate tables from chip memory at address zero, installs a custom interrupt handler, then runs an intro animation loop of 60 iterations with 60 sub-frames each, configuring copper lists and blitter dimensions per frame.
- `initialize_descriptor_and_swap_pointers`: Calls three subroutines to set up internal state, reads two word values from global variables at offsets 1878 and 1880 into d0 and d1, then computes a size by subtracting 2 from a global pointer value and adding 160.
- `dispatch_handler_by_global_index`: Reads a 16-bit global variable into d0; if it is between 1 and 9, decrements a word counter at a PC-relative location and calls a handler subroutine.
- `configure_descriptor_and_swap_pointers`: Calls two subroutines using a global pointer in a0 and two word values from globals as arguments, then subtracts 2 from the same global pointer value and stores the result split into high and low words at offsets 6 and 2 of a local structure.
- `look_up_and_call_handler_by_index`: Reads a 16-bit global variable, masks it to its low 4 bits, doubles the result twice to form a byte offset into a table of long-word entries.
- `compute_blit_sizes_from_tables`: Loads addresses of two PC-relative globals into a4 and a5, calls a subroutine that sums values from the structure in a5 and masks the results, then shifts d3 right by 3 and stores the resulting word into each global.
- `compute_blt_size_from_word_table`: Adds two 32-bit values from offsets 8 and 12 of the structure in a5 to the 32-bit values at offsets 0 and 4, then masks both results with 4094.
- `frag_movea_suba_bra_2`: Short code fragment that copies a location in the code to a0, then subtracts 4096 from a0, then jumps to another point in the code.
- `configure_blt_first_bit_only_mode`: Loads a pointer from a PC-relative address into a0, sets a6 to the Custom chip base at a fixed address, calls a subroutine that checks bit 6 of a status register, then writes a fixed address to BLTCON0 (offset 68), a fixed address to BLFCON0 (offset 64), 0 to BLTDMOD (offset 102), the pointer from a0 to BLTPTHL (offset 84), and 32664 to BLTSIZE (offset 88).
- `check_joystick_and_dispatch`: Saves all registers, reads the Joystick 1 data register at custom chip address and tests bit 5; if set, calls another routine and stores the result into a global word.
- `frag_bsr_movem_move_rte_2`: Short code fragment that calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `initialize_descriptor_table_entries`: Reads a 16-bit global counter, multiplies it by 184 (184) to index into a base-addressed table, and calls a subroutine for that entry.
- `configure_blt_copy_mode_small_size`: Sets a6 to the Custom chip base at a fixed address, calls a subroutine that checks bit 6 of a status register, then writes a fixed address to BLTCON0 (offset 68), a fixed address to BLFCON0 (offset 64), 0 to BLTDMOD (offset 102), the value in a0 to BLTPTHL (offset 84), and 151 to BLTSIZE (offset 88).
- `frag_subq_bne_bra_2`: Short code fragment that subtracts 1 from the memory at a0, then branches if the last result was not zero, then jumps to another point in the code.
- `wait_for_raster_line_3`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then returns.
- `frag_lea_adda_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then adds 5916 to a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then copies 0 to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then returns.
- `configure_display_from_mode_byte`: Reads a byte from a PC-relative location and dispatches on its value: zero, one, or thirteen branch to separate handlers.
- `frag_lea_move_addq_cmpi_beq_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies a0 to the memory at a1, then loads the address of a location in the code into a5, then adds 1 to the memory at a5, then compares the memory at a5 with 41, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_clr_addq_bra_2`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_lea_addq_tst_beq_move_rts_2`: Short code fragment that loads the address of a location in the code into a1, then adds 1 to a0, then tests the memory at a0, then branches if the last result was zero, then copies a0 to the memory at a1, then loads the address of a location in the code into a0, then copies 450 to the memory at a0, then returns.
- `frag_lea_adda_move_rts_3`: Short code fragment that loads the address of a location in the code into a0, then adds 5916 to a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then loads the address of a location in the code into a0, then copies 450 to the memory at a0, then returns.
- `frag_lea_move_addq_rts_2`: Short code fragment that loads the address of a location in the code into a5, then copies 0 to the memory at a5, then adds 1 to the memory at an offset from a5, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `initialize_blitter_display_configuration`: Calls another routine to set up the base, then writes multiple word and long values into a structure at the Custom chip base address in a6, configuring blitter control registers, dimensions, and pointers from values in a1 and a3.
- `frag_move_btst_bne_rts_2`: Short code fragment that copies an address to the memory at an offset from a6, then tests bit 0 of d1, then branches if the last result was not zero, then copies 32768 to the memory at an offset from a6, then copies 1994 to the memory at an offset from a6, then copies 2050 to the memory at an offset from a6, then returns.
- `frag_lea_movea_adda_bra_2`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1280 to a1, then jumps to another point in the code.
- `frag_lea_movea_adda_bsr_2`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1280 to a1, then calls another routine, then loads the address of a location in the code into a0, then copies a location in the code to a1, then adds 1792 to a1.
- `copy_word_pairs_into_buffer`: Loops 64 times using dbra on d7, copying two words from consecutive positions in the source pointed to by a0 (advancing by 12 bytes each iteration) into the destination pointed to by a1 at offsets 0 and 256.
- `populate_coordinate_descriptor_tables`: Reads a base address from a global variable, adds fixed offsets (1280, 1536, 1792, 2048), and stores the high and low words of each result into word fields at offsets 2 and 6 of several PC-relative descriptor structures.
- `compute_blitter_dimension_masks`: Reads two global word values, derives shifted and masked variants by adding constants then shifting right, and OR-combines them into 16-bit fields at offsets 0 and 2 of two structures in a chip memory region offset by 1280 and 1536 from a base pointer.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `dispatch_descriptor_table_operations`: Contains multiple entry paths: one stores a pointer from a0 into a global, reads a count from the pointed-to structure, shifts it left by 2, advances past a 2-byte header, and stores the resulting address globally; another toggles bit 0 of a global flag after calling a setup routine; a third stores two pointers and two words into globals then calls three subroutines in sequence.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then returns.
- `configure_blitter_single_plane_mode`: Selects one of several descriptor tables based on bit 0 of a global flag, computes a source address and blitter dimensions using multiply-by-44 and shift operations from the descriptor fields.
- `configure_blitter_dual_plane_mode`: Similar to R5 but loads a different base address from a global variable and uses a different BLTCON0 constant.
- `compute_descriptor_dimensions_in_loop`: Calls a reset routine, then loops over a count read from a descriptor table.
- `iterate_table_entries_calling_handler`: Loads a pointer to a data table into a3 and a pointer to a descriptor block into a4, then dereferences the descriptor to read a count into d7 (decremented by one for the loop bound).
- `reset_descriptor_boundary_values`: Selects one of two PC-relative descriptor tables based on bit 0 of a global flag byte, then writes four word values (160, 160, 128, 128) into offsets 0 through 7 of the selected table and returns.
- `clamp_descriptor_values_to_bounds`: Saves registers d0-d3 and a0 on the stack, selects a descriptor table by testing bit 0 of a global flag, then compares each of four word fields at offsets 0, 2, 4, and 6 against input values in d0 and d1.
- `configure_blt_con0_and_dimensions`: Calls another routine with size 44, writes the result to offset 96 of the custom chip base in a6, sets offsets 114 and 68 to fixed values, then swaps coordinate pairs if needed.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `setup_audio_data_and_reset_registers`: Begins with an unconditional branch to another routine.
- `advance_audio_playback_frame`: Saves registers d0 through d4 and a0 through a6, clears a word at a global address, then increments a byte counter.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `init_four_audio_channels`: Sets up four audio channels by loading each channel's volume register address into a5 and its corresponding configuration data block (at offsets 8538, 8582, 8626, and 8670 from the code) into a6, then calls a shared subroutine to process each pair.
- `initialize_four_audio_channels`: Sets up four audio channels by loading each channel's hardware register base address (at a fixed address, a fixed address, a fixed address, a fixed address) into a5 and its corresponding configuration data block pointer into a6, then calls the channel initialization routine four times.
- `initialize_audio_channel_from_descriptor`: Checks if the structure at a6 is null; if so it calls another routine to fetch a descriptor pointer from a table indexed by d1 and stores it at a6.
- `configure_display_entry_from_descriptor`: Computes a pointer by adding a value from d3 to the long at offset 4 of the structure in a6 and stores it into offsets 10 and 36.
- `frag_bsr_bra_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_8`: Short code fragment that calls another routine, then jumps to another point in the code.
- `search_table_and_configure_blitter`: Saves registers, reads a word from offset 0 of the structure in a6 and masks it to twelve bits, then searches a table of thirty-six words for the first entry greater than or equal to that value using a dbra loop.
- `update_audio_playback_state`: Performs two delay loops of 300 iterations each, then copies four sets of long and word values from PC-relative descriptor tables into audio channel registers at the Custom chip base in a5.
- `dispatch_command_from_low_nibble`: Calls a subroutine, then reads the word at offset 2 of the structure in a6, masks it to twelve bits and branches if zero.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_branch_by_division_remainder`: Reads a byte from a global variable, divides it by 3 using signed division, and checks whether the upper word of the result is zero or equal to 2 to select one of two branches.
- `frag_moveq_move_andi_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_16`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `scan_table_for_entry_below_value`: Doubles d0 as an index, computes a byte offset from the value at offset 18 of the structure in a6 multiplied by 72, and adds it to a PC-relative base table pointer.
- `frag_move_rts_5`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_scroll_position_with_lower`: Checks a global flag byte and exits if nonzero; otherwise masks the low nibble of the byte at offset 3 of a6, subtracts that value from the word at offset 16 of a6, and resets the mask to all-ones.
- `increment_scroll_position_with_upper`: Checks a global flag byte and exits if nonzero; otherwise masks the low nibble of the byte at offset 3 of a6, adds that value to the word at offset 16 of a6, and resets the mask to all-ones.
- `search_table_and_update_counter`: Searches a table of 37 words (indexed by the byte at offset 18 of the structure in a6 multiplied by 74) for the first entry greater than or equal to the twelve-bit value at offset 0, then stores the found word into offset 24.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr_2`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_counter_and_clamp`: Checks whether the word at offset 24 of the structure in a6 is zero and exits if so.
- `adjust_counter_and_search_table`: Subtracts d0 from the word at offset 16 of the structure in a6, then compares it with the word at offset 24; if the latter is larger, it stores that value into offset 16 and clears offset 24.
- `merge_nibbles_into_byte_2`: Reads the byte at offset 3 of the structure in a6 and branches away if zero; otherwise reads the byte at offset 26, merges its low or high nibble with the corresponding nibble from the byte at offset 3 based on which half is nonzero, and stores the combined result back to offset 26.
- `compute_scaled_index_from_structure`: Reads the byte at offset 27 of a6, shifts it right by 2, and masks with 31 to form an index in d0.
- `frag_tst_bpl_move_sub_bra_3`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_17`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `compute_scaled_offset_from_table`: Reads a byte from the table pointed to by a4 indexed by d0 into d2, multiplies it by the masked low nibble of the byte at offset 26 of a6, then shifts right by 7.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a6, then returns.
- `frag_bsr_bra_9`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_10`: Short code fragment that calls another routine, then jumps to another point in the code.
- `merge_nibbles_compute_scroll_index`: Merges the low and high nibbles of the byte at offset 3 of the structure in a6 into the byte at offset 28, then reads the byte at offset 29, shifts it right by 2, masks with 31 to form an index, loads a table address into a4, and reads the byte at offset 30 shifted right by 4 and masked with 3 into d2.
- `frag_tst_bpl_move_sub_bra_4`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_18`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `compute_scaled_scroll_offset_from_table`: Reads a byte from the table pointed to by a4 indexed by d0 into d2, multiplies it by the low nibble of the word at offset 28 of a6, then shifts the product right by 6.
- `clamp_value_and_update_scroll`: Subtracts d2 from d0; if the result is non-negative it clears d0, then clamps it to a maximum of 64 and stores it at offset 8 of a5.
- `decrement_counter_from_flag_byte`: Reads the byte at offset 3 of a6 into d0; if zero it branches forward.
- `frag_move_rts_6`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `add_high_nibble_to_accumulator`: Reads the byte at offset 3 of a6, shifts right by 4 to extract the high nibble; if zero it branches forward.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `set_three_flag_bytes_from_counter`: Reads the byte at offset 3 of a6, decrements it by 1, and stores the result into a global byte.
- `frag_moveq_move_cmp_bls_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `convert_bcd_byte_and_store_flag`: Reads the byte at offset 3 of a6, extracts the high nibble by shifting right by 4, multiplies it by 10, adds the low nibble (masked with 15) to form a decimal value.
- `frag_move_beq_lea_clr_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then loads the address of a location in the code into a4, then clears the memory at a4, then loads the address of a location in the code into a4, then copies d0 to the memory at a4, then returns.
- `dispatch_command_from_high_nibble`: Calls a subroutine, then reads the byte at offset 2 of the structure in a6, masks it with fifteen to extract the low nibble, and compares against values 8, 9, 11, 12, 13, 14, and 15.
- `frag_moveq_move_lea_movea_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at a6, then copies the top of the stack to a6, then returns.
- `dispatch_high_nibble_command`: Reads the byte at offset 3 of the structure in a6, masks with the high nibble and shifts right by 4 to extract a command value from 0 to 15.
- `frag_bset_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_move_andi_or_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_andi_or_rts_3`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_andi_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then copies d0 to the memory at an offset from a6, then returns.
- `check_timer_and_update_counter`: Checks a global flag byte and exits if nonzero, then reads the low nibble of the byte at offset 3 of a6 and exits if zero.
- `frag_move_bra_19`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts_2`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then returns.
- `configure_blitter_dma_transfer`: Saves d1, reads the low nibble of offset 3 in a6 and exits if zero.
- `frag_lea_tst_bne_moveq_move_andi_bra_3`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at a4, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_lea_tst_bne_moveq_move_andi_bra_4`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at a4, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `validate_state_and_push_register`: Reads the low nibble of the byte at offset 3 of a6 and compares it against a global byte; if they differ it branches away.
- `increment_counter_with_guard_checks`: Checks a global flag byte and exits if nonzero, then reads the low nibble of the byte at offset 3 of a6 into d0.
- `merge_nibbles_into_byte`: Tests a global flag at a PC-relative address and branches away if nonzero; otherwise reads the low nibble of a byte at offset 3 of the structure in a6, shifts it left by 4, merges it with the low nibble already at offset 31 of that structure, and stores the result back.
- `advance_pointer_and_wrap_byte`: Reads the high nibble of offset 31 in a6; if zero it exits.
