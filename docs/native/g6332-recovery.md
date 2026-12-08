# Game 6332 (megaroids (1991)(magic soft)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06332). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903264 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 105 of 105 named (0 author symbols), 105 of 105 described (20 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 242 of 242 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 509568 bytes, 61 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2444 of 2444 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 584 |
| code | 2510 |
| data | 329965 |
| padding | 1885 |
| unused | 568320 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Megaroids (1991)(Magic Soft)[cr SKR].adf:SKR_1991 | 1 | 83 | 5 |
| Megaroids (1991)(Magic Soft)[cr SKR].adf:TEXTO | 2 | 24 | 4 |
| Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids | 1 | 182 | 17 |
| Megaroids (1991)(Magic Soft)[cr SKR].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 172 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 262 | 4 |
| Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids#unpacked | 1 | 1710 | 61 |

## Cases handled

- runtime segment an address (play-rs-m1500-unpk01): 120 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 94 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- megaroids (1991)(magic soft)[cr skr]/Megaroids (1991)(Magic Soft)[cr SKR].adf:SKR_1991: emu (own depacker stub) stream found by ancient scan (18600 -> 31748 bytes) but only 0 of 13 sampled windows are in reference RAM: not used
- megaroids (1991)(magic soft)[cr skr]/Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 Pro (xfd), 284160 -> 509568 bytes), 177 of 177 windows confirmed in reference RAM, loaded at an address: recovered as u7
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- megaroids (1991)(magic soft)[cr skr]/Megaroids (1991)(Magic Soft)[cr SKR].adf:SKR_1991: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- megaroids (1991)(magic soft)[cr skr]/Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 509568 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Megaroids (1991)(Magic Soft)[cr SKR].adf:SKR_1991

- `frag_movem_bsr_lea_move_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address (2 times in a row), then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `unpack_bitpacked_color_data`: Reads a byte count from a data table, then uses two sub-calls to extract bit-packed color indices and offsets.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_multibyte_value_right`: Clears d1 as an accumulator, then loops d0 times: each iteration shifts d5 right by one bit, and if d5 becomes zero it loads the next longword from below a0 into d5 and rotates in the carry.

### Megaroids (1991)(Magic Soft)[cr SKR].adf:TEXTO

- `frag_jsr_beq_movea_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then copies 140 to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `frag_movea_lea_jsr_move_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids

- `initialize_hardware_registers`: Loads the custom chip base address into a6, writes 32767 to both the interrupt request and interrupt enable registers at offsets 150 and 154 of the custom chips, then stores 135 to CIA port B data direction register at a fixed address.
- `copy_boot_code_to_low_memory`: Raises the interrupt priority to level 4, sets the stack pointer to chip RAM at offset 32640, then copies 645 bytes from a data table into low memory starting at address 256.
- `copy_fill_bytes_to_buffer`: Scans a byte stream from an input pointer until it reaches address a fixed address, looking for a marker byte of -119 followed by a non-zero count; when found, it fills the output buffer at 4096 with that repeated byte value and stores the current input position in a global variable.
- `frag_adda_cmpa_bgt_movea_bra`: Short code fragment that adds an address to a0, then compares a1 with a4, then branches if the comparison was greater, then copies a1 to a0, then adds a location in the code to a0, then jumps to another point in the code.
- `decode_compressed_level_data_2`: Decodes compressed level data by reading bit flags from a 32-bit value, copying literal bytes or back-referencing previously decoded output using offsets computed from variable-length codes.
- `frag_moveq_bsr_tst_beq_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 10 to d2, then jumps to another point in the code.
- `frag_moveq_bsr_tst_beq_addi_bra_2`: Short code fragment that loads 12 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 265 to d2, then jumps to another point in the code.
- `initialize_decompression_parameters`: Loads 15 into d1, calls another routine, then computes a value in d2 by adding an offset and subtracting one, storing the result in d3.
- `frag_lsr_bne_bsr_bcs_moveq_bra`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 0 into d5, then loads 3 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_2`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 72 into d5, then loads 6 into d1, then jumps to another point in the code.
- `decode_compressed_level_data`: Decodes compressed level data by reading bit flags from a 32-bit value in d0, copying literal bytes or back-referencing previously decoded output into a buffer pointed to by a2 (growing downward), and calling helper routines to fetch additional bytes or bits when needed.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then copies d0 to d7, then copies d3 to the memory at a5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `frag_moveq_bsr_add_bra`: Short code fragment that loads 4 into d3, then loads 1 into d1, then calls another routine, then adds d2 to d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_addx_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_moveq_bsr_move_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then adds 14 to d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_3`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 2 into d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_moveq_bsr_move_dbra_cmpa_blt_bra`: Short code fragment that loads 1 into d3, then loads 6 into d1, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.

### Megaroids (1991)(Magic Soft)[cr SKR].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_cop_interrupts`: Writes to the coprocessor low-order horizontal compare register, then enables interrupts via the interrupt enable register, calls a routine to build a music sample pointer table, and returns.
- `frag_lea_move_moveq_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies 384 to d0, then loads 31 into d1, then copies d0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to d0, then loops back while counting down d1, then returns.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then tests bit 5 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `init_music_sample_table`: Searches a byte table at offset 952 from a base address for the smallest value among up to 127 entries, then builds a pointer table of 30 zeroed long-word entries linked to sample start addresses computed from a second index table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `store_word_via_audio_helper`: A short routine that touches audio channel length registers AUD0LCH through AUD3LCH and calls a helper that stores a 16-bit value from register d2 into the word at offset 6 of the structure pointed to by a5.
- `select_nibble_from_counter_division`: Loads zero into d0, reads a global byte into d0, divides it by 3 using signed division, then tests the upper word of the result.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Doubles the index in d0, loads a 16-bit value from offset 16 of the structure in a6 into d1, then loops up to 36 times through a table indexed by d0, comparing each word entry against d1.
- `store_word_at_offset_six`: Stores a 16-bit value from register d2 into the word at offset 6 of the structure pointed to by a5, then returns.
- `process_data_with_loop`: A small routine of nineteen instructions called from one other routine, containing a backward branch forming a loop that processes data across multiple iterations before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_command_word`: Combines a high nibble from d2 with the high byte at offset 0 of the structure in a6, then if nonzero uses that value as an index into two tables (one via a1, one via a3 scaled by 30) to load a pointer and position data into offsets 4, 8, 10, 14, and 18 of the structure.
- `update_audio_hardware`: Updates audio hardware registers by setting up DMA control and channel addresses/lengths from lookup tables, increments a global counter, and resets it when reaching 400 while updating other global variables.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_sprite_movement_modes`: Reads a mode nibble at offset 2 of the structure in a6 and branches on its value (0 through 4) to update a 16-bit position at offset 16 using direction, speed, or table-lookup data from nearby offsets, clamping against bounds stored at offset 24, then writes the low 12 bits of the result to offset 6 of the structure in a5.

### Megaroids (1991)(Magic Soft)[cr SKR].adf:Megaroids#unpacked

- `initialize_hardware_and_call_setup`: Clears a longword at address 0, loads the custom chip base address into a6, writes 32767 to offsets 154 and 150 of the custom chip registers (AUD0LCH and DMACON), then overwrites offset 150 with 34544 to enable DMA and interrupts.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `check_level_transition`: Clears a global flag, calls four subroutines, then checks whether a game-state variable equals 2 and a score threshold is met; if so it resets the state variable to 2, stores a value from a table, and calls two more subroutines before returning.
- `process_keyboard_text_input`: Calls another routine, then reads a character from a global variable.
- `render_score_and_sprite_list`: If a global flag is zero it returns; otherwise it shifts entries in a table of up to nine items, converts a score value at offset 346 into four ASCII digit characters followed by seven spaces, then walks a two-byte-per-entry list computing sprite tile offsets and copying 10 rows of 40 bytes per entry from a tile data table.
- `select_and_copy_data_block`: Compares a global word against two other global thresholds to select one of three data blocks, storing a selector value (0, 1, or 2) and the chosen threshold into global variables, then loads a pointer to the selected block and calls another routine to copy encoded data.
- `copy_encoded_data_blocks`: Reads bytes from a buffer in a0 to calculate offsets into a table, then for each byte that is not zero or 255, searches a list of 37 bytes to find an index and copies 18 bytes (in two groups of 9) from a source table at that index to a destination buffer using nested loops.
- `initialize_frame_and_check_mode`: Calls several sub-routines, clears two words at offsets 3342 and 3344 of a structure, writes a long value to offset 128 of a6, then compares a byte at offset 332e against the ASCII values for P and Q to write either 0 or 1 into a global mode variable.
- `increment_and_check_limit`: Increments a word at a global address, and if it reaches 200, clears the word, inverts a word at a different global address, and writes either one of two specific 32-bit values to offset 128 of a6 depending on whether the inverted value is zero.
- `dispatch_state_based_subroutines`: Calls four subroutines in sequence, then writes the constant 11490 as a longword at offset 128 of the structure in a6.
- `frag_bsr_move_moveq_dbra_clr_rts`: Short code fragment that calls another routine, then copies 11634 to the memory at an offset from a6, then loads 100 into d0, then calls another routine, then loops back while counting down d0, then clears a fixed memory address (4 times in a row), then returns.
- `frag_move_ext_divu_lea_bsr_swap`: Short code fragment that copies a location in the code to d0, then sign-extends d0, then divides d0 by 10 (unsigned), then loads the address of a fixed memory address into a0, then calls another routine, then swaps the halves of d0, then loads the address of a fixed memory address into a0.
- `copy_structured_data_blocks`: Loops 10 times to copy a byte from offset 0, a byte from offset 380, and a byte from offset 760 of a source structure (addressed via a table in d0) to corresponding offsets in a destination structure pointed to by a0, incrementing the destination pointer by 40 and the source pointer by 38 each iteration.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a6 with 254, then branches if the last result was not zero, then compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then returns.
- `frag_clr_move_bsr_rts`: Short code fragment that clears a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then calls another routine, then copies 49184 to the memory at an offset from a6, then returns.
- `frag_clr_move_bsr_rts_2`: Short code fragment that clears a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then calls another routine, then copies 49184 to the memory at an offset from a6, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then calls another routine, then copies 49184 to the memory at an offset from a6, then returns.
- `update_pointer_and_store_value`: Stores the value 32767 as a word at offset 154 of the structure in a6, copies a global longword into another global address, then writes the constant 5322 into that same global address.
- `handle_keyboard_input`: Checks an interrupt control register; if bit 3 is not set it stores zero in a global variable, otherwise it reads the keyboard serial data register, checks bit 0 of its complement, and if clear shifts the inverted value right by one into a global byte.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then loads 31 into d0, then copies 384 to d1, then copies d1 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to d1, then loops back while counting down d0, then returns.
- `initialize_system_tables`: Clears several global words and sets specific values in a series of globals, then calls subroutines to populate tables based on whether a global word is nonzero.
- `initialize_and_copy_tables`: Calculates a starting address from a global index scaled by 4 into a pointer table, then loops 3 times to write 32-bit values (split as two words with the high half first) into a destination table, incrementing the base address by 8000 each time.
- `frag_lea_moveq_move_divu_bsr_swap_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads 0 into d0, then copies a location in the code to d0, then divides d0 by 10 (unsigned), then calls another routine, then swaps the halves of d0, then jumps to another point in the code.
- `frag_lea_moveq_move_divu_bsr_swap_bra_2`: Short code fragment that loads the address of a fixed memory address into a2, then loads 0 into d0, then copies a location in the code to d0, then divides d0 by 10 (unsigned), then calls another routine, then swaps the halves of d0, then jumps to another point in the code.
- `decompose_second_counter_to_digits`: Loads a word from a global variable at offset 20B8, then performs successive unsigned divisions by 1000, 100, and 10, calling a helper routine after each step to store the resulting digit values into a buffer pointed to by a2 at address 1BD4C.
- `decompose_first_counter_to_digits`: Loads a word from a global variable at offset 2098, then performs successive unsigned divisions by 1000, 100, and 10, calling a helper routine after each step to store the resulting digit values into a buffer pointed to by a2 at address 1BD35.
- `copy_multiple_byte_fields`: Loops 4 times to copy a byte from a source at an offset determined by d0 into a destination pointed to by a2, along with bytes from offsets 10, 20, 30, 40, 50, 60, 70, 80, 90, and 100 of the source into destination offsets 40, 80, 120, 160, 200, 240, 280, 320, 360, and 400 respectively.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the last result was not zero, then returns.
- `decrement_counter_and_toggle_bit`: Tests a 16-bit global word; if it is non-zero, decrements it by one and flips bit 8 of a byte at a nearby global address, then returns.
- `decrement_counter_and_toggle_bit_2`: If a global 16-bit word is non-zero, decrements it and flips bit 8 of a byte at offset 4 in another global variable, then returns; if the word is zero, clears both the word and that byte before returning.
- `initialize_structure_from_table`: Clears a 16-bit word at a global variable, then loops through up to 3 entries in a table checking for a non-zero word.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then copies 1 to the memory at an offset from a6, then returns.
- `check_slots_and_initialize_state`: Loops through 60 word entries spaced 8 bytes apart starting from a table; if any entry is nonzero it exits early.
- `update_table_entries`: If a global word is non-zero, it decrements that word and returns.
- `frag_tst_bpl_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then loads 255 into d7, then returns, then loads 0 into d7, then returns.
- `clear_tables_and_populate_entries`: Clears three memory areas using loops of eight, eight, and one hundred twenty longwords respectively, then populates a table by writing a word value of 1 followed by data copied from another table into entries spaced 120 bytes apart for the count stored in a global variable, calls another routine, increments a global counter, and masks it with 3.
- `iterate_coordinate_tables`: Uses nested loops with an outer count of 3 and inner count of 14 to walk through a table of entries spaced 8 bytes apart.
- `update_and_clamp_coordinates`: Reads two words at offsets 2 and 4 of a2, calls a sub-routine and then a routine via a pointer in a5, computes an index from the word at offset 6 of a2 scaled by 4 into a table in a4, multiplies those table entries by a global constant, adds the results to the words at offsets 2 and 4 of a2, then clamps the horizontal value to the range 0–351 and the vertical value to the range 0–231.
- `process_input_and_collide_entities`: Reads a 16-bit value from offset 14 of the structure pointed to by a6 into a global variable, then checks two input flags (bits 5 and 6) from a global word to conditionally spawn two entity types by setting their state fields and decrementing counters via helper calls.
- `check_collision_bounds`: Uses nested loops (outer count 8, inner count from d5) to compare coordinate pairs from two structures against a bounding structure in a3.
- `frag_btst_bne_lea_moveq_tst_beq_bsr_add`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a5, then loads 3 into d7, then tests the memory at a5, then branches if the last result was zero, then calls another routine, then adds 8 to a5, then loops back while counting down d7, then returns.
- `set_bits_in_buffer`: Reads two coordinate words from the structure in a5, adds doubled offsets from a table indexed by a word at offset 6 of that structure, then checks whether the resulting coordinates fall within bounds (x between 33 and 352, y between 33 and 232); if out of range it clears the first word of the structure.
- `process_active_structures_loop`: Tests bit 14 of a byte at offset 2 from a6 and returns if set, otherwise loads the address of a global table into a5, then loops four times checking each word-sized entry; for each non-zero entry it calls another routine and advances by 8 bytes.
- `set_bits_in_buffer_2`: Reads two coordinates from the structure in a5, adds doubled table entries indexed by a value at offset 6, bounds-checks them (x between 32 and 352, y between 32 and 232), clears the first word of the structure on failure.
- `spawn_entity_on_fire_button`: Checks a global variable at address 12428 and returns if nonzero, then tests the sign bit of CIAA_PRA; if negative it clears a flag at a nearby global and returns.
- `spawn_entity_on_bit_six_input`: Checks a global variable at address 12460 and returns if nonzero, then tests bit 6 of CIAA_PRA; if clear it clears a flag at a nearby global and returns.
- `update_ship_state_and_sprite`: Manages a state machine for an entity: decrements or increments a countdown timer, resets it to 2 on expiry, and copies sprite data into a 144-byte-per-entry table.
- `update_first_entity_position`: Reads an index from a global at offset 8352, looks up two delta values from a table, and adds them to position words at offsets 8358 and 8356.
- `update_pointer_table_first_set`: Masks a global variable at address 12448 with 15, computes an offset by multiplying a word from a global by 144, writes a longword from another global into two positions in a table at absolute address a fixed address plus that offset (at offsets 0 and 72), then builds a combined address from the table base, the offset, and d3.
- `update_ship_state_and_sprite_2`: Manages ship state by decrementing or incrementing timers, reads joystick input from port 1 to toggle firing and steering direction, adjusts velocity with clamping against bounds of 29/242 and 115/448, then computes a sprite pointer into an eight-entry table and writes the resulting position data into two display structures.
- `update_second_entity_position`: Reads an index from a global at offset 8384, looks up two delta values from a table, and adds them to position words at offsets 8390 and 8388.
- `update_pointer_table_second_set`: Masks a global variable at address 12480 with 15, computes an offset by multiplying a word from a global by 144, writes a longword from another global into two positions in a table at absolute address a fixed address plus that offset (at offsets 0 and 72), then builds a combined address from the table base, the offset, and d3.
- `frag_btst_bne_move_addi_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then copies 8 to the memory at an offset from a6, then copies a location in the code to d0, then adds 4612 to d0, then copies d0 to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies 38420 to the memory at an offset from a6, then returns.
- `calculate_scaled_bitmask_index`: Multiplies a word in d5 by 144 to get a base offset in d0, divides a word in d4 by 16, shifts that quotient left by 12 bits and adds 4042 into d3, then doubles the quotient and adds it to d0.
- `swap_pointers_and_fill_structure`: Swaps two longwords between adjacent locations in a global table, adds 4644 to one value and writes it as split high and low words into a structure at a1, then adds 48 twice more to produce two additional addresses stored similarly.
- `clear_audio_and_reset_dma`: Loads a base pointer from a global, scans 128 bytes starting at offset 952 for the first byte greater than zero, then uses that value to compute an address within the data area.
- `update_audio_channels_and_display`: Increments a global byte counter, wrapping it when it reaches a limit stored in another global.
- `process_display_command_entry`: Reads a 32-bit command word from a table indexed by a counter in d1, extracts a 12-bit type field from bytes at offsets 0 and 2 of the structure, looks up display parameters from two tables indexed by that type, computes a data pointer and length, then writes DMA control registers to configure blitter or coplist DMA channels.
- `mask_and_compare_word_2`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_struct_command_handler`: Reads a 12-bit field at offset 2 of the structure in a6, masks it to twelve bits, stores the masked value back into the same offset, and if nonzero dispatches on the low nibble as a command index through a jump table.
