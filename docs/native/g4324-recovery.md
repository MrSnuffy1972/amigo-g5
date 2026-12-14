# Game 4324 (magic jumper (1990)(megalith)[cr trsi]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04324). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911542 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (26 by rule, 35 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1113 of 1113 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1850 of 1851 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 73686 |
| code | 6314 |
| data | 789666 |
| padding | 916 |
| unused | 40960 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Magic Jumper (1990)(Megalith)[cr TRSi].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Magic Jumper (1990)(Megalith)[cr TRSi].adf boot-block load | 1 | 124 | 2 |
| logged disk load from Magic Jumper (1990)(Megalith)[cr TRSi].adf boot-block load | 1 | 133 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1576 | 49 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 2 |

## Cases handled

- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: custom-format (non-DOS) disk, 1672 non-empty blocks: matched against track-loaded segments
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: the boot block reads 49152 bytes from disk offset 799744 to an address (found statically); recovered as a unit
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: the boot block reads 22528 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc01): 1113 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: 2 logged loads cover 71680 bytes of the image
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 2-17 (bytes 1024-9216) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.75)
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 385-433 (bytes 197120-222208) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.28)
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 435-472 (bytes 222720-242176) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 474-838 (bytes 242688-429568) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.80)
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 847-1513 (bytes 433664-775168) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.75)
- magic jumper (1990)(megalith)[cr trsi]/Magic Jumper (1990)(Megalith)[cr TRSi].adf: blocks 1716-1759 (bytes 878592-901120) hold ASCII text
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 230 bytes, added as run-time units
- 1 packed track region(s), 183808 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Magic Jumper (1990)(Megalith)[cr TRSi].adf:bootblock

- `initialize_video_mode`: Sets up video display registers with specific values and calls a library routine to configure graphics modes.

### logged disk load from Magic Jumper (1990)(Megalith)[cr TRSi].adf boot-block load

- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `compute_mask_value`: Performs bit manipulation operations on register values and uses a lookup table to compute a masked result, returning the computed value as a word.

### logged disk load from Magic Jumper (1990)(Megalith)[cr TRSi].adf boot-block load

- `copy_and_shift_data`: Copies data from one memory location to another while performing bit shifting operations on a value derived from input parameters, then continues processing based on comparison results with predefined thresholds.
- `frag_moveq_bsr_bcs_add_bra`: Short code fragment that loads 14 into d4, then loads 5 into d1, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then calls another routine, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 1 into d1, then loads 1 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_2`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 2 into d1, then loads 3 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_3`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 4 into d1, then loads 7 into d4, then jumps to another point in the code.
- `adjust_and_branch`: Adjusts a value based on comparison results and performs conditional branching, updating registers and memory locations accordingly.
- `frag_bsr_bcs_moveq_bra_4`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 5 into d1, then loads 0 into d2, then jumps to another point in the code.
- `frag_moveq_move_bsr_add_lea_dbra_bra`: Short code fragment that loads 14 into d1, then copies 544 to d2, then calls another routine, then adds d2 to d0, then loads the address of an indexed entry from a1 into a3, then copies the memory just below a3 (moving a3 down) to the memory just below a1 (moving a1 down), then loops back while counting down d4, then jumps to another point in the code.
- `frag_subq_bne_moveq_move_lsr_swap_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns.
- `tiny_lsr_rts`: Small routine of 2 instructions that shifts d6 right by 1, then returns.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clamp_coordinate_to_range`: Copies the value in d3 into d2 and compares it against 127.
- `test_point_against_linked_rectangles`: Reads two coordinates from a global pointer into d0 and d1, then walks a linked list of rectangular regions starting from a table in PC-relative memory.
- `update_entity_position_and_load_next`: Increments a frame counter at offset 16694 in the a5 structure, applying velocity deltas to position fields and loading new entity data from lookup tables when thresholds are reached; optionally sets bit 1 of a flag word and stores it through a pointer derived from an index table.
- `lookup_and_dispatch_sprite_entry`: Reads a global index word, uses it to select a table entry via a PC-relative offset table, reads a second global index into that entry, and if the resulting value is non-negative increments a 16-bit counter at offset 18198 from a5 by 2 and calls another routine; otherwise it clears both the counter at 18196 and 18198 to zero.
- `handle_input_and_toggle_fire`: Checks if a global byte equals 'X' and a flag word is zero, then sets the flag, toggles bit 5 of another word, writes to BEAMCON0 at a fixed address, and calls a routine that waits for input.
- `flush_pending_dma_and_activate_slot`: Sets bit 15 in the audio control register via a6, calls a delay routine with value 200, then checks four pending flags in a global byte at offset 19169 of a5; for each set flag it stores a data pointer and length of 4 into one of four DMA slot structures spaced 16 bytes apart starting at offset 31982 of a6, then clears the flag.
- `write_sprite_hardware_registers`: Reads a byte from one position before the pointer in a0 and writes it back, then OR-combines two values fetched from a table at offset 31054 (indexed by d0 and d1) into a 32-bit global variable at offset 19396 of the structure in a5.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_asr_asl_sub_add_rts`: Short code fragment that copies d0 to d2, then shifts d2 right by 4, then shifts d2 left by 4, then subtracts d2 from d0, then shifts d2 right by 3, then adds d2 to d1, then shifts d0 left by 8, then shifts d0 left by 4, then returns.
- `generate_interleaved_coordinate_table`: Loops 200 times, computing for each index i the quotient of i divided by 20 and the remainder, then combines them as (remainder * 4) + (quotient * 9200) into a 32-bit entry stored sequentially into a global table starting at a PC-relative address.
- `update_audio_channels_and_copper`: Updates four audio channel states by decrementing frame counters, cycling through 8-entry note tables written to hardware registers at offsets 31988, 32004, 32020, and 32036, then performs a 500-iteration delay loop before writing copper-list pointers from data tables into display registers at offsets 31982, 31998, 32014, and 32030 based on flags in a bitmask.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies a location in the code to d0, then returns.
- `wait_for_input_set_timers`: Loops calling another routine until it returns the value 25, then loops again until it returns 24.
- `frag_move_asr_andi_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 right by 8, then masks d0 with 511, then returns.
- `initialize_chip_bitplane_table`: Writes eight longwords per iteration into a table starting at an address computed from the program counter, using base values incremented by fixed offsets each pass.
- `decrement_nibble_triple_table`: Copies 32 longwords from a table at a0 into a local buffer, then iterates 20 times over 32 entries, extracting three nibbles from each word (low nibble, mid nibble, high byte), decrementing each by one and clamping to zero if negative, then repacking them back.
- `normalize_and_increment_nibble_table`: Writes 384 to offset 31972 in a6, then processes 32 entries by extracting three nibbles from each word, finding their minimum, subtracting it from all three, and storing the results plus the original word into a separate table.
- `update_sprite_positions_from_zero`: Calls the digit-conversion routine with d0 set to zero four times, then for each call reads bytes from three consecutive PC-relative buffer locations and passes each byte along with a fixed word value in d1 and a fixed offset in d2 to a sprite-loading routine, updating sprite positions at offsets 7200, 7234, 13000, and 13034.
- `update_sprite_positions_from_globals`: Reads two consecutive 16-bit values from a global variable via PC-relative addressing, passes each to the digit-conversion routine, then for each conversion reads bytes from three consecutive buffer locations and calls a sprite-loading routine with fixed word offsets in d1 and d2, updating sprites at offsets 7200 and 7234.
- `load_sprite_from_chip_table`: Loads base addresses for sprite data and chip memory, reads a word from a lookup table indexed by d0 minus 32, adds offsets to compute source pointers, then waits for the bit 14 of the custom blitter skip register at offset 31824 in a6 to clear.
- `frag_move_bra`: Short code fragment that copies a location in the code to d2, then copies a location in the code to d3, then copies 149 to d0, then jumps to another point in the code.
- `fill_screen_rows_with_sprites`: Reads two global coordinate words, computes the remaining rows as 10 minus their sum, then calls another routine in three sequential loops: first for the count from the first coordinate using base address a fixed address, then for the second coordinate using base a fixed address, and finally for the remainder using base a fixed address, incrementing a row counter starting at 159 between each call.
- `load_sprite_from_data_table`: Reads five words from a table indexed by d0 minus 148 multiplied by 16, using them as color, offset, and dimension values.
- `load_sprite_with_type_dispatch`: Checks if d0 is below 246 to select between two sets of base addresses for sprite, chip, and bitmap data.
- `load_sprite_fixed_dimensions`: Reads a word from a lookup table indexed by d0 doubled, adds it to a chip memory base address to form the source pointer.
- `copy_sprite_offsets_clear_state`: Loads a pointer to a data structure, compares its address against the longword at offset 24 of that structure, and if not below, adds the structure's base address to eight consecutive longwords at offsets 24 through 52.
- `reset_timer_and_keyboard`: Clears four words at offsets 31990, 32006, 32022, and 32038 in a6, writes 32783 to offset 31972 in a6, then writes a byte from a global variable to the CIA timer A high register and zero to the low register.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to the memory at an offset from a6 (4 times in a row), then copies 15 to the memory at an offset from a6, then returns.
- `convert_value_to_ascii_digits`: Splits a 16-bit value in d0 into thousands, hundreds, and tens components via unsigned division by 10000 and 100, then calls the ASCII conversion routine three times to store each component at separate buffer locations pointed to by successive addresses loaded from a PC-relative table.
- `convert_byte_to_ascii_pair`: Converts the unsigned 16-bit value in d3 into two ASCII digit characters and stores them sequentially at the buffer pointed to by a0.
- `frag_move_bra_2`: Short code fragment that copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (or.w) and then falls through into the code that follows, with no return of its own.
- `initialize_disk_and_load_table`: Writes to the custom chip INTENA, ADKCON, and CIAB_PRB registers to configure the disk subsystem, then calls several hardware helper routines.
- `poll_disk_until_sector_match`: Loops calling a disk direction-setting routine and a disk-read routine, incrementing d0 after each iteration and comparing it against a global variable at offset 26090; the loop exits when they match.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 5000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_bclr_moveq_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then calls another routine, then returns.
- `frag_move_dbra_bra`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then jumps to another point in the code.
- `set_direction_pin_until_match`: Sets or clears bit 2 of the CIAB data register at a fixed address based on bit 0 of d0, then enters a loop that repeatedly calls another routine to shift d3 right until it matches the 16-bit value stored in a global variable.
- `frag_btst_beq_bsr_bra_clr_bset`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_nop_bclr_subq_bsr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then pauses for one no-operation step (2 times in a row), then clears bit 0 of a fixed memory address, then pauses for one no-operation step (2 times in a row), then sets bit 0 of a fixed memory address, then subtracts 1 from a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bclr_nop_bset_addq_bsr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then pauses for one no-operation step (2 times in a row), then clears bit 0 of a fixed memory address, then pauses for one no-operation step (2 times in a row), then sets bit 0 of a fixed memory address, then adds 1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `load_disk_to_memory_buffer`: Configures Amiga custom chip disk registers (DMACON, DSKLEN, DSKSYNC, ADKCON) to read from track 0 sector 1, waits for the disk interrupt request flag with a timeout of an address iterations, then scans the buffer at a fixed address for data blocks marked with sync value 17545 and byte 85, extracting 128-byte chunks by masking every other bit with a fixed address and writing them to a destination buffer in a0.
- `frag_movem_cmpi_bne_tst_move_movea_bsr`: Short code fragment that saves registers on the stack, then compares the memory at a0 (advancing a0) with an address, then branches if the last result was not zero, then tests the memory at a0 (advancing a0), then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d2, then copies a0 to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `decode_compressed_byte_stream`: Reads variable-length tokens from the source stream pointed to by a2, using two helper routines to decode bit patterns into byte counts and literal values.
- `frag_subq_bne_moveq_move_lsr_swap_rts_2`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns, then shifts d6 right by 1, then returns.
- `extract_masked_bitfield_word`: Copies d6 to d0, shifts d6 right by d1, subtracts d1 from d7, rotates d6 by d7 and refills from -(a2), then masks d0 with a table word indexed by doubled d1.
- `send_byte_via_cia_parallel`: Sets bit 3 of CIAB Control Register B at a fixed address, writes the low byte of d0 to CIA TBLO at a fixed address and the high byte to CIA TBHI at a fixed address, then polls bit 1 of CIAB data register B until it clears, and finally sets the audio control word at offset 31976 from a6 to 49152.
- `initialize_cia_port_directions`: Writes 125 to the CIAB peripheral data register at a fixed address, computes a bitmask by shifting 1 left by a variable amount read from a global byte at 26802 and inverting it, ANDs that mask with 125 to produce a direction pattern stored at 26784, then sets bit 7 of the result and stores it at 26786.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_2`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns.
