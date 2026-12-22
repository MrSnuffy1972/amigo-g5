# Game 5653 (Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05653). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4838252 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 45 raw-word lines |
| Functions named and described | pass, 230 of 230 named (0 author symbols), 230 of 230 described (88 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1535 of 1535 (100.00%) |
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
- extended reference run ignored: it does not re-execute 433 of the 575 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121152 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121152 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-deep-nr1): 1098 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr1): 437 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `queue_blitter_sprite_positions_2`: Queues multiple sprite blit entries into a structure pointed to by a6, writing x/y position coordinates at offsets 72/84 (and optionally offset 76), color/priority values at offset 80, and a word value from d5 at offset 88.
- `queue_blitter_sprite_positions_4`: Computes a screen position from packed nibbles in d2 and an offset in d1, looks up a bitmap pointer via a table at offset 204 of a5 plus an offset at 124, then writes color/priority words to offsets 64 and 66 of the blitter sprite descriptor in a6.
- `queue_blitter_sprite_positions_3`: Repeatedly fills a blitter sprite descriptor structure (in a6) with position coordinates at offsets 72/84, color/priority values at offsets 76 and 80, and size or control words at offsets 88 and 64, advancing the base address by 8448 bytes between entries.
- `set_sprite_position_color`: Computes a screen position from a tile index and a base address, writes color/priority control words at offsets 64 and 66 of the sprite structure in a6, then stores four sets of position coordinates (at offsets 72/84 for x and offset 76 for y) along with color values (offsets 80 and 88), incrementing the base address by 8448 bytes between each set.
- `queue_blitter_sprite_positions`: Writes position coordinates (x at offsets 48/54, y at offset 76 of the structure in a6) and color/priority values (at offsets 80 and 88) into an BlitWait-style control block, polling bit 6 of the byte at offset 2 until each transfer completes before advancing to the next set.
- `initialize_sprite_render_state`: If the word at offset 10 of the structure in a0 is zero, it computes a source bitmap address from the level descriptor fields at offsets 204 and 124 in a5, calls a blit routine with dimensions of 32 by 32 pixels and a color register value, then sets two pairs of sprite position words in the structure pointed to by a6 to decimal 40 and -2.
- `set_bitfield_cells_from_table`: Reads two signed byte offsets from a 160-byte-per-entry table indexed by a counter, converts them into a bit position within a multi-plane bitmap (four planes spaced at fixed strides), and jumps through a switch table to set or clear the appropriate bits in each plane according to a mode value stored at offset 120 of the game state structure.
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
- `toggle_bit_pattern_clear_set`: Loops over four chip memory locations spaced 8448 bytes apart via a3, clearing bit d6 at the first and third and setting it at the second and fourth, then decrements d0 with dbra to repeat.
- `toggle_bit_pattern_set_set_clear`: Loops over four chip memory locations spaced 8448 bytes apart via a3, setting bit d6 at the first two and clearing it at the last two.
- `toggle_bit_pattern_clear_set_set`: Loops over four chip memory locations spaced 8448 bytes apart via a3, clearing bit d6 at the first two and setting it at the third while clearing the fourth.
- `toggle_bit_pattern_set_clear_set`: Loops over four chip memory locations spaced 8448 bytes apart via a3, setting bit d6 at the first, clearing it at the second, then setting it again at the third and fourth.
- `toggle_bit_pattern_clear_set_set2`: Loops over four chip memory locations spaced 8448 bytes apart via a3, clearing bit d6 at the first, then setting it at the second and third while clearing the fourth.
- `frag_bset_lea_bclr_dbra_movem_bra`: Short code fragment that sets bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then does the same 2 steps again (2 more times), then clears bit d6 of the memory at a3, then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_bclr_lea_bset_dbra_movem_bra`: Short code fragment that clears bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then does the same 2 steps again (2 more times), then sets bit d6 of the memory at a3, then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `toggle_bit_pattern_set_clear2_set`: Loops over four chip memory locations spaced 8448 bytes apart via a3, setting bit d6 at the first, clearing it at the second and third, then setting it at the fourth.
- `toggle_bit_pattern_clear_set2_set3`: Loops over four chip memory locations spaced 8448 bytes apart via a3, clearing bit d6 at the first, setting it at the second and third, then clearing the fourth.
- `toggle_bit_pattern_set_set2_set3`: Loops over four chip memory locations spaced 8448 bytes apart via a3, setting bit d6 at the first three locations and then clearing the fourth.
- `toggle_bit_pattern_clear2_set_set`: Loops over four chip memory locations spaced 8448 bytes apart via a3, clearing bit d6 at the first two, then setting it at the third and fourth.
- `toggle_bit_pattern_set_clear_set2`: Loops over four chip memory locations spaced 8448 bytes apart via a3, setting bit d6 at the first, clearing it at the second, then setting it at the third and fourth.
- `frag_bclr_lea_bset_dbra_movem_bra_2`: Short code fragment that clears bit d6 of the memory at a3, then loads the address of the memory at an offset from a3 into a3, then sets bit d6 of the memory at a3, then does the same 2 steps again (2 more times), then loops back while counting down d0, then restores saved registers from the stack, then jumps to another point in the code.
- `queue_display_list_entries`: Reads a pointer at offset 200 of a structure in a5; if null or its type nibble at offset 25 equals 1, 5, or 9, it copies four display-list command entries into the list pointed to by a6 using pre-loaded address registers, waiting on bit 6 of offset 2 between each entry and incrementing addresses by fixed step values.
- `initialize_sprite_display_position`: Selects sprite coordinates and a control word based on a flag at offset 48 of the structure in a5, then writes position offsets into fields at offsets 80, 82, 84, 86, and 88 of the structure in a6.
- `calculate_sprite_position`: Processes sprite coordinates and updates memory locations with calculated values, looping through multiple iterations based on bit testing.
- `load_character_data`: Loads character-specific data from a table and updates memory locations with calculated addresses, repeating the process for each character in a string.
- `test_global_flag_then_pack_source_bits`: Tests a byte at offset 48 of the structure in a5 and branches away if it is nonzero.
- `convert_bitmask_to_display_bytes`: When a flag at offset 48 of the structure pointed to by a5 is zero, it increments a counter at offset 82 (wrapping at 25), then loops 20 times reading bytes from two source tables and testing bits 2 through 4 of each byte to build an 8-bit mask stored into a destination buffer with stride 80.
- `pack_source_bits_per_row`: Loops over twenty rows, reading eight source bytes per iteration and testing bits 2 through 4 of each into the corresponding bit of one output byte, then storing that byte and advancing the destination pointer by eighty and the source pointer by sixteen hundred and twenty-four.
- `frag_lea_move_moveq_movea_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 407 to d1, then loads 0 into d0, then copies a0 to a1, then adds 33456 to a1, then copies d0 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `unpack_bitmasks_to_byte_planes`: Calls an initialization routine, then iterates over 50 rows and 40 columns, reading four longword bitmasks from parallel source tables (spaced by 33832 bytes) and writing the extracted bits as individual bytes into four separate output planes at a destination base.
- `initialize_render_parameters`: Sets up rendering parameters including a word value at offset 64 and clears several other word values, then updates memory locations with incrementing addresses.
- `paint_edge_masks_for_column`: Computes a column offset from a stored value and ORs an edge mask into two bitplane words.
- `mask_four_hardware_tables`: Loops 159 times over four chip register tables, masking each pair of consecutive words with either mask 65281 or mask 33023 depending on the table, then ORs specific bits into the last word of each group (bit 1 set in one table, bit 7 clear and bit 14 set in another).
- `emit_copper_display_list_2`: Computes source pixel offsets and blit widths from a level descriptor structure in a5, then writes Amiga copper display list commands (BPL/B) through a DMA buffer in a6, waiting for the copper busy bit at offset 2 of that buffer between each command.
- `increment_cycle_counter`: Increments a cycle counter in a global variable and calls another routine twice to perform additional processing.
- `update_all_sprite_positions`: Loops over sprite control blocks starting at a fixed table, checking an active flag at offset 24 of each block; for active sprites it updates animation frame counters and positions, toggles horizontal direction when bounds are exceeded, and calls sub-routines to decrement frame counters, mask bitplane words, copy pixel data, and process collisions.
- `initialize_sprite_control_block`: Initializes a sprite control block structure pointed to by a0, storing a masked value from d6 combined with bit 14 set into the word at offset 14, then writes constant values including 65521.
- `decrement_sprite_frame_counter`: Decrements a frame counter byte at offset 21 of the sprite control block in a0, and when it reaches zero resets several fields (offsets 38-41 to a constant, velocity words at offsets 4 and 6, and the counter itself) while conditionally setting bit 16 of a flag word from d6.
- `initialize_sprite_control_block_fields`: Stores a masked value from d6 combined with bit 14 set into the word at offset 14 of the structure in a0, then writes constant values 65521 and 65511 into offsets 4 and 6 respectively.
- `mask_four_bitplane_words`: Masks a value from d5 into four 32-bit words at negative offsets (8536, 17072, 25608, and 34144 bytes) from the pointer in a3, performing a bitwise AND of the register value with each word in place.
- `copy_sprite_pixels_into_bitplane_buffer`: Computes a column offset from two coordinate values passed in registers, using one value shifted right by 2 to index a lookup table and the other shifted right by 2 multiplied by 4 as a base.
- `process_lemming_collision_action`: Reads a collision or interaction byte from a map tile via two coordinate indices, stores it into the object structure at offset 25, then dispatches on the low nibble of that byte to perform direction reversal (types 2 and 3), animation frame change with optional sound effect trigger (type 4), or state transition with velocity reset and flag update in a global word (types 1, 5, and 6).
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `emit_copper_display_list`: Computes source pixel offsets and blit widths from a level descriptor structure in a5, then writes Amiga copper display list commands (BPL/BPT pointers, MOD, shift-and-length words, COP1CC control registers at offsets 64, 66, 70 of the structure in a6) into a buffer pointed to by a6.
- `compute_blit_offset_and_emit_copper_moves`: Computes a vertical pixel offset by iterating in steps of 2 against boundary values stored at offsets 4 and 6 of the structure in a5, storing the result at offset 18; if bit 3 of the flags word in d5 is set it also computes a secondary offset from d1 and d3 with bounds checks against offsets 2 and 16.
- `dispatch_disk_command_by_type`: Clears fields at offsets 2, 3, 14, 18, and 20 of the structure in a5, saves the ADKCON register value into offset 22, then dispatches on a command number in d1 via sequential decrement-and-branch tests.
- `initialize_chip_memory_regions`: Calls a setup routine, sets bit 2 of the CIAB data register at address a fixed address, clears the word at offset 18 of the structure in a5, and calls another routine.
- `retry_disk_seek_with_timeout`: If d0 is non-negative it stores d0 plus 3 into the byte at offset 4 of the structure in a5 and calls two other routines before returning.
- `compare_string_table_entries`: Compares up to 12 bytes from the buffer in a0 against each of 191 entries spaced 16 bytes apart starting at the pointer stored at offset 6 of the structure in a5, returning an index in d1 when a non-null match is found or zero otherwise.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_memory_region`: Writes initial values to hardware registers at offsets 126, 150, and 158 of the structure in a6, fills 80 words with the value 43690 from a pointer at offset 10 of the structure in a5, then loops up to 5 times calling two sub-routines while writing configuration values at offsets 32 and 36 of a6, checking for the sentinel value a fixed address after each iteration.
- `frag_move_movem_rts`: Short code fragment that copies 65531 to the memory at an offset from a5, then copies 16384 to the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `adjust_counter_with_handshake_pulses`: Compares d0 against a word counter at offset 0 of the structure in a5; if less, it pulses CIAB port B by setting bit 1, clearing bit 0, then setting bit 0 with delay calls between each step and decrements the counter, otherwise it sets bit 1, clears bit 0, sets bit 0 with delays and increments the counter, looping until they match.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a helper routine then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns, otherwise it pulses CIAB port B by setting bit 1, clearing bit 0, then setting bit 0 with delay calls between each step and loops back to test again.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_fields_from_words`: Reads pairs of 16-bit words from the buffer in a0, shifts the first word left by one bit and masks it with 43690, masks the second word with 21845, combines them with OR, and writes the result as a single word to the output buffer in a1, repeating for half the count in d7.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the video beam position at offset 6 of the structure in a6 changes the number of times specified in d0, counting each change as one raster line delay before returning.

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
- `initialize_hardware_and_dma`: Saves registers d0-d4 and a0-a6, loads the custom chip base address into a6 and a data table pointer into a5, then calls three subroutines in sequence to perform initialization.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `update_slot_size_and_pointers`: Looks up a slot, calls one routine and stores halved width and height values from a record into the slot together with a pointer and a second pointer offset by a size value.
- `search_for_four_byte_tag`: Searches for a four-byte tag from d0 in the buffer pointed to by a0 up to the end address in a2, comparing bytes one at a time with rotate-and-compare; returns a pointer past the matched tag in a0 on success or null if not found.
- `frag_movem_movea_tst_beq_bsr_addq_bra_r`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `store_data_to_offsets`: Looks up an offset from a table indexed by d0 doubled, computes a target address from that offset, stores three bytes from the structure in a2 at offsets 56 through 58 of the target, then writes a pointer derived from a2 minus 9 into four longword fields spaced 14 bytes apart starting at offset 8 of the target.
- `frag_movem_movea_tst_beq_bsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `call_routine_four_times_2`: Computes a base address from a table indexed by d0 doubled and an offset from a PC-relative reference, then calls another routine four times with a3 set to offsets 0, 14, 28, and 42 from that computed base address.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `load_track_data_and_set_timers`: Uses the index in d0 doubled as an offset into a global table to fetch a word value, which is added to a base data pointer to locate a track record.
- `conditionally_store_record_fields`: If bit 0 of d0 is set, stores the pointer in a3 at offset 10 of the structure in a2, zeroes the word at offset 8, clears byte 31, rotates d0 right by one bit, and returns; otherwise it loads chip memory base into a6, calls a sub-routine four times with table entries at offsets 140, 172, 204, and 236 from a PC-relative table, then calls another routine.
- `store_record_bytes_when_flagged`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `update_dma_control_bits`: Tests bits zero through three of the argument value in d0 and updates corresponding control bits in a global byte, writing values 1, 2, 4, or 8 to the DMA control register at offset 150 when each bit is set, then calls another routine with d0 cleared to zero.
- `frag_btst_beq_move_st_ror_rts`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_frame_update_sequence`: Saves all registers, sets up hardware and data pointers, then calls a sequence of subroutines; if the word at offset 268 of the data structure is zero it additionally calls four more subroutines before restoring registers and returning.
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
- `set_dma_control_register`: Writes the value 32 as a 16-bit word to offset 158 of the hardware register block pointed to by a6, then returns immediately.
- `frag_movem_movea_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a6, then copies 1 to a fixed memory address, then copies 15 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.l, bset.b) and then falls through into the code that follows, with no return of its own.
