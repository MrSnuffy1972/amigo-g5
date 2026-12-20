# Game 6175 (dr. plummet's house of flux (1989)(microillusions)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06175). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901262 top-level bytes in 124 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 423 of 423 named (0 author symbols), 423 of 423 described (163 by rule, 213 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3776 of 3776 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12832 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 17099 of 17100 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 543341 |
| code | 60112 |
| data | 234445 |
| padding | 28548 |
| unused | 34816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| assign | 2 | 435 | 7 |
| grav | 28 | 15393 | 310 |
| Disk-Validator | 1 | 386 | 1 |
| mathtrans.library | 17 | 848 | 96 |
| Dr. Plummet's House of Flux (1989)(MicroIllusions).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 3 |
| Shrink (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 3845 of the 3993 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121146 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121146 PCs the canonical run never executed (not a prefix of it)
- 24 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 48 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- dr. plummet's house of flux (1989)(microillusions)/Dr. Plummet's House of Flux (1989)(MicroIllusions).adf:data/Shrink: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 12832 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_room_entry_state_2`: Initializes room entry state fields at offsets 472 through 496 of the game state structure pointed to by a1, clearing counters and setting default values such as negative one for offset 484.
- `initialize_room_entry_state`: Initializes room entry state fields at offsets 472 through 496 of the game state structure in a1 by looking up entries in indexed tables via a dispatch function, setting default values of 20 or -1 when lookups fail.
- `process_room_transition`: Looks up a room entry from a table indexed by a value at offset 492 of the game state, retrieves associated data via two dispatch calls (commands 512 and 516), checks a type flag at offset 4 of the room entry against 1 and a condition at offset 16 of the current object, then sets a timer field at offset 476 to 20 before branching onward.
- `swap_room_entries_release_resources`: Swaps two entries between indexed tables using values at offsets 492 and 496 of the game state structure in a1, then conditionally releases resources via system calls when offset 500 is nonzero.
- `reassign_and_release_resources`: Swaps two entries between indexed tables using values from a global structure, then calls a system function to release resources.

### grav

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `dispatch_fragment_handler_entry`: Reads a 16-bit index from d0, looks up an entry in a global table by adding the scaled index to the table base pointer, and stores a value from offset 16 of the entry into a sub-array pointed to by the pointer at offset 12.
- `frag_movea_move_lea_moveq_bra`: Short code fragment that copies a0 to a2, then copies d0 to d2, then loads the address of a fixed memory address into a4, then loads the address of a fixed memory address into a3, then loads 0 into d1, then copies 161 to d0, then jumps to another point in the code.
- `shutdown_and_reply_message`: Calls an optional callback at offset 528 of the structure in a4, closes a library handle at offset 1124, and frees a linked memory chain.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `rotate_word_data_blocks`: Reads four consecutive 16-bit words from a source buffer pointed to by a global variable and accumulates their bits through repeated rotate-left-by-one and rotate-left-by-four operations into a single result word written to a destination buffer.
- `copy_longword_data_blocks`: Copies nine consecutive 32-bit longwords from a source buffer pointed to by a global variable into a destination buffer offset by 324 bytes from another global pointer.
- `clear_grid_tile_pattern`: Uses nested loops over a 13-by-20 grid of coordinates, calling a helper routine at each position with a zero value to clear tile data in a bitmap buffer loaded from a global pointer.
- `clear_byte_pattern_at_coordinates`: Writes zero bytes at eight calculated offsets within a bitmap buffer in a0 for each of four iterations.
- `copy_grid_tile_blocks`: Uses nested loops over a 13-by-20 grid, calling a helper routine at each position to copy 32 bytes of tile data from a source buffer loaded from one global pointer into a destination buffer loaded from another.
- `copy_symmetric_tile_blocks`: Copies 32 bytes of tile data per iteration across four symmetric positions (original, horizontally mirrored at column 39, vertically mirrored at row 24, and both-mirrored) within a 5x40-tile grid, for four successive rows advancing by 8000 bytes each time.
- `update_positional_velocity_arrays`: Loops over parallel word arrays indexed by d3 (starting at 126 and decrementing), skipping entries whose flag in the first table is zero, calling a helper routine after shifting two position values right by 5.
- `frag_mulu_move_lsr_add_cmpi_bcs_clr_rts`: Short code fragment that multiplies d1 by 128 (unsigned), then copies d0 to d6, then shifts d0 right by 3, then adds d0 to d1, then compares d1 with 50944, then branches if the carry flag is set, then clears an indexed entry from a0, then returns.
- `initialize_sprite_position_data`: Scans a table for the first zero entry, sets it to 7, then computes two coordinate values by reading from lookup tables indexed by a global counter, adding an offset of 8, shifting left by 5, and adding a base address.
- `update_sprite_animation_frame`: Decrements a countdown timer at a global variable and reloads it with 30 when it reaches zero.
- `frag_move_dbra_rts`: Short code fragment that copies 30000 to d0, then loops back while counting down d0, then returns.
- `generate_pseudo_random_number`: Reads a 32-bit global seed, doubles it, conditionally XORs with a constant if the carry is set or result is zero, then XORs the low word with a 16-bit global value and stores the result back as the new seed.
- `frag_clr_tst_beq_subq_moveq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then loads 1 into d0, then returns.
- `process_command_byte_stream`: Reads command bytes from a buffer pointed to by a global pointer, dispatching on their value: values below 128 trigger a two-byte read and a loop of repeated operations, values between 128 and 192 trigger a single-byte read, and values at or above 192 subtract 126 then perform a similar loop.
- `call_library_function_with_params`: Compares a pointer in a0 against address 516; if below, it pushes four parameters (zero, 4, 512) onto the stack and calls a library function through a global vector table.
- `frag_move_subq_bne_adda_rts`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then subtracts 1 from d2, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address, then adds a fixed memory address to a1, then returns.
- `dispatch_byte_command_handler`: Reads bytes from a command stream in a3, skipping bytes whose flag bit 2 is set at a lookup table offset 221 from a4.
- `read_and_validate_input_stream`: Clears specific bits in several register-pointed memory locations using bclr, writes a word from d1 into two bytes at offsets 115 and 117 of the structure in a4 via movep, then enters a loop that reads bytes through a pointer in a2, stores each byte, calls a function pointer to get the next input code, decrements a counter, and continues while the counter is nonzero and the input flag bit 3 is clear.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `accumulate_fixed_point_digits`: Sets bits 13 and 14 in a word at offset 2 of the frame pointed to by a5 with d0 as index, then loops calling a function pointer at offset 12 of a5 while bit 2 is set in the character table entry for d7.
- `frag_moveq_cmp_blt_ble_movea_move_bra`: Short code fragment that loads 48 into d0, then compares d7 with d0, then branches if the comparison was less, then loads 55 into d0, then compares d7 with d0, then branches if the comparison was less or equal, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `accumulate_octal_digit_values`: Loops calling a function pointer at offset 12 of a5, accumulating into a value at offset -24 by shifting it left 3 bits each iteration and adding the low 3 bits of d7.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a5 to the memory at a0, then jumps to another point in the code.
- `check_bit_and_store_zero`: Tests a long at offset -20 of the structure in a5, branching away if nonzero; otherwise stores 8 there, tests bit 7 of a byte indexed by d7 from a table at offset 221 of a4, and if that bit is clear stores zero through the pointer at offset 16 of the structure in a5 before tail-branching to another routine.
- `validate_hex_prefix_characters`: Stores d7 at offset -12 of a5, calls a function pointer at offset 12 of a5, then checks whether the saved value equals 48 and the new d7 is either 120 or 88.
- `frag_clr_subq_bra`: Short code fragment that clears the memory at an offset from a5, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `parse_hexadecimal_digit_string`: Reads characters from a table at offset 221 of a4 and converts them to hex values by testing bits 0, 1, and 2 to decide whether to subtract 48, 55, or 87.
- `frag_move_beq_tst_bne_movea_bra_2`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at a2 to a0, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a5 to the memory at a0, then jumps to another point in the code.
- `frag_lea_btst_bne_movea_move_moveq_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then tests bit 2 of an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `accumulate_single_hex_value`: Clears an accumulator at offset -8 of a5, then loops calling a function pointer at offset 12 of a5 while bit 2 is set in the character table entry for d7.
- `store_bytes_into_output_buffer`: Stores the low byte of d7 into the buffer pointed to by the pointer in a2, advancing that pointer by 1 each time.
- `frag_moveq_cmp_bne_movea_move_bra`: Short code fragment that loads 255 into d0, then compares d7 with d0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then copies a0 to d0, then jumps to another point in the code.
- `read_input_stream_with_validation`: Checks that a pointer in a2 is nonzero, then reads bytes from a buffer pointed to by a2, advancing the pointer each time.
- `classify_single_input_character`: Tests whether the byte in d7 is a minus sign (45), a period (46), or a digit between 48 and 57; if so it branches to a shared handler that may call an extended-precision parsing routine.
- `parse_and_store_extended_value`: Pushes arguments from the stack frame in a5 onto the machine stack, calls an extended-precision floating-point parsing routine, stores the returned longword result into d7, then checks a flag at offset -8 of the a5 structure; if the flag is zero it writes d7 through the pointer at offset 16 and returns zero in d0, otherwise it branches to handle an alternate output path.
- `frag_move_beq_tst_bne_movea_bra`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at a2 to a0, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a5 to the memory at a0, then jumps to another point in the code.
- `parse_numeric_expression`: Parses an expression string pointed to by a3, handling leading zeros, asterisk-prefixed stack operands, decimal parts separated by a period, and optional trailing characters like l or h, dispatching via jump tables for each token type.
- `frag_ori_bra`: Short code fragment that merges 0 into the memory just below a3 (moving a3 down), then merges 32 into the memory at an offset from a4, then merges 43 into the memory at a6 (advancing a6), then jumps to another point in the code.
- `frag_ori_move_bra`: Short code fragment that merges 0 into the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to a3, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `clear_bit_and_branch`: Clears bit zero of data register d6, writes a 16-bit value of twenty-four thousand five hundred seventy-six into two absolute memory locations, then unconditionally branches to another address further in the code segment.
- `update_text_display_buffer`: Converts a decimal value at offset -20 of the frame-local structure to an ASCII string via convert_decimal_to_ascii_string, stores the resulting length at offset -56, then shifts and pads the text buffer at offset -52 to match a target width stored at offset -14 using byte-copy and fill loops.
- `frag_move_subq_bcc_moveq_movea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the carry flag is clear, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to a0, then jumps to another point in the code.
- `fill_buffer_with_byte_loop`: Stores the byte in d0 into the buffer at a0, increments a0, decrements d1, and branches back to repeat while d1 is non-negative.
- `frag_tst_beq_movea_lea_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_movea_lea_move_bra`: Short code fragment that copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `check_flag_read_word`: Tests a byte at offset -15 of the frame-local structure for zero, branching past the routine if it is zero.
- `format_number_with_padding`: Reads a 32-bit value from the current pointer in a2, advances that pointer by 4 bytes, stores the value at offset -20 of the frame-local structure, and converts it to an octal string via convert_number_to_octal_string into a buffer pointed to by offset -52.
- `format_value_with_padding`: Reads a 32-bit value from the pointer at a2, advances that pointer by four bytes, stores the value in a local frame variable, then formats it into a text buffer with optional prefix and padding.
- `format_value_into_text_buffer`: Reads a 32-bit value from the pointer at a2, advances that pointer by four bytes, stores the value at frame offset -20, and if a flag at offset -4 is set, prepends the two ASCII characters '0' and 'x' to the output buffer before calling another routine to format the value.
- `format_dialog_field_value`: Reads a 32-bit value from the argument stack pointed to by a2, advances the pointer by 4 bytes, then computes the string length of the data at that address (or falls back to a default empty string if zero).
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a5, then loads 1 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `format_numeric_string_output`: Processes signed integer values using fixed-point arithmetic, handling sign flags at offset -80 and digit counts stored across several frame offsets.
- `parse_format_string_output_chars`: Reads bytes from a format string pointed to by a2, passing each ordinary character through a function pointer stored at offset 16 of a5.
- `count_format_specifiers_in_string`: Scans a null-terminated format string from a2 byte by byte, checking each character against a property table at offset 221 of a4 using bit 3 to skip certain tokens.
- `frag_link_moveq_movea_move_movem_bne_un`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then copies the memory at an offset from a4 to a0, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at an offset from a5, then copies several registers to or from memory, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_addq_movea_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then adds 1 to the memory at an offset from a4, then copies d7 to d0, then copies the memory at an offset from a4 to a0, then copies d0 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a4, then copies the top of the stack to d7, then returns.
- `parse_string_with_callback`: Stores the format string pointer into a global variable at offset 564 of the structure in a4 and clears the output value at offset 568, then calls another routine to parse the string using a callback function pointer stored at offset 16 of a5.
- `store_byte_into_output_buffer`: Increments a counter at offset 572 from a4 and decrements a count at offset 70 from a4.
- `initialize_and_execute_buffered_output`: Clears a counter at offset 572 of the structure in a4, then calls a formatting routine with a format string argument and a character-output callback.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `open_math_libraries`: Opens two mathematical libraries (mathffp.library and mathtrans.library) via exec.OpenLibrary, storing the first handle at offset 1108 and the second at offset 1092 of a global structure.
- `close_two_library_handles`: Checks whether the library handle at offset 1108 from a4 is non-null and if so calls CloseLibrary through the exec base.
- `frag_link_move_movea_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a6 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a5, then returns.
- `frag_link_move_movea_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies a6 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a5, then returns.
- `call_cosine_via_math_library`: Loads the argument from offset 8 of the stack frame into d0, then calls the SPCos entry (offset -42) of the mathtrans library whose base pointer is stored at offset 1124 from a4, and returns the result.
- `format_signed_value_with_padding`: Reads a 32-bit signed value from offset 8 of the structure in a0, converts it to a two-character uppercase letter representation using bit masking and subtraction of 41, then calls format_signed_value_as_bcd_string and format_bcd_number_with_padding to produce a right-aligned ASCII string in a local buffer on the stack.
- `frag_lsr_roxr_subq_bne_rts`: Short code fragment that shifts d0 right by 1, then rotates d1 right through the extend flag by 1, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `multiply_64bit_by_ten`: Multiplies a 64-bit value held in d0 and d1 by ten using shifts and adds with carry, producing the high word in d0 and the low word in d1.
- `shift_bits_into_decimal_digits`: Runs a 64-iteration loop that shifts a 64-bit value in d0 and d1 left one bit at a time, moving each bit into a 16-bit accumulator in d6 and subtracting ten with a carry into d1 whenever the accumulator exceeds nine.
- `parse_extended_floating_point`: Parses an ASCII floating-point number into a 96-bit extended-precision format stored at the structure pointed to by a1, handling an optional leading sign, integer digits accumulated via multiply-by-ten-and-add, a decimal point that increments a fractional digit counter, and an optional exponent with its own sign.
- `parse_floating_point_number`: Parses a floating-point number from ASCII characters in d6, handling an optional leading minus sign, integer digits accumulated into a mantissa word at offset 10 of the structure in a1 with a decimal exponent counter at offset 2, and an optional exponent part after 'E' or 'e' with its own sign.
- `frag_bsr_move_andi_add_clr_addx_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a1 to d6, then masks d6 with 15, then adds d6 to d1, then clears d6, then adds d6 and the extend flag to d0, then jumps to another point in the code.
- `frag_cmpi_bne_tst_addq_bra`: Short code fragment that compares d6 with 46, then branches if the last result was not zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `parse_scientific_notation_number`: Parses a floating-point number in scientific notation from a character stream, handling an optional exponent introduced by 'E' or 'e', an optional sign ('+' or '-') for the mantissa, and accumulating decimal digits into a 16-bit accumulator at offset 0 of the structure pointed to by a1.
- `frag_move_andi_bne_movea_clr_bra`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 8192, then branches if the last result was not zero, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then jumps to another point in the code.
- `shift_and_accumulate_bits`: Reads a word from offset 0 of the structure in a1 and conditionally negates it based on bit 12 of the word at offset 4, then adds the result to the word at offset 2.
- `frag_tst_beq_bmi_moveq_add_bsr_subq_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was negative, then loads 4 into d2, then adds d2 to the memory at an offset from a1, then calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_bsr_addq_bra_2`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `modify_and_store_register_value`: Checks bit 15 of a word at offset 4 of a structure in a1, sets bit 31 of a word at offset 0 of the same structure, calls another routine, and stores the result in a longword at offset 24 of a structure in a0.
- `frag_move_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d6, then branches if the last result was zero, then copies 0 to the memory at an offset from a0, then returns.
- `save_register_and_signal_flag`: Saves registers d0 through d5 and a0 through a2 on the stack, loads a function pointer from offset 16 of a0 and calls it via jsr, then stores the returned value in d6.
- `frag_move_andi_beq_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 2048, then branches if the last result was zero, then loads 255 into d6, then returns.
- `frag_move_or_beq_tst_bne_clr_subi_bra`: Short code fragment that copies d3 to the stack, then copies d0 to the stack, then merges d1 into the top of the stack, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then copies d1 to d0, then clears d1, then subtracts 32 from d2, then jumps to another point in the code.
- `normalize_floating_point_value`: Decrements a counter in d2, shifts a 32-bit value in d0:d1 left by one bit with carry, and loops while the result is non-negative.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies 1 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_moveq_tst_bmi_bclr_lea_br`: Short code fragment that copies 2 to the stack, then calls another routine, then loads 255 into d0, then tests d2, then branches if the last result was negative, then clears bit 7 of d0, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `execute_callback_with_argument`: Saves d7 on the stack, retrieves a value from offset 8 of the stack frame, and stores it at offset 512 of the structure pointed to by a4.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `open_library_check_result`: Saves registers d5-d7/a2-a3, pushes three arguments from the stack frame onto the stack, and calls a library-opening routine.
- `write_string_to_buffer`: Saves registers d6, d7, and a3, then scans forward through a null-terminated string at the address on the stack to find its length.
- `parse_quoted_string_tokens_2`: Parses tokens from a null-terminated string pointed to by a3, handling double-quote-delimited substrings and whitespace-delimited words separated by spaces, tabs, or newlines.
- `frag_move_movea_tst_beq_btst_bne_moveq`: Short code fragment that copies a3 to the stack, then copies the memory at an offset from a7 to a3, then tests the memory at an offset from a3, then branches if the last result was zero, then tests bit 3 of the memory at an offset from a3, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `check_text_state_flag`: Saves registers d2, d7, and a3, then retrieves two arguments from the stack.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `iterate_and_process_table_entries`: Reads a count from a global variable, decrements it by one, then loops downward while non-negative.
- `transform_string_via_lookup_table`: Walks a null-terminated string pointed to by a2 byte by byte.
- `frag_moveq_move_addq_bra`: Short code fragment that loads 0 into d1, then copies d0 to d1, then copies d1 to the memory at a2, then adds 1 to a2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `copy_string_with_length_limit`: Computes the lengths of two null-terminated strings pointed to by parameters on the stack, then copies bytes from the second string to the end of the first string up to a maximum count.
- `convert_decimal_to_ascii_string`: Repeatedly divides the long value by ten, stores each remainder plus character zero on the stack, then reverses the digits into the destination buffer and null-terminates it.
- `convert_number_to_octal_string`: Converts an unsigned integer into its octal digit representation by repeatedly masking the low three bits, adding 48 to form ASCII digits, and shifting right by three.
- `format_hex_value_into_buffer`: Converts the 32-bit value in d0 to lowercase hexadecimal digits using a lookup table, writes them reversed into the caller's buffer, terminates with a zero byte and returns the digit count.
- `parse_decimal_string_to_integer`: Parses a decimal number from a string, optionally skipping a leading plus or minus sign.
- `frag_link_movem_move_tst_bgt_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a7 to d7, then tests d7, then branches if the comparison was greater, then loads 255 into d0, then jumps to another point in the code.
- `lookup_and_validate_index_entry`: Saves registers d5-d7 and a2-a3, then pushes a stack argument and calls another routine to validate and look up an entry by index.
- `rand`: Short code fragment that copies a fixed memory address to d0, then copies 3677 to d1, then calls another routine, then adds 3 to d0, then masks d0 with an address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to a fixed memory address, then copies the top of the stack to d7, then returns.
- `write_string_to_output_buffer`: Reads bytes from a null-terminated string parameter one at a time in a loop.
- `reverse_copy_bytes_between_buffers`: Reads two buffer pointers and a count from the stack.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `free_linked_memory_chain`: Walks a linked list by reading the next-pointer at offset 0 of each node, frees each node via exec.FreeMem using the size stored at offset 8, and advances to the next node.
- `lookup_and_validate_index_entry_alt`: Saves registers d4-d7 and a3, then pushes a stack argument and calls another routine to validate and look up an entry by index.
- `allocate_node_and_link_list`: Adds 12 to a size argument in d7, then calls exec.AllocMem with the total size and memory type 0.
- `frag_movem_move_tst_bgt_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d7, then tests d7, then branches if the comparison was greater, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `iterate_linked_list_call_handler`: Walks a linked list starting from a global table pointer in a3, following the next-pointer at offset 0 of each node.
- `open_library_and_store_error_code`: Saves registers, optionally calls a cleanup routine, clears a global, calls an Amiga library open function with three arguments, and on failure calls another library function and stores its result plus a status value.
- `create_dos_file_handle`: Checks a global flag and optionally calls another routine to clear state, then calls a library function at offset -66 with file parameters.
- `dos_write_buffer_to_file`: Saves registers, optionally calls a helper, then calls the DOS library write function with file handle, buffer pointer and length, returning the byte count or -1 on error.
- `close_workbench_window_if_open`: Saves d7 and a6, loads the window pointer from the stack, calls cleanup if a global flag is set, closes the window via the library, returns zero.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `frag_tst_bpl_neg_bsr_rts`: Short code fragment that tests d0, then branches if the last result was not negative, then negates d0, then tests d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d1, then returns.
- `divide_32bit_by_16bit`: Performs a 32-bit unsigned division of the value in d0 by the 16-bit divisor in d1.
- `copy_string_and_show_requester`: Reads the length byte at offset -1 of a string pointer loaded from a global variable, clamps it to a maximum of 79 characters, and copies that many bytes into an 81-byte stack buffer.
- `print_break_task_info`: Copies a byte string from a0 to a1 in a loop driven by d0, then clears a terminator byte at offset -81 of the frame in a5.
- `open_intuition_and_init_window`: Checks if a global library pointer is null and if so calls exec.OpenLibrary with the name "intuition.library". It then stores a pointer from the stack frame into a global variable and pushes eight parameters including dimensions 60 by 250 onto the stack before calling another routine to initialize a window or screen.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_movem_movea_move_bne_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies a3 to d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `allocate_exec_signal_for_task`: Saves registers d7/a3/a6, retrieves a task pointer from the stack frame and a value into d7.
- `lookup_entry_by_index`: Validates an index passed on the stack: if it is negative, greater than or equal to a global count, or its corresponding 8-byte table entry at offset 96 of a global array is zero, it stores 9 into a global error variable and returns null.
- `set_signal_mask_and_check`: Calls exec.SetSignal with mask value 12288 to set the task's signal bits, then masks the result with 12288.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `allocate_dos_memory_packet`: Calls a library function at offset -84 through a global library pointer, passing a packet structure from the stack and command code -2.
- `forward_call_with_eight_parameters`: Saves registers d2-d3, a2-a3, and a6, then loads eight parameters from the caller's stack frame (four address pointers in a0-a3 and four longwords in d0-d3).
- `initialize_game_system`: Checks available chip memory via AvailMem, sets extra-memory flags, displays warning strings if memory is low, copies data from multiple source tables into a global structure, initializes graphics by calling InitGels twice on sprite lists, and configures display element properties including positions, sizes, and pointers.
- `open_file_and_read_value`: Opens the file "df0:" using a library function, checks if the result is zero and branches away if so, otherwise multiplies the handle by 4 to index into a table, reads a long value from offset 24 of an entry, stores intermediate pointers on the stack frame, calls another library function with the original handle, and returns the long value read from offset 24.
- `process_frame_and_update_bobs`: Increments a global frame counter, calls a timing routine, then conditionally clears two global word variables and calls an external routine when a transition flag is nonzero.
- `configure_display_registers`: Saves the graphics base register, writes word values 2 and 4 to a global pointer target calling a library function each time, copies a global long into two separate global pointers, writes word value 16 to two more targets with one library call, clears a word-sized global variable at offset 312, then restores the graphics base register and returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies 15 to the memory at a0, then returns.
- `load_and_format_best_scores`: Opens a file named 'BestScores' using a library call at offset -30, reads its contents into a global buffer and a second 252-byte buffer via library calls at offsets -42 and -36.
- `load_and_format_second_scores`: Opens a file named 'BestScores2' using a library call at offset -30, reads its contents into a global buffer of 315 bytes via library calls at offsets -42 and -36.
- `load_best_scores_data`: Calls a helper to check a condition, then opens a file named from a string table using a dosType of 1005 decimal via the dos library.
- `initialize_best_scores2`: Opens a file by calling a routine with a filename string, then on success calls a cleanup routine and closes the file descriptor with -1.
- `load_shrink_data_and_palette`: Loads a resource identified by the string "Shrink" and a data table into memory via a library function, storing the result pointer in a local variable.
- `frag_link_moveq_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `poll_input_and_dispatch_key`: Polls the input message port via exec.GetMsg and sets a global flag if a message arrives, then reads a byte from a table indexed by a counter that increments each iteration (wrapping at 1024), dispatching through a jump table of up to 96 entries based on ASCII character codes.
- `poll_input_port_messages`: Clears two global word variables, calls a helper routine, then enters a loop calling exec.GetMsg on a message port; when a message of class 1024 arrives with bit 9 clear in its qualifier field, it sets a flag and dispatches through a jump table indexed by the raw key code to handle specific key presses.
- `activate_scene_when_ready`: Tests three global variables for non-zero values and exits early if any is zero; otherwise writes word value 4 to a display pointer and calls a library function, sets two globals to 1, copies a long from one global to another pointer, writes word values from globals and the constant 48 into additional targets, and finally writes the word value 32772 to the display pointer before returning.
- `frag_tst_beq_moveq_move_movea_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then copies d0 to a fixed memory address, then copies a fixed memory address to a0, then copies 4 to the memory at a0, then clears a fixed memory address, then returns.
- `set_display_state_values_2`: Checks three global flags for non-zero and returns early if any is zero.
- `reset_state_and_set_defaults`: Clears a global word at offset 412 to zero, tests another global for non-zero and branches past the rest if it is set; otherwise clears a third global to zero, writes word value 1 through a pointer, copies a global long into a pointer target, and writes word value 16 to another target before returning.
- `check_object_proximity_and_trigger`: Reads a status word from a pointer, checks bit 1 and two global flags, then loops over up to 16 table entries computing distance offsets; if an entry is active and within bounds (less than 48 in one axis, less than 32 in the other), increments a counter, calls a spawn routine with the index, adds 350 to a global timer, and sets a flag.
- `update_camera_and_render_frame`: Sets camera or viewport parameters based on a global mode flag, updates sprite data via ChangeSprite, then loops over up to 32 frames synchronized by WaitTOF, calling sub-routines for input polling, object proximity checks, entity movement, and timed entity processing each frame.
- `initialize_sprite_and_clear_state`: Sets a direction index to 12 or 5 based on a flag, computes a sprite row offset by subtracting that index from 36 with a wraparound adjustment when it exceeds 23, then calls graphics.ChangeSprite with the computed position.
- `update_rotating_object_position`: Updates a 24-frame rotation index (offset 146) by incrementing or decrementing based on two direction flags, computes a derived vertical offset from that index, then looks up X and Y coordinates from two lookup tables scaled by 24 and stores them as screen positions.
- `update_vertical_scroll_camera`: Updates a vertical scroll accumulator by adding half of a signed velocity value, detects boundary crossings at multiples of 32 pixels (shifting by 5), triggers a bounce logic that reverses direction and adjusts secondary parameters when boundaries are hit, then calculates a clamped Y coordinate between 0 and 176 to position a sprite vertically using a graphics move routine.
- `update_sprites_and_load_view`: Calls the graphics library ChangeSprite function four times with different view source addresses and sprite data pointers, then calls LoadView with a global view pointer.
- `calculate_sprite_offset_change`: Reads a word from a global variable, multiplies it by 72 to compute an offset into a table pointed to by another global, stores the resulting address on the stack, then calls ChangeSprite with that computed sprite data pointer and finally calls LoadView.
- `load_sound_resources`: Loads multiple sound effect resources by iterating over three conditional branches selected by two global flag variables, calling a file-loading helper for each sound name string (bell, boink, bonus, boom, chink, drip, gun, shield, thrust) and storing the resulting pointers into consecutive global slots.
- `update_sprite_positions`: Iterates through 24 sprite slots, allocating memory for each via graphics library calls, retrieving sprite data with fixed identifiers, and storing computed coordinate values into parallel word-sized tables.
- `load_form_chunk_into_buffer`: Opens a file by numeric ID 1005, reads the first 4 bytes into a local buffer, and checks for a FORM marker.
- `open_graphics_libraries`: Attempts to open two libraries via exec.OpenLibrary using names referenced from the code segment, storing each handle in a separate global variable; if either call returns null it branches to an error handler routine.
- `initialize_graphics_system`: Allocates chip memory for multiple bitmaps and initializes graphics structures including bitmaps, raster ports, viewports, views, color maps, and a font.
- `initialize_gameport_device`: Allocates memory for an IO request structure, opens the gameport device via exec.OpenDevice, then performs three sequential I/O operations by setting command codes 11, 13, and 9 with associated data buffers and calling exec.DoIO for each.
- `poll_gameport_io_completion`: Calls exec.CheckIO on a global IO request pointer and, if completed, reads joystick or gamepad direction values from global variables at offsets 05C6 and 05C8.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `set_rgb_color_components`: Extracts red, green, and blue components from a 16-bit color value by shifting right 8, 4, and masking the low byte respectively (each masked with 15), then calls graphics.SetRGB4 with the extracted components on a bitmap pointed to by a parameter.
- `frag_movem_move_suba_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d7, then subtracts a1 from a1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a0, then copies d7 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_move_jmp_4`: Short code fragment that copies 24 to d0, then jumps to another point in the code.
- `frag_move_jmp_5`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_wait_t_o_f`: Library stub: loads its arguments and the graphics library base, calls WaitTOF and returns its result to the caller.
- `call_change_sprite`: Library stub: loads its arguments and the graphics library base, calls ChangeSprite and returns its result to the caller.
- `initialize_game_and_run_main_loop`: Clears a global flag, attempts to load resources by calling several initialization routines, sets the flag on success, clears the mouse pointer, activates the window, and flushes pending messages from the user port.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 20 into d4, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 21 into d4, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 22 into d4, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 23 into d4, then jumps to another point in the code.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `draw_character_grid_pattern`: Calls graphics.SetBPen with pen 13 on a graphics window, then runs nested loops over a rectangular area stepping by 8 pixels.
- `draw_text_at_position`: Moves the graphics cursor to two positions derived from its parameters (first parameter minus 3 and second parameter minus 7, then first parameter minus 3 and second parameter plus 1), sets both foreground and background pens to pen number 13, and draws a three-character string from a local table at each position using the graphics library.
- `frag_pea_bsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_4`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_sprite_at_first_slot`: Loads a sprite data pointer from a global variable plus offset 4236 into a local slot, then calls ChangeSprite with the graphics library base and a local sprite descriptor.
- `update_sprite_at_second_slot`: Loads a sprite data pointer from a global variable plus offset 4312 into a local slot, then calls ChangeSprite with the graphics library base and a local sprite descriptor.
- `update_sprite_at_third_slot`: Loads a sprite data pointer from a global variable plus offset 4388 into a local slot, then calls ChangeSprite with the graphics library base and a local sprite descriptor.
- `update_sprite_at_fourth_slot`: Loads a sprite data pointer from a global variable plus offset 4464 into a local slot, then calls ChangeSprite with the graphics library base and a local sprite descriptor.
- `call_change_sprite_2`: Library stub: loads its arguments and the graphics library base, calls ChangeSprite and returns its result to the caller.
- `open_exec_resource`: Loads the exec base pointer from a global variable, saves it in a6, and calls GetMsg on a message structure at offset 84 of a resource object obtained via a global pointer chain.
- `render_status_screen_2`: Clears the mouse pointer, calls a helper routine, then loops 16 times reading color entries from a colormap table via GetRGB4 and storing them into a local buffer.
- `update_sprite_attributes_pair`: Calls another routine twice, then copies a global long value to one attribute table entry and a global word to another, writes constants 250 and 33 to two more entries, duplicates those values into a second set of table entries, writes control word 32771, calls another routine again, and finally overwrites the first table with a different global long and sets two fields to 16.
- `set_sprite_flags_conditional`: Tests a global word for zero; if zero, writes a global long and a global word into two attribute table entries, stores constants 250 and 40 into two more entries, writes control word 32776, sets the flag variable to 8, calls another routine, then overwrites the first entry with a different global long and sets the second entry to 16.
- `update_sprite_attributes_dual`: Calls another routine twice, then writes a global long, a global word, constants 350 and 63, and control word 32769 into two separate sets of attribute table entries, calling another routine after each set.
- `update_sprite_attributes_alt_source`: Copies a global long from one source variable and a global word from another into two attribute table entries, writes constants 400 and 43 to four additional entries, duplicates those values into a second set of table slots, writes control word 32771, calls another routine, then overwrites the first table with a different global long and sets two fields to 16.
- `set_sprite_flag_alt_source`: Tests a global word for zero; if zero, writes a global long from one source and a global word from another into two attribute entries, stores constants 400 and 40 into two more entries, writes control word 32776, sets the flag to 8, calls another routine, then overwrites the first entry with a different global long and sets the second to 16.
- `update_graphics_data_180`: Copies a global long from one source variable and a global word from another into two attribute table entries, writes constants 180 and 63 to four additional entries, duplicates those values into a second set of slots, writes control word 32771, calls another routine, then overwrites the first table with a different global long, sets two fields to 16, and calls another routine again.
- `set_sprite_flag_conditional_180`: Tests a global word for zero; if zero, writes a global long from one source and a global word from another into two attribute entries, stores constants 180 and 63 into two more entries, writes control word 32776, sets the flag variable to 3, calls another routine, then overwrites the first entry with a different global long and sets the second to 16.
- `update_graphics_data_128`: Copies a global long from one source variable and a global word from another into two attribute table entries, writes constants 128 and 20 to four additional entries, duplicates those values into a second set of slots, writes control word 32771, calls another routine, then overwrites the first table with a different global long, sets two fields to 16, and calls another routine again.
- `initialize_object_with_guard`: Tests a global variable at offset 260 and exits if nonzero; otherwise stores a long from one global into the pointer at offset 266, writes constants 870, 544, 63, and 32776 to offsets 250, 218, 234, and 202 respectively, sets the guard variable to 3, calls another routine, then overwrites offset 266 with a different global long and writes 16 to offset 250.
- `write_fields_and_wait_vsync`: Saves register a6, writes a long from one global and a word from another into two pointer-targeted offsets, stores constants 300 and 53 to additional offsets, sets the value at offset 202 to 32771, calls another routine, then overwrites several fields with a different global long and constant 16, makes an OS library call through a base pointer, restores a6, and returns.
- `set_fields_and_call_handler`: Writes 8 to the pointer at offset 202, stores a global long into offset 266, writes a word from another global into offset 250, stores constants 180 and 50 to offsets 218 and 234, sets offset 202 to 32776, sets the guard variable at offset 260 to 5, calls another routine, then overwrites offset 266 with a different global long and writes 16 to offset 250.
- `update_fields_from_parameter`: Saves d7, loads a word argument from the stack into d7, stores a global long into the pointer at offset 266, writes a word from another global into offset 250, stores constant 220 to offset 218, writes d7 to offset 234, sets offset 202 to 32776, sets the guard variable at offset 260 to 8, restores d7, and returns.
- `update_graphics_with_os_call`: Writes various 16-bit values from memory locations to specific addresses in a table, makes an OS library call, writes additional data, makes another OS library call, and returns.
- `copy_word_array_with_vsync_loop`: Saves registers d5 through d7 and a6, then loops up to 24 times calling an OS WaitTOF function; each iteration reads a word from a global into d5, then runs an inner loop of up to 23 iterations copying words from one table to another using doubled indices as byte offsets, incrementing the counter and branching back.
- `frag_move_movea_jsr_lea_moveq_addq_bra`: Short code fragment that copies d5 to a fixed memory address, then copies a fixed memory address to a0, then copies a fixed memory address to a6, then calls another routine, then copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then loads 32 into d0, then calls another routine, then adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `set_palette_and_drain_messages`: Sets a graphics window as the current raster, activates it, then programs eight color registers from a colormap: black, five shades of red with decreasing blue intensity, green, and white.
- `sort_2d_grid_by_byte_comparison`: Iterates over a grid of rows (indices 0 to 3) and columns (indices 0 to 2), comparing 8 bytes at offset 6 within each 63-byte-stride row entry against the preceding entry in a separate table.
- `sort_1d_table_by_byte_comparison`: Iterates over a one-dimensional table of 15 entries with stride 21, comparing 8 bytes at offset 6 in each entry against the preceding entry.
- `copy_20_byte_table_blocks`: Takes three word parameters from the stack as row indices into a table with 63-byte rows; first copies 20 bytes from the table at row index d5 plus column offset d7 times 63 to a local buffer, then copies 20 bytes between two table locations indexed by d5 and d6 within the same row, then copies 20 bytes from the local buffer back to the table location indexed by d6.
- `copy_tile_data_between_slots`: Copies 20 bytes of tile data between three different memory locations using two parameters as indices into a global table with stride 21 and stride 33, routing through a temporary stack buffer so that the source slot is saved, the destination slot receives the original source data, and the temporary buffer is written back to the first slot.
- `read_keyboard_input_line`: Loops waiting for vertical blank and polls the raw keyboard message port, accumulating typed characters into a 12-byte local buffer displayed one character at a time on screen with a blinking cursor that toggles every 30 frames.
- `display_mission_selection_screen_2`: Activates the window, changes two sprites, loads a 32-entry RGB palette, sets pens, draws four mission labels from referenced text strings, and creates sprite-like elements in a loop of four iterations.
- `run_grav_main_loop`: Activates a window, loads two sprite images from tables referenced by text strings 'gag16.cmp', 'gag5.cmp', and 'gag6.cmp', sets up the rastport with pen colors and background, draws UI elements via three sub-calls with coordinate parameters, loads a 32-entry color palette, then enters a message-pump loop that drains pending window messages.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `copy_name_strings_and_format`: Copies twelve 20-byte name strings from a source table into a contiguous destination buffer, then loops four times over the result, calling another routine with each 63-byte entry's embedded format string and a corresponding pointer from a separate global array at offset 172.
- `copy_byte_blocks`: Copies 20 bytes from each of 15 source tables into corresponding locations in a global structure, repeating this operation with different source and destination offsets.
- `frag_bsr_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `draw_grid_of_text_cells`: Iterates over a 4-by-3 grid of cells indexed by two loop counters, computing each cell address from a base table using row stride 63 and column stride 21.
- `draw_table_entries_as_text`: Loops from index 0 to 14, calling a formatting routine for each entry and then using graphics Move, SetAPen, and Text calls to draw multiple fields of each entry onto a global RastPort at vertical positions computed as the loop index times 8 plus 37.
- `refresh_hud_display_fields`: Sets pen 1, then checks several dirty flags at offsets 36 through 52 of a structure; for each set flag it formats the corresponding numeric value into an 8-character buffer padded with spaces and draws it at a fixed screen position.
- `refresh_sprites_and_load_view`: Sets the RastPort twice for two different windows, calls a grid-clearing routine, then invokes a parameterized setup routine with seven arguments including width 168, height 32, and a data table address.
- `update_sprite_color_data`: Reads a 16-bit word from a grid tile table indexed by a global offset, stores it at offset 296 of a global structure, then extracts the high nibble (shifted right by 4) and the low nibble as separate indices.
- `render_hud_elements`: Renders text elements for fuel, score, and ship counts using graphics routines, updates global variables with computed values, and handles conditional display logic based on game state flags.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `evaluate_ride_condition_table`: Computes an index as seven times (a global counter minus one) plus a base address, then uses that index to jump into a 28-entry dispatch table.
- `function_epilogue_17`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `update_frame_counter_and_modify_value`: Increments a global word counter at a fixed address, calls a pseudo-random number generator with argument 32767, then XORs the result with a word from a global pointer and masks with 3.
- `frag_move_jmp`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies 16 to d0, then jumps to another point in the code.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `process_timed_entities_and_check`: Loops over up to 8 timed entity slots, reading four coordinate values from separate word tables at each slot index, right-shifting them by 5, drawing a line between two of the coordinates via a bounds-checked routine, decrementing a per-slot timer, and when the timer reaches zero storing the entity position into a display table.
- `update_primary_acceleration_values`: Takes an index parameter, doubles it for word-array addressing, copies and adds values between multiple global arrays at that offset, clamps results against 32767 and 0 boundaries by subtracting or adding 32768, then stores four shifted-right-by-5 results into consecutive global variables; if the second stored value is below 4 or above 396 it clears an entry and subtracts a delta.
- `process_secondary_acceleration_data`: Takes an index parameter, doubles it for word-array addressing, adds values from one global array into another at that offset, clamps the result against 32767 and 0 by subtracting or adding 32768, stores two values shifted right by 5 into global variables, and if the second value is below 4 or above 396 clears an entry and subtracts a delta from it.
- `handle_input_acceleration_update`: Takes an index parameter, doubles it for word-array addressing, adds two global input values into arrays at that offset, clamps results against 32767 and 0 boundaries by subtracting or adding 32768, stores two shifted-right-by-5 results into consecutive globals, and if the second is below 4 or above 396 clears an entry and subtracts a delta.
- `update_line_coordinates`: Updates line segment coordinates by reading from tables, performing arithmetic operations, clamping values within bounds, and storing results back to memory locations, then calls draw_line_with_bounds_check with the computed endpoints.
- `initialize_entity_slots_randomly_2`: Loops over three entity arrays (20, 64, and 8 slots), skipping any slot whose type word is nonzero.
- `spawn_secondary_random_entities`: Loops up to 64 times over an array of slots with a secondary counter capped at 32, skipping occupied slots.
- `draw_active_entity_lines`: Loops over 8 entity slots indexed by d7, checking a word flag at a table with stride 2 for each slot; if nonzero, reads four words from separate tables (stride 2), right-shifts each by 5 bits to convert from fixed-point to screen coordinates, and calls the line-drawing routine with those four values as arguments.
- `copy_tile_data_to_display_buffer`: Uses nested loops (outer up to 4, inner up to 16) to copy pairs of 16-bit words from a source buffer addressed through a pointer table and an offset array into a destination area indexed by the outer loop counter times 256 plus the inner counter times 2.
- `frag_addq_bra_8`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `setup_graphics_display_list`: Stores a flag value of 1 into a global array at the doubled index offset, calls a fixed-point multiplication routine with a global value and shift amount 14, reads a byte from a table indexed by another global, then initializes multiple display parameters in global variables before calling graphics.DrawGList with a graphics list pointer and sprite pointer.
- `initialize_entity_and_copy_word_pairs`: If a global counter is zero, increments it and stores an entity identifier, a word value, 63, 400, and 32770 into global fields via pointers, then calls a subroutine.
- `xor_byte_at_computed_offset`: Computes a memory address by multiplying an index by a stride from a global variable and adding two sub-routine offsets, then reads a byte from a parameter structure at offset 0.
- `and_byte_at_computed_offset`: Computes a memory address using a stride multiplication and two sub-routine offsets against a base pointer at global offset 522, then reads a byte from a parameter structure at offset 0.
- `xor_byte_at_second_offset`: Computes a memory address by multiplying an index by a stride and adding two sub-routine offsets against a base pointer at global offset 534, then reads a byte from a parameter structure at offset 8.
- `draw_line_with_bounds_check`: Sets the graphics draw mode to mode 2 via SetDrMd, then validates four coordinate parameters against maximum values of 1007 and 399.
- `and_byte_at_second_offset`: Computes a memory address using a stride multiplication and two sub-routine offsets against a base pointer at global offset 522, then reads a byte from a parameter structure at offset 8.
- `xor_byte_at_two_addresses`: Calls a fixed-point multiplication routine to compute an offset, then uses two sub-routine calls to derive two memory addresses from a base pointer at global offset 534.
- `and_byte_at_third_offset`: Computes a memory address using a stride multiplication and two sub-routine offsets against a base pointer at global offset 522, then reads a byte from a parameter structure at offset 8.
- `spawn_projectiles_from_active_enemies`: Loops through up to 16 active enemy slots, computes horizontal and vertical distance offsets (with wrapping at +/-1024) between the player position and each enemy, checks that both distances are within a threshold of 320 pixels, then calls a routine to determine if spawning is allowed.
- `update_flux_entity_positions`: Loops over up to six flux entities, computing each entity's screen position from a fixed-point table and a camera offset, with wrap-around adjustment of 1024 pixels.
- `check_room_boundary_collision`: Computes an expanded bounding box from two 16-bit position values (shifted right by 5, offset by +8 and -7) adjusted by velocity signs at global offsets 336 and 338, then iterates over the resulting tile range using a bitmask stored at 32768 shifted right per row.
- `load_and_validate_chunk_data`: Opens a resource file by name using graphics.library, reads three 16-bit values (width, height, and a count) from it into global variables, then reads a block of data whose size is computed as the count shifted left twice.
- `init_audio_subsystem`: Allocates memory for several buffers and message structures, opens audio.device using an IORequest with a reply port, and initializes the device handle.
- `release_all_allocated_resources`: Conditionally removes an interrupt server via exec.RemIntServer when a global flag is nonzero, closes a device via exec.CloseDevice when a device handle exists, then frees multiple memory blocks by calling a deallocation routine on each pointer stored in separate globals (sizes 68, 68, 896, and 2176 bytes), clearing every pointer to zero after freeing.
- `process_input_message`: Retrieves an input message from a global port using exec.GetMsg, extracts player index and button/axis bytes, replies to the message via exec.ReplyMsg, then updates a 30-byte-per-entry table with a flag value of 4 and sets a bitmask in another global structure.
- `frag_move_tst_bpl_addq_addi_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then tests d0, then branches if the last result was not negative, then adds 1 to the memory at an offset from a5, then adds 288 to the memory at an offset from a5, then jumps to another point in the code.
- `dispatch_input_messages`: Reads a frame index, bounds-checks it against 875, then retrieves two input messages from a global port via exec.GetMsg, populates each with a type code (17 or 1), player bit-mask, reply pointer, and data length, and sends them through a processing routine; after dispatching, it copies the frame index and button bytes into an output structure pointed to by a local variable.
- `function_epilogue_20`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `send_message_to_port`: Calls GetMsg on a global message port, and if a message is returned, clears the longword at offset 20 of the message struct, stores the low byte of the input parameter into the byte at offset 26, then calls PutMsg on another global message port with that message.
- `initialize_game_state_variables`: Calls another routine, then clears a global longword at offset 208 to zero.
- `compute_and_store_fixed_point_value`: Saves register d7, loads a global longword into it, then calls a fixed-point multiplication routine with that value and the constant 24.
- `clear_flag_and_iterate_counter`: Clears a global word at offset 208, then enters a loop starting with counter zero that increments the counter and calls another routine each iteration.
- `load_and_validate_chunky_file`: Opens a file by name using library function negative offset 30, reads a 4-byte header and checks for the magic value 'XSMD', then reads a 24-byte descriptor block into a global structure.
- `iterate_counter_calling_routine`: Saves register d7 on the stack, calls another routine, then initializes d7 to zero.
- `allocate_and_initialize_memory_block`: Computes an aligned size from two input parameters plus an overhead of 142 bytes, calls an allocation routine, then checks available memory via exec.AvailMem.
- `frag_move_beq_movem_rts`: Short code fragment that copies d7 to the memory at an offset from a2, then copies d6 to the memory at an offset from a2, then copies a3 to d0, then branches if the last result was zero, then copies a2 to the memory at a3, then copies a2 to d0, then restores saved registers from the stack, then returns.
- `free_linked_list_from_global_table`: Takes a short index parameter, uses it to look up a head pointer in a global table indexed by that value multiplied by 4.
- `allocate_and_clear_memory`: Takes an input size, adds 7, masks the lower 16 bits with 65528 to align it to an 8-byte boundary, then calls Allocate from the exec library on a global pool.
- `deallocate_aligned_memory_block`: Reads a pointer argument and a size argument from the stack, adds 7 to the size and masks the lower 16 bits with 65528 to compute an 8-byte-aligned size, then calls Deallocate on the global exec pool with the pointer and aligned size.
- `update_interrupt_data`: Updates interrupt-related data in a structure, modifies the interrupt enable register, and processes input data by copying values from source to destination with adjustments.
- `process_sprite_event_queue`: Advances a global timer by adding a rate value, then loops through a priority event queue comparing the high word of each entry against the timer; when a match occurs it selects one of four sprite descriptors via bits 4-5 of the event data, verifies two byte fields at offsets 27 and 28, and sets bit 3 in the descriptor's flag byte at offset 21.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `create_structure`: Allocates memory for a structure of fixed size (34 decimal bytes), initializes its fields including a status byte and linked list pointers, and returns a pointer to the initialized structure or null if allocation fails.
- `destroy_structure`: Frees a previously allocated structure by setting specific bytes to indicate deallocation, updating linked list pointers, and calling a system routine to release the memory block.
- `frag_movem_movea_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies a fixed memory address to a3, then copies d2 to d4, then jumps to another point in the code.
- `frag_movea_clr_move_bra`: Short code fragment that copies a2 to a1, then clears d0, then copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_clr_move_bmi_beq_add_adda_dbra_bra`: Short code fragment that clears d1, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was negative, then branches if the last result was zero, then adds d1 to d1, then adds an indexed entry from a3 to a1, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_asr_andi_add_neg_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d3, then copies d1 to d5, then shifts d5 right by 3, then masks d1 with 7, then adds d1 to d1 (2 times in a row), then negates d1, then jumps to another point in the code.
- `fill_pixel_block_stride`: Writes the byte value in d3 into eight consecutive memory locations starting at a1, advancing by the stride in d2 between each write, then loops this block via dbra on d5 and decrements an outer row counter in d0 before branching to another routine.
- `frag_andi_move_asr_add_neg_jmp`: Short code fragment that masks d1 with 127, then copies d1 to d5, then shifts d5 right by 3, then masks d1 with 7, then adds d1 to d1 (2 times in a row), then negates d1, then jumps to another point in the code.
- `frag_dbra_addq_move_movem_rts`: Short code fragment that loops back while counting down d0, then adds 1 to a2, then loops back while counting down d4, then copies a0 to d0, then restores saved registers from the stack, then returns.

### Disk-Validator

- `initialize_level_state`: Initializes level state by writing digit characters into a display buffer at computed offsets, resets several global counters and flags (including zeroing fields at offsets 764, 768, 772, and 776), then iterates over a table to populate per-entry bitmask values using shift operations based on entry indices.

### mathtrans.library

- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `frag_move_rts_2`: Short code fragment that copies a0 to a fixed memory address, then returns.
- `free_memory_block_and_unlink`: Tests a word at offset 32 of the structure in a6; if nonzero it branches to another routine, otherwise it unlinks the node by swapping forward and backward pointers through offsets 0 and 4.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `initialize_library_on_first_call`: Tests bit 3 of the byte at offset 14 in a6; if set it branches away.
- `decrement_counter_and_call`: Library code that decrements the 16-bit counter at offset 32 of the structure at A6.
- `frag_andi_bsr_ori_rts`: Short code fragment that masks d0 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `normalize_floating_point_mantissa`: Tests the byte in d0 for zero or negative and branches accordingly; otherwise it saves registers d4 through d6, adjusts d1 based on whether the low bit of d0 is set, shifts d0 right by 7, then initializes d4 and d5 with offsets from that shifted value and d6 to a constant.
- `adjust_bitfield_value`: Library code that sets the bit selected by register D1 in D0, then repeatedly shifts a running difference with a doubling accumulator until a termination condition is met.
- `frag_move_tst_jsr_bset_bclr_bra`: Short code fragment that copies d0 to d7, then tests d7, then calls another routine, then sets bit 1 of d0, then clears bit 3 of d0, then jumps to another point in the code.
- `call_jump_table_entries_sequentially`: Saves d6 on the stack, then calls a series of function pointers at fixed negative offsets from a5 in an alternating pattern: offset minus 66 with various constants in d1, offset minus 78 passing values through d3 or d0, and one call to offset minus 84.
- `frag_clr_bra_4`: Short code fragment that clears d1, then jumps to another point in the code.
- `evaluate_trig_expression_via_dispatch`: Loads a dispatch table from a global pointer, then calls multiple library functions through negative offsets from that base to evaluate a trigonometric expression.
- `apply_conditional_math_corrections_2`: Library routine that saves a global value into d4, copies another global into d0 with zero in d1, and calls a function pointer at offset minus 42 from a5.
- `apply_conditional_math_corrections`: Copies d5 to d2 and branches based on flags in d6 and d4.
- `dispatch_via_function_pointer_table`: Copies d7 to d1 and calls a routine at offset minus 48 from a5, then tests the result for negative and branches if so.
- `frag_move_jsr_bra`: Short code fragment that copies d2 to d0, then calls another routine, then copies d0 to d2, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies d2 to d0, then tests d4, then branches if the last result was not zero, then copies an address to d2, then jumps to another point in the code.
- `mask_return_value`: The library code calls a function through a pointer stored in a global variable twice, then calls another routine and returns its result with certain bits cleared.
- `frag_move_bra_7`: Short code fragment that copies 65534 to the stack, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 65535 to the stack, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 1 to the stack, then jumps to another point in the code.
- `dispatches_math_operation_by_code`: Reads an operation code byte from d7 and dispatches based on its value: codes below 57 or negative but above -72 cause an early return, while other codes are doubled and compared against thresholds 138 and 168 to select among several sub-handlers.
- `frag_move_bmi_cmpi_bhi_moveq_rts`: Short code fragment that copies d6 to d4, then branches if the last result was negative, then compares d6 with 255, then branches if the comparison was higher (unsigned), then loads 0 into d6, then returns.
- `frag_movem_move_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d7, then loads 0 into d1, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack, then returns.
- `frag_movem_move_moveq_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies d1 to d6, then copies d0 to d7, then loads 0 into d1, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_9`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_10`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_11`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_12`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_13`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_15`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_16`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `mathtrans_call_vector_store_d7`: Loads a library vector address into a0, saves d3-d7, calls the vector with d1 zeroed, then stores d7 through the returned pointer and returns d6 in d0.
- `frag_lea_bra_17`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_18`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_19`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_20`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_21`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_22`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_23`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_24`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_25`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_26`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_27`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_28`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_29`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_30`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_31`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_32`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_33`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_34`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_movem_adda_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then saves registers on the stack, then adds a fixed memory address to a0, then copies d6 to d1, then copies d7 to d0, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack (2 times in a row), then returns.
- `frag_movem_adda_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds a fixed memory address to a0, then copies d7 to d0, then calls the routine whose address is in a0, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_528`: Library stub: loads a library base from a global variable and calls the library function at offset minus 528 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `convert_integer_to_fixed_point`: Saves registers d1 through d6 and a0, masks d7 with 127, compares it against the constant an address (a fixed address), and if greater sets a sign flag on the stack and calls another routine to handle the large value.
- `frag_lsr_moveq_move_lea_bra`: Short code fragment that shifts d7 right by d7, then loads 0 into d6, then copies an address to d5, then loads the address of a fixed memory address into a0, then loads 24 into d1, then loads 1 into d2, then jumps to another point in the code.
- `execute_loop_with_branching`: The library code executes a loop that performs bit-shifting and decrementing, potentially calling other routines if a counter reaches a certain value.
- `mask_convert_and_adjust_value`: Library code that masks the low byte of d7 with decimal 127, calls a conversion routine, and if no overflow occurs saves d7 on the stack, sets d7 to a constant, calls another routine, then checks a condition; if not met it decrements d7 by one and returns zero in d7.
- `convert_adjust_and_finalize_value`: Library code that saves d6, calls a conversion routine on the value in d7, and if no overflow occurs pushes d7 onto the stack, sets d7 to a constant, calls another routine, then conditionally decrements d7 by one and calls a finalization routine before restoring d7 from the stack.
- `increment_validate_and_transform_value`: Library code that tests whether the low byte of d7 is zero and exits if so, otherwise increments it by one with overflow checking, calls a conversion routine, then applies two further transformations using constants and values retrieved from the stack before restoring d6 and returning.
- `frag_move_roxr_bra`: Short code fragment that copies an address to d7, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_tst_bpl_moveq_bra`: Short code fragment that copies the top of the stack to d6, then tests d6, then branches if the last result was not negative, then loads 0 into d7, then jumps to another point in the code.
- `frag_moveq_lsr_ori_movem_rts`: Short code fragment that loads 255 into d7, then shifts d7 right by 1, then merges 2 into the condition codes, then restores saved registers from the stack, then returns.
- `frag_move_lea_tst_rts`: Short code fragment that copies an address to d7, then loads the address of the memory at an offset from a7 into a7, then tests d7, then returns.
- `convert_fixed_point_value`: Masks the low byte of a 32-bit input in d7, checks it is nonzero and within a valid range (offset from decimal 96 between 24 and 31), then right-shifts by that offset to extract an integer part and left-shifts to isolate the fractional part.
- `accumulate_weighted_differences_from_2`: Computes a shift amount from a byte parameter and uses it to right-shift an accumulator.
- `accumulate_weighted_differences_from`: Increments a shift count in d2, copies d5 to d3 and d6 to d4, arithmetic-shifts both right by d2, tests d7 for negative and branches forward if so.
- `frag_sub_add_dbra_rts`: Short code fragment that subtracts d4 from d5, then subtracts d3 from d6, then adds the memory at a0 (advancing a0) to d7, then loops back while counting down d1, then returns.
- `frag_tst_beq_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was zero, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_moveq_bra_8`: Short code fragment that loads 255 into d7, then jumps to another point in the code.
- `normalize_floating_point_exponent`: Saves registers d1 through d6 and a0, extracts the high byte of d7 as an exponent, sets d7 to 65 and d6 to a packed value with bit 31 set and low byte 65, then calls two library routines to process these values.
- `reduce_fraction_and_normalize_result`: Loops over table entries pointed to by a0, subtracting shifted values from accumulators in d5 and d7, advancing the shift count in d2 and decrementing d1 each iteration.
- `frag_jsr_move_rts`: Short code fragment that calls another routine (2 times in a row), then copies an address to d6, then calls another routine, then copies d0 to the condition codes, then returns.
- `frag_tst_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_jsr_movem_jmp`: Short code fragment that calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_add_beq_eori_asr_subi_swap_rol_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then exclusive-ors 128 into d7, then shifts d7 right by 1, then subtracts 130 from d7, then swaps the halves of d7, then rotates d7 left by 7, then returns.
- `frag_swap_ror_eori_add_bvs_addq_rts`: Short code fragment that swaps the halves of d7, then rotates d7 right by 7, then exclusive-ors 128 into d7, then adds d7 to d7, then branches if the overflow flag is set, then adds 5 to d7, then branches if the overflow flag is set, then exclusive-ors 128 into d7, then rotates d7 right by 1, then returns.
- `frag_bcc_cmpi_beq_bne_addi_ror_tst_bra`: Short code fragment that branches if the carry flag is clear, then compares d7 with 124, then branches if the last result was zero, then compares d7 with 126, then branches if the last result was not zero, then adds 133 to d7, then rotates d7 right by 1, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_andi_tst_beq_moveq_bra`: Short code fragment that masks d7 with 65279, then tests d7, then branches if the last result was zero, then tests d7, then loads 0 into d7, then jumps to another point in the code.
- `frag_cmpi_bne_lsr_bra`: Short code fragment that compares d7 with 254, then branches if the last result was not zero, then shifts d7 right by 8, then shifts d7 right by 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lsl_moveq_roxr_ori_bra`: Short code fragment that shifts d7 left by 8, then loads 255 into d7, then rotates d7 right through the extend flag by 1, then merges 2 into the condition codes, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `normalize_fixed_point_value`: The library code normalizes a signed 32-bit fixed-point value in D6 by swapping its high and low words, adjusting a shift count based on sign and magnitude, then left-shifting the value while decrementing the count until the count reaches zero or the value overflows, returning early on overflow.

### Dr. Plummet's House of Flux (1989)(MicroIllusions).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_movea_jsr_ori`: Short code fragment that copies 18440 to d1, then loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then merges 0 into d0.
- `frag_moveq_movea_jsr_ori`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then merges 0 into d0.
- `frag_moveq_movea_jsr_ori_2`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then merges 0 into d0.
- `frag_moveq_movea_jsr_ori_3`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then merges 0 into d0.
- `frag_moveq_movea_jsr`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
