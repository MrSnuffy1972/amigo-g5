# Game 6100 (cardiaxx (1993)(team 17)[cr trsi]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06100). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913420 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 76 of 76 named (0 author symbols), 76 of 76 described (19 by rule, 54 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1094 of 1094 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 5120 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2079 of 2079 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 32869 |
| code | 13042 |
| data | 791731 |
| padding | 2 |
| unused | 75776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cardiaxx (1993)(Team 17)[cr TRSi].adf:bootblock | 1 | 16 | 1 |
| logged disk load from Cardiaxx (1993)(Team 17)[cr TRSi].adf boot-block load | 1 | 94 | 3 |
| logged disk load from Cardiaxx (1993)(Team 17)[cr TRSi].adf boot-block load | 1 | 607 | 25 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1343 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Cardiaxx (1993)(Team 17)[cr TRSi].adf bytes 301056-306176 (code never loaded by a reference run) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |

## Cases handled

- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: custom-format (non-DOS) disk, 1610 non-empty blocks: matched against track-loaded segments
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: the boot block reads 4096 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: the boot block reads 33792 bytes from disk offset 0 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 973 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: bytes 301056-306176 look like code no run loaded: recovered position-independently (load address unknown)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: 3 logged loads cover 38912 bytes of the image
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: 17 track-loaded blocks found in recovered runtime segments and classified through them
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 66-316 (bytes 33792-162304) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.63)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 328-328 (bytes 167936-168448) outside the filesystem hold data, not code (opcode density 0.039, entropy 4.14)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 332-332 (bytes 169984-170496) outside the filesystem hold data, not code (opcode density 0.043, entropy 4.62)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 340-511 (bytes 174080-262144) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.54)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 529-553 (bytes 270848-283648) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.57)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 577-584 (bytes 295424-299520) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.35)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 599-632 (bytes 306688-324096) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.37)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 634-1035 (bytes 324608-530432) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.32)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1037-1050 (bytes 530944-538112) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.20)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1052-1058 (bytes 538624-542208) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.51)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1060-1124 (bytes 542720-576000) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.94)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1126-1126 (bytes 576512-577024) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.32)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1130-1157 (bytes 578560-592896) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.79)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1159-1187 (bytes 593408-608256) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.96)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1189-1217 (bytes 608768-623616) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.86)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1219-1247 (bytes 624128-638976) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.71)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1249-1270 (bytes 639488-650752) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.96)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1272-1301 (bytes 651264-666624) outside the filesystem hold data, not code (opcode density 0.032, entropy 5.22)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1304-1321 (bytes 667648-676864) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.65)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1324-1341 (bytes 677888-687104) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.02)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1344-1401 (bytes 688128-717824) outside the filesystem hold data, not code (opcode density 0.042, entropy 5.78)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1416-1545 (bytes 724992-791552) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.71)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1560-1586 (bytes 798720-812544) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.47)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1592-1606 (bytes 815104-822784) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.85)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1612-1626 (bytes 825344-833024) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.50)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1632-1679 (bytes 835584-860160) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.88)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1704-1728 (bytes 872448-885248) outside the filesystem hold data, not code (opcode density 0.028, entropy 4.69)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1736-1748 (bytes 888832-895488) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.46)
- cardiaxx (1993)(team 17)[cr trsi]/Cardiaxx (1993)(Team 17)[cr TRSi].adf: blocks 1756-1759 (bytes 899072-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.91)
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 122 bytes, added as run-time units
- 1 never-loaded region(s), 5120 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cardiaxx (1993)(Team 17)[cr TRSi].adf:bootblock

- `load_and_jump_chip_programs`: Loads two programs into chip RAM by issuing DoIO commands with command code 2, setting load address, length, and checksum fields in the IORequest at a1.

### logged disk load from Cardiaxx (1993)(Team 17)[cr TRSi].adf boot-block load

- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Cardiaxx (1993)(Team 17)[cr TRSi].adf boot-block load

- `invoke_supervisor_exception_zero`: Complements bit zero of a byte pointed to by a6, sets d0 to the value 235 by OR-ing with immediate values, loads the address of the next instruction into a0, stores that address into absolute location 128 (the supervisor stack pointer), and executes trap zero to enter the supervisor call vector.
- `initialize_and_decompress_startup_data`: Disables interrupts by writing 32767 to INTENA and INTREQ, sets COP2LCH to one, enables DMA via DMACON, clears COLOR00, raises the interrupt priority level to 2, then calls a decompression routine on a PP20-compressed block located at offset 5212 from a PC-relative table.
- `decompress_pp20_data_block`: Checks that the first longword at a0 equals the fourcc 'PP20', then enters a decompression loop that reads encoded tokens via helper routines, copies literal bytes or back-references from previously decoded output into a destination buffer pointed to by a3/a2, and continues until the output pointer reaches the start boundary.
- `frag_lsr_beq_rts`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_beq_roxl_dbra_rts`: Short code fragment that loads 0 into d1, then shifts d5 right by 1, then branches if the last result was zero, then rotates d1 left through the extend flag by 1, then loops back while counting down d0, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `decompress_data_block`: Decompresses data by calling helper routines that read encoded tokens from a table indexed in a5.
- `frag_bsr_move_addq_dbra_cmpa_bcs_rts`: Short code fragment that calls another routine, then copies d1 to d3, then adds 1 to d2, then copies an indexed entry from a3 to the memory just below a3 (moving a3 down), then loops back while counting down d2, then compares a2 with a3, then branches if the carry flag is set, then returns.
- `probe_hardware_and_set_vectors`: Reads a word from a global variable at 11020, adds 4 to it, then issues two supervisor trap #15 calls with function codes 2 and 4 in a loop of 2 iterations checking for a nonzero result.
- `draw_seven_fixed_sprites`: Calls a drawing routine seven times with hardcoded byte indices (11, 15, 0, 3, 8, 14, 6) and increasing x-positions (9, 12, 15, 18, 20, 23, 26), all at y-position 0 and using the same base address in d5, to render a fixed set of sprites.
- `draw_two_sprites_from_counter`: Reads a 16-bit global variable, divides it by 10 to obtain a quotient and remainder, then calls a drawing routine twice at y-position 38 with x-positions derived from the quotient (offset by 28) and the remainder (offset by 28), using the same base address in d5.
- `compute_sprite_pair_position`: Computes a source graphics address from a byte index in d2 by dividing by 14 and combining quotient and remainder offsets, then writes color control values at offsets 98, 100, and 102 of the structure in a5.
- `initialize_sprite_pair_entries`: Initializes two sprite entries in a structure pointed to by a5, writing control values at offsets 64-70 and color registers at offsets 98, 100, and 102.
- `initialize_sprite_with_grid_position`: Computes a grid position from d2 by dividing by 14 to get a row and using the remainder for column offset, then adjusts the base address at 32832 accordingly with special handling when the row equals 2.
- `initialize_seven_sprites_sequentially`: Calls another routine seven times in sequence, each time setting d2 to a different grid index (11, 15, 0, 3, 8, 14, 6), d0 to an increasing x-coordinate value (9, 12, 15, 18, 20, 23, 26), d1 to zero, and d5 to a constant of 3580, thereby initializing seven sprites at fixed positions.
- `handle_timer_interrupt_countdown`: Saves all registers, then checks a global byte at a fixed address; if nonzero it decrements a counter at a fixed address unless that counter equals 1.
- `dispatch_screen_state`: Reads a global state variable and branches on its value (zero, one, two, or other).
- `subtract_bcd_digits_from_table`: Sets a global word at a fixed address to 5 and checks it; if nonzero it skips the main work.
- `compare_and_increment_bcd_table`: Sets a global word at a fixed address to 5 and checks it; if nonzero it skips the main work.
- `decrement_bcd_table_entries`: Sets a global word at a fixed address to 5 and checks it; if nonzero it skips the main work.
- `initialize_chip_memory_and_cop`: Copies four data blocks from chip RAM source addresses to destination addresses in chip RAM (a large block, a smaller block, a word table with stride, and a byte array), then copies a small buffer backward into the end of a chip memory region.
- `frag_move_add_rts`: Short code fragment that copies 7936 to a fixed memory address, then copies 38144 to a fixed memory address, then copies d1 to a fixed memory address, then copies 32768 to d1, then copies a0 to a fixed memory address, then copies 33296 to a fixed memory address, then copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then adds d0 to d1, then returns.
- `frag_btst_beq_move_rts`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a fixed memory address, then copies 16384 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_run_length_encoded_data`: Reads a 32-bit count from a0 into d0, then enters a loop that reads a control byte and a data byte.
- `initialize_and_run_main_loop`: Sets up the Amiga custom chips by disabling DMA, enabling blitter DMA with specific bit patterns, clearing interrupt requests, saving and replacing a vector, then calls several initialization subroutines.
- `run_frame_update_pipeline`: Calls several subroutines in sequence: first processes queued data, then copies four consecutive words from one global region to another at an offset of eight bytes.
- `process_queued_data_record`: Tests a global counter and if non-negative loads seven words from a pointer into consecutive globals, advances the pointer, adds three of those values to separate accumulator globals, decrements the counter, and masks three other globals with 254 before returning.
- `compute_cross_product_scaled`: Multiplies two input pairs (d0 by d4, d1 by d5) and another pair (d0 by d5, d1 by d4), subtracts one 32-bit product from the other, then arithmetic-shifts both results right by 7 to produce a scaled cross-product difference in d0 and sum in d2.
- `project_shape_vertices_to_screen`: Loops over shape entries from the parameter block in a6, reading three vertex indices from an index table and fetching their coordinates from two coordinate tables.
- `update_coordinate_bounds`: Compares d1 against two global word variables at offsets 44 and 46, updating each to the larger or smaller value respectively.
- `compute_cross_product_variant`: Performs the same pair of signed multiplications as R2 using registers d0, d1, d4, and d5, subtracts one 32-bit result from the other, and arithmetic-shifts both outputs right by 7; this is a second copy at a different address with identical logic.
- `compare_fragments_and_update_bounds`: Saves all registers, swaps coordinate pairs if needed so that one ordering is guaranteed, calls another routine to compare them, then updates four global bounding-box variables at offsets 34 through 38 with the extreme values from both sets of coordinates before calling a blit helper.
- `blit_rectangle_with_clipping`: Saves registers, computes source and destination addresses for a blit using a stride of 42 pixels per row, determines clipping flags by comparing coordinate pairs in d2/d3 against d0/d1, waits for the blitter via a subroutine call, then writes BLTCON0 with control value 2906, sets up BLTAMOD, BLTBMOD, BLTCPTH, BLTDPTH, and BLTSIZE registers, and stores a copy of the register values into a global buffer.
- `program_blitter_from_table_entries`: Reads a count from a global word at offset 1320, then loops that many times reading ten words or longwords from a data table and writing them to Amiga blitter registers (BLTBMOD, BLTAPTH, BLTAMOD, BLTADAT, BLTAFWM, BLTCON0, BLTCON1, BLTCPTH, BLTDPTH, BLTCMOD, BLTDMOD, BLTSIZE) at fixed values for BLTADAT and BLTAFWM.
- `frag_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `interpolate_and_store_at_360`: Clamps a coordinate pair against the constant 360 and performs linear interpolation between two endpoint values using the ratio of remaining distance to total distance.
- `interpolate_and_store_at_32`: Clamps a coordinate pair against the constant 32 and performs linear interpolation between two endpoint values using the ratio of remaining distance to total distance.
- `interpolate_and_store_at_240`: Clamps a coordinate pair against the constant 240 and performs linear interpolation between two endpoint values using the ratio of remaining distance to total distance.
- `interpolate_value_along_axis`: Performs linear interpolation: given endpoints d1 and d3 with a target range up to 30, computes d0 plus the product of (30 minus d1) times (d2 minus d0) divided by (d3 minus d1), returning the result in d0.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `clamp_coordinate_pairs_to_range`: Clamps four global word variables at offsets 3486 through 3492 so that each stays between 30 and 240 inclusive, skipping any that equal negative one.
- `frag_cmpi_beq_move_bsr_rts`: Short code fragment that compares a fixed memory address with 65535, then branches if the last result was zero, then copies 352 to d0, then copies a fixed memory address to d1, then copies 352 to d2, then copies a fixed memory address to d3, then calls another routine, then returns.
- `frag_cmpi_beq_move_bsr_rts_2`: Short code fragment that compares a fixed memory address with 65535, then branches if the last result was zero, then copies 32 to d0, then copies a fixed memory address to d1, then copies 32 to d2, then copies a fixed memory address to d3, then calls another routine, then returns.
- `filter_shapes_by_type_and_sum`: Loops over shape descriptors from a6, reading a type field and skipping entries whose type is not one.
- `compute_cross_product_area_test`: Computes two cross products from six coordinate registers to determine the signed area relationship between rectangles.
- `sort_table_entries_by_key`: Iterates over a table of 8-byte records starting at a global address, comparing each record's word at offset 0 against the word at offset 8; when the offset-8 value exceeds the offset-0 value and is not the sentinel 22136, it swaps the two 4-byte halves within the record and also swaps corresponding entries in a parallel table, then advances by 8 bytes per iteration until the counter reaches zero.
- `process_coordinate_table_entries`: Checks a sentinel value and a global countdown, then loops over eight-byte table entries; for each entry with a type of zero it initializes blitter dimensions to 400 by 200, resets clipping bounds to 65535, reads coordinate pairs from a six-byte-per-entry lookup table via index pointers, calls a comparison routine for each pair, then sets a flag and calls further subroutines.
- `blit_scroll_rows_with_blitter`: Increments a scroll counter, computes source and destination addresses for two blitter transfers using row offsets derived from global dimension variables, then programs the Amiga blitter registers (BLTAPTH, BLTDPTH, BLTCON0, BLTCON1, BLTSIZE, BLTAMOD, BLTDMOD) to copy a region.
- `blit_single_row_copy`: Saves registers, adds d3 to d0 for width and offsets both address pointers by d2, calls a blitter-wait subroutine, then writes BLTAPTH from a0, BLTBPTH and BLTDPTH from a1, sets BLTAMOD and BLTBMOD from d5 and d4, programs BLTCON0 to 3580 with BLTCON1 zero, and sets BLTSIZE from the computed width before restoring registers.
- `set_up_blitter_fill_rectangle`: Checks a global flag at offset 4298, then computes source and destination addresses from coordinate pairs in a six-byte-per-entry table, subtracting 32 from each x-coordinate.
- `blit_rectangle_control_b5_a`: Saves registers, skips if source and destination coordinates match, computes a source address using stride 168 per row, determines clipping direction flags by comparing coordinate pairs, calls a blitter-wait subroutine, then programs BLTCON0 with value 2906 along with BLTAMOD, BLTBMOD, BLTCPTH, BLTDPTH, and BLTSIZE registers for the blit operation.
- `blit_rectangle_control_b0_a`: Saves registers, skips if source and destination coordinates match, computes a source address using stride 168 per row, determines clipping direction flags by comparing coordinate pairs, calls a blitter-wait subroutine, then programs BLTCON0 with value 2826 along with BLTAMOD, BLTBMOD, BLTCPTH, BLTDPTH, and BLTSIZE registers for the blit operation.
- `swap_bitplane_pointer_tables`: Toggles a direction flag by complementing a global word; depending on whether the result is zero, loads one of two base addresses into four consecutive pointer variables spaced 42 bytes apart.
- `unpack_level_data_block`: Reads a pointer from a global variable into a0, then sequentially unpacks eight longwords and nine words from that source into various global variables.
- `frag_movea_cmpi_bne_lea_move_bra`: Short code fragment that copies a fixed memory address to a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies the memory at a0 (advancing a0) to a fixed memory address, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `sync_vpos_compare_nibble_tables`: Loops 16 times, each iteration waits for the low byte of the vertical backlight register at offset 6 in the custom chip area to reach 255 and then leave 255, then calls a nibble-comparison routine first on a table at offset a fixed address against a global reference, then on 15 four-byte entries starting at offset a fixed address against the same reference.
- `wait_vposr_sync_compare_table`: Loops 16 times, each iteration waiting for bit 0 of the byte at address a fixed address to become set and then clear before calling a nibble-comparison routine on two source tables (one with stride 2 bytes, one with stride 4 bytes over 15 entries).
- `adjust_value_nibble_by_nibble`: Compares three nibbles of the 16-bit value pointed to by a0 against the same nibbles of the 16-bit value pointed to by a1: first the high bits masked with 3840, then the middle bits masked with 240, then the low bits masked with 15.
- `blit_vertical_strip_region`: Clamps a global start value to a minimum of 30 and an end value to a maximum of 240, computes source and destination pointers from two global base addresses using stride calculations with multipliers 168 and 160, calls a blitter-wait subroutine, then programs BLTAPTH, BLTDPTH, BLTAMOD to 65534, BLTCON0 to 2544, and BLTSIZE from the clamped range before returning.
- `blit_two_fixed_bitmaps_via_blitter`: Performs two identical blitter transfers: the first copies from a source bitmap at a fixed chip address to a destination loaded from a global pointer, and the second copies from a different fixed source to the same destination.
- `configure_blitter_transfers`: Repeatedly loads a source address from a global pointer, calls another routine to compute the result, then writes that value into BLTAPTH and BLTDPTH, zeroes BLTCON0/BLTCON1 via DMACONL and DMISTOP, sets BLTSIZE, and repeats for three blocks with different control words (first 16724, then two identical 30762 values) and source addresses at chip memory offsets a fixed address and a fixed address.
- `write_credits_text_string`: Loads a global pointer into a0, subtracts 4 from it, then stores nine 32-bit immediate values sequentially through the pointer to write the ASCII string ' FOR JULIE, FROM ADAM...   ' (with surrounding spaces) into memory at that location.
- `frag_movem_tst_beq_subq_movea_jsr_move`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then copies 16 to a fixed memory address, then returns from the exception.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address (8 times in a row), then returns.
- `clear_chip_memory_block`: Loads a counter of 9215 into d0 and a base address of chip memory offset a fixed address into a0, then loops writing four zero longwords per iteration (16 bytes) until the counter reaches -1, effectively clearing approximately 36860 bytes of chip memory to zero.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `tiny_movea_rte`: Small routine of 2 instructions that copies (a7)+ to a6, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_joystick_trigger_bit`: Clears the bit selected by d0 in the byte at d1 and stores the result back through a6, then tests bit 2 of CIAA interrupt control register (offset 3841 from a6); if set it masks d1 with 127, decrements d5 as a countdown, and loops waiting for bit 5 of the same register to clear before returning.
