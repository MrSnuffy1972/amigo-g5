# Game 6064 (big run (1991)(storm computers)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06064). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906864 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (26 by rule, 13 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 322 of 322 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4608 bytes, 32 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1410 of 1410 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15823 |
| code | 5176 |
| data | 851649 |
| padding | 936 |
| unused | 33280 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Big Run (1991)(Storm Computers)[cr CSL].adf:bootblock | 1 | 12 | 1 |
| logged disk load from Big Run (1991)(Storm Computers)[cr CSL].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Big Run (1991)(Storm Computers)[cr CSL].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 740 | 33 |
| Big Run (1991)(Storm Computers)[cr CSL].adf bytes 2048-6656 (code never loaded by a reference run) | 1 | 564 | 32 |

## Cases handled

- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: custom-format (non-DOS) disk, 1693 non-empty blocks: matched against track-loaded segments
- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: the boot block reads 13312 bytes from disk offset 867328 to an address (found statically); recovered as a unit
- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 322 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: bytes 2048-6656 look like code no run loaded: recovered position-independently (load address unknown)
- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: 3 logged loads cover 18944 bytes of the image
- big run (1991)(storm computers)[cr csl]/Big Run (1991)(Storm Computers)[cr CSL].adf: blocks 23-1678 (bytes 11776-859648) hold a IMP: File Imploder stream (847872 -> 9736 bytes)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Big Run (1991)(Storm Computers)[cr CSL].adf:bootblock

- `bootblock_loads_chip_then_chip_memory`: Saves all registers, then sets up a structure at offset 36 of the address in a1 with load size 13312 bytes, source address an address, and destination address an address, and calls through offset -456 of the library base in a6 to perform the load.

### logged disk load from Big Run (1991)(Storm Computers)[cr CSL].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_level_transition_sequence`: Waits for a frame flag at offset 6 of the structure in a6, decrements a global timer and cycles two audio period values (stepping by 8192 and wrapping at 40960) while incrementing four parallel byte counters.
- `configure_blitter_and_cycle_phases`: Toggles a word at offset 1266 via XOR with 10240, stores a pointer and control values into the structure at a6, then tests a global state byte to either cycle four coordinate pairs through phase transitions or increment two indices and load data from lookup tables.
- `advance_phase_one_indices`: When a global state byte equals 1, increments two global word indices by 2 each, transitions the state to 2 when one index reaches 40, then reads 16-bit values from two coordinate tables into a destination structure at offsets 0 through 6 and calls a checksum routine.
- `advance_phase_two_indices`: When a global state byte equals 2, increments four global word indices by 2 each, transitions the state to 3 when one index reaches 78, then reads 16-bit values from three coordinate tables into a destination structure at offsets 0 through 14 and calls a checksum routine.
- `advance_index_and_populate_structure`: Checks a global state byte for the value 3, then increments two global word indices by 2 each.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `initialize_structure_parameters`: Sets a 32-bit value at offset 64 of a structure in a6, copies a pointer to a6 offset 84, clears a 16-bit word at offset 102, and writes 276 and 33248 to offsets 88 and 150 respectively.
- `batch_calculate_coordinate_offsets`: Repeatedly loads four 16-bit values from a source list into registers and calls another routine to process them into a destination structure pointed to by a1.
- `frag_ext_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that sign-extends d0, then subtracts d0 from d2, then branches if the last result was negative, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 17 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra`: Short code fragment that exchanges d2 and d3, then loads 1 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 25 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_2`: Short code fragment that exchanges d2 and d3, then loads 5 into d4, then jumps to another point in the code.
- `frag_neg_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that negates d2, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 21 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_3`: Short code fragment that exchanges d2 and d3, then loads 9 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra_2`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 29 into d4, then jumps to another point in the code.
- `calculate_coordinate_offset`: Processes coordinate data from input registers d0, d1, d2, and d3 using bit shifts, rotations, and arithmetic to compute scaled offsets.
- `update_bitfield_from_tables`: Updates a global variable by XORing it with a constant, then enters a loop that reads values from four tables to set bits in a bitfield at a memory location pointed to by a2.
- `initialize_audio_and_sample_data`: Sets audio hardware registers to specific period and volume values, configures a DMA-driven structure with sample pointers and metadata, and calls another routine four times to process individual sample data entries.
- `initialize_structure_fields`: Clears multiple fields in a structure pointed to by a0, sets a byte at offset 29 to 63, and populates several other fields using values from a table indexed by a calculated offset.
- `update_dma_and_return`: Modifies a global byte and a counter, calls four routines with different pointer offsets, writes a word to the DMA controller register, and returns via an exception return.
- `update_entity_state_and_dma`: Updates an entity structure pointed to by a0, managing sprite pointers via a global table in a6 and reading animation data from offset 10 of the entity.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_bne_bset_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_state_and_counters`: Iterates through a table to find a valid entry, updates a pointer and a counter in a structure, and performs several arithmetic operations on various counters and values within the same structure, including bitwise inversion and clamping values to a maximum of twelve or fifteen.

### Big Run (1991)(Storm Computers)[cr CSL].adf bytes 2048-6656 (code never loaded by a reference run)

- `initialize_and_run_game_loop`: Runs a main loop of 4 iterations that initializes tile buffers with sentinel values, loads level data via disk DMA, calls collision processing routines, configures custom chip display registers including bitplane pointers and control at offsets 32, 36, 150, 156, and 158 from the chip base, waits for the blitter, and performs a delay between iterations.
- `fill_display_buffer_pattern`: Writes the constant a fixed address at offset 1028 from a base pointer, then loops 11 times advancing by 16 bytes each iteration, calling helper routines to process coordinate data and compute checksums over the buffer region.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_level_tile_collisions`: Loops up to 11 times over tile data indexed by a counter multiplied by 1088, calling helper routines to check collision flags, compare coordinate bounds against global thresholds, test individual bits in a mask word, and invoke copy or checksum operations on buffer regions at offsets 8, 48, 56, and 64 from the tile base.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `compute_xor_parity_mask`: XOR-folds successive 32-bit words from a buffer pointed to by a0 into an accumulator over a count derived from d1 divided by 4, then masks the result with a fixed address to extract alternating bits and returns it.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `pulse_ciab_port_bit`: Writes the byte in d1 to the CIA-B port B register, computes a bit index from a global word plus 3, clears that bit then writes again, then sets it and writes a third time, producing a low-to-high pulse on the selected pin.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
