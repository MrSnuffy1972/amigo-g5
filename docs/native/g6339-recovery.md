# Game 6339 (mighty bombjack (1990)(elite)(m3)[cr skr - flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06339). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (940896 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 189 of 189 named (0 author symbols), 189 of 189 described (48 by rule, 124 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6177 of 6177 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11027 of 11027 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 49090 |
| code | 40642 |
| data | 552155 |
| padding | 1 |
| unused | 299008 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf:bootblock | 1 | 18 | 1 |
| logged disk load from Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf boot-block load | 1 | 163 | 2 |
| logged disk load from Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10339 | 153 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 507 | 33 |

## Cases handled

- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: custom-format (non-DOS) disk, 1174 non-empty blocks: matched against track-loaded segments
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: the boot block reads 40960 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 5749 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 428 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: 2 logged loads cover 63488 bytes of the image
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 82-174 (bytes 41984-89600) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.02)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 180-238 (bytes 92160-122368) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.29)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 240-462 (bytes 122880-237056) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.84)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 468-498 (bytes 239616-255488) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.07)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 504-796 (bytes 258048-408064) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.84)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 804-824 (bytes 411648-422400) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.92)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 828-828 (bytes 423936-424448) hold ASCII text
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 840-879 (bytes 430080-450560) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.27)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 888-1006 (bytes 454656-515584) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.98)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 1152-1152 (bytes 589824-590336) outside the filesystem hold data, not code (opcode density 0.051, entropy 5.20)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 1155-1183 (bytes 591360-606208) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.12)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 1185-1272 (bytes 606720-651776) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.20)
- mighty bombjack (1990)(elite)(m3)[cr skr - flt]/Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf: blocks 1344-1393 (bytes 688128-713728) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.79)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf:bootblock

- `load_chip_programs_via_dio`: Loads two chip memory programs by configuring the Exec DoIO dispatch vector in a custom task structure, calling DoIO to load the first program from offset 22528 into chip address 40960, then jumping to it; after that program sets DMA control and blitter control registers, it loads a second program from offset 16384 into chip address 2560 and jumps to it.

### logged disk load from Mighty Bombjack (1990)(Elite)(M3)[cr SKR - FLT].adf boot-block load

- `refill_bit_buffer_shift_byte`: Pops a longword from the stack into d0, stores its low byte in d7, and saves the current a0 pointer into a5.
- `decompress_run_length_encoded_data`: Loops d1 times, shifting d0 right one bit each iteration and calling another routine when the shifted value reaches zero to refill it, accumulating a result in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_byte_offset_call_helper`: Saves all data and address registers, enables interrupts by writing to the INTENA register, masks d7 and d6 to 16 bits and multiplies each by 6144, then passes the two results in d0 and d1 to a called routine.
- `store_pointers_compute_divmod_loop`: Stores two pointers and an incremented pointer into a local structure at offset 558 from the program counter, divides d0 by 5632 storing the quotient and remainder at offsets 12 and 14 of that structure, then calls three subroutines.
- `frag_move_btst_bne_bclr_nop_bset_bsr_rt`: Short code fragment that copies the memory at an offset from a4 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then pauses for one no-operation step, then sets bit 0 of the memory at a5, then calls another routine, then returns.
- `toggle_bit_and_test_flag`: Clears bit 0 and sets bit 1 of a byte at the address in a5, then tests bit 4 of a byte at offset 3867 from that same base; if the tested bit is clear it branches forward, otherwise it clears bit 0, executes a no-op, sets bit 0 again, calls a short fragment that copies memory and tests a bit, then branches back to re-test.
- `pulse_bit0_for_half_count`: Clears bit one of a control byte, halves a word value, then repeatedly clears and sets bit zero while calling a subroutine, until the count is zero.
- `frag_move_dbra_rts`: Short code fragment that copies 3904 to d7, then loops back while counting down d7, then returns.
- `reorganize_buffered_data_blocks`: Calculates block offsets based on modulo operations, iterates through source buffers to copy data into destination tables, and handles boundary conditions for data reorganization.
- `decompress_bitstream_data`: Scans a buffer for a specific marker, performs bitwise transformations and XOR operations to expand compressed data into a destination table using multiple loop iterations.
- `reset_dma_and_trap`: Disables DMA and interrupts by writing 32767 to both DMACON and INTENA, loads the address of a data table into an address register, stores it as the supervisor vector at absolute address 128, then executes a trap instruction followed by a branch forward.
- `initialize_game_display_system`: Initializes the Amiga hardware by disabling DMA and interrupts, setting up display registers for a 32-color mode with specific horizontal timings, installing coprocessor instructions, and clearing chipset memory.
- `update_camera_scroll_pan`: Checks bit 2 of d0 and if set and a scroll-direction variable at offset 5584 of the structure in a6 is not 2, sets that direction to 2 with a frame counter of 28.
- `set_stop_register_and_clear_block`: Stores 5 into a word at offset 348 of the structure in a6, calls another routine, writes decimal 1217 to the DIWSTOP hardware register, then clears decimal 48 words starting at offset 3082 of that structure.
- `reset_state_and_initialize`: Clears multiple word fields in the structure pointed to by a6, initializes counters and pointers for display buffers and sprite data, then calls several subroutines to process commands and update state variables.
- `reset_state_and_initialize_2`: Clears numerous game-state fields in the structure pointed to by a6 (counters, scores, flags), copies display data from offset 86 to offset 56, calls update_palette_with_delay_zero and initialize_display_buffers_full_clear, then initializes sprite parameters, bomb-related arrays starting at offset 3082 with sentinel values of 32766 and 32767, and resets player score pointers.
- `update_bomb_jack_state_2`: Updates internal state variables based on input conditions and joystick status, including handling button presses and updating counters.
- `initialize_animation_data`: Saves all registers, calls three subroutines (one after setting d7 to 69 and d6 to 1), reloads a pointer from offset 5556 of the structure in a6, then compares byte values at offsets 23, 37, and 21 of that pointed-to structure against constants 105, 106, and 113 respectively, restoring registers and returning.
- `initialize_state_and_wait_vblank`: Clears several word fields in the structure pointed to by a6 (offsets 348, 346, 46 set to zero; offsets 40 and 42 set to negative one; offset 5206 set to seven), calls another routine, then enters a loop that waits for vertical blanking by polling the VHPOSR register until bit 0 is set and the VPOSR value equals 54.
- `reset_variables_and_wait_vblank`: Sets the word at offset 5206 of the structure in a6 to ten, clears words at offsets 348 and 346, calls another routine, then enters a loop that waits for vertical blanking by polling VHPOSR until bit 0 is set and VPOSR equals 54.
- `copy_sprite_block_to_vram`: Computes an offset from fields in the input structure pointed to by a5, stores it at offset 26 of the global data in a6, then copies a grid of 4-row by 16-column longwords (stride 42 bytes per row, 9360 bytes between rows) from the source pointer into chip memory at address a fixed address plus an optional offset derived from field 5 of the input structure.
- `transfer_pixel_data`: Checks whether the word at offset 8 of the structure in a5 equals negative one and exits if so; otherwise it copies a 4-by-16 block of longwords from chip memory (optionally offset by the value at offset 10 shifted left by 8) into the destination pointed to by offset 5560 plus the offset stored at offset 8, advancing by 42 bytes per row and 9360 bytes between rows.
- `apply_bitmask_to_display_buffer`: Computes a display offset from parameters in a5, stores it at offset 26 of the base structure, then loops over a 4-by-16 grid applying rotated bitwise AND/OR mask operations to longwords in the display buffer via a pointer from offset 5560.
- `setup_rendering_coordinates`: Computes a linear offset from word values at offsets 0, 2, and 4 of the structure in a5 combined with a table entry from offset 4630 of the global base, stores it at offset 26, then copies a 4-by-16 block of longwords from chip memory (optionally adjusted by the value at offset 10 shifted left by 8) into the destination pointed to by offset 5556 plus that offset, advancing by 42 bytes per row and 9360 between rows.
- `transfer_pixel_data_with_condition`: Checks whether the word at offset 8 of the structure in a5 equals negative one and exits if so; otherwise it copies a 4-by-16 block of longwords from chip memory (optionally offset by the value at offset 10 shifted left by 8) into the destination pointed to by offset 5556 plus the offset stored at offset 8, advancing by 42 bytes per row and 9360 between rows.
- `apply_rotated_bitmask_planes`: Computes a pixel offset from parameter words pointed to by a5, looks up values from lookup tables indexed by those parameters, then loops over 3 planes of 16 rows applying rotated AND/OR bitmask operations (using NOT and ROR) to update a display buffer via a pointer stored at global offset 5556 in a6.
- `select_next_table_entry`: Increments a global counter modulo 4, uses it to index into a table at an absolute address, stores the retrieved value back into the global and saves the resulting pointer.
- `update_input_buffer`: Loops reading a key code from offset 50 of the structure in a6, masking it with 127, and appends unique codes to a sentinel-terminated buffer at offset 372.
- `process_animation_data_loop`: Calls another routine to set up state, then loads a pointer from a fixed address table indexed by a word at offset 2 of the structure in a6 and calls another routine with parameters d7=0, d6=50, d5=1, d4=2.
- `clear_four_interleaved_word_arrays`: Calls another routine with a data pointer from a fixed address, then clears 188 iterations of four word values set to zero at offsets spaced 9408 bytes apart within the structure pointed to by a6.
- `frag_movea_cmpi_bne_adda_move_rts`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then copies 32 to the memory at a4 (advancing a4) (2 times in a row), then copies 32 to the memory at a4, then returns.
- `frag_movea_cmpi_bne_adda_move_rts_2`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then copies 32 to the memory at a4 (advancing a4) (3 times in a row), then copies 32 to the memory at a4, then returns.
- `frag_movea_cmpi_bne_adda_rts`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then returns.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to a1, then copies 18816 to d0, then copies 65535 to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `fade_palette_to_zero`: Clears the fade factor at offset 342 of the structure in a6, sets a busy flag at offset 340 to one, then loops waiting for bit zero of VHPOSR and VPOSR equal to 54 (decimal), calling a palette-fade routine each frame until the busy flag clears.
- `fade_palette_to_sixteen`: Stores sixteen at offset 342 of the structure in a6, sets a busy flag at offset 338 to one, then loops waiting for bit zero of VHPOSR and VPOSR equal to 54 (decimal), calling a palette-fade routine each frame until the busy flag clears.
- `fade_palette_colors`: Scales the brightness of 31 palette entries read from a color table at chip RAM address a fixed address by a fade factor stored at offset 342 in the game state, writing the dimmed or brightened values to hardware registers starting at COLOR00.
- `frag_tst_beq_addi_cmpi_bne_clr_movem_rt`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 16, then branches if the last result was not zero, then clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `update_palette_with_delay_sixteen`: Stores sixteen at offset 342, sets a busy flag at offset 338 to one, and copies the value from offset 346 into offset 344 of the structure in a6; then loops waiting for bit zero of VHPOSR and VPOSR equal to 34 (decimal), calling a color-palette-update routine each frame until the busy flag clears.
- `update_palette_with_delay_zero`: Clears offset 342, sets a busy flag at offset 340 to one, and copies the value from offset 348 into offset 344 of the structure in a6; then loops waiting for bit zero of VHPOSR and VPOSR equal to 34 (decimal), calling a color-palette-update routine each frame until the busy flag clears.
- `update_color_palette`: Updates color palette entries based on a counter value, writing modified color data to two hardware color register ranges (COLOR00-COLOR15 or COLOR16-COLOR31) or to two software color tables, and adjusts the counter based on its current state.
- `delay_nested_loop_countdown`: Runs a nested loop where an inner counter iterates up to an address and an outer counter increments until it matches a global variable, then returns.
- `frag_move_clr_addi_cmp_bne_rts`: Short code fragment that copies d0 to the stack, then clears d0, then adds 1 to d0, then compares d0 with an address, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `initialize_display_buffers_full_clear`: Checks a field at offset 348 of the structure in a6 for minus one, clearing it or calling another routine accordingly.
- `update_score_display_and_clear_regions`: Checks offset 348 of the structure in a6, sets a global variable to one, calls another routine with a data pointer, then clears three blocks of 168 words each spaced 9408 bytes apart starting at offset 8400 from the pointer at offset 5556.
- `update_game_state`: Computes a state value by multiplying a 16-bit field at offset 2 of the structure in a6 by 100 and adding a counter from offset 5206, storing the result at offset 5208, then dispatches through a large switch on that value.
- `convert_number_to_decimal_string`: Converts a 16-bit value in d0 into decimal digits by repeatedly subtracting place values of 10000, 1000, 100, and 10, storing each digit as an ASCII character at consecutive addresses starting from a global buffer.
- `frag_move_tst_bne_lea_bra`: Short code fragment that copies d0 to the stack, then copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `process_byte_command_stream`: Reads command bytes from a buffer pointed to by a5, updating pointers stored at offsets 236 and 232 of the structure in a6; handles marker bytes 254, 253, and 250 with specific pointer arithmetic, then dispatches through a jump table for other byte values.
- `set_bits_across_four_planes`: Loops 7 times, each iteration reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_2`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_3`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_4`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_5`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_6`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_7`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_8`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `set_bits_across_four_planes_variant_9`: Loops 7 times, reading a byte from the buffer in a3 and applying it to four hardware bitplane registers spaced 9472 bytes apart.
- `apply_mask_set_first_four_registers`: Loops 7 times, each iteration reading a byte from the buffer in a3 and advancing the pointer.
- `apply_mask_clear_first_two_set_rest`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `apply_mask_set_outer_clear_second`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `apply_mask_clear_first_set_rest`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `apply_mask_clear_first_set_second_clear`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `apply_mask_set_first_two_clear_rest`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `apply_mask_clear_first_two_set_third`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `set_bitmask_planes_loop`: Loops seven times, each iteration reading a byte from the buffer in a3 and using it as a bitmask: ORs the mask into the plane at offset 0 of the structure in a1, ANDs its complement into the plane at offset 9408, ORs the mask into the plane at offset 18560, and ANDs its complement into the plane at offset 27968.
- `invert_bitmask_across_stride_table`: Loops seven times, each iteration reading a byte from the buffer in a3 and computing its bitwise complement into d1.
- `apply_mask_set_first_three_clear_last`: Loops 7 times reading a byte from the buffer in a3 and advancing its pointer.
- `mask_and_set_register_planes`: Loops seven times, reading a byte from the buffer in a3 each iteration and advancing a1 by 42 bytes.
- `set_and_mask_register_planes`: Loops seven times reading a byte from the buffer in a3 and advancing a1 by 42 bytes.
- `mask_set_mask_register_planes`: Loops seven times reading a byte from the buffer in a3 and advancing a1 by 42 bytes.
- `set_set_mask_register_planes`: Loops seven times reading a byte from the buffer in a3 and advancing a1 by 42 bytes.
- `clear_set_bitplane_masks`: Loops 7 times, each iteration reading a byte from the buffer in a3, clearing bits at offsets 169 and 9408 of the structure in a1 using the inverted byte, then setting bits at offsets 18304 and 28224 using the original byte.
- `set_bit_in_three_hardware_planes`: Loops seven times, each iteration reading a byte from the source buffer in a3 and writing it into three separate hardware plane registers at offsets 9344, 18752, and 28224 of the structure in a1, while clearing the complementary bits in the register at offset 9408.
- `mask_set_set_register_planes`: Loops seven times reading a byte from the buffer in a3 and advancing a1 by 42 bytes.
- `set_set_set_register_planes`: Loops seven times reading a byte from the buffer in a3 and advancing a1 by 42 bytes.
- `copy_byte_sequences_to_destination`: Reads a byte from a5, computes an offset into two source tables, then copies 8 bytes from each source to a destination area at a fixed memory address with a stride of 42 bytes per iteration, repeating for the count in d6.
- `compare_byte_sequences_at_offsets`: Compares 7 bytes starting at offsets 90 and 120 of the structure in a6; sets d7 to 0 if all are equal, 1 if the first sequence is greater, or 2 if less, based on the first differing byte.
- `initialize_bomb_jack_data`: Initializes various data structures and clears multiple memory locations, including display buffers and status flags.
- `frag_lea_move_cmp_bne_dbra_rts_clr`: Short code fragment that loads the address of a fixed memory address into a1, then copies 8 to d1, then copies the memory at a2 (advancing a2) to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then loops back while counting down d1, then copies 1 to d7, then returns, then clears d7, then returns.
- `initialize_counters_and_call_subroutines`: Runs a countdown loop from -1, then stores -1 at offset 32 of the structure in a6 and clears word-sized values at offsets 348 and 346.
- `copy_bytes_and_append_divided_value`: Copies 7 bytes from a0 into a buffer at a computed offset, appends 8 bytes from a fixed table, then divides a 16-bit value at offset 36 of the structure in a6 by 10 and stores the quotient and remainder as two bytes.
- `copy_byte_rows_backward`: Copies rows of 18 bytes between two global buffers, stepping backward by 19 bytes each iteration, for a count determined by subtracting a value at offset 38 of the structure in a6 from 9.
- `compare_rows_and_update_row_index`: Compares 7-byte sequences between a buffer in a0 and rows of a global table, decrementing a row counter on each mismatch; if all rows match it sets the counter to -1 and stores the result at offset 38 of the structure in a6.
- `swap_display_buffers_on_vblank`: Waits for bit 0 of the vertical reordering status register, toggles a flag at offset 5182 of the structure in a6, then copies 8 words with stride 4 from one of two source buffers to a destination, swapping which buffer is source based on the flag.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_move_clr_bsr_rts`: Short code fragment that copies 0 to d0, then clears d1, then calls another routine, then returns.
- `frag_move_clr_bsr_rts_2`: Short code fragment that copies 0 to d0, then clears d1, then calls another routine, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies d7 to d0, then calls another routine, then copies a5 to a fixed memory address, then calls another routine, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_bsr_clr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address, then loads the address of a fixed memory address into a5, then copies 38144 to the memory at an offset from a5, then copies 25088 to the memory at an offset from a5, then copies 37154 to the memory at an offset from a5, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `configure_cia_port_and_delay`: Initializes CIA port B data direction as output and writes to port A, then reads port B, masks bits using a rotated value derived from d0, optionally clears bit 2 if d1 is nonzero, writes the result back, and calls another routine with a count of 50.
- `frag_move_ori_tst_beq_bclr_rts`: Short code fragment that copies a fixed memory address to d2, then merges 4 into d2, then tests d0, then branches if the last result was zero, then clears bit 2 of d2, then copies d2 to a fixed memory address, then returns.
- `poll_fire_button_toggle_portb`: Reads the CIAA_PRA register and tests bit 4 in a loop, branching to another routine when that bit is clear.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `step_motor_track_position`: Compares the target track in d0 with the current position in a global variable and exits if equal.
- `toggle_ciab_bits_and_loop`: Computes a loop count by negating d0, shifting right by 1, and subtracting 1.
- `modify_port_bits`: Modifies bit patterns in a hardware port register by performing bitwise OR and AND operations with rotation calculations, conditionally clearing specific bits based on input parameters.
- `read_disk_track_bitstream_checksum_2`: Initializes the disk controller by writing to DSKLEN, DSKPTH, and INTREQ registers, then reads 5111 words from a fixed memory address in five passes of 511 words each.
- `read_disk_track_bitstream_checksum`: Calls another routine with track number four, then reads 5111 words from a fixed address in five passes of 511 words each, extracting every other bit with mask 21845, shifting left by one, and combining pairs into bytes written to a buffer.
- `frag_addi_rts`: Short code fragment that adds 6144 to a fixed memory address, then returns.
- `frag_subq_bsr_dbra_rts`: Short code fragment that subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_bset_move_rte`: Short code fragment that sets bit 0 of a fixed memory address, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_bclr_beq_rts`: Short code fragment that clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `parse_ilbm_form_chunk`: Parses an IFF FORM/ILBM structure pointed to by a0, checking for the FORM and ILBM four-character tags and branching to failure if either is missing.
- `frag_lea_adda_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a5, then adds the memory at a0 (advancing a0) to a0, then jumps to another point in the code.
- `convert_chunky_to_planar_pixels`: Reads a chunk count from the first word at a0, divides it by three to get the number of pixels, then loops that many times reading three bytes per pixel from a3.
- `copy_blocks_from_header_data`: Checks that a structure pointer in a5 is non-null and that the byte at offset 10 equals 1, then reads a count from offset 2 clamped to a maximum of 200.
- `copy_or_fill_byte_blocks`: Reads a signed byte count from the source buffer in a0; if non-negative it copies that many bytes from a0 to a1, and if negative it duplicates the next single byte into a1 that many times.
- `tile_copy_four_destinations`: Copies 19 words per row from the source in a0 to four destination buffers starting at a1, with offsets of 0, 9376, 18752, and 28128 bytes respectively, advancing each destination by 2 extra bytes between rows.
- `tile_copy_five_destinations`: Copies 19 words per row from the source in a0 to five destination buffers starting at a1, with offsets of 0, 9376, 18752, 28128, and 37504 bytes respectively, advancing each destination by 2 extra bytes between rows.
- `parse_ilbm_body_chunks`: Validates a FORM ILBM header, scans BMHD, CAMG and BODY chunks, decodes packed pixel data from the CAMG chunk, and tiles the result into a destination buffer via a copy routine for up to 200 rows.
- `xor_words_across_planes`: Reads a count from the command buffer in a0 and loops that many times, each iteration reading an offset word whose low 2 bits select a pair of destination planes spaced 9376 bytes apart from four base pointers derived from a1.
- `wait_for_vblank_dma_sync`: Saves all registers, writes 33408 to DMACON at offset 150 of the custom chip base, then polls INTREQR at offset 18 up to 2 times waiting for bit 5 to be set.
- `update_bomb_jack_state`: Processes joystick input flags from the structure at offset 354 or 360 (selected by a flag at offset 5582) to update Bomb Jack's horizontal and vertical position coordinates, sets movement direction flags at offset 22, and decrements a movement timer at offset 24.
- `process_game_state_and_input`: Dispatches on a state word at offset 8 of the structure in a6, copying sprite data from a source table into chip memory for state 4, triggering a palette fade effect with COLOR00 and COLOR16 for other active states, and processing keyboard input including character 'Q' to toggle flags and manage a message queue.
- `update_bombjack_state_machine_2`: Manages a multi-phase state machine for a character, selecting animation frame indices based on a countdown timer at offset 5186 of the structure in a6.
- `process_player_input_and_movement`: Reads joystick state, sets a fire flag at offset 254, cycles through four color-palette stages writing to COLOR20 and COLOR24 when the fire button is pressed and a counter at offset 68 is nonzero, then moves two player positions by plus or minus 2 pixels with boundary checks against offsets 380 and 390, cycling animation frame indices between 0-5 and 6-11 based on countdown timers.
- `update_bombjack_state_machine`: Manages a multi-phase state machine for a character, selecting animation frame indices based on a countdown timer at offset 5186 of the structure in a6 and writing direction or action codes to offset 280.
- `combine_tile_planes_by_or_2`: Combines two tile-plane bitmaps into a destination buffer by OR-ing their pixels.
- `combine_tile_planes_by_or`: Reads word offsets from a table pointed to by a4, indexes into two base pointers in d6 and d5 via a lookup table at d7, and OR-combines 32-bit longwords from four source planes into a destination buffer.
- `composite_sprite_bitmask_layers_2`: Composites sprite bitmask layers by iterating over 9 groups of 10 entries, using word indices from a table via a base pointer to look up source addresses in two separate data tables.
- `composite_sprite_bitmask_layers`: Iterates over 10 groups of 9 entries, using word indices from a table via a base pointer to look up source addresses in two separate data tables, then OR-combines four longwords from each pair of sources into a destination buffer at stride 40 bytes per entry.
- `update_fragment_positions_animations`: Iterates over fragments dispatched by type (2, 3, or others), updating each fragment's screen coordinates based on direction flags stored in the high nibble of its position word, cycling animation frame indices between bounds, and handling boundary checks against global scroll values to set new directions or deactivate fragments.
- `update_fragment_positions_directions`: Updates each fragment's screen position by adjusting its X and Y coordinates based on a direction encoded in the upper nibble of a flags word at offset 6, cycling an animation frame index at offset 4 between values 57 and 64 when a global flag is set.
- `update_fragment_position_and_direction`: Updates a fragment's screen position by adjusting its X and Y coordinates based on a direction encoded in the upper nibble of a flags word, cycling through four diagonal movement vectors.
- `frag_move_eori_andi_bne_bra`: Short code fragment that copies d2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d2, then exclusive-ors 1 into d2, then copies d2 to the memory at an offset from a1, then masks d2 with 1, then branches if the last result was not zero, then copies 26 to the memory at an offset from a1, then jumps to another point in the code.
- `update_fragment_position_and_animation`: Updates fragment position by modifying coordinates based on direction flags, adjusts animation frames using sprite indices, and handles collision detection with tile boundaries while managing vertical movement constraints.
- `process_bomb_explosion_direction`: Processes bomb explosion events by reading sprite data from a table indexed by a masked counter, writing explosion coordinates into two parallel output buffers at an offset derived from a timer value, and computing one of eight directional vectors (1 through 8) from the position delta between two coordinate pairs stored in registers a0 and a3.
- `resolve_bomb_direction_collision`: Reads sprite data from a table indexed by the low seven bits of d0, writes position and clears a companion field in two display-buffer tables, then accumulates a global counter.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `handle_keyboard_scan_interrupt`: Saves registers and checks whether a word at offset 12 of the structure in a6 is zero; if so it reads byte 50 and dispatches on values 89 (clears a global word, sets fields at offsets 164 and 8) or 80 (sets offset 12 to 1).
- `frag_cmp_bgt_clr_bra`: Short code fragment that compares d0 with 6, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `initialize_sprite_entry_fields`: Reads a word from offset 352 of the structure in a6 and scans through entries starting at offset 3082 looking for one whose first word equals 32766.
- `process_tile_collision`: Reads a tile type word from memory at an offset computed from d5 and a pointer in a6, then compares it against values 6, 7, 9, 13, 12, 5, and 8.
- `update_collision_state`: Loops through up to 24 entries in a coordinate table pointed to by offset 302, comparing each entry's two words against adjusted coordinates from offset 3082 (masked and optionally shifted by direction flags in d5).
- `manage_timer_events`: Writes the byte value 2 into a buffer through a pointer at offset 5624 of a6, then tests a word counter at offset 190; if nonzero it decrements that counter and, when it reaches zero, writes the byte value 5 into the same buffer via the same pointer.
- `set_position_coordinates`: Reads two words from offsets 3082 and 3084 of a6, masks each with 65520, then adjusts them by subtracting or adding 16 based on bits 0 and 1 of d5 and the value at offset 380.
- `process_game_coordinates`: Checks two timer words at offsets 190 and 186 for zero, then reads coordinate words from offset 3082 masked with 65520.
- `calculate_score_first_player`: Starts with base 47 and adds four byte values from offsets 79, 82, 80, and 85 of a6.
- `calculate_score_second_player`: Identical logic to the first player score routine but reads from different offsets: base 47 plus bytes at offsets 109, 112, 110, and 115 of a6.
- `compute_bonus_value`: Sums a base of 47 with bytes at offsets 139, 142, 140, and 145 of the structure in a6, adds the byte at offset 144 halved minus one (clamped to zero if negative), then decodes three BCD digits from offsets 120, 121, and 122 into a value that is halved and clamped to a maximum of 5.
- `frag_btst_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then copies the top of the stack to a0, then returns.
- `read_joystick_input`: Reads a byte from offset 50 of a6, masks it with 127 for direction comparison and 128 for fire button state.
- `update_position_flags`: Reads a word from offset 362 of a6 and masks with 57344 to test upper bits.
- `handle_joystick_state`: Reads the CIAA joystick data register at a fixed address and the custom chip JOY1DAT register, extracting direction bits and fire button state.
- `compare_and_increment_record_field`: Loads a pointer from offset 5372 of the structure in a6, reads a word from offset 354 into d1, and tests a global flag at offset 5572.
- `fill_record_and_reset_display`: Advances a pointer in a1 by four bytes, increments a counter at offset 4928 from a6, stores two words from d1 and d2 into the record, then increments a second counter at offset 4932.
- `frag_move_rts`: Short code fragment that copies a1 to the memory at an offset from a6, then returns.
- `process_buffered_input_records`: Checks a flag word at offset 354 from a6 and bit 15 of a word at offset 360; if the flag is set it writes -16 to offset 164 and clears four state words.
- `handle_cia_joystick_interrupt`: Clears the disk-change interrupt bit in the custom interrupt request register, then checks CIAA interrupt control register bit 3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_jmp`: Short code fragment that adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `initialize_audio_and_dma_registers`: Sets a word to 256 in a data structure, clears several long-word fields, stores a code pointer, then writes volume 127, period 1, and length 0 to all four Amiga audio channel registers (AUD0 through AUD3).
- `increment_global_word_counter`: Swaps the upper and lower 16 bits of d0 and stores the result into a global variable at offset 2 of a structure.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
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
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `parse_sprite_data_stream`: Reads opcodes from a data stream pointed to by a5, dispatching on opcode values to set sprite properties such as position at offset 70, animation speed at offset 72, frame rate at offset 98, and collision flags.
