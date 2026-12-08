# Game 6321 (Little Wizards v1.0 (1991)(Demonware)[h QTX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06321). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 36 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 127 of 127 named (0 author symbols), 127 of 127 described (16 by rule, 95 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 350 of 350 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 272930 bytes, 84 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4405 of 4406 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 314694 |
| code | 17288 |
| data | 370844 |
| padding | 10390 |
| unused | 187904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:type | 2 | 117 | 2 |
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:1 | 2 | 49 | 5 |
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:2 | 2 | 99 | 7 |
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:3 | 2 | 1038 | 28 |
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:bootblock | 1 | 10 | 1 |
| Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:lw (raw code file, load address unknown) | 1 | 3093 | 84 |

## Cases handled

- Little Wizards v1.0 (1991)(Demonware)[h QTX]/Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:lw: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 272930 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:1

- `frag_lea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a1 with a0, then branches if the last result was not zero, then jumps to another point in the code.
- `open_library_and_load_file`: Opens a library via an exec call, stores the handle, then on success builds a table of four entries with incrementing addresses.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `load_file_and_configure_ciab`: Opens the file df0:lw via a library call, reads its contents into memory at chip address dc000 with length 27800, then closes the file.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.

### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:2

- `setup_and_initialize_system`: Sets up system libraries, configures interrupt registers, and initializes various hardware components including display and input handling.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then copies an address to the memory at an offset from a5, then copies 38 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then returns.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero, then returns.
- `frag_lea_move_cmpa_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads the address of a location in the code into a2, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then compares a2 with a0, then branches if the last result was not zero, then returns.
- `frag_lea_move_bmi_addq_bra_movea_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then copies d0 to the memory at a1, then adds 4 to a1, then jumps to another point in the code, then copies a0 to a4, then returns.
- `process_input_buffer_entries`: Reads a 16-bit value from the buffer pointed to by a4, branching on sentinel values ffff (end) or fffe (restart).
- `open_and_load_animation_file`: Opens the file df0:anim via a library call, reads its contents into memory at chip address dc000 with length 20000, then closes the file.

### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:3

- `initialize_game_and_wait_input`: Opens dos.library, copies data tables into chip RAM at a fixed address and a fixed address, clears the global variable area and chip memory from a fixed address onward, initializes tile attribute rows with values 4 and 8192, sets the coprocessor to a table at a fixed address, then enters a vertical-blank-synchronized loop that waits for fire button press on port 1 before opening dos.library again.
- `increment_four_word_pairs`: Loops four times over a table starting at absolute address 7f8ce, reading a 32-bit value from each 8-byte entry, adding two to it, and writing the result back as two 16-bit halves with byte-swapping.
- `decrement_four_word_pairs`: Loops four times over a table starting at absolute address 7f8ce, reading a 32-bit value from each 8-byte entry, subtracting two from it, and writing the result back as two 16-bit halves with byte-swapping.
- `populate_coordinate_table_entries`: Reads a global word value, doubles it, adds chip base 40000 to form an initial address, then writes that address as two swapped 16-bit halves into four consecutive 8-byte entries starting at absolute address 7f8ce.
- `merge_two_word_tables_to_buffer`: Divides a global word value by ten to compute two indices, each multiplied by fourteen and added to base 7f170 to form source pointers.
- `combine_adjusted_index_with_base_table`: Reads a global word value and subtracts two, clamping to zero if negative.
- `merge_divmod_indices_into_buffer`: Divides a global word value by ten to compute two indices, each multiplied by fourteen and added to base 7f170 to form source pointers.
- `frag_lea_moveq_move_lsl_adda_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 left by 3, then adds d0 to a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 to the memory at an offset from a1, then returns.
- `adjust_and_validate_counter`: Adjusts a global variable by adding a constant, extracts the lower four bits, and validates that the result is neither zero nor greater than five.
- `open_and_process_files`: Opens and processes multiple files using library calls, stores file handles in a global variable, and performs conditional operations based on file read results.
- `clear_and_repack_word_grid`: Clears a block of 784 words starting at a global variable, then copies 560 words from a source table into a destination grid.
- `clear_table_and_copy_block`: Clears a byte table of 512 entries, then iterates over 100 rows of 4 elements each (stride 224 bytes) looking for an element whose low byte equals 9; when found it computes bitfield values and stores them into an entry in a separate data table.
- `find_target_positions`: Searches through four rows (stride 224 bytes) of a grid for an element equal to 16, storing the row index and a computed offset into two global variables.
- `scan_and_update_offsets`: Iterates 100 times over a grid, scanning each of four rows (stride 224 bytes) for the first non-zero element.
- `frag_clr_bsr_move_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then clears a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `process_grid_elements_and_decode_counters`: Saves two global coordinate words, opens and reads a file into a 1648-byte buffer, then iterates over a 7-by-100 grid of word entries indexed by two counters; each non-zero entry is classified by its low byte (values below 5, equal to 9, or equal to 18) to set a type and value pair in globals before calling a processing routine.
- `compute_grid_address_and_call`: Computes a memory address by loading a base pointer, adding a global word at offset 1002 doubled, then adding another global word at offset 1004 multiplied by 2400, and calls a setup routine with the resulting address in a2.
- `compute_grid_address_and_call_twice`: Computes a memory address using the same base pointer and global index scaling as R1 (word at offset 1002 doubled, word at offset 1004 multiplied by 2400), then calls two subroutines sequentially with the computed address in a2.
- `update_grid_tile_word`: If a global flag is nonzero it returns immediately; otherwise, if another global is zero, it calls a subroutine and computes two grid pointers indexed by doubled row and multiplied-by-2400 column offsets.
- `clear_two_memory_locations`: Swaps two index values between global variables, then uses each index (shifted left by 2) to look up a pointer from a table.
- `convert_bytes_and_copy_pairs`: Reads two global bytes at offsets 101A and 101B, adds 48 to each to produce ASCII values stored at offsets 1CDE and 1CDF, then computes source pointers into a table at 7F170 by multiplying each byte by 14, and calls a byte-pair copy routine with destination in a0 and sources in a1 and a3.
- `compute_word_and_copy_byte_pairs`: Reads two global bytes at offsets 101E and 101F, multiplies the first by 10, adds the second, stores the result as a word at offset 1674, then computes source pointers into a table at 7F170 by multiplying each byte by 14, and calls a byte-pair copy routine with destination in a0 and sources in a1 and a3.
- `compute_word_and_copy_byte_pairs_alt`: Reads two global bytes at offsets 1022 and 1023, multiplies the first by 10, adds the second, stores the result as a word at offset 1676, then computes source pointers into a table at 7F170 by multiplying each byte by 14, and calls a byte-pair copy routine with destination in a0 and sources in a1 and a3.
- `compute_scaled_word_and_copy_pairs`: Reads two global bytes at offsets 1026 and 1027, multiplies the first by 10, adds the second, then multiplies the sum by 15 and stores the result as a word at offset 1678, then computes source pointers into a table at 7F170 by multiplying each byte by 14, and calls a byte-pair copy routine with destination in a0 and sources in a1 and a3.
- `copy_byte_pairs`: Loops six times, copying one byte from the address in a3 and one byte from the address in a1 into consecutive positions at the destination in a0.
- `copy_word_pairs_offset`: Computes two source pointers into a table at offset 7f170 using a global index divided and multiplied by constants, then copies six word pairs to a destination derived from a2 plus an offset.
- `initialize_and_setup_structures`: Computes a source pointer from a global index multiplied by 80, then if bit 6 of a flag byte at offset 2 in the structure pointed to by a5 is clear, initializes several fields (offsets 64 through 102) with specific constants.
- `setup_and_initialize_structure`: Clears a word in a grid element computed from two global indices (one doubled, one multiplied by 224).

### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Little Wizards v1.0 (1991)(Demonware)[h QTX].adf:lw (raw code file, load address unknown)

- `clear_memory_to_chip_base`: Clears a memory region by writing zero bytes sequentially starting at a label-relative address in a0 and incrementing until the pointer reaches chip RAM base at a fixed address, then returns.
- `open_dos_library_init`: Opens dos.library via exec.OldOpenLibrary and stores the returned pointer into a global variable, returning early if the open fails.
- `wait_for_structure_value_stable`: Reads a 16-bit value through the pointer in a5 at offset 4, shifts it right by 8 bits and masks to obtain a 9-bit result, then loops re-reading that same field until two consecutive reads yield the identical masked value.
- `initialize_effect_data_2`: Initializes effect data structures by copying configuration values from multiple tables, setting up counters and flags, and performing arithmetic operations on game state variables.
- `initialize_effect_data`: Initializes effect data structures by copying configuration values from multiple tables, setting up counters and flags, and performing arithmetic calculations on width parameters before returning.
- `update_game_state`: Updates global variables based on input conditions and performs memory operations including copying and clearing data blocks, then returns zero or negative one depending on comparison results.
- `process_keyboard_input`: Reads and bit-reverses-inverts the CIAA serial register in a polling loop, then scans a two-byte-per-entry table for a matching key code to advance or decrement an index into parallel buffers, writing sentinel value 36 on backspace.
- `frag_move_lsl_addi_movea_lea_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 4, then adds 192 to d0, then copies a location in the code to a4, then loads the address of the memory at an offset from a4 into a4, then jumps to another point in the code.
- `configure_rendering_parameters_a`: Computes a bitfield value from a global variable shifted left by 4 plus 88, derives two pointers from it and from a base table.
- `frag_move_lsl_addi_movea_lea_bra_2`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 4, then adds 192 to d0, then copies a location in the code to a4, then loads the address of the memory at an offset from a4 into a4, then jumps to another point in the code.
- `configure_rendering_parameters_b`: Performs the same pointer computation and structure initialization as its counterpart but OR-s the bitfield with 3340 instead of 3580 when writing to offset 64.
- `read_keyboard_digit_pair`: Reads the CIAA keyboard serial data register, rotates and inverts each byte, filters for characters between 1 and 10, and converts them to digit values stored at consecutive memory locations.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then loads 3 into d7, then copies the memory at a3 (advancing a3) to the memory at a4 (advancing a4), then loops back while counting down d7, then returns.
- `frag_moveq_bra`: Short code fragment that loads 5 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_move_andi_addi_lsr_dbra_rts`: Short code fragment that loads 2 into d7, then copies d7 to d0, then copies d5 to d1, then masks d1 with 15, then adds 26 to d1, then copies d1 to the memory just below a0 (moving a0 down), then shifts d5 right by 4, then loops back while counting down d7, then returns.
- `add_bcd_byte_blocks`: Adds four bytes from one memory region to another in reverse order using BCD-adjusted addition with carry propagation across all four byte pairs, then returns.
- `clear_and_extract_nibbles`: Clears two longwords at a fixed table location, then loops eight times extracting each 4-bit nibble from a value in d0 by shifting right and masking with 15, calling another routine for each nibble.
- `frag_bsr_lea_clr_cmpi_bls_addi_move_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then clears the memory at a0, then loads the address of a location in the code into a2, then compares d1 with 9, then branches if the comparison was lower or same (unsigned), then adds 6 to d1, then copies d1 to the memory at a2, then jumps to another point in the code.
- `frag_bsr`: Short code fragment that calls another routine (3 times in a row).
- `copy_and_add_bcd_bytes`: Copies a longword from one table location to an adjacent location, then adds four bytes in reverse order from the source region to the destination region using BCD-adjusted addition with carry propagation across all four byte pairs.
- `check_masked_word_thresholds`: Multiplies a counter in d1 by 50, then repeatedly checks whether bits masked by a fixed address from the word at offset 4 of the structure in a5 equal either 62464 or 62720.
- `update_entity_state_machine`: Decrements a global countdown timer and, upon expiry, walks a linked list of entity structures by following negative-offset chain pointers.
- `update_object_coordinates`: Updates an object's position by adding a signed velocity from offset 0 of the structure in a6, calling one of two subroutines on overflow past a 16-unit boundary, updating a nibble at the pointer in offset 8, and adjusting three coordinate words at the pointer in offset 12 by a fixed offset.
- `initialize_negative_word_table`: Stores ten predefined negative word constants at consecutive offsets spaced 42 bytes apart starting from a fixed table address, then sets two additional global byte values to 252 and 8 before returning.
- `populate_small_word_entries`: Loads the address of a table into a6 and writes ten small positive word values (ranging from 1 to 7) at offsets spaced 42 bytes apart, then stores byte values 4 and 8 at two fixed global addresses before returning.
- `process_effect_data_entry`: Processes a single effect data entry by computing position values from the word at offset 16 multiplied by 16 plus constants 224 or 160, comparing them against two global variables to decide whether to clear the flag at offset 14 and call another routine.
- `decrement_and_process_effects`: Reads a 16-bit global counter at offset a fixed address into d3 and returns if zero; otherwise decrements it by one and stores it back.
- `advance_timed_entry_and_update`: Compares a word at offset 8 of the structure in a0 (multiplied by 16 plus a constant) against a global variable, returning early after zeroing the word at offset 14 if either match occurs.
- `manage_effect_state`: Compares a value derived from offset 8 of the structure in a0 against two global boundary variables, updating a counter at offset 10 and advancing a pointer at offset 4 through a loop while entries are valid, then calls another routine to finalize state by clearing or resetting fields at offsets 10, 12, and 224 of related structures.
- `validate_boundary_conditions`: Loops 8 times over a table of 48-byte entries, checking whether values in d1 and d2 match stored boundary values at offsets 18, 20, and 36 within each entry, returning -1 on a match or 0 after all iterations.
- `compare_value_against_bounds`: Reads a word from a global variable, adds 16, and compares it against the word pointed to by a6; if the value is less than that sum it returns negative one.
- `initialize_two_entry_data_block`: Loads two pointers from the structure in a0, checks bit 6 of the byte at offset 2 of the structure in a5, and if clear writes specific word values to offsets 100, 102, 64, and 66.
- `initialize_three_entry_data_block`: Loads three pointers from the structure in a0, checks bit 6 of the byte at offset 2 of the structure in a5, and if clear writes specific word values to offsets 96 through 102 and 64 through 66.
- `configure_effect_with_loop`: Loads a pointer from the address in a0, then sets width to 48 at offset 102 and height to 256 at offset 64 of the structure in a5, clearing offset 66.
- `frag_lsl_lea_movea_move_bra`: Short code fragment that shifts d0 left by 3, then loads the address of a location in the code into a2, then copies an indexed entry from a2 to a1, then copies an indexed entry from a2 to d0, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 2882 to d2, then jumps to another point in the code.
- `frag_lsl_lea_movea_move_adda_bra`: Short code fragment that shifts d0 left by 3, then loads the address of a location in the code into a2, then copies an indexed entry from a2 to a1, then copies an indexed entry from a2 to d0, then loads the address of a fixed memory address into a2, then adds d1 to a2, then loads the address of a fixed memory address into a3, then adds d1 to a3, then copies 3266 to d2, then jumps to another point in the code.
- `frag_lsl_lea_movea_move_adda_bra_2`: Short code fragment that shifts d0 left by 3, then loads the address of a location in the code into a2, then copies an indexed entry from a2 to a1, then copies an indexed entry from a2 to d0, then loads the address of a fixed memory address into a2, then adds d1 to a2, then loads the address of a fixed memory address into a3, then adds d1 to a3, then copies 1922 to d2, then jumps to another point in the code.
- `load_and_process_effect`: Reads a global counter, decrements it by one, multiplies by 8 to index into a table, and loads a pointer from offset 0 and a word value from offset 4 of the selected entry.
- `decrement_counter_and_index_table`: Decrements a global word counter by one, shifts the result left by 3 to index into a pointer table, loads a pointer from offset 0 and a long value from offset 4 of the indexed entry, then loads a second pointer from another table using the counter shifted right by 1.
- `index_effect_table_and_branch`: Takes a value already in d0, shifts it left by 3 to index into a pointer table, loads a pointer from offset 0 and a long value from offset 4 of the entry, then loads a second pointer from another table using the value shifted right by 1.
- `process_effect_sequence`: Reads a global counter, shifts it left by 3 to index into a table for a pointer and a word value from offsets 0 and 4.
- `manage_effect_timing`: Tests a global phase counter: if negative it increments and returns; if zero it decrements another countdown timer and reloads it from a global when it reaches zero.
- `setup_visual_effect`: Checks bit 6 of the word at offset 2 in the structure pointed to by a5 and branches forward if set, otherwise stores 34 at offsets 100 and 102, stores 2544 at offset 64, clears the word at offset 66, writes two fixed memory addresses into offsets 80 and 84, stores 3268 at offset 88, then calls two subroutines before returning.
- `frag_move_moveq_andi_mulu_bsr_lsr_dbra`: Short code fragment that copies a fixed memory address to d5, then loads 5 into d7, then copies d7 to d0, then copies d5 to d1, then masks d1 with 15, then multiplies d1 by 204 (unsigned), then calls another routine, then shifts d5 right by 4, then loops back while counting down d7, then returns.
- `initialize_multiple_effect_tables`: Calls two initialization subroutines, then repeatedly loads source buffer addresses in a0, destination addresses in a1, and output addresses in a2 while setting multiplier parameters in d4, d5, d6 and control values in d7, calling a shared processing subroutine ten times with different parameter sets before returning.
- `convert_number_to_digits`: Reads a global word value, divides it by 10 using unsigned division, and extracts the quotient and remainder from the result.
- `initialize_system_and_load_file`: Sets bit 15 of a global word at offset 154 of the structure in a5, calls two subroutines, then writes constants 32767 and 49160 to that same location.
- `load_external_file_via_dos`: Saves the current library base from a6, loads a graphics library pointer into a6, opens a file by name using library call negative 30, and stores the result handle in a global variable.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then returns.
- `frag_btst_bne_move_clr_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 50 to the memory at an offset from a5, then copies 2544 to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `process_byte_sequence`: Loops 26 times, reading a byte from the buffer in a0, multiplying it by the value in d4 to compute an offset added to the base address in a1.
- `initialize_effect_grid`: Uses three nested loops (6 outer rows, 12 columns, 2 sub-entries) to initialize an effect grid.
- `frag_lea_moveq_tst_beq_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 7 into d7, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_sprite_counters_loop`: Loops 8 times over a table of sprite structures spaced 48 bytes apart, checking whether the word at offset 38 is nonzero; if so it decrements the counter at offset 16 and calls another routine when that counter reaches zero.
- `update_rendering_data_entries`: Loops eight times over an array of 48-byte structures starting at a global address.
- `process_effect_entries_conditionally`: Loops eight times over an array of 20-byte entries starting at a global address.
- `process_effect_entries_loop`: Loops 8 times over a table of effect entries spaced 20 bytes apart, checking whether the word at offset 14 is nonzero; if nonzero it calls another routine to process that entry.
- `frag_lea_tst_beq_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then returns.
- `process_wizard_state_machine`: Decrements a state counter at offset 22 of the structure in a6, applies velocity offsets from fields 13 and 14 to position fields 0 and 2 when it reaches zero, then reads a command byte from the wizard data pointed to by a0 and dispatches on its value.
- `process_sprite_data`: Tests bits 7 and 6 of a byte at offset 224 from a0, returning immediately if both are clear.
- `initialize_rendering_parameters`: Loops up to eight times over an array of 20-byte entries starting at a global address, looking for one whose word at offset 14 is zero.
- `initialize_rendering`: Computes source and destination addresses from offsets in the structure pointed to by a6: adds offset 12 to a base for the source, and combines offsets 4 and 6 with a bit-shifted calculation for the destination.
- `setup_render_context`: Computes addresses from base pointers in a6 and fixed offsets, then writes calculated coordinates, flags, and pointer values into the structure at a5 across a loop of up to 2 iterations, advancing address registers by fixed increments each pass.
- `frag_lea_subq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then subtracts 2 from a fixed memory address, then subtracts 4 from a fixed memory address, then jumps to another point in the code.
- `update_scroll_offsets`: Increments two global scroll offset variables, reads a byte from a data table to compute a multiplied index into a base address, then stores computed pointers and flags into the structure at a5 across nested loops of 6 outer and 2 inner iterations before setting a final status value.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to a2, then jumps to another point in the code.
- `compute_coordinate_offset`: Reads a byte from a parameter table via a6, multiplies it by a stride value from offset 28 of that table, adds the result to a base address from offset 20, and stores the computed pointer along with a second address and a word flag into the structure at a5.
- `render_pattern_loop`: Clears a status word in the structure at a5, then loops 3 times storing the current a0 pointer, a fixed base address, and a constant flag value into offsets 80, 84, and 88 of that structure, advancing both pointers by 196 decimal bytes each iteration.
- `initialize_scene_and_poll_joystick`: Calls subroutines to load data tables and store a constant value at offset 128 of the structure in a5, then reads CIAA_PRA twice to check bits 6 and 7 for joystick button states; if bit 6 is clear it skips ahead, otherwise it calls additional subroutines with different table pointers before returning.
- `initialize_scene_and_read_keyboard`: Calls the same sequence of data-loading subroutines as R1 and stores a constant at offset 128 of the structure in a5, but instead of polling joystick hardware it calls a keyboard-reading subroutine and then two additional processing subroutines before returning.
- `frag_lea_clr_cmpa_bne_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero, then returns.
- `frag_bsr_move_btst_bne_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d1, then tests bit d1 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `update_scroll_coordinates_downward`: Initializes four global coordinate variables to fixed starting values and clears a direction flag, then enters a loop that calls two subroutines each iteration.
- `update_scroll_coordinates_upward`: Enters a loop that calls two subroutines each iteration, then increments a vertical position by 36 and checks it against an upper bound.
- `set_render_flags`: Loads a global pointer from a fixed address, adds an offset of 82 to it, then writes a status value of 4 at offset 102, the word 256 at offset 64, the computed pointer at offset 84, and a constant flag word at offset 88 of the structure in a5.
- `render_text_glyphs`: Processes character data from a string buffer to calculate positions and render graphical glyphs, updating display structure fields with calculated values for each character.
- `update_sprite_data`: Processes sprite information from a buffer and writes transformed data to a destination table.
- `fill_and_copy_memory_blocks`: Fills a memory region from address 6FD50 to 7F23C with the byte value 200 using a loop.
- `calculate_and_store_values`: Performs division operations on a parameter and stores calculated byte values to memory.
- `compute_and_write_bytes`: Computes byte values using division and subtraction operations, then writes these values sequentially to memory.
- `initialize_graphics_pointers`: Calculates graphics memory addresses based on a parameter and initializes several structure fields with specific values.
- `compare_and_modify_pixels`: Compares pixel data from two sources and modifies bits in the destination based on comparison results.
- `decrement_and_modify_pixels`: Decrements a counter and processes pixel data by modifying bits in the destination.
