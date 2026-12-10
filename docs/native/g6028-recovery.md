# Game 6028 (Ancient Games (1991)(Energize)[cr CSL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06028). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910160 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 721 raw-word lines |
| Functions named and described | pass, 457 of 457 named (0 author symbols), 457 of 457 described (199 by rule, 178 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4769 of 4769 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 16022 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8948 of 8948 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 169307 |
| code | 39052 |
| data | 184542 |
| padding | 5259 |
| unused | 512000 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ancient Games (1991)(Energize)[cr CSL].adf:a_greek | 1 | 7585 | 370 |
| Ancient Games (1991)(Energize)[cr CSL].adf:Crystal | 2 | 85 | 3 |
| Ancient Games (1991)(Energize)[cr CSL].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 299 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 825 | 60 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Ancient Games (1991)(Energize)[cr CSL].adf:Crystal#unpacked | 1 | 0 | 0 |

## Cases handled

- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_RESUL.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (9192 -> 32066 bytes)
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_CLIFF.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (6516 -> 32066 bytes)
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_RUN.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (10760 -> 32066 bytes)
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_ARCH.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (14152 -> 32066 bytes)
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_TITLE.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (17512 -> 32066 bytes)
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:BK_ADVAN.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (14676 -> 32066 bytes)
- 11 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500-unpk01): 271 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Ancient Games (1991)(Energize)[cr CSL]/Ancient Games (1991)(Energize)[cr CSL].adf:Crystal: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 8048 -> 16022 bytes), 6 of 6 windows confirmed in reference RAM, loaded at an address: recovered as u8
- 1 never-loaded region(s), 16022 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ancient Games (1991)(Energize)[cr CSL].adf:a_greek

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_and_load_globals`: Clears two global variables, calls another routine twice, then uses a global counter multiplied by twenty as an index to copy five longwords from a table into consecutive global locations.
- `load_entry_data_and_wait`: Zeroes two global variables, calls another routine twice to initialize and load entry data, then uses a global index multiplied by twenty to copy five longwords from two tables into consecutive global variables.
- `initialize_and_load_entry_data`: Sets a global word to 1, then zeroes another global.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 15240 to a0, then copies 9 to d0, then copies 9 to d1, then copies 0 to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d1, then adds 80 to a0, then loops back while counting down d0, then returns.
- `run_main_game_loop`: Sets the stack pointer to a fixed address, then performs initial hardware and system setup by calling several subroutines and setting a global mode flag to one.
- `scan_table_for_active_entry`: Loops through entries of a table at a fixed address, checking each entry's word at offset two for the value one.
- `dispatch_frame_update_sequence`: Calls sixteen subroutines in a fixed order to perform one frame of game processing, covering display initialization, input reading, timer and state management, entity iteration, sprite queue processing, bitplane rendering with scroll, audio channel configuration, and other subsystem updates.
- `frag_cmpi_bne_jsr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then returns, then calls another routine, then returns.
- `initialize_display_and_blit_config`: Reads a global word at offset 23232, shifts it right by 4, adds 15, and stores the result into a global variable.
- `frag_movea_move_lsl_jsr_rts`: Short code fragment that copies 3826 to a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_clr_move_divu_cmpi_ble_jsr_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then divides d0 by 40 (unsigned), then compares d0 with 4, then branches if the comparison was less or equal, then copies 4 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_clr_move_divu_cmpi_ble_jsr_rts_2`: Short code fragment that clears d0, then copies a fixed memory address to d0, then divides d0 by 40 (unsigned), then compares d0 with 4, then branches if the comparison was less or equal, then copies 4 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_jsr_rts`: Short code fragment that calls another routine, then copies 0 to d0, then calls another routine (2 times in a row), then copies 1 to d0, then calls another routine (3 times in a row), then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `init_display_format_globals`: Sets several global variables to fixed constants (ten, one hundred twenty-eight, two, thirty-two, and zero), then reads a 16-bit value from a global word, masks it to the lower sixteen bits, divides it by ten unsigned, extracts the low byte of the quotient into d0, and calls another subroutine.
- `frag_movem_cmpi_beq_andi_move_jsr_rts`: Short code fragment that saves registers on the stack, then compares d0 with 32, then branches if the last result was zero, then masks d0 with 15, then copies d0 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_and_fill_display_buffer`: When a global equals seven, computes a pointer into a display buffer using an index from a global, then fills four rows of the buffer with sentinel values (all-ones longword followed by all-ones word at offsets zero, 8000, 16000, and 24000).
- `frag_movea_bsr_rts`: Short code fragment that copies an address to a0, then calls another routine, then copies an address to a0, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 7999 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `clear_memory_block`: Sets a series of longwords to zero in a loop based on a fixed count.
- `frag_movea_jsr_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then calls another routine, then returns.
- `frag_movea_jsr_rts_2`: Short code fragment that copies an address to a1, then copies an address to a0, then calls another routine, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `merge_bit_tables`: Performs a bitwise logical merge of two tables of 16-bit words using nested loops.
- `frag_clr_movea_move_rts`: Short code fragment that clears d1, then copies 6570 to a0, then copies an indexed entry from a0 to d1, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_cmpi_beq_bne_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_movea_clr_jsr_tst_beq_move_rts`: Short code fragment that copies 8588 to a1, then clears d0, then copies a fixed memory address to a6, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `frag_move_bsr_adda_dbra_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then copies a1 to a fixed memory address, then adds 12 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address (2 times in a row), then calls another routine, then loops back while counting down d7, then calls another routine, then returns.
- `frag_move_bsr_adda_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then copies a1 to a fixed memory address, then adds 12 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address (2 times in a row), then calls another routine (2 times in a row), then returns.
- `frag_movem_bsr_cmp_beq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then compares d0 with 0, then branches if the last result was zero, then calls another routine, then compares d0 with 65535, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns.
- `open_file_and_read_data`: Saves all registers, checks if a global flag is zero; if so it increments the flag, calls an initialization routine, then opens a file via a DOS library call and reads data; on success it closes the file, restores registers, and calls three cleanup subroutines before returning.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_dos_and_dispatch`: Calls CurrentDir with the string DF0: and if it returns non-zero, stores the result in a global variable and calls IoErr before returning; otherwise it calls Lock, then performs a sequence of initialization subroutines including loading data tables and setting a global flag to 1.
- `frag_tst_bne_addq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `copy_word_table`: Copies a block of 4000 words from a source pointer to a destination pointer using a stride of 1 word for the destination and 4 words for the source, writing the source words at offsets 0, 4000, 8000 and 12000 in the destination for each iteration.
- `configure_hardware_registers`: Modifies a global variable, performs a library call to access a task, and writes various values to hardware registers including DMA and interrupt control.
- `frag_move_rts_4`: Short code fragment that copies 5646 to a fixed memory address, then copies 2065 to a fixed memory address, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `handle_blitter_interrupts`: Reads the custom chip interrupt request register, acknowledges bits seven through ten (blitter interrupts), and for each active bit checks a corresponding global counter; if the counter is not positive it sets the blitter DMA control and enables the matching interrupt in INTENA, then clears the counter and acknowledges the interrupt.
- `update_clamped_values`: Copies values between several global variables and applies clamping logic to ensure they stay within specific bounds.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_neg_sub_bra`: Short code fragment that negates d0, then subtracts d0 from a fixed memory address, then jumps to another point in the code.
- `frag_add_bra`: Short code fragment that adds d0 to a fixed memory address, then jumps to another point in the code.
- `frag_neg_sub_bra_2`: Short code fragment that negates d1, then subtracts d1 from a fixed memory address, then jumps to another point in the code.
- `frag_add_bra_2`: Short code fragment that adds d1 to a fixed memory address, then jumps to another point in the code.
- `check_joystick_bits`: Checks specific bits in a global variable and a hardware register to update several global variables.
- `frag_bsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `check_interrupt_flag`: Checks a bit in a hardware register and a global variable to conditionally execute other routines.
- `handle_vertical_blank_interrupt`: Saves all registers, reads the intersection of INTENAR and INTREQR at the custom chip base, and tests bit five (vertical blank).
- `update_event_data`: Updates several memory locations using values from registers and increments global counters based on conditional checks.
- `frag_cmpi_beq_bsr_bra_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then calls another routine (2 times in a row), then returns.
- `frag_move_cmpi_bne_rts`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_cmpi_bne_rts_2`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_cmpi_bne_cmp_bgt_addi_rts`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater, then copies 0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `frag_cmpi_beq_bsr_bra_rts_2`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then calls another routine (2 times in a row), then returns.
- `execute_nested_loops`: Performs a series of nested loops that execute various routines and update a global variable through multiple iterations.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `store_low_register_words`: Calls three routines in turn and stores the low word of a data register left by each call into separate global variables.
- `compare_nibble_against_threshold`: Doubles an index in d6, reads a word from a table indexed by that value via a3, shifts right by d4 bits, masks the low four bits, and compares the result against d1.
- `extract_nibble_fields`: Splits a 16-bit value into three 4-bit fields, storing the low nibble, the next nibble and the third nibble in three separate global variables.
- `store_packed_table_entry`: Builds a 16-bit value from two global nibble fields and a fixed value, and stores it into a table entry at an index shifted left by one.
- `load_table_entry_word`: Loads a 16-bit value from a table at an index derived from a global variable and stores it into another global variable.
- `update_color_palette`: Calculates a new color value by summing bit-shifted components from a memory location and writes the result to a hardware color register in a loop.
- `frag_move_dbra_rts_3`: Short code fragment that copies 10000 to d1, then copies 1 to d2, then loops back while counting down d2, then loops back while counting down d1, then returns.
- `frag_move_bra`: Short code fragment that copies 6 to d2, then jumps to another point in the code.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 8 to d2, then calls another routine, then loops back while counting down d2, then returns.
- `frag_move_bsr_dbra_rts_2`: Short code fragment that copies 10 to d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 15000 to d1, then pauses for one no-operation step (2 times in a row), then loops back while counting down d1, then returns.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_bclr_btst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears bit 7 of the memory at a0, then clears bit 6 of the memory at a0, then loads the address of a fixed memory address into a0, then tests bit 7 of the memory at a0, then branches if the last result was zero, then tests bit 6 of the memory at a0, then branches if the last result was zero, then returns.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_andi_lsr_add_lea_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 771, then copies d0 to d1, then shifts d1 right by 6, then adds d1 to d0, then masks d0 with 15, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `check_cia_joystick_lines`: Clears bits seven and six in a CIA register at address a fixed address, then tests bits seven and six of the CIA data register at a fixed address.
- `frag_bsr_cmpi_bne_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `shift_global_flag`: Reads a global variable, masks certain bits, and conditionally sets a high bit based on the parity of certain bits, then shifts the value right and stores it back to the global variable.
- `read_and_store_input_values`: Calls another routine to read input, masks the result with 127, and stores it in a global variable.
- `increment_wrap_globals`: Increments six different global variables and wraps them to zero once they exceed specific predefined limits.
- `frag_move_cmpi_bne_bsr_bra`: Short code fragment that copies 32 to d4, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 32 to d3, then calls another routine, then jumps to another point in the code.
- `convert_number_to_digit_string`: Loops from d6 down to zero, dividing a value in d7 by ten each iteration to extract digits.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to d3, then calls another routine, then copies 1 to d5, then copies 48 to d4, then jumps to another point in the code.
- `format_value_as_decimal_digits`: Converts the 16-bit value in d7 into ASCII digit characters by repeatedly dividing by ten and storing each remainder plus forty-eight into a buffer at offset eight from a1, counting down through d6.
- `format_negative_string`: Formats a numeric value into a string buffer, prepending a minus sign character and setting specific values at the start of the buffer.
- `format_number_as_decimal_string`: Converts a 16-bit value in d7 into ASCII digits by repeatedly dividing by 10 and storing digit characters (or spaces for zero) into a buffer at a1 plus offset 8, looping from index d6 down to 0.
- `frag_move_bra_2`: Short code fragment that copies 32 to d0, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra_2`: Short code fragment that copies 32 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `select_index_and_store_byte`: Compares a value against four thresholds in a global table to select an index and stores a byte at an offset from a pointer.
- `write_byte_via_indexed_pointer`: A routine selects an index 0-4 by comparing a value in a register against four thresholds stored in a global variable and stores a byte from a register through an indexed pointer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `process_pointer_table_entries`: Loads four words from the table pointed to by a1 into global variables at offsets 8404, 8406, and 8408; if the fourth word equals 1 it zeroes the third global.
- `calculate_scaled_offset`: Computes a value by multiplying a global variable at offset 20D6 by 40 and adding a bit-manipulated portion of another global variable at offset 20D4, storing the result in a global variable at offset 20DA. Then extracts the low 4 bits of that same variable, shifts right by 3, and stores the result as a word at offset 20DE.
- `process_conditional_pointer`: Checks a value at an offset from a global pointer and, if non-zero, performs a series of operations including a bitwise merge.
- `apply_bitmask_to_display_planes`: Loops 8 times reading 4 bytes from a source pointer in a3 and ORing them together to form a mask, then applies that inverted mask with AND and the original data with OR to four destination planes pointed to by a4 at offsets 0, 32768, 65536, and 98304 (or offset 1 variants when a global flag is nonzero).
- `initialize_device_structure`: Opens an input device and uses function pointers from a global structure to initialize and configure a new object.
- `frag_move_cmp_beq_bne_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_btst_bne_bclr_bra`: Short code fragment that tests d1, then branches if the last result was negative, then copies the memory at an offset from a0 to d0, then tests bit 4 of d0, then branches if the last result was not zero, then clears bit 2 of the memory at an offset from a0, then branches if the last result was not zero, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_rts_bclr_addi_bra`: Short code fragment that copies d1 to a fixed memory address, then loads 0 into d0, then returns, then clears bit 2 of the memory at an offset from a0, then adds 1 to a fixed memory address, then jumps to another point in the code, then copies a0 to d0, then returns.
- `allocate_message_port`: Allocates an Amiga OS signal using AllocSignal, then allocates 34 bytes of memory with AllocMem.
- `set_handler_data`: The routine checks a pointer argument and, if non-zero, calls a function obtained from a global variable table.
- `decompress_bitstream`: Reads a compressed bitstream using a bit-reader to expand data into a destination buffer based on variable-length codes.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `decrement_buffer_values`: Iterates through a memory buffer using nested loops, decrementing bytes that are greater than zero and calling another routine during the process.
- `frag_movea_move_bra`: Short code fragment that copies a1 to a3, then copies a2 to a4, then copies 1 to d4, then jumps to another point in the code.
- `scatter_data_to_buffer`: Loops 4 times copying 16 words from a source table in a1 to non-contiguous offsets in a destination buffer pointed to by a2, spreading them across four planes separated by 32768 bytes.
- `decrement_and_process_grid_entries`: Iterates over an 11-by-19 grid of bytes starting at a fixed chip-RAM address; for each byte greater than zero it decrements the byte and calls a processing subroutine, advancing pointers through three parallel buffers.
- `frag_movea_move_bra_2`: Short code fragment that copies a1 to a5, then copies a2 to a4, then copies a3 to a6, then copies 1 to d4, then jumps to another point in the code.
- `scatter_data_and_fill_values`: Loops 4 times, first filling four word positions in a third buffer pointed to by a3 with the value from d2 at offsets 0, 40, 80, and 120.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 2 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `blit_shifted_bitplanes_to_screen`: Loops over rows of source bitplane data, reading four 16-bit words per row from a source buffer pointed to by a0, shifting them right by a variable amount stored in a global, then ORs or ANDs the shifted results into four screen destinations spaced 8000 bytes apart (corresponding to four Amiga bitplanes).
- `frag_cmpi_bne_btst_beq_bra`: Short code fragment that compares d6 with 0, then branches if the last result was not zero, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `unpack_bitplanes_with_shift`: Reads 16-bit words from a source buffer pointed to by a0, shifts them right by a variable amount stored in d5, then ORs or ANDs the results into four bitplane buffers at offsets 0, 8000, 16000 and 24000 bytes from a1.
- `unpack_bitplanes_with_shift_3`: Reads 16-bit words from a source buffer pointed to by a0, shifts them right by a variable amount stored in d5, then ORs or ANDs the results into four interleaved bitplane destinations at offsets 2, 8002, 16002 and 24002 from a1, advancing the destination pointer by 2 bytes per iteration.
- `unpack_bitplanes_with_shift_4`: Reads four 16-bit words from the source buffer in a0, ORs them together, shifts the result right by a variable amount stored in d5, then ANDs the complement of that shifted value into four destination words at offsets 0, 32768, 65536 and 98304 bytes from a1.
- `compute_scroll_offset_bounds`: Initializes three global variables to zero or one less than a base value, then checks whether the computed offset falls below a lower bound and above an upper bound, branching to adjustment routines when out of range.
- `tiny_adda_rts`: Small routine of 2 instructions that adds 4 to a7, then returns.
- `set_flag_and_adjust_scroll_offset`: Sets bit 0 of a global flag byte, then computes an offset from a global value shifted left by 4 and compares it against another global; if the offset exceeds that global, it calculates a remainder divided by 16, subtracts it from a global at offset 2B68, stores the remainder shifted left by 3 into the global at offset 2B66, and branches to shared continuation code.
- `set_bit_one_and_adjust_offset`: Sets bit 1 of a global flag byte, then compares a global value against another global; if the first is greater or equal, it computes the difference shifted right by 4 and subtracts that from a global at offset 2B68, then branches to shared continuation code.
- `compare_and_branch_coordinates`: Stores zero into a global variable at offset 2B6C, copies a word from offset 2D66 to offset 2B6E, then compares the value at offset 2D6A against offset 2D74 and branches if less than.
- `frag_add_cmp_ble_move_sub_bra`: Short code fragment that adds a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_bge_sub_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `copy_memory_block`: Computes a destination address from a base constant plus scaled global variables at offsets 2D68 and 2D6A, and a source address from a table indexed by the global variable at offset 2D62.
- `blend_words_with_bitmask`: Computes a destination address from a global pointer at offset 10BE plus scaled offsets, and a source address from a table indexed by the global variable at offset 2D62 plus an offset from 2D6C. Uses nested loops to OR four source words together, invert the result, AND it with four destination words across planes separated by 32768 bytes, then OR each source word into its corresponding destination plane.
- `merge_bitplane_masks_into_buffer`: Computes source and destination pointers from several global index variables, then uses nested loops to OR four words from the source into the destination while ANDing the first four words with the inverted OR of those same four words, advancing by 160 bytes per row across a grid of rows.
- `frag_movea_lsl_move_rts`: Short code fragment that copies 11642 to a0, then shifts d0 left by 4, then copies an indexed entry from a0 to a fixed memory address (5 times in a row), then copies 0 to a fixed memory address, then returns.
- `dispatch_state_handler_by_timer`: Checks whether a global counter at offset 5B36 is positive and decrements it with wraparound; otherwise if a mode flag equals 1, clears a global at offset 5AF0, calls another routine, reads a global word masked to its low 4 bits, indexes into a table of function pointers, and calls the selected handler.
- `update_state_transition_flags`: Calls another routine, clears two global variables at offsets 2E0E and 2E10, then reads a global variable at offset 11DC. If it is zero and the previous value at offset 2E0C was 1, sets the flag at 2E0E to 1; if nonzero and the previous value was 0, sets the flag at 2E10 to 1.
- `frag_movea_cmpi_blt_move_add_rts`: Short code fragment that copies an address to a2, then compares the memory at an offset from a2 with 140, then branches if the comparison was less, then copies a fixed memory address to d0, then adds a fixed memory address to d0, then adds d0 to a fixed memory address, then returns.
- `manage_timer_and_state_counters`: When a global variable at offset 0C38 equals 2, adds a counter from offset 5AE4 to an accumulator at offset 5ADE and if it reaches 1280 or more, resets the accumulator and increments a counter at offset 5AE2.
- `frag_move_jsr_cmpi_beq_addi_blt_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the comparison was less, then copies 2 to a fixed memory address, then returns.
- `frag_jsr_cmpi_beq_addi_blt_move_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the comparison was less, then copies 2 to a fixed memory address, then returns.
- `update_scroll_speed_from_index`: Checks three guard conditions on a structure pointed to by a0 (offsets 52, 46, and 26) and a global mode flag; if all pass and a pending index at a global address is nonzero, it looks up that index in a word table to obtain a speed value, stores it into another global, adds it to offset 50 of the structure and writes it to offset 10, then calls an audio playback routine.
- `frag_cmpi_blt_move_rts`: Short code fragment that compares a fixed memory address with 1120, then branches if the comparison was less, then compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address, then returns.
- `update_level_transition_timer`: Decrements a global countdown timer; when it reaches one, checks a state flag and either advances a level counter (incrementing it, resetting several globals, setting a multiplier to the new level times 128) or triggers a transition via another routine after configuring a display structure at offset 32.
- `increment_wrapped_counter_dispatch`: If the word at offset 4 of a0 is less than 150, increments a global counter by 2, then looks up and calls a function pointer from a table indexed by another global variable.
- `frag_subi_rts`: Short code fragment that subtracts 8 from a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_addi_rts`: Short code fragment that adds 8 to a fixed memory address, then returns.
- `increment_global_timer_and_check`: Increments a global counter, clamps it at 511, sets a flag in the entity structure at offset 52 when the limit is reached, decrements a second timer and resets two counters to 20 when that timer drops to 2 or below.
- `update_scroll_offset_and_counters`: Clears a global variable, checks two conditions against a structure at 66DD0, then reads a counter from a global, multiplies it by 4 and adds 2 to compute a scroll delta; this delta is added to several offset globals, and when the accumulated value drops below 80 it clamps to zero and derives display parameters before calling two subroutines.
- `check_threshold_and_trigger_event`: Compares a word at offset 46 of the structure in a0 against zero and another word at offset 50 against 140; if both conditions pass, calls another routine, then checks whether a global at offset 2E10 equals 1, sets a global at offset 5AFC to 1, and calls an audio playback routine with channel 0.
- `reset_state_and_reinitialize_round`: Checks that a word at offset 52 in a0 equals 1 and decrements a countdown global; if the countdown is below 2, it compares two global counters, resets approximately fifteen global variables to zero or one, increments a phase counter, then calls five subroutines to reinitialize game state.
- `advance_scroll_position_and_play_sound`: Clears a global counter, checks a flag in the structure at a fixed address; if not set and another mode flag is clear, reads a global index, shifts it left by 2 and adds 1 to compute a scroll delta, stores it into globals and adds it to a position field in the structure; if a game-mode global equals 2, calls an audio routine with channel 5 and resets the index.
- `frag_cmpi_blt_move_rts_2`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address, then returns.
- `frag_jsr_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_movea_move_lsl_jsr_rts_2`: Short code fragment that copies 14334 to a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_blt_move_subi_rts`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address (2 times in a row), then copies 6 to a fixed memory address, then subtracts 5 from a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 5, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_2`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_3`: Short code fragment that compares a fixed memory address with 15, then branches if the comparison was less, then subtracts 15 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 2, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_4`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 4, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `decrement_timer_set_state`: If a global timer is at least 10, subtracts 10 from it and stores 20 into another global.
- `frag_move_addi_rts`: Short code fragment that copies 8 to a fixed memory address, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_5`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then subtracts 5 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `read_input_and_update_timer`: Calls an input-reading routine, masks the result with 15 to get a direction index; if nonzero it loads a word from a table entry into a global at offset 5ACE, sets a timer at offset 5AD0 to 20, adds a second word from the same table entry to a global accumulator at offset 5AD6, and clamps that accumulator to zero if it goes negative.
- `frag_move_rts_8`: Short code fragment that copies 20 to a fixed memory address, then copies 13 to a fixed memory address, then copies 0 to a fixed memory address, then copies 2 to a fixed memory address, then returns (2 times in a row).
- `adjust_index_against_threshold_table`: Clamps a global value to 0 if negative, then compares it against entries in a word table indexed by another global.
- `call_handler_compute_offset`: Calls a function pointer from a table indexed by the low nibble of a global variable, then computes a value by multiplying another global by 3 and adding it to a third global, storing the result in a fourth global.
- `track_state_change_dispatch`: Reads a global state variable; if it is nonzero and a second global equals 0, calls another routine.
- `frag_cmpi_beq_ble_subi_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_bge_addi_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 2, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_9`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_cmpi_beq_bge_addi_move_rts_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 2, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_ble_subi_move_rts_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_movea_move_lsl_jsr_bsr_rts`: Short code fragment that copies 15170 to a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then calls another routine (2 times in a row), then returns.
- `apply_bitmask_to_display_planes_2`: When a global equals 2, computes source and destination addresses from coordinate globals, writes value 2 to four bytes in a metadata area, then loops 16 times reading four words from a pattern table, shifting them right by a variable amount to produce a bitmask, and AND-OR combining that mask with four longwords of the bitplane display data at offsets 0, 32768, 65536, and 98304.
- `frag_subi_rts_2`: Short code fragment that subtracts 4 from a fixed memory address, then returns.
- `frag_subi_addi_rts`: Short code fragment that subtracts 4 from a fixed memory address, then adds 4 to a fixed memory address, then returns.
- `frag_addi_rts_2`: Short code fragment that adds 4 to a fixed memory address, then returns.
- `frag_addi_rts_3`: Short code fragment that adds 4 to a fixed memory address (2 times in a row), then returns.
- `frag_cmpi_beq_bgt_addi_ble_move_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then branches if the comparison was greater, then adds 1 to a fixed memory address, then branches if the comparison was less or equal, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `decrement_scroll_with_clamp`: Decrements a global value by 1; if it was already 0 or greater it clamps it to 0.
- `frag_subi_bge_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then returns.
- `frag_addi_rts_4`: Short code fragment that adds 4 to a fixed memory address, then returns.
- `frag_subi_addi_rts_2`: Short code fragment that subtracts 4 from a fixed memory address, then adds 4 to a fixed memory address, then returns.
- `frag_subi_rts_3`: Short code fragment that subtracts 4 from a fixed memory address, then returns.
- `frag_subi_rts_4`: Short code fragment that subtracts 4 from a fixed memory address (2 times in a row), then returns.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `scroll_row_toward_target`: Reads a signed target value from a global; if negative, decrements another global by 1 and calls a subroutine repeatedly until the counter reaches -1.
- `scroll_column_toward_target`: Reads a signed target value from a global; if negative, decrements another global by 1 and calls a subroutine repeatedly until the counter reaches -1.
- `frag_cmpi_bge_move_blt_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then copies 303 to a fixed memory address, then returns.
- `frag_cmpi_bge_move_blt_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then compares a fixed memory address with 156, then branches if the comparison was less, then copies 155 to a fixed memory address, then returns.
- `clamp_two_globals_minus22_22`: Clamps two consecutive 16-bit global variables (at offsets 15928 and 15930) to the signed range of minus 22 to plus 22.
- `frag_move_bsr_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then returns.
- `frag_movea_move_andi_lsl_jsr_rts`: Short code fragment that copies 16070 to a1, then copies a fixed memory address to d0, then masks d0 with 15, then shifts d0 left by 2, then copies an indexed entry from a1 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_beq_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_rts_10`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_beq_bra_3`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_ble_subi_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `decrement_counter_and_set_flag`: Checks a global flag at offset 16394; if it is zero, sets another global variable at offset 16404 to one, then compares the global counter at offset 16400 against zero and decrements it by one if positive, finally setting the flag at offset 16394 to one before returning.
- `frag_move_rts_11`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_cmpi_bne_move_cmp_ble_addi_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `increment_counter_and_set_flag`: Checks a global flag at offset 16394; if it is zero, sets another global variable at offset 16404 to one, then loads the upper bound from offset 16402 into d0 and increments the counter at offset 16400 by one if it has not yet reached that bound, finally setting the flag at offset 16394 to one before returning.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `iterate_table_entries_by_index`: Calls another routine, then loops from zero up to a global count, using each iteration index to look up a chained value from a table at fixed offsets and compute a base address by shifting left by 6 bits before calling a processing routine.
- `frag_cmpi_bne_bsr_rts`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then calls another routine, then compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `frag_move_sub_lsl_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address (2 times in a row), then copies the memory at an offset from a5 to d0, then subtracts d0 from a fixed memory address, then copies the memory at an offset from a5 to d1, then shifts d1 left by 1, then copies d1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `update_state_progression`: Updates several global state variables based on the relationship between a counter and a threshold value.
- `clamp_scroll_position_to_range`: Computes a clamped position by adding a global offset to a base value, constraining the result between zero and 200, storing the clamped amount at one global variable and the remainder at another, and multiplying by a factor from the entity structure when overshooting in the negative direction.
- `frag_move_lsl_movea_cmpi_beq_adda_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 2, then copies an address to a4, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then copies an address to a4, then adds an indexed entry from a4 to a4, then copies a4 to a fixed memory address, then returns.
- `initialize_game_parameters_and_flags`: Copies a global value into another global, stores a constant pointer, then calls three sub-routines to fill memory blocks, advance pointers, and accumulate clamped values.
- `fill_memory_blocks`: Loops through a buffer pointed to by a1, writing the value two into specific offsets based on comparisons with a length value stored at offset 12 of the structure in a5.
- `advance_pointer_and_accumulate_size`: Reads a signed word from a global variable at address 22290; if it is not positive, substitutes zero, then shifts the value right by four bits to compute a half-size, advances the pointer in a1 by that amount, and adds twice that amount to two separate global accumulators at addresses 22322 and 22326 before returning.
- `accumulate_clamped_value`: Reads a 16-bit global index, looks up a value from a table of longs, clamps it to a maximum of 32000, and adds the result to two separate global accumulators.
- `apply_bitplane_masks`: Iterates over rows of a source bitmask table, shifts each 16-bit word right by a global shift amount, combines four words into a 32-bit mask per plane, and applies it to the destination bitplane data using AND-then-OR across four planes spaced at 8000-byte intervals.
- `populate_sorted_table_from_entries`: Loops up to 35 times over a table of 64-byte records starting at address 66DD0, checking if byte at offset 6 equals 1.
- `insert_value_into_sorted_table`: Computes a target value from the structure in a0, then walks a linked list of entries starting at a global index to find the correct insertion point by comparing against threshold values at offset 6 of each entry.
- `frag_bsr_rts_5`: Short code fragment that calls another routine (5 times in a row), then returns.
- `frag_movea_move_cmpa_blt_rts`: Short code fragment that copies an address to a0, then copies 0 to the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then returns.
- `frag_movea_move_cmpa_blt_rts_2`: Short code fragment that copies an address to a0, then copies 0 to the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then returns.
- `clear_global_block_conditionally`: Checks whether a global variable equals 5; if not, it zeroes a block of 16 consecutive longwords (64 bytes) starting at a fixed global address.
- `zero_global_word_array`: Unconditionally writes zero to 12 consecutive longword-sized entries (48 bytes total) in a global array starting at a fixed address, then returns.
- `frag_movea_move_dbra_rts_3`: Short code fragment that copies an address to a0, then copies 223 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_4`: Short code fragment that copies 27582 to a0, then copies 15 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies 23744 to a0, then copies 0 to the memory at a0 (advancing a0) (3 times in a row), then returns.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `set_flag_and_call_init_chain`: Sets a global variable at offset 6AC2 to 1, then sequentially calls ten subroutines in sequence before returning.
- `frag_movea_move_lsl_rts`: Short code fragment that copies 27856 to a0, then copies a fixed memory address to d0, then shifts d0 left by 1, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `frag_movea_move_lsl_rts_2`: Short code fragment that copies 27856 to a0, then copies a fixed memory address to d0, then shifts d0 left by 1, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `initialize_game_state_variables`: Writes initial values to approximately 48 scattered global word variables, setting most to zero but also assigning specific constants such as 1, 4, 8, 10, 20, 150, and 95 to particular addresses.
- `decompress_data_to_buffer`: Loads a table index from a global variable, uses it to look up a source pointer and length from two separate tables, then calls a decompression routine to expand compressed data into a destination buffer at a fixed address.
- `store_bitmask_data_words`: Contains a sequence of or-immediate instructions that OR various constant byte values into registers d0, d4, and d5, along with one move of a0 to d5.
- `copy_five_entries_and_sort_them`: When a global state variable equals 6, copies five 8-byte entries from a source table at 66DD0 into a destination table at 5D3C, taking the key from offset 48 of each source record and reading an index word from a separate pointer array.
- `build_selection_table_and_sort`: When a global state variable is between 1 and 3 inclusive, selects one of three source pointer arrays based on that value, then loops four times copying entries from records at 66E10 into a table at 5D3C. Each entry stores the word at offset 48 of the source record as its key, sets a flag field to 1, and reads an index from the selected array.
- `sort_table_entries_by_key`: Performs three passes over five 8-byte entries in a table, comparing the signed 16-bit value at offset 4 against the signed 16-bit value at offset 12 of each entry; when the value at offset 4 is less than the value at offset 12, the full 8-byte entry pair is swapped by temporarily storing one through a scratch buffer.
- `initialize_ship_placement`: If a global flag equals one, clears a 32-entry table of 16-bit values at a fixed address, then loops up to five times: reads input via another routine to find an unoccupied slot in the table, reads a second input value masked to two bits (rejecting already-used slots), and populates a 64-byte structure starting at a fixed address with default fields and data copied from the selected table entry.
- `load_entity_data_from_table`: Reads a global index, looks up a pointer from a table of word-sized entries, then iterates over an array of 64-byte entity slots starting at a fixed address.
- `populate_sprite_table_from_global`: Depending on whether a global mode variable equals 1 or 3, iterates over a table of 64-byte sprite entries starting at a fixed address.
- `process_sprite_queue_entries`: Reads a count from a global variable and iterates over a table of pointers, processing each entry by calling another routine to find a free sprite slot.
- `allocate_sprite_from_pool`: Scans up to 34 entries of a 64-byte-per-entry sprite pool for an inactive slot (byte at offset 6 not equal to 1).
- `find_free_sprite_and_initialize`: Searches through up to 34 entries of a sprite pool for the first inactive slot (byte at offset 6 not equal to 1).
- `iterate_entity_table_dispatching`: Loops over a table of 64-byte entries starting at a fixed address, stepping by 64 up to offset 2304.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_lsl_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 28754 to a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `update_entity_frame_and_state`: Sets the word at offset 4 of the entity structure in a2 to 150, then adds four times the low nibble of the word at offset 54 to it.
- `manage_audio_playback_countdown`: Clears a counter at offset 24 of the structure in a2 and a global flag, then checks a global mode variable.
- `advance_entity_waypoint_index`: Reads a value from offset 50 of the entity structure, subtracts 10, compares it against a table entry indexed by the counter at offset 28, increments that counter if the value is less, and sets a word at offset 46 to 14 when a countdown at offset 26 reaches zero.
- `update_entity_animation_frame_state`: Checks that a global mode variable equals 1, then branches through several conditions on fields at offsets 46, 26, and 10 of the structure in a2.
- `update_entity_scroll_and_state`: Calls another routine, then if a counter at offset 26 is at least 1, sets fields at offsets 8 and 50, reads a global scroll value shifted right by 4 into offset 10, increments two global counters, adjusts a remaining distance, and conditionally calls further routines to change the entity state flag at offset 52.
- `update_entity_animation_state_machine`: Branches on a global phase variable through ranges 7-9, 10-12, 13-15, and above 16 to set different animation frame values at offset 0 of the structure in a2.
- `initialize_entity_with_countdown`: Sets byte flags at offsets 7 and 20 of the structure in a2, then decrements a counter at offset 26 if positive.
- `adjust_entity_position_and_check_bounds`: Subtracts a global variable from the x-coordinate at offset 2 of the structure in a2, sets a timer field at offset 4 to 156, then calls another routine.
- `advance_entity_secondary_animation`: Gated on a global mode variable equaling 1, this routine increments a counter at offset 46 of the structure in a2 and writes frame values 28 or 29 to offset 0 based on whether that counter is below 5.
- `update_entity_frame_alternate_mode`: Checks that a global mode variable is below 2; if so, sets the word at offset 4 of the entity in a2 to 124 and adds eight times the low nibble of the word at offset 54.
- `select_animation_frame_by_phase`: Uses a global phase variable to branch through ranges below 7, 7-9, 10-12, 13-15, and above 16, writing different frame values to offset 0 of the structure in a2.
- `frag_move_cmpi_bge_rts`: Short code fragment that copies 11 to d0, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 31 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_bsr_addi_rts`: Short code fragment that calls another routine, then adds 20 to the memory at an offset from a2, then returns.
- `match_entity_type_and_apply_effects`: Searches a table of five entries comparing a value at offset 48 of the structure in a2 against each entry's first word.
- `frag_move_movea_lsl_jsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies 30804 to a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `update_entity_with_directional_input`: Sets the word at offset 4 of the entity in a2 to 150, adds four times the low nibble of the word at offset 54, then calls a subroutine.
- `advance_entity_through_waypoint_sequence`: Clears a counter at offset 24, then checks a countdown at offset 26.
- `set_bits_and_modify_globals`: Reads a long from offset 492 of the structure in a4 into d0, masks byte at offset 748 with value 108, reads a long from offset 908 into d1, sets bit d1 at offset 1068, subtracts 1292 from word at offset 1452, sets bit d2 at offset 1580, adds the constant an address to long at offset 1964, and sets bit d3 at offset 2092.
- `frag_move_rts_12`: Short code fragment that copies 1 to the memory at an offset from a2, then returns.
- `update_entity_frame_with_input_check`: Checks that a global mode variable is below 2; if so, sets the word at offset 4 of the entity in a2 to 124 and adds eight times the low nibble of the word at offset 54.
- `frag_bsr_rts_6`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2 (2 times in a row), then returns.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_rts_4`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_lsr_andi_addi_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then copies a fixed memory address to d0, then shifts d0 right by 1, then masks d0 with 3, then copies d0 to the memory at an offset from a2, then adds 47 to the memory at an offset from a2, then returns.
- `frag_move_rts_13`: Short code fragment that copies 1 to the memory at an offset from a2, then copies 2 to the memory at an offset from a2, then returns.
- `cycle_entity_animation_frames`: Sets byte flags at offsets 7 and 18 of the structure in a2 and stores frame value 18 at offset 0.
- `update_entity_timer_and_frame_index`: Sets bytes at offsets 20, 18, and 7 of the structure in a2 to 1, then returns if the word at offset 26 is not positive.
- `initialize_entity_from_global_coordinates`: Loops over a table of 64-byte entries starting at a fixed address up to another fixed end address.
- `initialize_entity_scroll_position`: Sets byte fields at offsets 20, 23 and 7 of the entity structure, then based on a global threshold either stores fixed values at offsets 4 and 2 or sets offset 0 to 23 and offset 14 to 18, calls another routine, and computes a scroll position by adding 170 to a global value.
- `frag_move_bsr_rts_2`: Short code fragment that copies 2 to the memory at an offset from a2, then copies 1 to the memory at an offset from a2, then calls another routine, then returns.
- `frag_bsr_rts_7`: Short code fragment that calls another routine, then returns.
- `compute_entity_frame_with_animation`: Clears the byte at offset 20 of the structure in a2 and writes 37 to offset 0, then checks a global variable for equality with 1.
- `frag_movea_move_cmpi_blt_bsr_rts`: Short code fragment that copies an address to a0, then copies 1 to the memory at an offset from a0, then compares a fixed memory address with 10, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_bsr_rts_8`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_rts_5`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `handle_directional_input_movement`: Calls another routine to read input values, then checks a global result.
- `update_counter_from_global_range`: Calls another routine whose result is stored in a global variable, then compares that value: if it is 20 through 28, increments the word at offset 10 of the structure in a2 by one when below 12; if it is 29 through 39, decrements the word at offset 10 by one when above 8; otherwise returns immediately.
- `allocate_entry_in_free_slot_table`: Sets the word at offset 52 of the structure in a2 to 1, then scans forward from a fixed global address in steps of 8 bytes looking for a zero longword.
- `update_scroll_speed_and_clamp_position`: Reads a global speed index, clamps it between 2 and 4, shifts the value 1 left by that amount, and stores the result into two global variables.
- `frag_cmpi_beq_move_sub_rts`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was zero, then copies a fixed memory address to d0, then subtracts d0 from the memory at an offset from a2, then returns.
- `adjust_entity_position_from_scroll`: Checks a global mode variable and a byte at offset 22 of the entity structure, then adds a global scroll delta to the value at offset 42, subtracts that result from the value at offset 44, and stores the difference into offset 2 of the entity structure.
- `adjust_entity_position_toward_target`: If the byte at offset 22 of the structure in a2 is not 1, it adds a global word to the value at offset 42, then subtracts half of that result from the word at offset 44 and stores the difference into offset 2.
- `adjust_entity_vertical_velocity`: Checks whether the byte at offset 22 of the structure in a2 equals 1 and returns immediately if so; otherwise it reads a global word, adds it to the value at offset 42 of the structure, shifts that sum right by 2, subtracts the result from the word at offset 2 of the structure, and stores the difference back.
- `frag_bsr_move_rts_6`: Short code fragment that calls another routine, then copies a fixed memory address to the memory at an offset from a2, then calls another routine, then returns.
- `resolve_entity_collision_direction`: Compares the entity's position fields at offsets 2 and 4 against target positions at offsets 34 and 36, computing horizontal and vertical distances into globals and assigning direction codes (2 or 6 for horizontal, 0 or 4 for vertical).
- `clear_sixteen_longwords_block`: Writes zero to sixteen consecutive longwords at offsets 0 through 60 of the memory block pointed to by a2, then returns.
- `frag_cmpi_bgt_movea_move_andi_lsl_jsr_r`: Short code fragment that compares the memory at an offset from a2 with 0, then branches if the comparison was greater, then copies 33208 to a0, then copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then masks d0 with 7, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_bgt_movea_move_andi_lsl_jsr_r_2`: Short code fragment that compares the memory at an offset from a2 with 0, then branches if the comparison was greater, then copies 33240 to a0, then copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then masks d0 with 7, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_sub_rts`: Short code fragment that subtracts d1 from the memory at an offset from a2, then returns.
- `frag_add_sub_rts`: Short code fragment that adds d1 to the memory at an offset from a2, then subtracts d1 from the memory at an offset from a2, then returns.
- `frag_add_rts`: Short code fragment that adds d1 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_add_rts_2`: Short code fragment that adds d1 to the memory at an offset from a2, then returns.
- `frag_add_rts_3`: Short code fragment that adds d1 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_add_rts_4`: Short code fragment that adds d1 to the memory at an offset from a2, then returns.
- `frag_sub_add_rts`: Short code fragment that subtracts d1 from the memory at an offset from a2, then adds d1 to the memory at an offset from a2, then returns.
- `frag_sub_rts_2`: Short code fragment that subtracts d1 from the memory at an offset from a2, then returns.
- `frag_sub_rts_3`: Short code fragment that subtracts d1 from the memory at an offset from a2 (2 times in a row), then returns.
- `render_bitplane_layer_with_scroll`: Checks that a global flag equals 1, then sets up source, destination, and control pointers using a scroll offset from a global variable masked to 5 bits; computes a vertical position by adding the masked value to 168 and multiplying by 40, then calls nine subroutines in sequence to blit bitplane rows.
- `frag_movea_move_adda_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d0, then copies 2 to the memory at an offset from a0 (2 times in a row), then adds 20 to a0, then loops back while counting down d0, then returns.
- `blit_bitplane_rows_with_variable_height`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 to compute a source offset into the table in a0, and adds d6 to the destination pointer in a1.
- `blit_bitplane_rows_fixed_height`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 for the source offset in a0, and subtracts 1280 from d6 before adding it to the destination pointer in a1.
- `blit_bitplane_rows_with_table_lookup`: Reads a byte from a2, masks it to 4 bits, and multiplies by 1280 for the source offset.
- `copy_bitplane_rows_with_offset`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 to compute a source offset into the bitplane data in a0, adjusts the pointer using a table lookup, then uses nested loops calling another routine four times per row for a number of rows read from a global table indexed by d7.
- `update_bpic_bitplane_masks`: When d5 is less than 7680, ORs four consecutive words from the source table in a3 into d3, inverts d3, and uses it to mask and merge new word values into four bitplanes at offsets 0, 32768, 65536, and 98304 bytes from a4; otherwise it skips the update and advances both pointers before returning.
- `load_entity_display_parameters`: Uses a global index to look up an entry in a table at offset 5D3C, then copies four longwords from a source table into consecutive offsets of a structure pointed to by a1, calls a text-drawing routine with the looked-up value as a parameter, and calls two additional subroutines for further display setup.
- `copy_single_entry_from_table`: Reads a word index from a global variable, uses it to look up an entry in a table at address 37552 (scaled by 16), and copies four longwords from that entry into a destination structure.
- `copy_five_entries_from_table`: Calls another routine once, then loops five times (counter 0 to 4).
- `frag_bsr_rts_9`: Short code fragment that calls another routine (7 times in a row), then returns.
- `frag_movea_move_jsr_rts`: Short code fragment that copies 71458 to a1, then copies a fixed memory address to d7, then copies 2 to d6, then calls another routine, then returns.
- `frag_movea_move_jsr_rts_4`: Short code fragment that copies 37552 to a0, then copies 37374 to a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then calls another routine, then returns.
- `frag_movea_move_lsl_adda_jsr_rts`: Short code fragment that copies 37408 to a0, then copies 37334 to a1, then copies a fixed memory address to d0, then shifts d0 left by 4, then adds d0 to a0, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then calls another routine, then returns.
- `copy_next_entry_from_table`: Reads a global counter at 23252, increments it by one, scales it by 16, and uses the result as an offset into a table at 37408.
- `decrement_counter_and_call_entries`: Checks whether a global counter at 23248 is greater than zero; if so it decrements it and selects an offset from a pointer array indexed by the value at 23246, otherwise it uses a different index from 23250.
- `frag_movea_move_lsl_adda_jsr_rts_2`: Short code fragment that copies 34990 to a1, then copies a fixed memory address to d0, then shifts d0 left by 2, then adds d0 to a1, then calls another routine, then returns.
- `process_six_data_entries`: Loads six successive addresses from a data table into a1 and calls another routine for each one, processing them sequentially before returning.
- `frag_move_movea_adda_jsr_rts`: Short code fragment that copies the memory at a1 to d0, then copies 54324 to a1, then adds d0 to a1, then calls another routine, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `frag_movea_move_jsr_rts_5`: Short code fragment that copies 42506 to a1, then copies 11 to d7, then calls another routine, then returns.
- `frag_movea_move_jsr_rts_2`: Short code fragment that copies an address to a1, then copies 0 to d7, then calls another routine, then returns.
- `run_energy_game_frame`: Calls a setup routine with a data pointer, initializes d7 to zero and calls a display routine with a buffer in a1, then invokes three further subroutines in sequence; afterwards it loads another address into a3 for the setup routine, calls one more subroutine, and restores the original data pointer before returning.
- `run_game_over_sequence`: Calls a setup routine with a data pointer, then indexes into a table at offset 40 using index 5 shifted left by 3 to load a pointer and a word value, calls a copy routine with those values, initializes d7 to zero and calls a display routine, copies data from a fixed source address to chip RAM, and invokes several more subroutines before restoring the original data pointer and returning.
- `initialize_screen_and_wait_for_input`: Calls several initialization subroutines, sets three global variables to 7, 26, and 1, then enters a loop that repeatedly calls subroutines until a global variable at offset 2E10 reaches 1; it then resets two globals and enters a second similar wait loop before calling two final routines.
- `initialize_screen_layout_data`: Calls an external routine, then a local subroutine, copies two words from global source addresses into consecutive destination globals, calls another subroutine, loads a pointer from a global variable into a0 and calls through it.
- `initialize_screen_layout_offset_variant`: Calls an external routine, then a local subroutine, copies a word from a global source into a destination global and adds 12 to it, copies another word from a different global source.
- `frag_movea_adda_move_rts`: Short code fragment that copies 37552 to a1, then copies 38946 to a0, then adds 8 to a0, then copies the memory at a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (3 times in a row), then returns.
- `fill_eight_byte_color_slots`: Loops eight times starting at offset 8 in a buffer, comparing a counter against a global index; when they match it writes a byte from another global variable plus 64 into the current slot, otherwise it skips the write, and increments both the pointer and counter each iteration.
- `fill_twelve_byte_color_slots`: Loops eight times starting at offset 20 in a buffer, comparing a counter initialized to 12 against a global index; when they match it writes a byte from another global variable plus 64 into the current slot, otherwise it skips the write, and increments both the pointer and counter each iteration.
- `build_string_with_space_fill`: Calls another routine on a source structure, then loops 20 times writing space characters (value 32) into a destination buffer.
- `frag_movea_move_andi_lsl_jsr_rts_2`: Short code fragment that copies 39032 to a1, then copies a fixed memory address to d0, then masks d0 with 15, then shifts d0 left by 2, then copies an indexed entry from a1 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_ble_subi_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_bne_ble_subi_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_14`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_cmp_ble_addi_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_bne_move_cmp_ble_addi_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `start_audio_channel_from_table`: Reads a channel number from d0, indexes into a 16-byte-per-entry table to fetch sample pointer, length, volume and period, then programs the corresponding Paula audio channel (AUD0–AUD3) by writing its LCH, LEN, VOL and PER registers, enables the channel's DMA bit via DMACON, sets INTENA and clears INTREQ for that channel, and marks it active in a per-channel flag.
- `dispatch_audio_channel_config`: Checks four consecutive global word variables for the value one and, for each match, writes a specific pair of values to the custom chip DMACON and INTENA registers to configure an audio channel's DMA and interrupt settings.
- `store_byte_and_set_flags`: Stores the low byte of register d0 into memory at one byte before the address in a2, calls another routine, sets two separate global variables to one, then calls another routine again before returning.
- `frag_movea_move_jsr_bsr_rts`: Short code fragment that copies 29334 to a1, then copies 0 to d7, then calls another routine, then copies 1 to a fixed memory address (2 times in a row), then copies an address to a0, then calls another routine, then returns.
- `frag_cmpi_bne_move_movea_bsr_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies an address to a0, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then returns.
- `mt_init`: The routine walks a byte table and builds a pointer table for music samples, zeroing entries and linking them to a sample start table.
- `reset_hardware_registers`: Writes a sequence of values to several global variables that correspond to hardware control and volume registers.
- `dispatch_audio_channel_commands`: Checks a global enable flag; if zero, returns immediately.
- `process_audio_channel_command`: Reads a command word from a list indexed by a counter, looks up a matching entry in a table of thirty-byte records using a four-bit channel identifier, and computes an audio sample address and length.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_struct_command_handler`: Reads a 12-bit value from offset 2 of the structure in a6 and masks it to 12 bits, storing the result at offset 6 of the output structure in a5; if the masked value is zero it returns, otherwise it extracts the low nibble as a command type and dispatches through a jump table.
- `dispatch_and_run_subsystems`: Saves all data and address registers, zeroes a global word at offset 20EA, then twice selects one of sixteen 16-byte entries from a table at A548 using the low nibble of d0 as an index and calls two subroutines for each selected entry.
- `initialize_and_run_frame_loop`: Loads a data table address into a3, makes three subroutine calls for initialization, clears several global state variables (setting one to 8000 decimal), loads a second table address into a3, then enters a loop that calls another routine, increments a global counter, and repeats until the counter reaches 289.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `copy_data_block`: Decrements global counters and performs a nested loop to copy blocks of data from a source table to a destination memory location.
- `frag_move_bsr_rts_4`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine, then returns.
- `transfer_memory_blocks`: Copies data from a source table to a destination address using nested loops and specific stride increments.
- `frag_movea_move_jsr_rts_3`: Short code fragment that copies 92870 to a0, then copies an address to a1, then copies 6268 to d0, then calls another routine, then returns.

### Ancient Games (1991)(Energize)[cr CSL].adf:Crystal

- `depack_packed_stream_backward`: Decodes a packed stream by reading control bits from the bit buffer, copying literal bytes or back-reference runs backwards into memory starting from the output buffer end.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Ancient Games (1991)(Energize)[cr CSL].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_bitmapped_tiles_with_mask`: Strobes the CIA port B register several times, then loops through frames controlled by a global counter.
- `reset_global_flag`: Checks if a specific bit is set in a global variable, performs a decrementing loop, and then clears that bit and sets the variable to a fixed value.
- `frag_movem_btst_beq_bsr_move_rte`: Short code fragment that saves registers on the stack, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then calls another routine (4 times in a row), then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `modify_global_variable_with_bounds`: If a global variable is zero, it adds 273 to a second global variable when that is zero, wrapping to 1 at 4095, and otherwise subtracts 273, resetting the first global to 200 and the second to zero at 273.
- `update_sprite_attribute_table`: Decrements a global variable and returns unless its low nibble equals 14; otherwise it copies two blocks of 32-bit words between tables, then loops over a 59-word table copying each word to the next, and finally shifts 1-bit-wide bitmap columns into a buffer by a bit offset computed from a global counter.
- `update_global_pointer_range`: Decrements a global variable and, if a certain bitmask condition is met, sets a global variable to a new pointer value and calculates two subsequent pointer offsets in a table.
- `copy_block_on_timer_zero`: Decrements a global byte counter and, when it reaches zero, reloads it with 100 and copies a block of memory from a source pointer to a fixed destination at offset 70e62 using three nested loops: an inner loop of 20 word transfers, a middle loop of 22 rows with a 4-byte gap between them, and an outer loop of 1 plane with a large stride added after each iteration.
- `initialize_memory_range`: Fills a range of memory starting at a fixed address with zeros using a loop, and writes several constant values to a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_bsr_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_rts_10`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_move_cmpi_bne_rts_3`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_cmpi_bne_rts_4`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `reset_flag_and_compare_counter`: Stores zero into a global 16-bit flag, then immediately compares it to one and branches away if not equal.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `allocate_memory`: Stores the addresses of three screen buffers, SCREENA, SCREENB and SCREENC, into the one-screen, two-screen and back-buffer globals and returns.
- `frag_cmpi_beq_bsr_bra_2`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_rts_11`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_bsr_rts_12`: Short code fragment that calls another routine (2 times in a row), then returns.
- `clear_cia_bits_check_portb`: Clears bits 7 and 6 in a global flag byte at offset 255 of the CIA-A registers, then tests bits 7 and 6 in the CIA-B data direction register; if either bit is clear it branches away to another routine, otherwise it returns.
- `frag_move_rts_15`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_andi_lsr_add_lea_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 771, then copies d0 to d1, then shifts d1 right by 6, then adds d1 to d0, then masks d0 with 15, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `clear_cia_bits_check_and_reset`: Clears bits 7 and 6 of a CIA register, then tests those same two bits in another CIA register; if either bit is clear, it branches away, otherwise it stores zero into a global word variable before returning.
- `frag_move_rts_16`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `poll_cia_bits_until_patterns`: Calls another routine three times in sequence, each time looping until a global word matches a target value: first zero, then one, then zero again.
- `shift_global_flag_2`: Reads a global variable, masks certain bits, and conditionally sets a high bit based on the parity of certain bits, then shifts the value right and stores it back to the global variable.
- `frag_ori_bsr_andi_move_bra`: Short code fragment that merges 231 into an indexed entry from a7, then calls another routine, then masks d0 with 127, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_andi_cmpi_bgt_move_movem_rts`: Short code fragment that calls another routine, then masks d0 with 127, then compares d0 with 99, then branches if the comparison was greater, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_bne_bsr_bra_2`: Short code fragment that copies 32 to d4, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 32 to d3, then calls another routine, then jumps to another point in the code.
- `convert_number_to_ascii_digits`: Loops from index d6 down to 0, repeatedly dividing the value in d7 by 10 using unsigned division, extracting the remainder as a digit, converting it to an ASCII character by adding 30, and storing each byte into a buffer at address a2 indexed by d6; handles the leading-zero case by writing the character '0' when both quotient and remainder are zero.
- `frag_move_cmpi_beq_bra_3`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bsr_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to d3, then calls another routine, then copies 1 to d5, then copies 48 to d4, then jumps to another point in the code.
- `format_unsigned_number_right_aligned`: Converts the 16-bit value in d7 into decimal digits by repeatedly dividing by 10, writing each digit character (ASCII '0' through '9') from right to left into a buffer at offset 8 of the structure pointed to by a1 indexed by d6.
- `format_negative_string_2`: Formats a numeric value into a string buffer, prepending a minus sign character and setting specific values at the start of the buffer.
- `format_two_numbers_with_sign`: Converts two values into decimal digit strings within a buffer pointed to by a1.
- `frag_move_cmpi_beq_bra_4`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 32 to d0, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra_5`: Short code fragment that copies 32 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `select_index_and_store_byte_2`: Compares a value against four thresholds in a global table to select an index and stores a byte at an offset from a pointer.
- `write_byte_via_indexed_pointer_2`: A routine selects an index 0-4 by comparing a value in a register against four thresholds stored in a global variable and stores a byte from a register through an indexed pointer.
- `parse_fragment_header_and_loop`: Saves registers, reads three words from the input buffer into consecutive global variables and a fourth word into d0; if that word equals 1 it zeroes the third global and loads a3 with a fixed address.
- `frag_suba_movem_rts`: Short code fragment that subtracts 8 from a1, then restores saved registers from the stack, then returns.
- `compute_scaled_bitfield_offset`: Clears a global long variable, multiplies a 16-bit global value by 40 (decimal) and stores the result, then extracts bits from another global word by shifting right 1, masking with 248, shifting right 2, and adds that to the accumulated total; finally masks the second global word with 15, shifts right 3, and stores the result in a separate global word.
- `process_conditional_pointer_2`: Checks a value at an offset from a global pointer and, if non-zero, performs a series of operations including a bitwise merge.
- `merge_byte_masks_into_bitplanes`: Loops 8 times reading four bytes from the source at a3, ORing them to form a mask and negating it, then ANDs that mask with each of four destination words at offsets 0, 32768, 65536, and 98304 from a4 before ORing each source byte into the corresponding destination word.
- `merge_byte_masks_into_planes`: Loops d5 times, reading four bytes from the source at a3, ORing them together and negating to form a mask; then for each of four destination planes spaced 8192 apart from base a4, it ANDs the mask into one byte and ORs the corresponding source byte into another byte; advances both pointers (source by 4, destination by 40) each iteration.
- `scatter_words_through_nested_loops`: Runs an outer loop of 11 iterations, each containing an inner loop of 19 passes that checks a byte counter at a0, decrements it if positive, and calls another routine before advancing pointers a1 by 8, a2 by 2, and a3 by 2.
- `frag_movea_move_bra_3`: Short code fragment that copies a1 to a5, then copies a2 to a4, then copies a3 to a6, then copies 1 to d4, then jumps to another point in the code.
- `scatter_words_to_interleaved_planes`: Loops 4 times, filling four word slots at offsets 0, 40, 80, and 120 in the a3 buffer with the value from d2, then copies 16 words from the source at a1 into four destination planes at a2 spaced 8000 bytes apart; advances the source by 640 bytes and both destinations by 160 bytes per iteration, restoring saved registers before returning.
- `frag_movea_move_dbra_rts_5`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 2 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_6`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `unpack_bitplanes_with_shift_1`: Reads eight bytes of packed data per iteration from the source buffer, ORs them together to derive a mask, shifts by a variable amount, then clears and sets bits across four bitplane destinations at offsets 0, 8066, 16132 and 24198.
- `frag_cmpi_bne_btst_beq_bra_2`: Short code fragment that compares d6 with 0, then branches if the last result was not zero, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `unpack_bitplanes_with_shift_2`: Reads 8 bytes of packed data per iteration from the source buffer in a0, ORs them together to derive a mask, shifts by a variable amount in d5, and writes the resulting bit pattern into four interleaved bitplane buffers at offsets 0, 32768, 65536, and 98304 from a1 using AND (for the inverted mask) then OR (for each individual word).
- `unpack_bitplanes_with_shift_5`: Reads 8 bytes of packed data per iteration from the source buffer in a0, ORs them together to derive a mask, shifts by a variable amount in d5, then ANDs the inverted mask and ORs the shifted nibbles into four bitplane destinations at offsets 2, 8002, 16002, and 24002 from a1.
- `unpack_bitplanes_with_shift_6`: Reads 8 bytes of packed data per iteration from the source buffer in a0, ORs them together to derive a mask, shifts by a variable amount in d5, then ANDs the inverted mask into four destination words at offsets 0, 32768, 65536 and 98304 bytes from a1 and ORs each of the four individual source words (shifted) into the corresponding destination word.
- `reset_counters_and_check_bounds`: Clears a global word to zero, copies another global word minus one into a third global, then clears a fourth global to zero.
- `tiny_adda_rts_2`: Small routine of 2 instructions that adds 4 to a7, then returns.
- `set_flag_and_adjust_counters`: Sets bit 0 of a global byte, then computes an offset from a global word shifted left by 4 and adds it to d0.
- `set_flag_and_adjust_counter`: Sets bit 1 of a global byte, then loads a global word into d0 and compares it with another global.
- `reset_counter_and_check_bounds`: Clears a global word at offset 36 from another global, copies a second global into it, then compares a position global against a lower-bound global and an upper-bound global (computed by adding the row-count global to the position).
- `adjust_counter_from_difference`: Adds a global word to d0 and compares with another global.
- `frag_move_cmp_bge_sub_bra_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `copy_tile_block_grid`: Computes a destination address from global offset variables and copies an 80-byte block of data word by word using nested loops, where the outer loop iterates over rows and the inner loop copies eight words per row before advancing both source and destination pointers.
- `blit_masked_tile_block`: Computes a bitwise NOT mask from four OR'd 16-bit words read from a source tile block, ANDs it into four destination planes at offsets 0, 16384, 32768 and 49152 to clear those pixels, then ORs the original four words back into the same four planes to set them.
- `blend_bitmask_with_source_rows`: For each row in a nested loop, ORs four source words together and uses the bitwise NOT of that result to AND-clear four destination words, then ORs eight more source words into eight consecutive destination words.
- `empty_stub_16`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.
- `start_dma_audio_channel`: Reads a channel number and selects one of four audio channels, each guarded by its own busy flag.
- `start_audio_dma_playback`: Checks a global flag and returns if it equals one; otherwise enables DMA and interrupts, reads a sample pointer, length in bytes, period value, and volume from the structure pointed to by a0 into global variables, sets an active-playback flag, then writes the sample pointer to AUD0LCH, half the byte-length to AUD0LEN, the volume word to AUD0VOL, and the period word to AUD0PER.
- `start_audio_dma_channel_one`: Checks if a global flag equals 1 and returns otherwise it stops DMA by writing 2 to DMACON, enables interrupt bit 8 in both INTENA and INTREQ, sets the global flag to 1, then reads from the structure pointed to by a0: stores a word at offset 14 into a global variable, copies a longword sample pointer, computes half the byte length as the DMA length, and reads two words for volume and period.
- `init_audio_dma_channel_two`: If a global flag is not already set to one, disables DMA by writing four to DMACON and enables interrupt requests by writing 512 to both INTENA and INTREQ, then sets the flag.
- `start_audio_channel_three_playback`: Checks if a global flag is greater than or equal to 1 and returns if so.
- `dispatch_audio_channel_flags`: Tests four consecutive global word flags at offsets 1442 through 1448; if any equals 1 it branches to a corresponding handler that sets custom chip interrupt-enable and DMA-control registers.
- `frag_move_bra_5`: Short code fragment that copies 32896 to a fixed memory address, then copies 33281 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 33024 to a fixed memory address, then copies 33282 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 33280 to a fixed memory address, then copies 33284 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 33792 to a fixed memory address, then copies 33288 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_18`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_19`: Empty routine: returns to the caller immediately without doing anything.
