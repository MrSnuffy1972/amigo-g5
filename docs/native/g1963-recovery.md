# Game 1963 (leander (1991)(psygnosis)[cr skr][t +3 goonies]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01963). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2710560 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 96 of 96 named (0 author symbols), 96 of 96 described (8 by rule, 17 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1110 of 1121 (99.02%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1953 of 1964 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3221 |
| code | 7546 |
| data | 2481147 |
| padding | 22 |
| unused | 218624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf:bootblock | 1 | 49 | 2 |
| logged disk load from Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf boot-block load | 1 | 93 | 4 |
| logged disk load from Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf boot-block load | 1 | 142 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1229 | 63 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 451 | 17 |

## Cases handled

- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 2 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 2 of 3).adf: custom-format (non-DOS) disk, 1695 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 3 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 3 of 3).adf: custom-format (non-DOS) disk, 1400 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 460 of the 798 PCs the canonical run logged (121382 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: the boot block reads 2048 bytes from disk offset 899072 to an address (found statically); recovered as a unit
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: the boot block reads 2048 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc01): 613 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 317 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: 2 logged loads cover 4096 bytes of the image
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 1 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.95)
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 2 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 2 of 3).adf: blocks 2-4 (bytes 1024-2560) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.37)
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 3 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 3 of 3).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.67)
- 4 packed track region(s), 2473472 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf:bootblock

- `detect_memory_then_unpack_stream`: Makes a sequence of memory allocation calls, storing a different fixed value for each outcome, then unpacks a bit-packed stream backwards from the end of a buffer until a limit is reached.
- `read_block_and_jump`: Fills in an I/O request for a 1536-byte read into a fixed buffer address, issues it through the device I/O call, then jumps into the code loaded at that buffer.

### logged disk load from Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf boot-block load

- `decompress_bitstream_data_4`: Decompresses a bitstream into a destination buffer by reading variable-length bit sequences and writing either single bytes or blocks of bytes from a table.
- `write_decrementing_global_until_wrap`: Writes a decrementing 16-bit value repeatedly to one global location, starting at minus one and running until the counter wraps back to minus one, then returns minus one.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 1 of 3).adf boot-block load

- `initialize_boot_screen_and_poll_keyboard`: Clears a block of memory, draws text glyphs to the bitplane, and enters a loop that polls for keyboard input to toggle three global bytes or exit when a specific key is pressed, before calling a routine to copy code to low memory.
- `copy_code_to_low_memory`: Copies 132 bytes from a code block in the boot block to a fixed low-memory address with a byte loop, then returns.
- `unpack_backward_bitstream`: Reads a bit-packed stream from a fixed data area and fills a buffer from its end toward its start.
- `initialize_and_loop`: Sets a global variable to 200, configures hardware registers including interrupts and DMA, clears a memory block, and enters an infinite loop that updates DMA and coprocessor registers while polling input and calling other routines.
- `set_dma_control_word`: Writes the value 210 to a memory location at offset 502 decimal and then jumps to another address.
- `initialize_dma_registers`: Sets two memory locations to the value 230 and then enters an infinite loop performing various system operations.
- `configure_video_attributes`: Loads a base address into register a0, reads from several memory locations with offsets, and writes specific values to memory locations based on conditional checks.
- `decode_keyboard_serial_byte`: Takes the raw byte from the keyboard serial register, inverts it and rotates it right by one bit, and stores the result in a global.
- `call_three_routines_sequentially`: Calls three unnamed routines one after another and returns.
- `draw_text_glyphs_to_bitplane`: Draws each character of a zero-terminated string into a bitplane 320 pixels wide, copying an eight-row glyph from a font table for each character and moving one column right per character.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_frame_with_fire_button_poll`: Runs an infinite loop that initializes two global word variables to zero and 4095, then polls the vertical blank counter up to 249 times waiting for the vertical retrace flags in the video status register while checking bit 7 of the joystick port register.
- `initialize_bitstream_parameters`: Clears several global variables, sets a global variable with bit 15 set, and calls another routine if a signed 16-bit value is less than negative six.
- `check_tag_and_clear_port`: Calls subroutines and writes a full byte of ones to the CIA B port register, then runs a further subroutine if the first longword at a pointer reads as the text PP20.
- `search_record_list`: Stores two longwords into a structure, calls another routine, and then loops up to 128 times to compare a value against a pointer in a list, clearing a word field in a structure or setting it to all ones based on the result.
- `match_case_insensitive_record`: Compares a string with case-insensitive matching, converting letters to uppercase, against 32-byte records and moves to the next record on each mismatch.
- `swap_code_block_around_call`: Copies a 60-byte saved block over its own code, moves a source range into a working area, and calls a subroutine.
- `decompress_bit_stream_data`: Checks a magic constant in a global variable and performs a memory copy if it does not match; otherwise, it enters a loop that reads a control value and performs conditional bit-stream expansion by copying bytes from a source to a destination based on bit flags and length values.
- `test_d5_then_return`: Tests whether the d5 register shifted right by one is nonzero, then returns in either case without doing anything else.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `process_bit_stream`: Loops through a count in a register, shifting bits from a value into a register while decrementing a pointer.
- `split_offset_and_iterate_range`: Stores a start and an end address, divides a byte offset by 5632 into a quotient and remainder, then calls subroutines in a loop until the address reaches the end.
- `set_bit_and_poll`: Sets the least significant bit of a byte at a certain offset and then loops while a bit in a remote memory location remains unset.
- `toggle_control_bits`: Writes a byte to a location in a6, clears a bit at an offset in d0 of that same location, sets bit 1 of that location, polls bit 4 of a location at offset 1 of a5, and if bit 4 is not set, clears bit 0 of the location in a5, sets bit 0 of the location in a5, calls another routine, and branches to another routine.
- `pulse_bit0_for_half_count`: Clears bit one of a control byte, halves a word value, then repeatedly clears and sets bit zero while calling a subroutine, until the count is zero.
- `write_control_bytes_wait_bit0`: Writes four control values to bytes at fixed offsets from an address register, then polls one of those bytes until bit zero is set.
- `copy_sectors_from_offset`: Sets or clears bit two of a control byte from a flag, calls a subroutine, then splits a byte offset into 512-byte sector and remainder values to copy data from a buffer into a destination.
- `decode_disk_sectors_with_checksum`: Arms disk DMA with the sync word, then scans a read buffer for sync-marked sectors.
- `validate_block_data`: Updates a pointer by adding 1024, calls another routine three times with different d1 values, and returns after checking conditions.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `interleave_and_mask_bits`: Calls two helpers to store values into a destination, then modifies a byte by either setting or clearing its highest bit based on its current state.
- `frag_bclr_movem_rts`: Short code fragment that clears bit 7 of the memory at a0, then restores saved registers from the stack, then returns.
- `fill_memory_with_pattern`: Fills a memory block with a repeating pattern of bits, starting with a short sequence and followed by a much larger block.
- `store_values_and_wait`: Writes several values into a structure, copies a longword from one location to another, and then calls a routine that waits for a bit to be set.
- `interleave_bits_from_source`: Iterates through a source table to perform bitwise manipulations and stores the results into a destination buffer.
- `execute_empty_loop`: Performs a loop that decrements a counter a fixed number of times without performing any operations.
- `wait_for_flag_then_store`: Spins until bit one of a status word reached through the frame pointer is set, then stores the value two into another field of the same record.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `wait_for_ciab_bit`: Spins until bit four of a global variable is set, then returns.
- `fill_buffer_and_wait`: Fills a memory range with a pattern, then enters a loop that repeatedly calls another routine and checks a value, potentially writing an error code to a structure if a specific condition is met.
- `frag_cmp_bne_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `poll_and_set_bits`: Modifies bits in a hardware register, calls another routine, and decrements a value at an offset from a pointer.
- `poll_and_increment_counter`: Manipulates bits in a global variable and calls another routine repeatedly in a loop.
- `forward_call_result`: Calls one routine, saves its result, calls a second routine, and returns the saved result.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `poll_and_toggle_bits`: Polls a bit in a hardware register and enters a loop that toggles bits in a hardware register and calls other routines.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `clear_selected_control_bit`: Clears bit seven of a global variable and then clears a bit in that same variable based on a value retrieved from a memory offset.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `rearrange_bits_in_buffer`: Processes a buffer by taking words from a source and interleaving their bits into a destination buffer.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_register_change`: Repeats a wait a number of times taken from the argument; each wait spins on a word in a structure reached through the frame pointer.
- `decompress_arithmetic_coded_block`: Decodes an arithmetic-coded compressed block into a destination buffer pointed to by a1 plus an offset.
- `execute_loop_and_clear_globals`: Repeatedly calls another routine until it returns zero, then clears two global variables.
- `frag_moveq_jsr_rts`: Short code fragment that loads 0 into d1, then calls another routine, then returns.
- `call_another_routine_repeatedly`: Calls another routine six times in sequence and then returns.
- `loop_until_routine_returns_zero`: Calls another routine repeatedly until it returns zero, then calls a function and returns.
- `loop_and_update_globals`: Calls another routine repeatedly until it returns zero, then calls a function, updates a global variable and another value, and calls a final function.
- `poll_until_zero_then_calls`: Calls a routine repeatedly until it returns zero, then calls another routine and four more routines before returning.
- `loop_until_routine_returns_zero_2`: Calls another routine repeatedly until it returns zero, then calls a function and returns.
- `frag_move_lea_jsr_tst_bne_rts`: Short code fragment that copies 0 to d2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `execute_conditional_subroutine_sequence_3`: Clears a long register, loads two addresses into registers, and calls a subroutine.
- `execute_recursive_loop`: Repeatedly calls itself until the return value is zero, then calls another routine and a final routine before returning.
- `wait_and_call_in_loops`: Sets a counter to 63, then for each count waits until a global variable reads minus one, calls a subroutine 32 times, and decrements the counter until it reaches minus one.
- `count_up_waiting_and_calling`: Sets a counter to zero and counts up to 64, and each pass waits until a global variable reads minus one, then calls a subroutine 32 times.
- `wait_for_global_then_spin`: Waits until a global variable equals minus two, then spins forever in an empty loop.
- `lookup_nibbles_into_word`: Uses three fields of a source word as indices into a byte table at a computed base, combines the looked-up bytes with carries into one word, and stores it through a destination pointer.
- `initialize_blitter_and_memory`: Copies eight longwords from a fixed source into a fixed destination, clears 10000 longwords of memory, advances a counter with wrap-around, and writes a set of constants to blitter registers.
- `update_dma_and_cop_registers`: Writes values to several registers including COP and DMA control registers and waits for a global variable to reach a specific value.
- `install_vector_and_enable_interrupts`: Stores a routine address into a global variable and then writes a constant value to another global variable.
- `handle_interrupt_request_flags`: Checks bit five of a global byte to call gated subroutines, otherwise writes bit six or bit four to the global variable while touching interrupt and custom registers.
- `perform_table_operations`: Clears a block of memory, copies a series of values from one table to another, calls another routine repeatedly, and then writes several zeroed longwords to a series of memory locations.
- `find_max_byte_in_range`: Scans 127 consecutive bytes starting at offset 952 of a structure pointed to by a global variable, tracking the largest byte value encountered.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_and_poll_pointer`: Clears a block of memory and then repeatedly calls another routine while using a global pointer to track progress.
- `configure_audio_hardware`: Initializes several memory locations to zero or specific values and modifies a hardware control register by setting a specific bit.
- `validate_and_initialize_structure`: Calls another routine with bounds 1024 and 4096, then performs a case-insensitive string comparison.
- `validate_audio_entry_table`: Stores two pointers into offsets 6 and 10 of a structure in a5, calls another routine with bounds 1024 and 4096, then iterates up to 128 entries of 32 bytes each comparing the first longword against a value in d2.
- `compare_strings_case_insensitive`: Compares two character strings for equality while ignoring case by converting lowercase letters to uppercase before comparison, advancing through a table of 32-byte entries on mismatch.
- `relocate_code_block`: Saves 60 bytes from a global buffer starting at offset negative 60 into a local table, shifts the remaining buffer contents upward by that amount, calls another routine to process the relocated data, then restores the saved 60 bytes back to their original position.
- `decompress_pp20_compressed_data`: Checks whether a buffer at a global address starts with the four-byte identifier PP20.
- `test_d5_then_return_2`: Tests whether the d5 register shifted right by one is nonzero, then returns in either case without doing anything else.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `extract_bits_from_bitstream`: Extracts a variable number of bits from a bitstream stored in d5 and a stack buffer pointed to by a0.
- `split_offset_and_iterate_range_2`: Stores start and end addresses, divides a byte offset by 5632 into quotient and remainder, then calls subroutines in a loop until the address reaches the end.
- `set_bit_and_poll_2`: Sets the least significant bit of a byte at a certain offset and then loops while a bit in a remote memory location remains unset.
- `toggle_control_bits_2`: Writes a byte to a location in a6, clears a bit at an offset in d0 of that same location, sets bit 1 of that location, polls bit 4 of a location at offset 1 of a5, and if bit 4 is not set, clears bit 0 of the location in a5, sets bit 0 of the location in a5, calls another routine, and branches to another routine.
- `pulse_bit0_for_half_count_2`: Clears bit one of a control byte, halves a word value, then repeatedly clears and sets bit zero while calling a subroutine, until the count is zero.
- `write_control_bytes_wait_bit0_2`: Writes four control values to bytes at fixed offsets from an address register, then polls one of those bytes until bit zero is set.
- `reorganize_buffered_data_blocks`: Tests bit 0 of a word at offset 12 of a structure in a4 to set or clear bit 2 of a status byte, then calls another routine.
- `decompress_bitstream_data`: Checks a flag bit then configures Amiga custom chip DMA registers including DMACON, DSKSYNC, ADKCON, and DSKPTH to set up a data transfer.
