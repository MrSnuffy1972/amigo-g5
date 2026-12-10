# Game 2694 (Ancient Games): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02694). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910160 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 721 raw-word lines |
| Functions named and described | pass, 527 of 527 named (0 author symbols), 527 of 527 described (208 by rule, 190 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3485 of 3485 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 16022 bytes, 5 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8903 of 8903 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 169307 |
| code | 40856 |
| data | 182738 |
| padding | 5259 |
| unused | 512000 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ancient Games.adf:a_greek | 1 | 7609 | 410 |
| Ancient Games.adf:Crystal | 2 | 85 | 3 |
| Ancient Games.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 299 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1180 | 80 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 196 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Ancient Games.adf:Crystal#unpacked | 1 | 299 | 5 |

## Cases handled

- Ancient Games/Ancient Games.adf:BK_RESUL.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (9192 -> 32066 bytes)
- Ancient Games/Ancient Games.adf:BK_CLIFF.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (6516 -> 32066 bytes)
- Ancient Games/Ancient Games.adf:BK_RUN.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (10760 -> 32066 bytes)
- Ancient Games/Ancient Games.adf:BK_ARCH.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (14152 -> 32066 bytes)
- Ancient Games/Ancient Games.adf:BK_TITLE.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (17512 -> 32066 bytes)
- Ancient Games/Ancient Games.adf:BK_ADVAN.CPX: Exploder Style Data File (xfd)-packed, unpacked with ancient (14676 -> 32066 bytes)
- 8 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 271 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Ancient Games/Ancient Games.adf:Crystal: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 8048 -> 16022 bytes), 6 of 6 windows confirmed in reference RAM, loaded at an address: recovered as u8
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- 1 never-loaded region(s), 16022 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ancient Games.adf:a_greek

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_and_load_globals`: Clears two global variables to zero, calls another routine twice, then uses the first cleared global as an index multiplied by twenty to copy five longwords from a table into consecutive global variables.
- `select_entry_and_copy_fields_2`: Clears two global words, calls a subroutine that initializes data structures, then uses a global index multiplied by twenty to read five longwords from two separate tables and stores them into consecutive destination addresses.
- `select_entry_and_copy_fields`: Sets a global flag to 1 and clears another global word, then initializes two data structures via subroutine calls.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 15240 to a0, then copies 9 to d0, then copies 9 to d1, then copies 0 to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d1, then adds 80 to a0, then loops back while counting down d0, then returns.
- `run_main_game_loop`: Sets the stack pointer to a fixed address, then calls a sequence of initialization subroutines including hardware configuration, data loading, and state setup.
- `scan_table_for_active_entry`: Loops through entries of a table at a fixed address, checking each entry's word at offset two for the value one.
- `dispatch_frame_update_sequence`: Calls sixteen subroutines in a fixed order to perform one frame of game processing, covering display initialization, input reading, timer and state management, entity iteration, sprite queue processing, bitplane rendering with scroll, audio channel configuration, and other subsystem updates.
- `frag_cmpi_bne_jsr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then returns, then calls another routine, then returns.
- `initialize_display_and_blit_config`: Reads a global word at offset 5AC0, shifts it right by 4, adds 15, and stores the result into a global variable.
- `frag_movea_move_lsl_jsr_rts`: Short code fragment that copies 3826 to a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_clr_move_divu_cmpi_ble_jsr_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then divides d0 by 40 (unsigned), then compares d0 with 4, then branches if the comparison was less or equal, then copies 4 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_clr_move_divu_cmpi_ble_jsr_rts_2`: Short code fragment that clears d0, then copies a fixed memory address to d0, then divides d0 by 40 (unsigned), then compares d0 with 4, then branches if the comparison was less or equal, then copies 4 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_jsr_rts`: Short code fragment that calls another routine, then copies 0 to d0, then calls another routine (2 times in a row), then copies 1 to d0, then calls another routine (3 times in a row), then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `format_and_display_counter`: Initializes several globals to constants including ten, one hundred twenty-eight, two, and thirty-two.
- `frag_movem_cmpi_beq_andi_move_jsr_rts`: Short code fragment that saves registers on the stack, then compares d0 with 32, then branches if the last result was zero, then masks d0 with 15, then copies d0 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_and_fill_display_buffer`: When a global equals seven, computes a pointer into a display buffer using an index from another global, then fills four rows of the buffer with sentinel values (all-ones longword followed by all-ones word at offsets zero, 8000, 16000, and 24000).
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
- `initialize_once_with_file_io`: Saves all registers, tests a global word and if it is zero increments it to one then calls an initialization routine.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `open_default_disk_and_load_config`: Attempts to open the default disk drive device; on failure it falls through to load configuration data from multiple file paths, parse pointer table entries, call several initialization subroutines, and set a global flag to 1.
- `frag_tst_bne_addq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `copy_word_table`: Copies a block of 4000 words from a source pointer to a destination pointer using a stride of 1 word for the destination and 4 words for the source, writing the source words at offsets 0, 4000, 8000 and 12000 in the destination for each iteration.
- `configure_hardware_registers`: Modifies a global variable, performs a library call to access a task, and writes various values to hardware registers including DMA and interrupt control.
- `frag_move_rts_4`: Short code fragment that copies 5646 to a fixed memory address, then copies 2065 to a fixed memory address, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `handle_blitter_interrupts`: Reads the INTREQR register and masks with 1920 to check for blitter interrupts on bits seven through ten.
- `update_clamped_values`: Copies values between several global variables and applies clamping logic to ensure they stay within specific bounds.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_neg_sub_bra`: Short code fragment that negates d0, then subtracts d0 from a fixed memory address, then jumps to another point in the code.
- `frag_add_bra`: Short code fragment that adds d0 to a fixed memory address, then jumps to another point in the code.
- `frag_neg_sub_bra_2`: Short code fragment that negates d1, then subtracts d1 from a fixed memory address, then jumps to another point in the code.
- `frag_add_bra_2`: Short code fragment that adds d1 to a fixed memory address, then jumps to another point in the code.
- `check_joystick_bits`: Checks specific bits in a global variable and a hardware register to update several global variables.
- `frag_bsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `check_interrupt_flag`: Checks a bit in a hardware register and a global variable to conditionally execute other routines.
- `handle_cia_interrupt`: Saves all registers, reads the intersection of INTENAR and INTREQR from custom chip registers, and tests bit five.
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
- `compare_nibbled_table_value`: Doubles d6 to form a word index, reads a word from the table pointed to by a3 at that index, shifts right by d4 bits, and masks with fifteen.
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
- `check_cia_bits`: Clears bit seven and bit six in a CIA register at address a fixed address, then tests bits seven and six of another CIA register at a fixed address.
- `frag_bsr_cmpi_bne_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `shift_global_flag`: Reads a global variable, masks certain bits, and conditionally sets a high bit based on the parity of certain bits, then shifts the value right and stores it back to the global variable.
- `read_and_store_input_values`: Calls another routine to read input, masks the result with 127, and stores it in a global variable.
- `increment_wrap_globals`: Increments six different global variables and wraps them to zero once they exceed specific predefined limits.
- `frag_move_cmpi_bne_bsr_bra`: Short code fragment that copies 32 to d4, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 32 to d3, then calls another routine, then jumps to another point in the code.
- `convert_number_to_digits`: Loops backward from d6 down to zero, dividing d7 by ten each iteration.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to d3, then calls another routine, then copies 1 to d5, then copies 48 to d4, then jumps to another point in the code.
- `format_number_as_decimal_digits`: Converts the unsigned 16-bit value in d7 to decimal ASCII by repeatedly dividing by ten, storing each digit character into a buffer at a1 offset by eight plus the index in d6.
- `format_negative_string`: Formats a numeric value into a string buffer, prepending a minus sign character and setting specific values at the start of the buffer.
- `format_signed_number_as_digits`: Converts the signed 32-bit value in d7 to decimal ASCII digits stored into a buffer at a1.
- `frag_move_bra_2`: Short code fragment that copies 32 to d0, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra_2`: Short code fragment that copies 32 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `select_index_and_store_byte`: Compares a value against four thresholds in a global table to select an index and stores a byte at an offset from a pointer.
- `write_byte_via_indexed_pointer`: A routine selects an index 0-4 by comparing a value in a register against four thresholds stored in a global variable and stores a byte from a register through an indexed pointer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `process_pointer_table_entries`: Loads three words from the table in a1 into global variables at offsets 20D4, 20D6, and 20D8, then reads a fourth word; if it equals 1, the variable at offset 20D8 is zeroed and a3 is set to a fixed address.
- `calculate_scaled_offset`: Computes a new value by multiplying a global variable by a constant and adding a bit-manipulated value, then stores a bit-shifted result in a global variable.
- `process_conditional_pointer`: Checks a value at an offset from a global pointer and, if non-zero, performs a series of operations including a bitwise merge.
- `apply_bitmask_to_display_planes`: Loops 8 times reading 4 bytes from a source pointer in a3 and ORing them together to form a mask, then applies that inverted mask with AND and the original data with OR to four destination planes pointed to by a4 at offsets 0, 32768, 65536, and 98304 (or offset 1 variants when a global flag is nonzero).
- `initialize_device_structure`: Opens an input device and uses function pointers from a global structure to initialize and configure a new object.
- `frag_move_cmp_beq_bne_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_btst_bne_bclr_bra`: Short code fragment that tests d1, then branches if the last result was negative, then copies the memory at an offset from a0 to d0, then tests bit 4 of d0, then branches if the last result was not zero, then clears bit 2 of the memory at an offset from a0, then branches if the last result was not zero, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_rts_bclr_addi_bra`: Short code fragment that copies d1 to a fixed memory address, then loads 0 into d0, then returns, then clears bit 2 of the memory at an offset from a0, then adds 1 to a fixed memory address, then jumps to another point in the code, then copies a0 to d0, then returns.
- `initialize_object_structure`: Calls AllocSignal to allocate a signal, then AllocMem to allocate a structure of size 34 with clear flags; if allocation fails it frees the signal.
- `set_handler_data`: The routine checks a pointer argument and, if non-zero, calls a function obtained from a global variable table.
- `decompress_bitstream`: Reads a compressed bitstream using a bit-reader to expand data into a destination buffer based on variable-length codes.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `decrement_buffer_values`: Iterates through a memory buffer using nested loops, decrementing bytes that are greater than zero and calling another routine during the process.
- `frag_movea_move_bra`: Short code fragment that copies a1 to a3, then copies a2 to a4, then copies 1 to d4, then jumps to another point in the code.
- `scatter_data_to_buffer`: Copies specific words from a source table to various non-contiguous offsets within a destination buffer in a loop.
- `decrement_and_process_grid_entries`: Iterates over an 11-by-19 grid of bytes starting at a fixed chip-RAM address; for each byte greater than zero it decrements the byte and calls a processing subroutine, advancing pointers through three parallel buffers.
- `frag_movea_move_bra_2`: Short code fragment that copies a1 to a5, then copies a2 to a4, then copies a3 to a6, then copies 1 to d4, then jumps to another point in the code.
- `scatter_data_and_fill_values`: Loops 4 times, first filling four word positions in a third buffer pointed to by a3 with the value from d2 at offsets 0, 40, 80, and 120.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 2 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `blit_masked_bitfield_to_bitplanes`: Iterates over rows of a packed source bitmap, extracting bit fields using a shift amount from a global variable, then applies them as masked AND/OR operations across four planar bitmaps spaced 8064 bytes apart.
- `frag_cmpi_bne_btst_beq_bra`: Short code fragment that compares d6 with 0, then branches if the last result was not zero, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `unpack_bitfield_to_planar_bitmaps`: Reads packed 16-bit words from the source buffer pointed to by a0, extracts bit fields using a shift amount in d5, and writes the resulting bits into four planar bitmap buffers addressed via a1 with offsets of 8000, 16000, and 24000 bytes apart.
- `unpack_bitfield_to_planar_bitmaps_2`: Reads packed 16-bit words from the source buffer pointed to by a0, extracts bit fields using a shift amount in d5, and writes the resulting bits into four planar bitmaps at offsets 2, 8002, 16002, and 24002 bytes from a1.
- `unpack_bitfield_to_planar_bitmaps_3`: Reads packed 16-bit words from the source buffer pointed to by a0, extracts bit fields using a shift amount in d5, and writes the resulting bits into four planar bitmaps at offsets 0, 32768, 65536, and 98304 bytes from a1.
- `clamp_position_to_range_bounds`: Initializes a position from a global base value minus one and a secondary counter to zero, then clamps the position between two global boundary values by adjusting it in units of 16 when out of range.
- `tiny_adda_rts`: Small routine of 2 instructions that adds 4 to a7, then returns.
- `set_flag_and_adjust_counters`: Sets bit 0 of a global byte, then computes an offset from a global word shifted left by 4 and compares it against another global threshold; if the offset exceeds the threshold, it calculates a difference, shifts it right by 4, subtracts that value from a global counter at offset 2B68, and stores eight times the value into the global at offset 2B66 before branching to shared exit code.
- `set_bit_and_reduce_counter`: Sets bit 1 of a global byte, then compares a global word at offset 2D68 against another global at offset 2D72; if the first is greater or equal, it computes an offset from a global shifted left by 4, subtracts the second global, shifts right by 4, and subtracts the result from the counter at offset 2B68 before branching to shared exit code.
- `compare_and_branch_bounds`: Stores zero into a global at offset 2B6C, copies a value from offset 2D66 to offset 2B6E, then loads the value at offset 2D6A and compares it with the value at offset 2D74; if less, it branches away.
- `frag_add_cmp_ble_move_sub_bra`: Short code fragment that adds a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_bge_sub_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `copy_memory_block`: Copies data from a source table to a destination address using nested loops and word-sized transfers.
- `blend_words_with_bitmask`: Computes a destination address from a global pointer at offset 10BE plus scaled offsets, and a source address from a table indexed by the global variable at offset 2D62 plus an offset from 2D6C. Uses nested loops to OR four source words together, invert the result, AND it with four destination words across planes separated by 32768 bytes, then OR each source word into its corresponding destination plane.
- `merge_bitplane_masks_into_buffer_2`: Computes source and destination pointers from several global index variables, then uses nested loops to OR four words from the source into the destination while ANDing the first four words with the inverted OR of those same four words, advancing by 160 bytes per row across a grid of rows.
- `frag_movea_lsl_move_rts`: Short code fragment that copies 11642 to a0, then shifts d0 left by 4, then copies an indexed entry from a0 to a fixed memory address (5 times in a row), then copies 0 to a fixed memory address, then returns.
- `check_state_and_dispatch_handler`: Checks whether a global at offset 5B36 is positive or a state word at offset 5AEE equals 1; if the state equals 1, it zeroes a global at offset 5AF0, calls another routine, then reads a global at offset C38, masks its low 4 bits, uses that as an index into a table of function pointers at offset 2EF8, and calls the selected handler.
- `update_state_flags_from_global`: Calls another routine, then clears two global variables at offsets 2E0E and 2E10.
- `frag_movea_cmpi_blt_move_add_rts`: Short code fragment that copies an address to a2, then compares the memory at an offset from a2 with 140, then branches if the comparison was less, then copies a fixed memory address to d0, then adds a fixed memory address to d0, then adds d0 to a fixed memory address, then returns.
- `manage_timer_and_state_counters`: When a global variable at offset 0C38 equals 2, adds a counter from offset 5AE4 to an accumulator at offset 5ADE and if it reaches 1280 or more, resets the accumulator and increments a counter at offset 5AE2.
- `frag_move_jsr_cmpi_beq_addi_blt_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the comparison was less, then copies 2 to a fixed memory address, then returns.
- `frag_jsr_cmpi_beq_addi_blt_move_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the comparison was less, then copies 2 to a fixed memory address, then returns.
- `update_scroll_speed_from_index`: Checks three guard conditions on a structure pointed to by a0 and a global mode flag; if all pass and a pending index is nonzero, it looks up that index in a word table to obtain a speed value, stores it into another global, adds it to offset 50 of the structure and writes it to offset 10, then calls an audio playback routine.
- `frag_cmpi_blt_move_rts`: Short code fragment that compares a fixed memory address with 1120, then branches if the comparison was less, then compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address, then returns.
- `decrement_timer_and_advance_phase`: Calls another routine with a structure pointer, checks a word at offset 52 of that structure for zero, decrements a global counter at offset 5B38, and if it drops to 1 or below while a phase flag at offset 5ABE equals 1, resets two counters to 20, writes values into a table starting at offset 5D3C, and calls another routine.
- `advance_phase_and_reset_counters`: If the global at offset 5AB6 is less than 6 and not greater than the value at 5ABA, it sets multiple globals to fixed values including 20 at offset 5B38, writes constants into the structure pointed to by a0, increments the counter at 5AB6, multiplies it by 128 into offset 5ADE, and clears several other counters.
- `frag_move_movea_bsr_rts`: Short code fragment that copies 10 to a fixed memory address, then copies 23868 to a0, then copies 0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `increment_wrapped_counter_dispatch`: If the word at offset 4 of a0 is less than 150, increments a global counter by 2, then looks up and calls a function pointer from a table indexed by another global variable.
- `frag_subi_rts`: Short code fragment that subtracts 8 from a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_addi_rts`: Short code fragment that adds 8 to a fixed memory address, then returns.
- `increment_timer_and_reset_phase`: Increments a global timer counter and clamps it at 511, sets a flag in a structure at offset 52, calls another routine, decrements a countdown at offset 5B38 by 2, and if the countdown drops to 2 or below resets two counters to 20 and initializes fields in a data block before calling a subroutine.
- `update_scroll_offset_and_counters`: Clears a global variable, loads a structure pointer, and exits early if a word at offset 52 of that structure equals one or another global is greater than or equal to one.
- `check_threshold_and_trigger_event`: Compares a word at offset 46 of the structure in a0 against zero and another word at offset 50 against 140; if both conditions pass, it calls another routine, then checks whether a global at offset 2E10 equals 1, sets a global at offset 5AFC to 1, and calls an audio playback routine with channel index 0.
- `reset_state_and_call_init_routines`: Checks that a word at offset 52 of the structure in a0 equals 1 and decrements a global countdown; when it reaches zero or below, clears approximately fifteen global words to zero, sets one global to 1, increments another global, resets a field at offset 52 of a0 to 0, then calls five subroutines via JSR.
- `frag_move_movea_bsr_rts_2`: Short code fragment that copies 10 to a fixed memory address, then copies 23868 to a0, then copies 0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `advance_scroll_position`: Reads a global counter, computes a value as counter times four plus one, stores it to a scroll offset variable and adds it to a position field at offset 50 of the structure at chip base.
- `frag_move_bsr_rts_2`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine, then returns.
- `frag_cmpi_blt_move_rts_2`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address, then returns.
- `frag_jsr_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_movea_move_lsl_jsr_rts_2`: Short code fragment that copies 3826 to a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_blt_move_subi_rts`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then copies 30 to a fixed memory address (2 times in a row), then copies 6 to a fixed memory address, then subtracts 5 from a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 5, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_2`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_3`: Short code fragment that compares a fixed memory address with 15, then branches if the comparison was less, then subtracts 15 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 2, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_4`: Short code fragment that compares a fixed memory address with 10, then branches if the comparison was less, then subtracts 10 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 4, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `decrement_counter_with_clamp`: Checks whether a global counter at offset 5AD6 is at least 10; if so, subtracts 10 from it and stores 20 into another global.
- `frag_move_addi_rts`: Short code fragment that copies 8 to a fixed memory address, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_blt_subi_move_beq_rts_5`: Short code fragment that compares a fixed memory address with 5, then branches if the comparison was less, then subtracts 5 from a fixed memory address, then copies 20 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 7 to a fixed memory address, then returns.
- `read_input_and_accumulate_value`: Calls another routine to read input, masks the result with 15, and if nonzero uses it as an index into a table at offset 37BC; it stores the word at that index into a global at offset 5ACE, sets a global at offset 5AD0 to 20, adds the word at index plus 2 from the table to a global accumulator at offset 5AD6, and clamps the accumulator to zero if it goes negative.
- `frag_move_rts_3`: Short code fragment that copies 20 to a fixed memory address, then copies 13 to a fixed memory address, then copies 0 to a fixed memory address, then copies 2 to a fixed memory address, then returns (2 times in a row).
- `search_table_for_threshold`: Clamps a signed global to 0 if negative, then loads a table base address into a0 and indexes it by a global index shifted left by 1.
- `frag_move_rts_8`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `call_handler_compute_offset`: Calls a function pointer from a table indexed by the low nibble of a global variable at offset 11DA, then computes a value by multiplying another global at offset 3968 by 3 and adding it to a global at offset 3966, storing the result in a global at offset 5AD2.
- `dispatch_state_transition_handler`: If a global at offset 11DC is nonzero, copies it into a state variable at offset 2E0C. If that state variable was 0 before the copy, it calls another routine; if the state variable was 1, it sets a flag global at offset 3F06 to 1.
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
- `decrement_and_adjust_counters`: Subtracts 1 from a global at offset 3E38; if the result is non-negative it skips ahead.
- `frag_subi_bge_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then returns.
- `frag_addi_rts_4`: Short code fragment that adds 4 to a fixed memory address, then returns.
- `frag_subi_addi_rts_2`: Short code fragment that subtracts 4 from a fixed memory address, then adds 4 to a fixed memory address, then returns.
- `frag_subi_rts_3`: Short code fragment that subtracts 4 from a fixed memory address, then returns.
- `frag_subi_rts_4`: Short code fragment that subtracts 4 from a fixed memory address (2 times in a row), then returns.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `scroll_row_toward_target`: Reads a signed target value from a global at offset 3E38; if negative, decrements another global at offset 3E34 by 1 and calls a subroutine repeatedly until the counter reaches -1.
- `scroll_column_toward_target`: Reads a signed target value from a global at offset 3E3A; if negative, decrements another global at offset 3E36 by 1 and calls a subroutine repeatedly until the counter reaches -1.
- `frag_cmpi_bge_move_blt_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then copies 303 to a fixed memory address, then returns.
- `frag_cmpi_bge_move_blt_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then compares a fixed memory address with 156, then branches if the comparison was less, then copies 155 to a fixed memory address, then returns.
- `clamp_two_globals_minus22`: Clamps two consecutive 16-bit global variables at offsets 3E38 and 3E3A to the signed range of minus 22 to plus 22.
- `frag_move_bsr_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then returns.
- `frag_movea_move_andi_lsl_jsr_rts`: Short code fragment that copies 16070 to a1, then copies a fixed memory address to d0, then masks d0 with 15, then shifts d0 left by 2, then copies an indexed entry from a1 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_beq_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_rts_10`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_beq_bra_3`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_ble_subi_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `decrement_counter_set_flag`: If a global at offset 3F0A is zero, sets another global at offset 3F14 to 1, then checks whether a counter at offset 3F10 is greater than 0; if so it decrements that counter and sets the first global to 1.
- `frag_move_rts_11`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_cmpi_bne_move_cmp_ble_addi_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `check_and_increment_counter`: Checks if a global flag at offset 3F0A is zero; if not, branches away.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `iterate_table_entries_by_index`: Calls another routine, then loops from zero up to a global count, using each iteration index to look up a chained value from a table at fixed offsets and compute a base address by shifting left by 6 bits before calling a processing routine.
- `frag_cmpi_bne_bsr_rts`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then calls another routine, then compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `frag_move_sub_lsl_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address (2 times in a row), then copies the memory at an offset from a5 to d0, then subtracts d0 from a fixed memory address, then copies the memory at an offset from a5 to d1, then shifts d1 left by 1, then copies d1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `update_state_progression`: Updates several global state variables based on the relationship between a counter and a threshold value.
- `compute_clamped_difference_and_product`: Zeroes a 32-bit global at offset 5728, then reads a signed word from global offset 5714 and adds the signed word at offset 14 of the structure in a5; if the sum is non-negative and below 200 it stores the addend into a global at offset 5726 and zeroes offset 5724, otherwise it computes an absolute difference, multiplies it by the word at offset 12 of the structure, and stores the product into the 32-bit global.
- `frag_move_lsl_movea_cmpi_beq_adda_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 2, then copies an address to a4, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then copies an address to a4, then adds an indexed entry from a4 to a4, then copies a4 to a fixed memory address, then returns.
- `initialize_game_parameters_and_flags`: Copies a global value from offset 10BE into offset 572E, stores a constant pointer to address 64E90 into offset 5732, then calls three sub-routines in sequence; finally it reads a 16-bit global at offset 5712, adds 128, masks the low 4 bits, writes the result to global offset 571C, and calls one more routine.
- `fill_memory_blocks`: Iterates through a memory buffer and writes the value two into specific offsets based on comparisons with a length value.
- `advance_pointer_and_accumulate_size`: Reads a signed word from a global variable at offset 22290; if it is not positive, substitutes zero, then shifts the value right by four bits to compute a half-size, advances the pointer in a1 by that amount, and adds twice that amount to two separate global accumulators at offsets 22326 and 22330 before returning.
- `accumulate_clamped_table_value`: Reads a signed word from a global variable at offset 22292; if it is not positive, substitutes zero, then uses that value as an index into a table of longs to look up a value, clamps it to a maximum of 32000, and adds the result to two separate global accumulators at offsets 22326 and 22330 before returning.
- `blit_shifted_bitmask_planes`: Reads packed 16-bit bitmask words from a source table pointed to by a global pointer, shifts each word right by a variable shift amount stored in another global, then combines the shifted words with AND/OR operations into four destination bitplane buffers spaced 32768 bytes apart.
- `populate_sorted_table_from_entries`: Loops up to 35 times over a table of 64-byte records starting at address 66DD0, checking if the byte at offset 6 equals 1; for each matching record it calls another routine to insert the entry into a sorted structure, increments a match counter at offset 596C, advances through the table by 64 bytes per iteration, and stops after 35 iterations.
- `insert_value_into_sorted_table`: Computes a target value from the structure in a0 by summing words at offsets 4 and 14, then overrides it to zero or 1000 based on a byte flag at offset 23.
- `frag_bsr_rts_5`: Short code fragment that calls another routine (5 times in a row), then returns.
- `frag_movea_move_cmpa_blt_rts`: Short code fragment that copies an address to a0, then copies 0 to the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then returns.
- `frag_movea_move_cmpa_blt_rts_2`: Short code fragment that copies an address to a0, then copies 0 to the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then returns.
- `clear_global_block_conditionally`: Checks whether a global variable equals 5; if not, it zeroes a block of 16 consecutive longwords (64 bytes) starting at a fixed global address.
- `clear_global_word_table`: Zeroes a contiguous block of 12 longwords (48 bytes) starting at a fixed global address by writing zero to each offset from 0 through 44 in steps of 4, then returns.
- `frag_movea_move_dbra_rts_3`: Short code fragment that copies an address to a0, then copies 223 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_4`: Short code fragment that copies 27582 to a0, then copies 15 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies 23744 to a0, then copies 0 to the memory at a0 (advancing a0) (3 times in a row), then returns.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `set_flag_and_call_subroutines`: Stores 1 into a global word variable, then sequentially calls ten subroutines for game state initialization, data decompression, entity loading, and sprite table population before returning.
- `frag_movea_move_lsl_rts`: Short code fragment that copies 27856 to a0, then copies a fixed memory address to d0, then shifts d0 left by 1, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `frag_movea_move_lsl_rts_2`: Short code fragment that copies 27856 to a0, then copies a fixed memory address to d0, then shifts d0 left by 1, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `frag_ori`: Short code fragment that merges 2 into d2 (5 times in a row).
- `initialize_game_state_variables`: Writes initial values to approximately 48 scattered global word variables, setting most to zero but also assigning specific constants such as 1, 4, 8, 10, 20, 150, and 95 to particular addresses.
- `decompress_data_to_buffer`: Loads a table index from a global variable, uses it to look up a source pointer and length from two separate tables indexed by that value, then calls a decompression routine to expand compressed data into a destination buffer at a fixed address.
- `or_immediate_data_sequence`: Performs a sequence of OR immediate operations on registers d0, d4, and d5 with various byte constants, along with one no-op OR of word zero to d0 and one move of a0 into d5.
- `copy_five_entries_and_sort_them`: When a global state variable equals 6, copies five 8-byte entries from a source table at address 66DD0 into a destination table at 5D3C, taking the key from offset 48 of each source record and reading an index word from a separate pointer array.
- `build_selection_table_and_sort`: When a global state variable is between 1 and 3 inclusive, selects one of three source pointer arrays based on that value, then loops four times copying entries from records at 66E10 into a table at 5D3C. Each entry stores the word at offset 48 of the source record as its key, sets a flag field to 1, and reads an index from the selected array.
- `sort_table_entries_by_key`: Performs three passes over five 8-byte entries in a table, comparing the signed 16-bit value at offset 4 against the signed 16-bit value at offset 12 of each entry; when the value at offset 4 is less than the value at offset 12, the full 8-byte entry pair is swapped by temporarily storing one through a scratch buffer.
- `initialize_ship_placement`: If a global flag equals one, clears a 32-entry table of 16-bit values at a fixed address, then loops up to five times: reads input via another routine to find an unoccupied slot in the table, reads a second input value masked to two bits (rejecting already-used slots), and populates a 64-byte structure starting at a fixed address with default fields and data copied from the selected table entry.
- `load_entity_data_from_table`: Reads a global index, looks up a pointer from a table of word-sized entries, then iterates over an array of 64-byte entity slots starting at a fixed address; for each slot whose active flag at offset 6 is zero, it copies six words and two bytes from the source entry into the slot fields at offsets 0, 2, 4, 6, 8, 12, 14, and 16, sets both flag bytes to 1, and advances.
- `populate_sprite_table_from_global`: Depending on whether a global mode variable equals 1 or 3, iterates over a table of 64-byte sprite entries starting at a fixed address.
- `process_sprite_queue_entries`: Reads a count from a global variable and iterates over a table of pointers, processing each entry by calling another routine to find a free sprite slot.
- `set_hardware_registers_and_spawn_entry`: Sets bits on several hardware registers via OR immediate operations using pointers in a0, a1, and other registers.
- `find_free_sprite_and_initialize`: Searches through up to 34 entries of a sprite pool for the first inactive slot (byte at offset 6 not equal to 1).
- `iterate_entity_table_dispatching`: Loops over a table of 64-byte entries starting at a fixed address, stepping by 64 up to offset 2304.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_lsl_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 28754 to a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `update_entity_frame_and_dispatch`: Sets word at offset 4 of the structure in a2 to 150, adds an index derived from the low nibble of offset 54 times 4 to it, then branches on whether offset 50 is below 2340 or not.
- `manage_audio_playback_countdown`: Clears a counter at offset 24 of the structure in a2 and a global flag, then checks a global mode variable.
- `advance_entity_through_waypoint_2`: Reads a value at offset 32 of the structure in a2, subtracts 10, then compares it against a word from a table indexed by the counter at offset 1C; if the result is less than the table entry it increments the counter, otherwise if the countdown at offset 1A is positive it sets the word at offset 2E to 14 and returns.
- `update_entity_animation_frame_state`: Checks that a global mode variable equals 1, then branches through several conditions on fields at offsets 46, 26, and 10 of the structure in a2.
- `update_entity_scroll_and_state`: Calls another routine, then if a counter at offset 26 is at least 1, sets fields at offsets 8 and 50, reads a global scroll value shifted right by 4 into offset 10, increments two global counters, adjusts a remaining distance, and conditionally calls further routines to change the entity state flag at offset 52.
- `dispatch_entity_state_by_level`: Checks a global level variable against thresholds 7, 10, 13, and 16 to branch into different code fragments that each set the frame word at offset 0 of the structure in a2 and modify fields such as offsets 2, 4, and 26.
- `frag_move_lsr_add_andi_addi_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then copies a fixed memory address to d0, then shifts d0 right by 4, then adds d0 to d1, then masks d1 with 7, then adds 78 to d1, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_rts_12`: Short code fragment that copies 31 to the memory at an offset from a2, then copies 14 to the memory at an offset from a2, then copies 56 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then copies 32 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_move_jsr_rts`: Short code fragment that copies 35 to the memory at an offset from a2, then copies 14 to the memory at an offset from a2, then copies 56 to the memory at an offset from a2, then copies 0 to d0, then calls another routine, then returns.
- `frag_move_subi_addi_rts`: Short code fragment that copies 36 to the memory at an offset from a2, then subtracts 2 from the memory at an offset from a2, then adds 6 to the memory at an offset from a2, then returns.
- `frag_move_subi_addi_rts_2`: Short code fragment that copies 37 to the memory at an offset from a2, then subtracts 0 from the memory at an offset from a2, then adds 10 to the memory at an offset from a2, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies 38 to the memory at an offset from a2, then adds 6 to the memory at an offset from a2, then copies 1 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_ble_subi_rts`: Short code fragment that copies 39 to the memory at an offset from a2, then compares the memory at an offset from a2 with 164, then branches if the comparison was less or equal, then subtracts 4 from the memory at an offset from a2, then returns.
- `frag_move_cmpi_ble_subi_rts_2`: Short code fragment that copies 1 to the memory at an offset from a2 (2 times in a row), then compares the memory at an offset from a2 with 0, then branches if the comparison was less or equal, then subtracts 1 from the memory at an offset from a2, then returns.
- `initialize_entity_position_by_level`: Clears a byte at offset 20 of the structure in a2, calls another routine to update state flags, and if a result flag equals 1 sets a countdown at offset 26 to 4, initializes the entity slot, and plays audio channel 1.
- `adjust_entity_position_and_check_state`: Subtracts a global word from offset 2 of the structure in a2, stores 156 into offset 4, calls another routine, then compares offset 50 against 140.
- `frag_move_cmpi_bgt_rts`: Short code fragment that copies 0 to a fixed memory address, then compares the memory at an offset from a2 with 0, then branches if the comparison was greater, then copies 1 to the memory at an offset from a2 (2 times in a row), then returns.
- `update_entity_frame_with_counters`: Checks that a global mode variable equals 1, then tests fields at offsets 46 and 10 of the structure in a2.
- `frag_addi_move_cmpi_blt_rts`: Short code fragment that adds 1 to the memory at an offset from a2, then copies 28 to the memory at an offset from a2, then compares the memory at an offset from a2 with 5, then branches if the comparison was less, then copies 29 to the memory at an offset from a2, then returns.
- `frag_move_addi_lsr_cmpi_blt_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to a fixed memory address, then shifts d0 right by 1, then adds 65 to d0, then copies d0 to the memory at an offset from a2, then compares the memory at an offset from a2 with 70, then branches if the comparison was less, then copies 69 to the memory at an offset from a2, then returns.
- `frag_move_rts_13`: Short code fragment that copies 64 to the memory at an offset from a2, then returns.
- `process_entity_frame_and_speed`: Checks a global mode flag; if below 2 it sets a frame base value of 124 at offset 4 of the structure in a2 and adds an offset derived from the low nibble of the word at offset 54 shifted left by 3 bits, then compares the word at offset 50 against 1168 and branches to different processing paths based on that threshold.
- `dispatch_entity_state_by_level_2`: Compares a global level variable against thresholds 7, 10, 13, and 16 to branch into different code fragments that each set the frame word at offset 0 of the structure in a2, optionally adjusting offsets 2 and 4.
- `frag_move_cmpi_bge_rts_2`: Short code fragment that copies 15 to the memory at an offset from a2, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 35 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_bge_addi_rts`: Short code fragment that copies 16 to the memory at an offset from a2, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 36 to the memory at an offset from a2, then adds 6 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_bge_addi_rts_2`: Short code fragment that copies 17 to the memory at an offset from a2, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 37 to the memory at an offset from a2, then adds 1 to the memory at an offset from a2, then adds 10 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_bge_addi_rts_3`: Short code fragment that copies 18 to the memory at an offset from a2, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 38 to the memory at an offset from a2, then adds 4 to the memory at an offset from a2, then adds 6 to the memory at an offset from a2, then copies 1 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_bge_rts_3`: Short code fragment that copies 19 to d0, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 39 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_cmpi_bge_rts`: Short code fragment that copies 11 to d0, then compares the memory at an offset from a2 with 2, then branches if the comparison was greater or equal, then copies 31 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_bsr_addi_rts`: Short code fragment that calls another routine, then adds 20 to the memory at an offset from a2, then returns.
- `match_entity_type_and_apply_effects`: Searches a table of five entries comparing a value at offset 48 of the structure in a2 against each entry's first word.
- `frag_move_movea_lsl_jsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies 28754 to a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `update_entity_animation_and_dispatch`: Sets a frame base value of 150 at offset 4 of the structure in a2, adds an offset from the low nibble of the word at offset 54 shifted left by 2 bits, calls two subroutines, then checks a global mode flag and if equal to 1 calls two more subroutines before returning.
- `advance_entity_through_waypoint_sequence`: Clears a counter at offset 24, then checks a countdown at offset 26.
- `read_hardware_registers_and_set_bits`: Reads a longword from an offset in a4 into d0, masks byte at another offset in a4 with value 108, reads a longword from a third offset into d1, sets a bit selected by d1 in a fourth offset of a4, subtracts 1292 from a word at a fifth offset, sets a bit selected by d2 in a sixth offset, adds a constant to a longword at a seventh offset, and sets a bit selected by d3 in an eighth offset.
- `frag_move_rts_14`: Short code fragment that copies 1 to the memory at an offset from a2, then returns.
- `process_entity_state_and_copy_counter`: Checks a global mode flag; if below 2 it sets a frame base of 124 at offset 4 of the structure in a2 and adds an offset from the low nibble of the word at offset 54 shifted left by 3 bits, then calls a subroutine, compares offset 50 against 1168, and if below that threshold checks another global flag to either call two subroutines or copy the value at offset 26 into offset 10.
- `frag_move_rts_15`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_bsr_rts_6`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2 (2 times in a row), then returns.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_rts_4`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `frag_bsr_move_lsr_andi_addi_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then copies a fixed memory address to d0, then shifts d0 right by 1, then masks d0 with 3, then copies d0 to the memory at an offset from a2, then adds 47 to the memory at an offset from a2, then returns.
- `frag_move_rts_16`: Short code fragment that copies 1 to the memory at an offset from a2, then copies 2 to the memory at an offset from a2, then returns.
- `initialize_entity_and_advance_counter`: Sets bytes at offsets 7 and 18 of the structure in a2 to 1 and writes 18 to offset 0.
- `frag_cmpi_ble_move_addi_jsr_rts`: Short code fragment that compares the memory at an offset from a2 with 0, then branches if the comparison was less or equal, then copies 1 to the memory at an offset from a2, then adds 1 to a fixed memory address, then copies 2 to d0, then calls another routine, then returns.
- `frag_move_cmpi_bgt_rts_2`: Short code fragment that copies 1 to the memory at an offset from a2 (3 times in a row), then compares the memory at an offset from a2 with 0, then branches if the comparison was greater, then returns.
- `advance_entity_frame_with_clamp`: Clears the byte at offset 20 of the structure in a2, increments the word at offset 26, then computes a frame value as 33 plus the result of shifting offset 26 right by 3 and stores it at offset 0.
- `frag_bsr_cmpi_bgt_move_rts`: Short code fragment that calls another routine, then compares the memory at an offset from a2 with 0, then branches if the comparison was greater, then copies 36 to the memory at an offset from a2 (2 times in a row), then copies 1 to the memory at an offset from a2, then returns.
- `initialize_entity_slot_from_globals`: Loads a fixed address into a0, checks that the word at offset 16 equals 11 and the word at offset 26 equals 0.
- `frag_adda_cmpa_blt_rts`: Short code fragment that adds 64 to a0, then compares a0 with an address, then branches if the comparison was less, then returns.
- `frag_move_cmpi_bgt_rts_3`: Short code fragment that copies 1 to the memory at an offset from a2, then copies 2 to the memory at an offset from a2, then copies 1 to the memory at an offset from a2, then compares a fixed memory address with 9, then branches if the comparison was greater, then copies 130 to the memory at an offset from a2, then copies 170 to the memory at an offset from a2, then returns.
- `initialize_entity_fields_and_set_position`: Stores 23 at offset 0 and 18 at offset 14 of the structure in a2, clears the byte at offset 20, calls a subroutine, then conditionally overwrites offset 0 with 25 or 26 and sets offset 14 to 1 based on two global comparisons; finally copies a global value into another global after adding 170 to it.
- `frag_move_bsr_rts_3`: Short code fragment that copies 2 to the memory at an offset from a2, then copies 1 to the memory at an offset from a2, then calls another routine, then returns.
- `frag_bsr_rts_7`: Short code fragment that calls another routine, then returns.
- `compute_entity_frame_with_animation`: Clears the byte at offset 20 of the structure in a2 and writes 37 to offset 0, then checks a global variable for equality with 1.
- `frag_movea_move_cmpi_blt_bsr_rts`: Short code fragment that copies an address to a0, then copies 1 to the memory at an offset from a0, then compares a fixed memory address with 10, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_bsr_rts_8`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_rts_5`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a2, then returns.
- `adjust_frame_from_input_ranges`: Calls another routine to read input, then reads a global result word and branches on its value.
- `frag_jsr_move_cmpi_blt_ble_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with 20, then branches if the comparison was less, then compares d0 with 29, then branches if the comparison was less or equal, then compares d0 with 39, then branches if the comparison was less or equal, then returns.
- `frag_move_cmp_bge_addi_bra`: Short code fragment that copies the memory at an offset from a2 to d0, then compares d0 with 12, then branches if the comparison was greater or equal, then adds 1 to the memory at an offset from a2, then jumps to another point in the code.
- `decrement_frame_and_dispatch_state`: Reads the frame word at offset 10 of the structure in a2; if greater than 8 it subtracts 1, otherwise if positive it subtracts 1 and calls two other routines.
- `frag_move_cmpi_bge_bsr_rts`: Short code fragment that copies 0 to the memory at an offset from a2, then compares the memory at an offset from a2 with 1, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a2, then calls another routine (2 times in a row), then returns.
- `allocate_entry_in_free_slot_table`: Sets the word at offset 52 of the structure in a2 to 1, then scans forward from a fixed global address in steps of 8 bytes looking for a zero longword.
- `compute_speed_multiplier_and_adjust`: Reads a global word, shifts it right by 1 and clamps it between 2 and 4, uses that value to compute a power-of-two multiplier stored in two globals, then if a countdown global is positive decrements it by 4 and subtracts the multiplier from offset 4 of the structure in a2.
- `increment_counter_and_clamp_value`: Increments a global word counter, adds the value in d2 to a word at offset 4 of the structure in a2, and clamps it to 170 if it exceeds that threshold.
- `initialize_entity_scroll_offset`: Sets low bits of registers d1 through d5 using OR immediate operations with constants 5, 4, 3, 2, and 1.
- `frag_cmpi_beq_move_sub_rts`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was zero, then copies a fixed memory address to d0, then subtracts d0 from the memory at an offset from a2, then returns.
- `update_entity_vertical_offset`: Compares a global word against 1 and branches if equal, then checks byte at offset 22 of the structure in a2 for equality with 1 and branches if so.
- `adjust_entity_position_toward_target`: If the byte at offset 22 of the structure in a2 is not 1, it adds a global word to the value at offset 42, then subtracts half of that result from the word at offset 44 and stores the difference into offset 2.
- `adjust_position_with_speed_offset`: Checks whether the byte at offset 22 of the structure in a2 equals 1 and returns immediately if so.
- `frag_bsr_move_rts_6`: Short code fragment that calls another routine, then copies a fixed memory address to the memory at an offset from a2, then calls another routine, then returns.
- `frag_move_cmp_blt_sub_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then copies the memory at an offset from a2 to d2, then compares d1 with the memory at an offset from a2, then branches if the comparison was less, then copies the memory at an offset from a2 to d3, then subtracts d3 from d1, then copies d1 to a fixed memory address, then copies 6 to a fixed memory address, then jumps to another point in the code.
- `compute_alignment_and_direction_flag_2`: Subtracts d1 from the word at offset 34 of a2 and stores the result in a global variable, then writes the constant 2 to an adjacent global.
- `compute_alignment_and_direction_flag`: Subtracts d2 from the word at offset 36 of a2, stores the result into a global variable along with the constant 4 into an adjacent global, then masks two globals to clear their low 2 bits and sums them.
- `frag_sub_cmpi_blt_move_rts`: Short code fragment that subtracts d1 from d2, then compares d2 with 6, then branches if the comparison was less, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_move_beq_cmpi_bne_rts`: Short code fragment that copies a fixed memory address to d1, then branches if the last result was zero, then copies 3 to d1, then compares a fixed memory address with 6, then branches if the last result was not zero, then copies 5 to d1, then copies d1 to a fixed memory address, then returns.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1 to d1, then compares a fixed memory address with 6, then branches if the last result was not zero, then copies 7 to d1, then jumps to another point in the code.
- `frag_move_rts_17`: Short code fragment that copies 0 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2 (2 times in a row), then returns.
- `clear_memory_block_2`: Sets sixteen consecutive longwords in a memory block to zero.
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
- `render_bitplane_layer_with_scroll`: Checks that a global flag equals one, then sets up source, control, and destination pointers using a scroll offset from a global variable masked to five bits.
- `frag_movea_move_adda_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d0, then copies 2 to the memory at an offset from a0 (2 times in a row), then adds 20 to a0, then loops back while counting down d0, then returns.
- `blit_bitplane_rows_variable_height`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 to compute a source offset into the table in a0, and adds d6 to the destination pointer in a1.
- `blit_bitplane_rows_fixed_height`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 for the source offset in a0, and subtracts 1280 from d6 before adding it to the destination pointer in a1.
- `blit_bitplane_rows_with_table_lookup`: Reads a byte from a2, masks it to 4 bits, and multiplies by 1280 for the source offset.
- `copy_bitplane_rows_with_offset`: Reads a byte from a2, masks it to 4 bits, multiplies by 1280 to compute a source offset into the bitplane data in a0, adjusts the pointer using a table lookup indexed by d7, then uses nested loops calling another routine four times per row for a number of rows read from a global table indexed by d7.
- `update_bpic_bitplane_masks`: When d5 is less than 7680, ORs four consecutive words from the source table in a3 into d3, inverts d3, and uses it to mask and merge new word values into four bitplanes at offsets 0, 32768, 65536, and 98304 bytes from a4; otherwise it skips the update and advances both pointers before returning.
- `load_entity_display_parameters`: Uses a global index to look up an entry in a table at offset 5D3C, then copies four longwords from a source table into consecutive offsets of a structure pointed to by a1, calls a text-drawing routine with the looked-up value as a parameter, and calls two additional subroutines for further display setup.
- `copy_single_entry_from_table`: Reads a word index from a global variable, uses it to look up an entry in a table scaled by 8 then by 16 into a second table, and copies four longwords from that entry into a destination structure.
- `copy_five_entries_from_table`: Calls another routine once, then loops five times (counter 0 to 4).
- `frag_bsr_rts_9`: Short code fragment that calls another routine (7 times in a row), then returns.
- `frag_movea_move_jsr_rts`: Short code fragment that copies 71458 to a1, then copies a fixed memory address to d7, then copies 2 to d6, then calls another routine, then returns.
- `frag_movea_move_jsr_rts_2`: Short code fragment that copies 37552 to a0, then copies 37374 to a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then calls another routine, then returns.
- `frag_movea_move_lsl_adda_jsr_rts`: Short code fragment that copies 37408 to a0, then copies 37334 to a1, then copies a fixed memory address to d0, then shifts d0 left by 4, then adds d0 to a0, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then calls another routine, then returns.
- `copy_next_entry_from_table`: Reads a global counter, increments it by one, scales it by 16, and uses the result as an offset into a table.
- `decrement_counter_and_call_entries`: Checks whether a global counter is greater than zero; if so it decrements it and selects an offset from a pointer array indexed by one global value, otherwise it uses a different index from another global.
- `frag_movea_move_lsl_adda_jsr_rts_2`: Short code fragment that copies 34990 to a1, then copies a fixed memory address to d0, then shifts d0 left by 2, then adds d0 to a1, then calls another routine, then returns.
- `process_six_data_entries`: Loads six successive addresses from a data table into a1 and calls another routine for each one, processing them sequentially before returning.
- `frag_move_movea_adda_jsr_rts`: Short code fragment that copies the memory at a1 to d0, then copies 54324 to a1, then adds d0 to a1, then calls another routine, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `frag_movea_move_jsr_rts_3`: Short code fragment that copies 42506 to a1, then copies 11 to d7, then calls another routine, then returns.
- `frag_movea_move_jsr_rts_4`: Short code fragment that copies an address to a1, then copies 0 to d7, then calls another routine, then returns.
- `run_energy_game_frame`: Calls a setup routine with a data pointer, initializes d7 to zero and calls a display routine with a buffer in a1, then invokes three further subroutines in sequence; afterwards it loads another address into a3 for the setup routine, calls one more subroutine, and restores the original data pointer before returning.
- `run_game_over_sequence`: Calls a setup routine with a data pointer, then indexes into a table at offset 40 using index 5 shifted left by 3 to load a pointer and a word value, calls a copy routine with those values, initializes d7 to zero and calls a display routine, copies data from a fixed source address to chip RAM, and invokes several more subroutines before restoring the original data pointer and returning.
- `initialize_screen_and_wait_for_input`: Calls several initialization subroutines, sets three global variables to 7, 26, and 1, then enters a loop that repeatedly calls subroutines until a global variable at offset 2E10 reaches 1; it then resets two globals and enters a second similar wait loop before calling two final routines.
- `initialize_screen_layout_data`: Calls an external routine, then a local subroutine, copies two words from global source addresses into consecutive destination globals, calls another subroutine, loads a pointer from a global variable into a0 and calls through it.
- `initialize_screen_layout_offset_variant`: Calls an external routine, then a local subroutine, copies a word from a global source into a destination global and adds 12 to it, then copies another word from a different global source.
- `frag_movea_adda_move_rts`: Short code fragment that copies 37552 to a1, then copies 38946 to a0, then adds 8 to a0, then copies the memory at a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (3 times in a row), then returns.
- `fill_eight_byte_color_slots`: Loops eight times starting at offset 8 in a buffer, comparing a counter against a global index; when they match it writes a byte from another global variable plus 64 into the current slot, otherwise it skips the write, and increments both the pointer and counter each iteration.
- `fill_twelve_byte_color_slots`: Loops eight times starting at offset 20 in a buffer, comparing a counter initialized to 12 against a global index; when they match it writes a byte from another global variable plus 64 into the current slot, otherwise it skips the write, and increments both the pointer and counter each iteration.
- `build_string_with_space_fill`: Calls another routine on a source table at offset 8 of a global structure, then loops 20 times writing space characters (value 32) into a destination buffer at offset 8 of another global structure.
- `frag_movea_move_andi_lsl_jsr_rts_2`: Short code fragment that copies 16070 to a1, then copies a fixed memory address to d0, then masks d0 with 15, then shifts d0 left by 2, then copies an indexed entry from a1 to a0, then calls the routine whose address is in a0, then returns.
- `frag_cmpi_ble_subi_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_bne_ble_subi_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_18`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_cmp_ble_addi_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_bne_move_cmp_ble_addi_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `start_audio_channel_playback`: Selects one of four audio channels based on a 4-bit index into a sound descriptor table, checks whether that channel is already active via a per-channel flag, and if not, programs the corresponding Amiga Paula AUDxLCH, AUDxLEN, AUDxVOL, and AUDxPER registers with sample address, length (computed as half the byte-size difference), volume, and period values read from the descriptor entry.
- `apply_dma_interrupt_configurations`: Checks four consecutive global word variables for the value one and, when a match is found, writes a specific pair of values to the custom chip DMACON and INTENA registers to configure a particular DMA channel and interrupt.
- `store_byte_and_set_flags`: Stores the low byte of register d0 into memory at one byte before the address in a2, calls another routine, sets two separate global variables to one, then calls another routine again before returning.
- `frag_movea_move_jsr_bsr_rts`: Short code fragment that copies 29334 to a1, then copies 0 to d7, then calls another routine, then copies 1 to a fixed memory address (2 times in a row), then copies an address to a0, then calls another routine, then returns.
- `frag_cmpi_bne_move_movea_bsr_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies an address to a0, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then returns.
- `mt_init`: The routine walks a byte table and builds a pointer table for music samples, zeroing entries and linking them to a sample start table.
- `reset_hardware_registers`: Writes a sequence of values to several global variables that correspond to hardware control and volume registers.
- `update_audio_channel_positions`: Advances a global frame counter, selects one of four audio channels based on the counter modulo three, and writes a new high-byte position value from a lookup table into the corresponding channel's location-high register (AUD0LCH through AUD3LCH) after loading each channel's length.
- `process_display_list_command`: Reads a 4-byte command entry from a display list pointed to by a0 indexed by d1, decodes its type from the high nibbles of bytes zero and one, looks up matching parameters in a table via a3, computes a data pointer and length into the command structure at a6, then writes the resulting DMA length to the copper wait register at a fixed address and accumulates copper move values into a global bitmask.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_struct_command_handler`: Reads a command type from offset 2 of the structure in a6, masks it to twelve bits, and if nonzero dispatches through subcommands one through four and ten to modify fields at offsets sixteen and eighteen (scroll positions clamped between zero and sixty-four or wrapping around bounds of one-thirteen and eight hundred fifty-six) and copy results into offset six of the structure in a5.
- `dispatch_and_run_subsystems`: Saves all data and address registers, zeroes a global word at offset 20EA, then twice selects one of sixteen 16-byte entries from a table using the low nibble of d0 as an index and calls two subroutines for each selected entry.
- `initialize_and_loop_two_hundred_ninety`: Loads a table address into a3 and makes three subroutine calls, then clears several global variables including setting one to 8000 decimal.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `copy_data_block`: Decrements global counters and performs a nested loop to copy blocks of data from a source table to a destination memory location.
- `frag_move_bsr_rts_5`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine, then returns.
- `transfer_memory_blocks`: Copies data from a source table to a destination address using nested loops and specific stride increments.
- `frag_movea_move_jsr_rts_5`: Short code fragment that copies 92870 to a0, then copies an address to a1, then copies 6268 to d0, then calls another routine, then returns.

### Ancient Games.adf:Crystal

- `depack_packed_stream_backward`: Decodes a packed bitstream by reading control bits to distinguish literal bytes from back-reference runs, copying decoded bytes backwards into chip memory starting at address a fixed address.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Ancient Games.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_tilemap_and_bitplanes`: Reads port B of CIA-A to set bits, then loops through a global counter: copies a block of longwords from one memory region to another, shifts a table of 59 longs left by two bits each, and when the counter reaches zero resets it to eight.
- `reset_global_flag`: Checks if a specific bit is set in a global variable, performs a decrementing loop, and then clears that bit and sets the variable to a fixed value.
- `frag_movem_btst_beq_bsr_move_rte`: Short code fragment that saves registers on the stack, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then calls another routine (4 times in a row), then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `modify_global_variable_with_bounds`: If a global variable is zero, it adds 273 to a second global variable when that is zero, wrapping to 1 at 4095, and otherwise subtracts 273, resetting the first global to 200 and the second to zero at 273.
- `update_sprite_attribute_table`: Decrements a global variable and returns unless its low nibble equals 14; otherwise it copies two blocks of 32-bit words between tables, then loops over a 59-word table copying each word to the next, and finally shifts 1-bit-wide bitmap columns into a buffer by a bit offset computed from a global counter.
- `update_global_pointer_range`: Decrements a global variable and, if a certain bitmask condition is met, sets a global variable to a new pointer value and calculates two subsequent pointer offsets in a table.
- `copy_memory_block_3`: Decrements a global byte counter and, if it reaches zero, reloads it with 100 and swaps two pointers in a circular linked list.
- `initialize_memory_range`: Fills a range of memory starting at a fixed address with zeros using a loop, and writes several constant values to a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_bsr_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_rts_11`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_move_cmpi_bne_rts_3`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_cmpi_bne_rts_4`: Short code fragment that copies 0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `check_and_increment_frame_counter`: Clears a global flag word at an absolute address, then compares it with 1; since it was just cleared the branch is not taken and the routine returns.
- `frag_move_rts_21`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_22`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `frag_cmpi_beq_bsr_bra_2`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_rts_12`: Short code fragment that calls another routine (2 times in a row), then returns.
- `initialize_color_palette_tables`: Saves all registers, then runs a nested loop: an outer loop of 7 iterations calls three subroutines each time, and an inner loop of 16 iterations loads a palette table into a4 and calls two more subroutines per entry before decrementing the inner counter.
- `frag_bsr_rts_13`: Short code fragment that calls another routine (3 times in a row), then returns.
- `update_three_color_channel_values`: Calls another routine three times in sequence, each time with a different bit-shift amount (0, 4, and 8) applied to one of three consecutive global word variables, storing the returned result back into each variable.
- `compare_nibble_against_threshold`: Doubles the index in d6 to form a word offset, reads a 16-bit value from a table indexed by a3 plus that offset, shifts right by d4 bits, masks with 15 to extract a nibble, and compares it against d1.
- `unpack_nibbles_from_word`: Reads a 16-bit word from an absolute address and splits it into three separate nibbles: the low 4 bits are masked and stored to one global variable, bits 4-7 are masked and shifted right by 4 into a second variable, and bits 8-11 are masked and shifted right by 8 into a third variable.
- `repack_nibbles_into_word_and_store`: Reads three global nibble variables, combines them into a single word by shifting the second left by 4 bits and the third left by 8 bits and adding all together, then stores the result as a word into a table indexed by twice the value of d5 using address register a4 as the base.
- `frag_move_lsl_rts`: Short code fragment that copies a fixed memory address to d5, then shifts d5 left by 1, then copies an indexed entry from a4 to a fixed memory address, then returns.
- `write_color_registers_from_palette`: Calls another routine, then loops 16 times reading words from a local palette table pointed to by a0.
- `frag_move_dbra_rts_4`: Short code fragment that copies 10000 to d1, then copies 1 to d2, then loops back while counting down d2, then loops back while counting down d1, then returns.
- `frag_move_bra_9`: Short code fragment that copies 6 to d2, then jumps to another point in the code.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d2, then returns.
- `frag_move_bsr_dbra_rts_3`: Short code fragment that copies 10 to d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 15000 to d1, then pauses for one no-operation step (2 times in a row), then loops back while counting down d1, then returns.
- `frag_bsr_rts_10`: Short code fragment that calls another routine (2 times in a row), then returns.
- `clear_cia_bits_check_custom`: Clears bit 7 and bit 6 of a global byte in the CIA chip area, then tests bits 7 and 6 of another global byte in the custom chip area; if either test bit is clear it branches away, otherwise it returns.
- `frag_move_rts_19`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_andi_lsr_add_lea_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 771, then copies d0 to d1, then shifts d1 right by 6, then adds d1 to d0, then masks d0 with 15, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `clear_cia_bits_check_and_reset`: Clears bits 7 and 6 of a register in the CIA at base address a fixed address, then tests bits 7 and 6 of a register in the other CIA at base address a fixed address; if both are set it stores zero into a global word variable before returning, otherwise it returns without writing.
- `frag_move_rts_20`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `poll_global_flag_until_match`: Calls another routine, then compares a global word with 0 and branches back if not zero; repeats the call-and-compare pattern first against value 1, then against value 0 again, before returning.
- `shift_global_flag_2`: Reads a global variable, masks certain bits, and conditionally sets a high bit based on the parity of certain bits, then shifts the value right and stores it back to the global variable.
- `frag_movem_bsr_andi_move_bra`: Short code fragment that saves registers on the stack, then calls frag_bsr_andi_cmpi_bgt_move_movem_rts, then masks d0 with 127, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_andi_cmpi_bgt_move_movem_rts`: Short code fragment that calls another routine, then masks d0 with 127, then compares d0 with 99, then branches if the comparison was greater, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `increment_wrapping_counter_array`: Pushes byte value 49 onto the stack via a1, then increments six consecutive global counter words.
- `frag_move_cmpi_bne_bsr_bra_2`: Short code fragment that copies 32 to d4, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 32 to d3, then calls another routine, then jumps to another point in the code.
- `convert_number_to_ascii_digits`: Loops from index d6 down to 0, repeatedly dividing the low 16 bits of d7 by 10 and converting each remainder to an ASCII digit by adding 30.
- `frag_move_cmpi_beq_bra_3`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bsr_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 0 to d3, then calls another routine, then copies 1 to d5, then copies 48 to d4, then jumps to another point in the code.
- `format_single_digit_and_process`: Sets d4 to a space character (32) and d5 to 1, then divides the low word of d7 by 10.
- `format_negative_string_2`: Formats a numeric value into a string buffer, prepending a minus sign character and setting specific values at the start of the buffer.
- `format_signed_value_and_process_records`: Converts the signed 32-bit value in d7 to decimal ASCII digits in a buffer at a1.
- `frag_move_cmpi_beq_bra_4`: Short code fragment that copies d4 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 32 to d0, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra_5`: Short code fragment that copies 32 to d0, then compares d5 with 0, then branches if the last result was zero, then copies 48 to d0, then jumps to another point in the code.
- `select_index_and_store_byte_2`: Compares a value against four thresholds in a global table to select an index and stores a byte at an offset from a pointer.
- `write_byte_via_indexed_pointer_2`: A routine selects an index 0-4 by comparing a value in a register against four thresholds stored in a global variable and stores a byte from a register through an indexed pointer.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `parse_and_process_data_records`: Saves all data and address registers, then reads four words from the input pointer in a1 into global variables at offsets 7CC, 7CE, 7D0, and a temporary register.
- `frag_suba_movem_rts`: Short code fragment that subtracts 8 from a1, then restores saved registers from the stack, then returns.
- `calculate_scaled_offset_2`: Computes a new value by multiplying a global variable by a constant and adding a bit-manipulated value, then stores a bit-shifted result in a global variable.
- `process_conditional_pointer_2`: Checks a value at an offset from a global pointer and, if non-zero, performs a series of operations including a bitwise merge.
- `merge_byte_masks_into_bitplanes`: Loops 8 times, reading four bytes from the source in a3, ORing them together and negating to form a mask.
- `merge_byte_masks_into_planes`: Loops d5 times, reading four bytes from the source at a3, ORing them together and negating to form a mask.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bclr_addi_bra`: Short code fragment that clears bit 2 of the memory at an offset from a0, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `allocate_io_request_and_scatter_data`: Allocates an IORequest of 34 bytes via CreatePool, initializes its fields (type 4 at offset 8, command byte from d0 at offset 9, source pointer at offset 10, reply port at offset 16), and adds it to a device; on failure falls back to allocating a smaller 48-byte message structure.
- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `scatter_data_and_compute_checksum`: Contains two code paths: one computes a CRC-like checksum by rotating through bits of a long word loaded from a pointer, XOR-ing with an accumulator and shifting into a result register over a counted loop.
- `frag_movea_move_bra_4`: Short code fragment that copies a1 to a3, then copies a2 to a4, then copies 1 to d4, then jumps to another point in the code.
- `interleave_word_data_blocks`: Copies 16-bit words from a source buffer in a1 into four interleaved destination regions at offsets 0, 32768, 65536, and 98304 from a2, repeating for 4 groups with the source advancing by 640 bytes and the destination by 160 each iteration.
- `frag_movea_move_bra_3`: Short code fragment that copies a1 to a5, then copies a2 to a4, then copies a3 to a6, then copies 1 to d4, then jumps to another point in the code.
- `scatter_data_and_fill_values_2`: Loops four times, first filling four word positions in a third buffer pointed to by a3 with the value from d2 at offsets 0, 40, 80, and 120.
- `frag_movea_move_dbra_rts_5`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 2 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_6`: Short code fragment that copies an address to a0, then copies 279 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `composite_bitplanes_shift_mask_4`: For each iteration of a loop controlled by a counter, reads four 16-bit words from the source pointed to by a0, ORs them together and shifts right by a sub-word bit offset masked to 6 bits, then writes the resulting mask into four destination planes spaced at fixed byte intervals using AND-NOT for clearing and OR for setting.
- `frag_cmpi_bne_btst_beq_bra_2`: Short code fragment that compares d6 with 0, then branches if the last result was not zero, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `composite_bitplanes_shift_mask`: For each iteration of a loop controlled by d6, reads four 16-bit words from the source pointed to by a0, ORs them together and shifts right by a variable amount in d5 to produce a mask, then ANDs that mask into four destination planes at offsets 0, 8000, 16000 and 24000 from a1.
- `composite_bitplanes_shift_mask_2`: For each iteration of a loop controlled by d6, reads four 16-bit words from the source pointed to by a0, ORs them together and shifts right by d5 bits to produce a mask; clears destination bits at offsets 2, 32770, 65538 and 98306 from a1 using the inverted mask, then ORs each of the four individual source words (shifted by d5) into the corresponding destination offset.
- `composite_bitplanes_shift_mask_3`: For each iteration of a loop controlled by d6, reads four 16-bit words from the source pointed to by a0, ORs them together and shifts right by the bit count in d5 to produce a mask.
- `check_scroll_boundary_counters`: Clears two global counters at offsets 0 and 4, copies the value from offset 2 into the counter at offset 4, then decrements it by one.
- `tiny_adda_rts_2`: Small routine of 2 instructions that adds 4 to a7, then returns.
- `update_scroll_boundary_counters`: Sets bit 0 of a global flag, then computes an offset from a global row count shifted left by four and adds it to d0.
- `adjust_second_scroll_counters`: Sets bit 1 of a global flag, then loads a global value into d0 and compares it against a global limit.
- `validate_scroll_offset_bounds`: Clears a global variable at offset 0, copies a value from offset 2 into the variable at offset 4, then compares a global position against a lower limit and branches if below.
- `recompute_scroll_offset_remainder`: Adds a global value to d0 and compares against another global limit.
- `frag_move_cmp_bge_sub_bra_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `copy_memory_block_2`: Copies data from a source table to a destination address using nested loops and word-sized transfers.
- `blend_words_with_bitmask_planes`: Computes a destination address from a global pointer plus scaled offsets and a source address from a table indexed by a global variable.
- `merge_bitplane_masks_into_buffer`: Computes source and destination pointers from several global index variables and a fixed base address.
- `frag_movea_lsl_move_rts_2`: Short code fragment that copies an address to a0, then shifts d0 left by 4, then copies an indexed entry from a0 to a fixed memory address (5 times in a row), then copies 0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bne_ble_subi_move_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_23`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_cmp_ble_addi_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `increment_counter_with_gates`: Checks a global flag variable and branches away if nonzero, then compares a counter against a limit in another global variable; if the counter is greater, it increments the limit by 1 and sets the flag to 1 before returning.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_audio_channel_init`: Takes a channel index in the low nibble of d0, multiplies it by 16 to index into a table at a fixed address, reads the 16-bit type field at offset 12 of the selected entry, and branches to one of four audio channel initialization subroutines based on whether the value is 1, 2, 3, or 4; if none match it returns without action.
- `initialize_audio_channel_zero`: Checks if a global flag equals 1 and returns if so.
- `initialize_audio_channel_one`: Checks if a global flag equals 1 and returns if so.
- `initialize_audio_channel_two`: Checks if a global flag equals 1 and returns if so.
- `initialize_audio_channel_three`: Checks if a global flag is greater than or equal to 1 and returns if so.
- `dispatch_audio_modes_and_reset`: Compares four consecutive global words starting at offset 5A2 against 1, branching to different handlers for each match that set custom chip audio and DMA control registers.
- `frag_move_bra_5`: Short code fragment that copies 32896 to a fixed memory address, then copies 33281 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 33024 to a fixed memory address, then copies 33282 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 33280 to a fixed memory address, then copies 33284 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 33792 to a fixed memory address, then copies 33288 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_18`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_19`: Empty routine: returns to the caller immediately without doing anything.

### Ancient Games.adf:Crystal#unpacked

- `tick_countdown_and_toggle_flag`: If a countdown word at a global address is nonzero, decrements it and returns.
- `process_frame_data_block`: An 81-instruction routine called during execution whose disassembly was not recovered; its purpose cannot be described from available data.
- `swap_two_pointers_and_store`: Decrements two byte variables by 16 each, then checks if the upper nibble of the first equals 240; if so it sets a flag byte to 1, swaps two long-word pointers in global variables, and stores the new pointer value plus offsets 5888 and 11776 into three word fields at offsets 14, 30, and 46 of a structure.
- `copy_word_rows_to_display_buffer`: Decrements a byte counter and returns if nonzero; otherwise reloads it with 100, swaps two long-word pointers in globals, then copies 20 consecutive 16-bit words from the source into a chip-memory display buffer at address an address, repeating for 22 rows with a 4-byte gap and skipping 4830 bytes between two blocks.
- `install_cop_and_switch_vectors`: Clears a block of chip memory starting at address sixty-five thousand five hundred thirty-six (about eight thousand nine hundred fifty-nine longwords), then writes a new coprocessor list pointer and triggers a coprocessor jump.
