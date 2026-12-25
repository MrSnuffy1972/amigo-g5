# Game 5653 (Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05653). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4838252 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 45 raw-word lines |
| Functions named and described | pass, 230 of 230 named (0 author symbols), 230 of 230 described (88 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1555 of 1555 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5141 of 5163 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2016462 |
| code | 18098 |
| data | 2801992 |
| padding | 1700 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3625 | 80 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 640 | 106 |

## Cases handled

- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1115 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 440 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf:bootblock

- `load_chip_segments_via_exec`: Sets up a memory structure at a1 with segment parameters and calls AllocMem, then tries three chip-memory address ranges in sequence by calling DoIO for each; on success it jumps to the loaded code at the corresponding entry point, or falls through to jump there with zero arguments if all attempts fail.

### Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf:bootblock

- `load_chip_segments_via_exec_2`: Configures a structure pointed to by a1 with segment addresses and sizes, calls AllocMem to allocate chip memory, then probes three fixed address ranges via DoIO; each successful probe jumps to the loaded code at that range's entry point, otherwise it continues to the next attempt or exits with zeroed registers.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf boot-block load

- `dispatch_disk_command`: Saves registers, clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, stores the ADKCONR value at offset 22, then dispatches on d1 (values 1 through 9) by calling sub-routines for disk reset, track seeking, motor control via CIAB_PRB bit manipulation with a retry loop polling CIAA_PRA bit 5 up to 400 times, and name-table search.
- `read_four_disk_blocks_with_retry`: Saves registers, calls a reset routine, sets bit 2 of CIAB_PRB, clears a counter at offset 16 in the structure pointed to by a5, then calls a calibration routine; if no error occurs it reads four consecutive 1024-byte blocks from the buffer pointer stored at offset 4 into successive memory locations, checking an error flag at offset 20 after each block and branching to an error handler on failure.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_to_target_disk_track`: Compares a 16-bit track counter at offset 18 of the structure in a5 against d0 and returns when they match; otherwise it steps the disk head one track inward or outward by toggling direction and step bits on CIAB_PRB with delay calls between pulses, incrementing or decrementing the counter each iteration until the target is reached.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_disk_status_clears`: Loops calling a delay routine and testing bit 4 of CIAA_PRA; while that bit remains set it issues direction, step, and step-release pulses on CIAB_PRB with delays between each, then clears the 16-bit counter at offset 18 of the structure in a5 and returns when the status bit is clear.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf boot-block load

- `dispatch_disk_command_2`: Clears fields at offsets 0, 1, 12, 16, and 20 of the structure in a5, saves the ADKCON register value from offset 16 of the custom chip registers into offset 22 of that structure, then dispatches on the command number in d1 (values 1 through 9) by calling various disk subroutines including motor control, track seeking, and sector reading.
- `read_four_track_blocks`: Calls a setup routine, sets bit 2 of CIAB port B, clears the error field at offset 16 of the structure in a5, then calls another routine to seek.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match_2`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_to_target_disk_track_2`: Compares d0 against the word at offset 18 of the structure in a5, returning immediately if equal; otherwise it steps the disk head by one track toward or away from the center using CIAB_PRB bit manipulation with delay calls, adjusting the counter up or down and looping until the target track is reached.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_disk_status_clears_2`: Repeatedly calls a delay routine and checks bit 4 of CIAA_PRA; while set, it pulses direction, step, and release lines on CIAB_PRB with intervening delays, then zeroes the word at offset 18 in the structure pointed to by a5 before returning once that status bit clears.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_sprite_display_positions_2`: Writes position coordinates into a display control block pointed to by a6, setting X/Y pairs at offsets 72/84 and source pointers at offsets 76/80 along with a size word at offset 88.
- `write_sprite_display_positions_5`: Computes a screen position from coordinates in d1 and d2, writes sprite control words into the display block pointed to by a6 at offsets 64 and 66, then stores source pointers and X/Y pairs at offsets 72 through 88.
- `write_sprite_display_positions_3`: Writes position coordinates into a display control block pointed to by a6, setting X/Y pairs at offsets 72/84 and source pointers at offsets 76/80, then sets a word at offset 88 from d5.
- `write_sprite_display_positions_4`: Computes a screen position from packed coordinates in d1/d2, looks up the base blitter address from a table via a5, and writes X/Y pairs at offsets 72/84 of the display control block in a6 along with source pointers from a2/a3 and a size word from d5.
- `write_sprite_display_positions`: Writes position coordinates into a display control block pointed to by a6, setting X/Y pairs at offsets 72/84 and source pointers at offsets 76/80 with vertical spacing of 8448 pixels between successive entries, then polls the busy flag at offset 2 (bit 6) in a tight loop after each write.
- `write_sprite_display_positions_6`: If the word at offset 10 of the structure in a0 is zero, it computes a source pointer from offsets 204 and 124 of the structure in a5 minus 704, calls a sprite-queueing routine with dimensions 32 by 32, four layers, and flag bits 2127, then writes width and height of 40 into offsets 96 and 102 and values of -2 into offsets 98 and 100 of the display control block in a6.
- `write_tile_bitmask_layers`: Reads two signed byte offsets from a 160-byte-per-entry table indexed by a counter, converts them into a pixel coordinate within bounds defined by global variables at offsets 64, 122 and the scroll offset, then computes a linear address into a tile-map buffer.
- `frag_dbra_movem_bra`: Short code fragment that loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `toggle_bits_advance_stride_loop`: Loops over four iterations, each time clearing bit d6 at the address in a3, advancing a3 by 8256 bytes, then setting or clearing bit d6 at the new address and advancing again.
- `set_clear_bits_stride_loop`: Loops over four iterations, each time setting bit d6 at the address in a3, advancing a3 by 8256 bytes, then setting or clearing bit d6 at the new address and advancing again.
- `clear_alternate_bit_flags`: Loops a number of times given by d0, each iteration clearing bit d6 at the address in a3, advancing a3 by 8320 bytes, then setting bit d6 at the new a3 and clearing it again after one more advance of 8320 bytes.
- `set_clear_set_stride_loop`: Loops over four iterations, each time setting bit d6 at the address in a3, advancing a3 by 8256 bytes, then clearing or setting bit d6 at the new address and advancing again.
- `toggle_bit_pattern_loop`: Loops d0 times, each iteration toggling bit d6 in the byte at a3, advancing a3 by 3328 bytes, and repeating the toggle-advance sequence three more times before decrementing the loop counter.
- `frag_bset_lea_bclr_dbra_movem_bra`: Short code fragment that sets bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then does the same 2 steps again (2 more times), then clears bit d6 of the memory at a3, then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_bclr_lea_bset_dbra_movem_bra`: Short code fragment that clears bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then does the same 2 steps again (2 more times), then sets bit d6 of the memory at a3, then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `toggle_bitfield_entries_loop`: Loops a number of times controlled by d0, each iteration advancing a pointer in a3 by 8320 bytes and toggling bit d6 at the current position four times (set, clear, clear, set), producing a net set of that bit.
- `alternate_bit_pattern_loop`: Loops d0 times, each iteration advancing a3 forward by 8320 bytes three times while toggling bit 6 of the byte at a3 (clear, set, clear, set in sequence).
- `toggle_bit_pattern_loop_2`: Loops for the value in d0 plus one iterations, each time toggling bit d6 at the address in a3 and then advancing a3 by 8448 bytes to the next entry.
- `toggle_bit_across_table_entries`: Loops over a table with 8320-byte stride, clearing bit d6 at offset 0 of each entry for the first half of iterations and setting it in the second half, then restores registers from the stack and branches to another routine.
- `toggle_bit_field_loop`: Loops d0 times, each iteration setting a bit in the byte at a3, advancing a3 by 8320 bytes, clearing the same bit at the new address, advancing again by 8320, then setting the bit once more and advancing by 8320.
- `frag_bclr_lea_bset_dbra_movem_bra_2`: Short code fragment that clears bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then sets bit d6 of the memory at a3, then does the same 2 steps again (2 more times), then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `queue_copper_list_with_wait_syncs`: Reads a pointer at offset 200 of a structure in a5; if null or its type nibble at offset 25 equals 1, 5, or 9, builds four copper-list entries using caller-supplied address and color registers from a2/a3/d5, writing each entry's address with increments of 8448 bytes and waiting for bit 6 of the status byte at offset 2 to clear between writes.
- `set_sprite_position_and_wait`: Selects a sprite graphic word and screen coordinates based on a flag at offset 48 of the structure in a5, optionally calling a sprite-position helper routine first.
- `calculate_sprite_position`: Processes sprite coordinates and updates memory locations with calculated values, looping through multiple iterations based on bit testing.
- `load_character_data`: Loads character-specific data from a table and updates memory locations with calculated addresses, repeating the process for each character in a string.
- `pack_source_bits_per_row_2`: Tests a byte at offset zero of the structure in a5 and, if nonzero, returns immediately.
- `update_bitmask_and_fill_display`: When a flag at offset 48 of the structure in a5 is zero, it cycles a counter at offset 82 (wrapping at 25), then builds a 20-byte bitmask by testing bits 2 through 4 of each byte across 8 entries in a source table and writing one packed byte per row into a destination buffer with stride 80.
- `pack_source_bits_per_row`: Loops over twenty rows, reading eight source bytes per iteration and testing bits 2 through 4 of each into the corresponding bit of one output byte, then storing that byte and advancing the destination pointer by eighty and the source pointer by sixteen hundred and twenty-four.
- `frag_lea_move_moveq_movea_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 407 to d1, then loads 0 into d0, then copies a0 to a1, then adds 33456 to a1, then copies d0 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `unpack_bitmasks_to_planes`: Calls an initialization routine, then iterates over 50 rows of 40 entries each, reading four longword bitmasks from four source tables spaced at offsets 0, 33952, 67904, and an address bytes apart.
- `initialize_render_parameters`: Sets up rendering parameters including a word value at offset 64 and clears several other word values, then updates memory locations with incrementing addresses.
- `paint_edge_masks_for_column`: Computes a column offset from a stored value and ORs an edge mask into two bitplane words.
- `mask_sprite_bitplane_entries`: Loops 159 times over four chip-memory tables, masking each pair of consecutive 16-bit words with either a mask that preserves bits 0-8 and bit 15 or a mask that preserves bits 0-7 and bit 15, then ORs the second word of each group with a constant to set specific bits (low byte to all-ones for the first two tables, high byte to all-ones for the last table).
- `queue_sprites_for_blit_2`: Stores half-width and height values into a structure pointed to by a5, then branches on flag bits in d5 to select between two sprite-queuing paths.
- `increment_cycle_counter`: Increments a cycle counter in a global variable and calls another routine twice to perform additional processing.
- `process_terrain_entity_loop`: Iterates over terrain entity structures starting at a fixed table address, reading each entity's active flag at offset 12 and its type word from offsets 14-15.
- `initialize_bitmap_structure_fields_2`: Stores a masked value from d6 combined with a constant into the word at offset 14 of the structure in a0, then writes fixed constants to other offsets of the same structure.
- `decrement_counter_scan_entries`: Decrements a byte counter at offset 21 of the structure in a0; if it reaches zero, either resets several fields (offsets 19, 7, 4, 6, 10 and 21) and sets bit 16 of a flags register, or calls another routine.
- `initialize_bitmap_structure_fields`: Stores a masked value from d6 combined with a constant into the word at offset 14 of the structure in a0, then writes fixed constants to offsets 4, 6, 42, and 10 of that same structure before returning.
- `mask_four_bitplane_rows`: Masks a value from d5 into four separate bitplane rows by performing bitwise AND operations at offsets 8568, 17136, 25704, and 34272 bytes below the base pointer in a3.
- `copy_bitmap_data_to_plane`: Computes a column offset from two coordinate values and a lookup table, then copies three-byte-wide strips of bitmap data from offsets twenty-seven through thirty-five of the source structure into four separate bitplane rows at computed positions.
- `process_terrain_tile_action`: Reads a terrain tile byte via a column lookup table indexed by two coordinates, stores it into the entity structure at offset 25, then dispatches on the low nibble of that byte to perform one of several actions: set movement speed and direction flags (types 1, 5, 6), reverse horizontal velocity sign (types 2, 3), or trigger a sound effect via another routine (type 4).
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `queue_sprites_for_blit`: Stores half-width and height values into a structure pointed to by a5, then branches on flag bits in d5 to select between two sprite-queueing paths.
- `compute_blit_offset_and_queue_sprites`: Computes a pixel offset from D0/D1 against bounds in A5, stores results at offsets 18 and 20 of the A5 structure, then writes sprite parameters (offsets, flags, screen coordinates) into consecutive entries at offsets 40 through 66 of the A6 structure, waiting on a busy flag at offset 2 between each write.
- `dispatch_disk_command_by_type`: Saves all registers, zeroes fields at offsets 2, 3, 14, 20 and sets offset 18 to 65535 in the structure pointed to by a5, then saves the ADKCONR register into offset 22.
- `verify_disk_blocks_with_retries`: Calls an initialization routine, sets bit 2 of the CIAB peripheral data register, clears a word at offset 18 of the structure in a5, and calls another routine.
- `retry_disk_seek_with_timeout`: If d0 is non-negative it stores d0 plus 3 into the byte at offset 4 of the structure in a5 and calls two other routines before returning.
- `compare_strings_in_entry_table`: Searches a table of 191 entries, each 16 bytes apart, pointed to by a pointer at offset 6 of the structure in a5.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_and_verify_pattern`: Writes several hardware register values at offsets 158, 126, 150, 36 and 32 of the structure in a6, fills 80 words with the value 43690 from a buffer pointer at offset 10 of a5, then loops five times calling two subroutines while writing values to offset 36, checking after each iteration whether a long word equals a fixed address and branching out if it does.
- `frag_move_movem_rts`: Short code fragment that copies 65531 to the memory at an offset from a5, then copies 16384 to the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `step_motor_toward_target`: Compares the signed word at offset 0 of the structure in a5 against d0; while they differ, it pulses CIAB port B bits 1 and 0 with delay calls between each step to drive a motor one increment toward the target, then increments or decrements the counter at offset 0 and loops back.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_pairs_from_source`: Loops over a count derived from d7 (halved then decremented by one), reading two words per iteration from the buffer in a0.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the video beam vertical position register at offset 6 of the structure in a6 changes, incrementing a counter each time it changes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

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
- `initialize_hardware_and_cia_registers`: Saves all data and address registers, sets the chip memory base in a6 and a table pointer in a5, then calls three subroutines to perform setup.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `update_slot_size_and_pointers`: Looks up a slot, calls one routine and stores halved width and height values from a record into the slot together with a pointer and a second pointer offset by a size value.
- `search_for_four_byte_tag`: Scans memory starting at a0 up to the end address in a2, comparing four consecutive bytes against the 32-bit value in d0 rotated by 8 bits at a time.
- `frag_movem_movea_tst_beq_bsr_addq_bra_r`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `store_data_to_offsets`: Uses d0 as an index into a word table to compute an offset, adds it to a base address to locate a record.
- `frag_movem_movea_tst_beq_bsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `call_routine_four_times_2`: Uses d0 as an index into a word table to compute an offset, adds it to a base address to locate a record in a3.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `load_record_and_set_cia_timer`: Uses the index in d0 (shifted left by 1) to look up a word offset from a table pointed to by a5, adds that offset to a base address to locate a record.
- `conditionally_store_record_fields`: Tests bit 0 of d0; if set it stores the pointer from a3 at offset 10 of the structure in a2, zeroes the word at offset 8, clears byte 31, rotates d0 right by one bit, and returns.
- `store_record_bytes_when_flagged`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `update_dma_control_bits`: Tests bits zero through three of the argument value in d0 and updates control bits in a global byte, writing corresponding values (1, 2, 4, or 8) to the DMA control register at offset 150 when each bit is set, then calls another routine with d0 cleared to zero.
- `frag_btst_beq_move_st_ror_rts`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `execute_frame_update_sequence`: Saves all data and address registers, sets up the hardware base pointer in a6 and a table pointer in a5, then calls three subroutines unconditionally; if a word at offset 268 of the table is zero it additionally calls four more subroutines before restoring all registers and returning.
- `decrement_counter_or_reload_five`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `frag_movea_tst_beq_subq_rts_addi`: Short code fragment that copies the memory at an offset from a2 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then tests the memory at an offset from a2, then branches if the last result was zero, then returns, then adds 12 to the memory at an offset from a2, then returns.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `copy_record_and_write_dma`: When a field in the source record is set, copies about fourteen bytes of the record to a destination, writes the argument to the DMA control register, clears the source field and sets a status byte in a linked block to minus one.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `step_value_with_delay_counter`: After one call to an unnamed routine, runs a delay counter; when it expires it reloads the counter and steps a 16-bit value up toward 63 or down toward zero, depending on a mode byte, and writes the result to a second record.
- `select_output_pair_from_record`: When a flag byte in the record is clear, writes a longword and a word to the output: the record's stored values if its count is nonzero, otherwise the source longword with a count of one.
- `call_routine_four_times`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_channel_block_set_dma`: When a flag byte is set, writes the argument to the DMA control register, loads a block pointer from a table indexed by the record's channel number, copies fields from that block into the record and clears the flag.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_bset_rts`: Short code fragment that jumps to another point in the code, then sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts_tst_bne_subq_move`: Short code fragment that clears bit 1 of a fixed memory address, then returns, then tests the memory at an offset from a1, then branches if the last result was not zero, then subtracts 3 from d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a3, then returns.
- `frag_subi_move_rts`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_2`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_andi_lea_st_rts`: Short code fragment that subtracts 187 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then sets an indexed entry from a1 to all ones, then returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_move_subi_rts`: Short code fragment that compares the memory at an offset from a2 with 255, then branches if the last result was not zero, then copies the memory at an offset from a2 to the memory at an offset from a2, then subtracts 209 from d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts_move`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32772 to the memory at an offset from a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32784 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies 32800 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32832 to the memory at an offset from a6, then returns.
- `frag_subi_andi_lea_sf_rts`: Short code fragment that subtracts 229 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then clears an indexed entry from a1, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `frag_move_rts_8`: Short code fragment that copies 2 to the memory at an offset from a6, then returns.
- `frag_move_rts_9`: Short code fragment that copies 4 to the memory at an offset from a6, then returns.
- `frag_move_rts_10`: Short code fragment that copies 16 to the memory at an offset from a6, then returns.
- `set_dma_control_register`: Writes the value 32 to offset 158 of the hardware register block pointed to by a6, then returns immediately.
- `frag_movem_movea_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a6, then copies 1 to a fixed memory address, then copies 15 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.l, bset.b) and then falls through into the code that follows, with no return of its own.
