# Game 6142 (cosmic pirate (1988)(zippo games)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06142). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921344 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 73 raw-word lines |
| Functions named and described | pass, 178 of 178 named (0 author symbols), 178 of 178 described (82 by rule, 85 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 592 of 592 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3160 of 3160 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 77238 |
| code | 12648 |
| data | 825627 |
| padding | 199 |
| unused | 5632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cosmic Pirate (1988)(Zippo Games).adf:bootblock | 1 | 103 | 2 |
| logged disk load from Cosmic Pirate (1988)(Zippo Games).adf boot-block load | 1 | 154 | 7 |
| logged disk load from Cosmic Pirate (1988)(Zippo Games).adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1722 | 107 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 523 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 534 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 0 |

## Cases handled

- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: custom-format (non-DOS) disk, 1747 non-empty blocks: matched against track-loaded segments
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: the boot block reads 1024 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: the boot block reads 71680 bytes from disk offset 15360 to an address (found statically); recovered as a unit
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 213 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 81 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 274 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: 2 logged loads cover 72704 bytes of the image
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: blocks 2-10 (bytes 1024-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: blocks 24-29 (bytes 12288-15360) outside the filesystem hold data, not code (opcode density 0.012, entropy 5.09)
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: blocks 170-695 (bytes 87040-356352) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.88)
- cosmic pirate (1988)(zippo games)/Cosmic Pirate (1988)(Zippo Games).adf: blocks 697-1759 (bytes 356864-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.35)
- 2 static segment(s), 320 bytes: code static descent found outside every recovered unit (RECOV_STATIC)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cosmic Pirate (1988)(Zippo Games).adf:bootblock

- `install_coplist_and_decrypt_code`: Installs a custom COPPER list by copying display data into chip RAM at a fixed address and control data into chip RAM at a fixed address, then writes the address of that COPPER list to the COPPER jump register.
- `update_timer_on_interrupt`: Reads the custom interrupt request register and checks bit 5; if set, adds 10 to a global timer value, resetting it to a fixed base when it exceeds a threshold, then stores the low and high words of the timer at offsets 18 and 22 of a structure in chip memory.

### logged disk load from Cosmic Pirate (1988)(Zippo Games).adf boot-block load

- `process_disk_sector_checksum`: Saves registers, calls another routine to get a disk sector value, and if it differs from a stored global sets up an I/O request with command 2, buffer address at chip RAM offset e408, length 1024, and executes it via DoIO.
- `process_bit_flags_and_copy`: Calls another routine four times to build a 32-bit value in d1, then iterates over a 256-entry loop testing individual bits against a local flag array and setting entries to 0 or 1 accordingly.
- `frag_move_cmpa_bcs_movea`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then compares a3 with 59912, then branches if the carry flag is set, then copies 59400 to a3.
- `issue_disk_read_command`: Sets up an IORequest structure by storing a global address as the data buffer, advancing that global by 512 bytes, setting the sector number to 59400 and length to 512, sets the command word to CMD_READ (2), then calls DoIO via the exec library.
- `frag_movea_clr_move_add_dbra_rts`: Short code fragment that copies 58376 to a0, then clears d0, then copies 127 to d1, then adds the memory at a0 (advancing a0) to d0 (2 times in a row), then loops back while counting down d1, then returns.
- `frag_bset_ori_movea_jsr_move`: Short code fragment that sets bit d1 of an indexed entry from a2, then merges 240 into d7, then copies a fixed memory address to a6, then calls another routine, then copies an address to a7, then copies 60712 to a0, then copies 17919 to d0.
- `rotate_longword_table_entries`: Loops over a table of longwords pointed to by a0 for d0 iterations, computing a running accumulator in d2 that increments each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_and_btst_beq_movea_jmp_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with a fixed memory address, then tests bit 4 of d1, then branches if the last result was zero, then copies an address to a5, then jumps to the address in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_move_rts`: Short code fragment that copies 67484 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns (2 times in a row).
- `frag_movea_move_dbra_rts`: Short code fragment that copies 70132 to a0, then copies a fixed memory address to a1, then copies a fixed memory address to a2, then copies 391 to d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `clear_chip_memory_blocks`: Walks a table of entries, each containing a size and flags, clearing blocks of chip memory to zero when bit 16 of the flags is set.
- `frag_move_bra_5`: Short code fragment that copies 0 to a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_rts`: Short code fragment that copies 240 to a fixed memory address, then copies 15 to a fixed memory address, then jumps to another point in the code, then returns.
- `frag_movea_move_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a1, then copies 334 to d0, then copies 7 to d7, then copies the memory at a0 to an indexed entry from a2, then copies the memory at a0 (advancing a0) to an indexed entry from a1, then adds 4 to a1, then adds 4 to a2, then loops back while counting down d7, then returns.
- `frag_movea_move_addq_dbra_rts_2`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a1, then copies 366 to d0, then copies 7 to d7, then copies the memory at a0 to an indexed entry from a2, then copies the memory at a0 (advancing a0) to an indexed entry from a1, then adds 4 to a1, then adds 4 to a2, then loops back while counting down d7, then returns.
- `replicate_word_to_offsets`: Loops 16 times reading a word from the buffer in a0 and writing it to three fixed offsets (106, 170, and 530) within two separate structures pointed to by global pointers loaded into a1 and a2.
- `populate_dual_structure_fields`: Calls three subroutines with fixed data addresses, then writes four 32-bit values (offset by a global base) as paired high/low words into two parallel structures at offset 24.
- `store_word_pair_with_stride`: Calls another routine, then loops twice storing the low word of d3 at offset 402 and its high word at offset 406 within the structure in a0.
- `frag_move_movea_bsr`: Short code fragment that copies a fixed memory address to d3, then copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to d3, then copies a fixed memory address to a0.
- `frag_move_swap_addq_addi_dbra_rts`: Short code fragment that copies 426 to d1, then copies 2 to d0, then copies d3 to an indexed entry from a0, then swaps the halves of d3, then copies d3 to an indexed entry from a0, then swaps the halves of d3, then adds 8 to a0, then adds 44 to d3, then loops back while counting down d0, then returns.
- `initialize_coplist_and_display`: Copies 88 longwords from a source buffer into a display list, fills four coprocessor move entries with stride values derived from a global variable, then copies two groups of word-sized data (31 and 17 entries) from a ROM table into the list.
- `frag_movea_adda_move_clr_rts`: Short code fragment that copies a fixed memory address to a0, then adds 286 to a0, then copies 2048 to the memory at a0, then clears the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then copies 96 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_movea_adda_move_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 286 to a0, then copies an address to a1, then copies 6 to d1, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d1, then returns.
- `setup_blt_and_jump`: Computes blitter source and destination pointers by adding offsets 1402 and 1674 to a global base address, sets both A and D modulo to 14, configures BLTCON0 with value 2544 and clears BLTCON1, stores 27213 into d6, then branches to another routine.
- `configure_blt_loop_transfer`: Calls another routine via a global function pointer, then loops 50 times configuring blitter destination and source paths from a global base address with modulo 30, BLTCON0 set to 2544, BLTCON1 cleared, and size 27205 in d6.
- `setup_blt_multi_line_transfer`: Searches a null-terminated table for a byte matching d0 to find an index, multiplies it by 24 to compute a source address from a global base.
- `setup_blt_transfer_stride_132`: Calls another routine to compute values, then multiplies d2 by 132 and adds a global base address.
- `setup_blt_transfer_stride_40`: Calls another routine to compute values, then multiplies d2 by 40 and adds a different global base address than the stride-132 variant.
- `frag_moveq_movea_move_beq_cmp_addq_bra`: Short code fragment that loads 0 into d4, then copies 70070 to a0, then copies the memory at a0 (advancing a0) to d5, then branches if the last result was zero, then compares d0 with d5, then branches if the last result was zero, then adds 1 to d4, then jumps to another point in the code.
- `frag_mulu_add_rts`: Short code fragment that multiplies d4 by 24 (unsigned), then adds a fixed memory address to d4, then returns.
- `update_scroll_and_sprite_table`: Updates horizontal and vertical scroll offsets from global velocity variables, wrapping a frame counter modulo 64, then computes scaled screen coordinates using fractional arithmetic.
- `fill_sprite_word_table`: Loops 19 times, computing from a byte in d1 an index into a table via a2 and reading a word offset added to d7.
- `initialize_paired_word_arrays`: Loops 31 times calling an external routine with 512 in d0 to get a random value, storing it at two base addresses (one starting at absolute address and one offset by 64 bytes), then advancing both pointers by 2 each iteration.
- `initialize_single_array_pair`: Calls an external routine with 32 in d0 to get a value, doubles it, adds it to two base addresses to form output pointers, then calls the same routine twice more with 512 in d0, storing each returned word at both pointer locations and at offset 64 from each.
- `load_copper_list_via_doio`: Sets up an IORequest structure with command 2 (read) pointing to a global buffer address, calls exec.DoIO, then sums 256 longs from the buffer and compares against a global value.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then copies 85744 to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `calculate_camera_scroll_offsets`: Reads camera position from a structure pointer, applies velocity deltas to update the world offset, then computes parallax scroll values by subtracting base coordinates from current position and scaling them through bit shifts and masks into two global word variables.
- `adjust_coordinates_toward_targets`: Reads two coordinate values from global variables, subtracting 175 and 90 respectively, then compares each against entries in an indexed table selected by a byte at a global address.
- `populate_pointer_stride_arrays`: First loop writes a base address into a table pointed to by a global, incrementing by a stride from another global for a count of entries.
- `frag_bsr_bra`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `store_sprite_data_with_stride`: Loads a 32-bit value from a global variable, optionally adds a constant offset if another global exceeds 235, then stores the result as two 16-bit words at offsets 402 and 406 within a structure pointed to by a0, repeating this store twice with an 8-byte stride between iterations.
- `frag_move_add_bpl_addi_bra`: Short code fragment that copies a fixed memory address to d0, then adds a fixed memory address to d0, then branches if the last result was not negative, then adds 336 to d0, then jumps to another point in the code.
- `compute_tile_offset_from_position`: Compares a position value in d0 against 336, subtracting it if larger, then derives two separate values: one by XOR-ing with 15 and masking to 4 bits stored globally, another by shifting right 4 and left 1 stored at a different global offset, finally combining these with additional arithmetic into coordinate calculations.
- `compute_offset_from_threshold`: Compares d0 against 192; if greater or equal, subtracts 192 and stores the result in a global.
- `compute_scroll_delta_and_dispatch`: Stores constants 19 and 11 into four global words, then reads two position globals, shifts each right by 4 bits, and stores the results into two other globals.
- `iterate_counter_sequence`: Reads a global variable as a loop bound, then iterates from 0 up to that bound minus 1, calling another routine on each pass with an incrementing index in one register and the bound value, advancing two counters by 1 and decrementing the loop counter each iteration.
- `frag_moveq_move_subq_bra`: Short code fragment that loads 0 into d3, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then subtracts 1 from d4, then copies 0 to d1, then copies 11 to d2, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_moveq_move_addi_bra`: Short code fragment that loads 0 into d3, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then adds 11 to d4, then loads 0 into d1, then copies 11 to d2, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_moveq_move_subq_clr_bra`: Short code fragment that loads 0 into d3, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then subtracts 1 from d3, then clears d2, then copies 20 to d1, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_moveq_move_addi_clr_bra`: Short code fragment that loads 0 into d3, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then adds 20 to d3, then clears d2, then copies 20 to d1, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_addq_bsr_subq_bra`: Short code fragment that adds 1 to a fixed memory address (2 times in a row), then calls another routine, then subtracts 1 from a fixed memory address (4 times in a row), then jumps to another point in the code.
- `frag_subq_bsr_addq_subi_bra`: Short code fragment that subtracts 1 from a fixed memory address (2 times in a row), then calls another routine, then adds 1 to a fixed memory address (2 times in a row), then subtracts 1 from a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls frag_moveq_move_addi_bra, then jumps to another point in the code.
- `frag_movem_bsr_addq_dbra_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 1 to d2, then adds 1 to d4, then loops back while counting down d7, then returns.
- `frag_movem_bsr_addq_dbra_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 1 to d1, then adds 1 to d3, then loops back while counting down d7, then returns.
- `lookup_directional_offset_pairs`: Uses two global position values as indices into lookup tables to fetch paired word offsets, storing each pair into consecutive global variables, then computes screen-relative coordinates by subtracting base positions from current ones and scaling through shifts and masks.
- `update_tile_and_trigger_blt`: Stores d3 and d4 as tile coordinates, reads a tile-type byte from a map table indexed by those coordinates, and wraps them against boundary values of 12 and 21.
- `initialize_sprite_and_trigger_blt`: Loops through a sprite list comparing against a target value, initializes a found sprite structure with position data and type flags based on the input byte in d0, then writes to Amiga custom chip registers BLTAPTH, BLTSIZE, and BLTDPTH to trigger a blitter operation.
- `frag_move_clr_rts`: Short code fragment that copies 38 to a fixed memory address, then copies 82 to a fixed memory address, then clears a fixed memory address, then copies 2544 to a fixed memory address, then returns.
- `frag_clr_tst_beq_bmi_bset_bra`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then branches if the last result was negative, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_tst_beq_bmi_rts`: Short code fragment that sets bit 1 of a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then branches if the last result was negative, then sets bit 2 of a fixed memory address, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 3 of a fixed memory address, then returns.
- `frag_tst_bne_bmi_move_bsr_dbra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was negative, then copies 19 to d1, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then loops back while counting down d1, then returns.
- `advance_sprite_frame_and_blit`: Compares a type byte at offset 18 of the structure in a0 against a byte at offset 14, branching away if they differ.
- `set_blitter_source_destination_size`: Compares d2 against 42 and a global threshold; if within range, adds 42 to d7 (copied from d1), scales d0 by 4, writes d7 to BLTDPTH, writes the value at a6+d0 to BLTAPTH, and writes 3073 to BLTSIZE to start a blit.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_move_addq_cmp_bne_clr_mulu_movea_a`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with 20, then branches if the last result was not zero, then clears d0, then copies d0 to a fixed memory address, then multiplies d0 by 26 (unsigned), then copies an address to a0, then adds d0 to a0, then returns.
- `check_visibility_and_blit_sprite`: Looks up a sprite type from a table indexed by the input byte in d0, checks whether its screen coordinates fall within visible bounds (less than 19 horizontally and 10 vertically from camera), then calls a blitter setup routine four times with adjusted source pointers and dimensions.
- `pack_bitfield_from_registers`: Combines inputs in d0, d1, and d2 into a packed result in d5 by shifting d1 left 8 bits and OR-ing with d0 shifted right 1 for the upper word, then adding d2 to d1, extracting bit 8 as a flag shifted left 7, shifting d3 left 8, OR-ing with bit 0 of d0, and combining all parts.
- `frag_tst_bne_move_andi_bsr_rts_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d3, then masks d3 with 224, then calls another routine, then copies d3 to a fixed memory address, then returns, then jumps to another point in the code.
- `read_joystick_input_buttons`: Checks a global flag and, if zero, reads JOY0DAT or JOY1DAT depending on a controller-mode variable, then tests individual bits of the register value to set specific bits in a flags byte at d3.
- `copy_sprite_row_bytes`: Computes a source address from a character index in d0 offset into a table at an absolute address, then copies 7 bytes from that source to a destination buffer pointed to by a global pointer plus a word offset.
- `frag_move_rts_3`: Short code fragment that copies d6 to a fixed memory address, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies d6 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_rts_4`: Short code fragment that copies 33792 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1024 to a fixed memory address, then returns.
- `expand_tile_map_rows`: Reads a source tile-map pointer and a character-data pointer from globals, then copies five longwords per row (at offsets 0, 40, 80, 120, and 160 decimal) into a destination buffer across a nested loop of 200 outer rows and 10 inner columns.
- `interleave_word_data_with_padding`: Copies words from a source table into a destination buffer in a nested loop of 23 outer and 4 inner iterations, writing three words from the source (at offsets 0, 238, and 478 decimal) each followed by a zero word.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_bra`: Short code fragment that copies a fixed memory address to a1, then copies 2560 to d1, then jumps to another point in the code.
- `frag_movea_move_bsr_bra`: Short code fragment that copies a fixed memory address to a1, then copies 3840 to d1, then copies a fixed memory address to a0, then calls compute_bounding_box_across_planes (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies a fixed memory address to a0, then copies 1280 to d1, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies a fixed memory address to a0, then copies 1280 to d1, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_movea_move_bra_4`: Short code fragment that copies a fixed memory address to a0, then copies 1280 to d1, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_move_add_movea_adda`: Short code fragment that copies d1 to d2, then adds d1 to d2, then copies 80 to a2, then copies 160 to a3, then adds a1 to a2, then adds a1 to a3.
- `compute_bounding_box_across_planes`: Reads three pointers from an array indexed by d1 and d2 offsets, then for each of 320 elements (32 rows of 10) ORs the three longwords together and stores the result at offset 40 in each of the three destination structures.
- `compute_bounding_box_word_planes`: Similar to the longword version but operates on words: reads from a source table at two fixed offsets (3200 and 6400 bytes), ORs three words together, and stores the result at offset 40 in each of three destination buffers across a loop of 80 rows by 20 columns.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a3, then copies a fixed memory address to a4, then copies a3 to a5, then jumps to another point in the code.
- `copy_planes_and_build_pointer_table`: Copies three groups of 9 longwords from source planes separated by 8320 bytes into a destination buffer across 207 outer iterations.
- `frag_movea_bra_2`: Short code fragment that copies a fixed memory address to a3, then copies a fixed memory address to a4, then copies a3 to a5, then jumps to another point in the code.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_tst_beq_rts`: Short code fragment that copies a fixed memory address to a0, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a0, then returns.
- `frag_movea_rts`: Short code fragment that copies a fixed memory address to a0, then returns.
- `frag_movea_move_tst_beq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a fixed memory address to a1, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a fixed memory address to a1, then returns.
- `copy_cycling_sprite_frame_words`: Checks a global flag; if nonzero, increments a frame counter masked to values 0 through 3, then copies 3 words from a source table (selected by the frame index times 2) into a destination buffer at a global pointer plus offset 370 decimal.
- `decrement_timer_and_copy_display_list`: Decrements a countdown variable in memory; if it reaches zero, resets another counter to 1 and calls another routine.
- `compute_relative_screen_position`: Checks if a global mode equals 2 and returns early otherwise, computes horizontal and vertical deltas between two pairs of global coordinates with constant offsets subtracted, clamps each delta to a maximum range, then combines them into a packed result stored through two pointer globals.
- `frag_moveq_move_bsr_movea_bset_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies 16 to d2, then calls another routine, then copies a fixed memory address to a0, then copies d5 to the memory at a0, then copies a fixed memory address to a0, then sets bit 7 of d5, then copies d5 to the memory at a0, then returns.
- `initialize_cia_and_interrupts`: Writes zero to the CIAA control register and then 136 to the interrupt control register at the CIA base.
- `handle_cia_interrupt_request`: Saves registers, reads the interrupt request register at offset 30 of the custom chip base and masks it with 8 to clear that pending interrupt.
- `reset_copper_and_check_display_flag`: Saves d2, writes specific values to Copper and Blitter registers at fixed offsets from a1 (including setting bit 0 of the value at offset 3584), restores and rotates the saved byte into a global variable, then tests bit 0 at offset 3328 and if set clears offset 3584 and writes 136 to offset 3328 before branching back.
- `frag_move_rts_6`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `copy_interleaved_sprite_data_blocks`: Computes a source address from a table indexed by d0 shifted left 4 bits, then copies five longwords per iteration (at offsets 0, 40, 80, 120, and 160 decimal) into a destination buffer across a loop whose count comes from a word at an offset in the source table.
- `copy_sprite_entries_in_loop`: Computes an index from d0 shifted left by four, then loops a count of times copying five longwords each from a source structure into a destination structure at stride 50 bytes per iteration.
- `copy_sprite_entries_from_table`: Computes an index from d0 shifted left by four, loads source and destination base addresses plus a count from a table at fixed offsets.
- `copy_sprite_entries_in_loop_2`: Computes an index from d0 shifted left by four, loads source and destination base addresses plus a count from a table, then loops that many times copying five longwords each from five separate source offsets into consecutive destination slots spaced 40 bytes apart.
- `frag_cmp_bcc_movea_adda_bra`: Short code fragment that compares d0 with 10, then branches if the carry flag is clear, then copies a fixed memory address to a0, then adds 2280 to a0, then jumps to another point in the code.
- `copy_sprite_data_from_offsets`: If the index in d0 is less than 10, looks up source and destination offsets from two indexed tables, then copies 18 groups of 3 longwords each from five source regions (separated by fixed byte offsets) into a destination buffer with 50-byte stride between groups.
- `frag_clr_jsr_bsr_bra`: Short code fragment that clears a fixed memory address (2 times in a row), then calls another routine (2 times in a row), then jumps to another point in the code.
- `flush_disk_io_requests`: Repeatedly issues DoIO with command 14 on a global I/O request structure until the message port has no successor node, then sends command 15 and waits again.
- `frag_addq_move_jmp`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `decrement_or_increment_timer_counter`: Loads a base address into a0 and tests a signed word at a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_and_restore_global_variable`: Calls another routine three times with two reads and writes of a global word variable in between.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_cmp_bne_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with an address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_asr_add_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 right by 1, then copies d0 to the memory at an offset from a6, then adds d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then shifts d0 right by 1, then copies d0 to the memory at an offset from a6, then adds d0 to the memory at an offset from a6, then returns.
- `apply_velocity_with_screen_wrap`: Reads two longword velocities from offsets 108 and 112 of a structure pointed to by a6, calls another routine on each, adds them to positions at offsets 0 and 4, then wraps the results.
- `update_position_from_direction_table`: Sets bit 2 of a byte at a4, increments a counter at offset 66 of the structure in a6 masked to eight bits, and clears offset 86.
- `frag_tst_bmi_cmp_bcs_move_rts`: Short code fragment that tests d1, then branches if the last result was negative, then compares d1 with the memory at an offset from a6, then branches if the carry flag is set, then copies the memory at an offset from a6 to d1, then returns.
- `frag_move_neg_cmp_bcs_rts`: Short code fragment that copies d1 to d3, then negates d3, then compares d3 with the memory at an offset from a6, then branches if the carry flag is set, then copies the memory at an offset from a6 to d1, then negates d1, then returns.
- `frag_ori_rts`: Short code fragment that merges 152 into d1, then merges 154 into d1, then merges 24 into d1, then merges 88 into d1, then merges 110 into d1, then merges 152 into d1 (6 times in a row), then returns.
- `compute_direction_flags_from_position`: Compares the high bytes of horizontal positions at offsets 0 and 4 of two structures to build a four-bit direction code in d5, toggling bits for relative position.
- `advance_timed_event_index`: Increments a counter at offset 132 of the structure in a6 and compares it to a threshold at offset 130.
- `frag_addq_andi_bne_eori_rts`: Short code fragment that adds 1 to the memory at an offset from a6, then masks the memory at an offset from a6 with 31, then branches if the last result was not zero, then exclusive-ors 1 into the memory at an offset from a6, then returns.
- `periodically_advance_horizontal_position`: Increments a counter at offset 130 of the structure in a6 masked to two bits.
- `initialize_two_word_tables`: Clears a global word to zero, stores the address of the first table into a global pointer, then loops 16 times writing successive incrementing values as words into two separate tables starting at fixed addresses.
- `process_signed_table_entries`: Toggles a direction flag in a global word and selects one of two source tables accordingly.
- `parse_bytecode_stream`: Iterates through a bytecode stream, dispatching opcodes including immediate-value loads, subroutine calls via a return-address table at offset a fixed address, and literal byte copying into an output buffer, until a terminator is reached.
- `handle_input_byte_dispatch`: Reads a byte from a pointer in a6 and exits if zero.
- `frag_move_rts_7`: Short code fragment that copies the memory at a6 (advancing a6) to a fixed memory address, then returns.
- `frag_move_bsr_jsr_dbra_clr_rts`: Short code fragment that copies 2 to d7, then calls another routine (2 times in a row), then loops back while counting down d7, then clears a fixed memory address, then returns.
- `decrement_timer_and_advance_position`: After checking three global flags, decrements a countdown word; when it reaches zero, reloads it from a linked list entry and adds two stored delta values to accumulated position globals.
- `scatter_place_markers_dispatch`: Computes a chip-memory pointer by multiplying a register value by 1152 plus 9 and adding it to a global base address, then calls a pseudo-random generator with a range of 10.
- `scatter_place_markers_copy_template`: Clears eight 128-byte rows at offset 8159 of a chip-memory region by copying nine bytes from a template table into each row, then sets two global word values to 128 and calls another routine.
- `scatter_random_bytes_in_buffer`: Calls a pseudo-random generator three times to compute a random offset into a buffer via a0, then writes four incrementing byte values at the computed position and again 127 bytes later in the same buffer.
- `fill_repeating_byte_pattern_rows`: Calls a pseudo-random generator twice to compute a random starting offset into a buffer via a0, then loops four times writing five incrementing byte values starting from 11 at each iteration, advancing the pointer by 124 bytes between iterations.
- `copy_table_entries_with_stride`: Clears a global word, stores two addresses into globals, calls another routine twice with different arguments (one being 100), then clears a memory location and loops 8 times copying words from a source table at address a fixed address into two destination structures at offset 366, advancing each pointer by 4 bytes per iteration.
- `load_data_from_index_tables`: Reads a global word as an index into a byte table at a fixed address and stores the fetched byte to a global.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_movea_moveq_move_beq_bpl_neg_bra`: Short code fragment that copies a fixed memory address to a0, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then branches if the last result was not negative, then negates d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_8`: Short code fragment that copies d0 to a fixed memory address, then copies the memory at a0 (advancing a0) to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `frag_move_andi_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 112, then copies d0 to a fixed memory address, then returns.
- `generate_pseudo_random_shifted_value`: Loads a global word, doubles it 16 times in a loop, setting bit 0 when bit 3 is set after the shift and toggling bit 0 when bit 14 is clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_four_sprite_slots`: Sets bit 1 in CIAA_PRA, calls two subroutines, then loops four times initializing sprite slot structures of 48 bytes each from a descriptor table at stride 2: each slot gets type 1, zeroed fields, a default pointer, a word offset and type 2, and a resolved data pointer computed by adding a signed offset to the base address.
- `reset_audio_and_dma_registers`: Clears five bytes and four words at offsets relative to a base address using set-flag instructions, then writes 15 to the DMACON register (enabling DMA channels), 255 to ADKCON, and zero to all four audio channel volume registers AUD0VOL through AUD3VOL.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a3, then copies 1 to the memory at an offset from a3 (4 times in a row), then returns.
- `enable_dma_audio_channels`: Checks a flag byte at offset 1543 from the base in a3; if nonzero, writes 255 to ADKCON, then loops four times setting bits 3 through 0 into d1 (initialized to 33280) and writes the result to DMACON. Finally it sets the flag byte at offset 1545 to indicate DMA is enabled.
- `update_audio_channels_and_sprites`: Checks a flag byte at offset 1545 of a global data structure and branches if zero.
- `advance_audio_stream_pointer`: Reads a word offset at offset 10 of the structure in a0 and adds it to the value at offset 8 to form an index into a table via a3.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `write_default_audio_channel_data`: Copies a word from offset 28 to offset 30 of the structure in a0, stores a1 into offset 4, then writes a fixed longword value from a PC-relative constant into offset 0 of the structure in a4 and 32 into offset 4.
- `reset_audio_channels_and_dma`: Clears several word fields at offsets 4060, 4072, 4084, and 4096 in a structure pointed to by a3, sets six bytes elsewhere in the same structure via a helper call, then writes 15 to ADKCON (enabling audio DMA for all four channels) and 255 to DMACON (enabling all DMA channels), and returns.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then copies a location in the code to the memory at an offset from a3, then jumps to another point in the code.
- `parse_and_initialize_sprite_data`: Checks a flag byte at offset 1544 from a3 and exits if already set.
- `initialize_sprite_audio_state`: Sets bit 1 of CIAA_PRA and writes 255 to the audio DMA control register, then masks d0 to 10 bits and stores it as a sprite index in a global variable.
- `copy_sprite_words_and_wait`: Writes d2 to DMACON, then copies 11 words from a source table (offset by d0) into the structure pointed to by a1.
- `spin_short_delay_loop`: Counts a loop variable down from five hundred and twelve to zero and returns, giving a short busy-wait delay.
- `enable_dma_then_delay`: Writes to DMACON with bit 15 set to enable DMA channels, then calls another routine that counts a loop variable down from five hundred and twelve to zero as a short busy-wait delay before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_divu_swap_addi_move_clr_dbra_rts`: Short code fragment that divides d0 by 10 (unsigned), then swaps the halves of d0, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then clears d0, then swaps the halves of d0, then loops back while counting down d2, then returns.
