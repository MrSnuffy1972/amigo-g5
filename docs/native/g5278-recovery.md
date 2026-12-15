# Game 5278 (Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05278). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918880 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 90 raw-word lines |
| Functions named and described | pass, 151 of 151 named (0 author symbols), 151 of 151 described (55 by rule, 66 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1556 of 1556 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3971 of 3972 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 13067 |
| code | 28932 |
| data | 872777 |
| padding | 8 |
| unused | 4096 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf:bootblock | 1 | 147 | 5 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf boot-block load | 1 | 381 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3218 | 96 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 225 | 23 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf bytes 20480-26112 (code never loaded by a reference run) | 1 | 0 | 0 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf bytes 30208-30720 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 1237 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 192 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: bytes 20480-26112 look like code no run loaded: recovered position-independently (load address unknown)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: bytes 30208-30720 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: 3 logged loads cover 17408 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: 30 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 2-37 (bytes 1024-19456) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.54)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 67-67 (bytes 34304-34816) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.76)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 82-461 (bytes 41984-236544) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.74)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 463-1591 (bytes 237056-815104) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.55)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 1594-1699 (bytes 816128-870400) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf: blocks 1704-1737 (bytes 872448-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.28)
- 2 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf:bootblock

- `run_bootblock_config_menu`: Sets up chip memory pointers in the boot structure, performs disk I/O, clears 16384 longwords at chip address a fixed address, opens graphics.library and installs a custom coplan list.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Scales a register value left by two bits to form an index into a table, then copies four bytes from that indexed location to the buffer pointed to by a0 in a loop of four iterations before returning.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][t +2 Band].adf boot-block load

- `initialize_boot_block_environment`: Clears chip memory from the current pointer up to address a fixed address, opens graphics.library via exec.OldOpenLibrary after calling exec.Forbid, allocates a bitplane at a fixed address with dimensions 320 by 200, sets DMACON to 33568, and hooks a custom copper list.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `frag_lea_jsr_tst_beq_movea_moveq_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `frag_move_bra`: Short code fragment that copies 255 to d0, then jumps to another point in the code.
- `decompress_disk_track_data`: Saves all registers, reads a destination pointer, track number, and track count from the parameter block.
- `pulse_floppy_motor_control_lines`: Sets all bits of the B-side parallel port to select the drive, then clears and sets individual control bits (motor, side-select, disk-change) with short delays between each change.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_chip_disk_dma_transfer`: Configures Amiga custom chip registers for a disk DMA transfer: sets ADKCON to 34048, DMACON to 33296, and DSKSYNC to 17545, then calls a delay routine.
- `toggle_cia_bit_and_pulse`: Toggles bit 2 of CIA port B, then tests bit 0 of d0.
- `frag_bset_bsr_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_3`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a0, then loads 2 into d0, then loads 11 into d1, then calls another routine, then jumps to another point in the code.
- `configure_display_dma`: Processes data from a fixed memory location to update video buffer contents through multiple iterations, managing interrupt enable flags before returning.
- `reset_disk_drive_via_cia`: Resets the floppy disk drive by writing all-ones then clearing bits 7, 3, and 0 of CIA port B with delay pulses between each step, calls a sub-routine, sets bit 1 of port B, then checks bit 4 of CIAA_PRA (disk write-protect or track-zero signal); if that bit is clear it branches away, otherwise it toggles bits 0 and 1 of port B with delays and jumps to a later block.
- `pulse_cia_port_b_with_delay`: Sets bit 2 of CIA port B, then conditionally clears it if bit 0 of d0 is set.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_disk_dma_and_wait`: Sets ADKCON to 34048 and DSKSYNC to 17545, calls a sub-routine, then configures DSKLEN to 16384 and DSKPTH to a fixed address.
- `frag_move_rts_3`: Short code fragment that copies 16384 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_bchg_btst_bne_bclr_bsr_bset_rts`: Short code fragment that flips bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_bsr_bset_bclr_rts`: Short code fragment that calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_2`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_position_with_input`: Reads a global state variable and adjusts a sprite coordinate at the structure in a0 based on flags in d7: bit 2 decreases the value by five when above 23, bit 8 increases it by five when below 112.
- `run_main_frame_update_sequence`: Calls five routines in sequence for game state dispatching, camera initialization, terrain scrolling, scroll configuration, and object processing.
- `dispatch_game_state_handler`: Reads a global state variable and branches to one of several handlers based on its value (zero, one, two, or four), returning immediately for unrecognized values.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_scroll_and_blit`: Divides the low byte of d0 by four to get a tile index and checks it is less than eighteen.
- `blit_four_chip_planes_2`: Checks a global variable for values four or seven; if neither matches, computes a blit size from a global word shifted left by six bits with a low constant ORed in, otherwise uses a fixed size.
- `process_object_table_entries`: Depending on a global flag, either iterates over a table of 48 entries with stride 34 bytes comparing type fields at offset 8 against constants 255 and 61 while calling helper routines, or clears the field at offset 6 of every entry in that table.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_handler`: Reads the 16-bit type field at offset 8 of the object structure pointed to by a0 and branches to the appropriate handler based on its value: types below 3 go to one shared path, while types 61, 64, 70, 71, and 72 each branch to distinct handlers.
- `update_scroll_position_with_clamping`: Updates scroll position fields at offsets 0 and 2 of a structure in a0 using joystick input from a global bitmask, clamps values to bounds, adjusts a secondary offset at index 1 with constants 144 and 100, and loops continuously.
- `scale_value_by_divisor`: Reads a signed word at offset 10 of the structure in a0, doubles it, adds 16 to form a divisor, then shifts d0 left by 4 bits and divides the result by that divisor, masking the quotient to 16 bits.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `adjust_scroll_position_with_input_2`: Maps a 16-bit value in d1 through a cascade of threshold comparisons (950, 448, 277, 192, 141, 107, 83, 64, 50, 40, 30, 22, 15, 10, 5) to set a speed index at offset 10 of the structure in a0.
- `adjust_scroll_position_with_input`: Reads a global variable and a flags word from the structure in a0 at offset 4 to determine behavior.
- `initialize_camera_and_terrain`: Calls another routine to update scroll position, stores horizontal and vertical scroll values from global variables into a local structure, decrements a global counter by ten, and sets a field at offset twenty of that structure to ninety-one.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_sprite_rows_with_fallback`: When conditions are met, enables DMA and performs four copper-synchronized blit passes copying sprite data from chip memory to two destinations using a fill value of 65535 for first/last masks and a source word as the blit data register, with each pass advancing the destination pointer by 32768.
- `update_scroll_and_blit_terrain`: Updates scroll position globals using joystick or mouse input, clamps them via a helper routine, then configures blitter DMA registers (BLTCON0 set to 970 for a fill pattern) with modulo values derived from the horizontal scroll offset and initiates a terrain tile block blit by calling another routine.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_terrain_via_blitter_hardware`: Increments a counter in d7, sets up source and destination pointers from registers a1 and a2 with offsets, clears a global variable, writes a DMA enable value to the DMA control register, then waits for the DMA ready bit.
- `copy_word_table_to_bitplane_layout`: Loops copying 16-bit words from a source table pointed to by a4 into four interleaved bitplane destination buffers starting at a0, writing each word at offsets separated by 8192 bytes (corresponding to the Amiga's planar bitmap layout) and zero-filling the fifth plane slot for each row.
- `compute_scroll_offset_and_sprite_table`: Computes a hardware scroll offset from two global 16-bit variables (the first shifted right by 4 and multiplied by 64, the second shifted right by 4 and doubled) into address register a2, then derives a sprite-table index from the low nibble of the first variable, selects an entry from a table via that index scaled by 20, and offsets a pointer by the same index scaled by 40 before returning.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `save_registers_and_format_digits`: Saves all data registers d0 through d7 and address registers a0 through a6 onto the stack, then calls another routine four times in succession.
- `shift_and_convert_nibble_digit`: Shifts registers d0 and d1 left four times each through the extend flag, then masks d1 to its low 4 bits and adds 48 to form an ASCII digit.
- `process_input_and_scale_deltas`: Triggers a trap instruction at address fourteen decimal (a zero-divide or similar exception) after performing setup.
- `dispatch_level_init_routine`: Divides a global counter at offset 176 by three, stores the quotient back to offset 184, then uses a decrement-and-branch chain to jump to one of twelve sub-handlers indexed by the original counter value.
- `frag_move_cmpi_beq_clr_addq_bra`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code.
- `spawn_objects_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `initialize_object_from_type`: Clears the 16-bit field at offset 26 of the structure in a1, then branches on the type word at offset 8 to set initialization parameters (fields at offsets 26, 28, and 30) for different object types including values 2 through 19, 61, 70, 71, and 72.
- `initialize_entry_from_index_table`: Sets the words at offsets 26, 28, and 30 of the structure in a1 to 32768, 16, and 16 respectively.
- `copy_entry_and_decrement_counters`: Calls another routine and branches away if it returns non-zero, otherwise copies two words from offset 0 and offset 2 of the source entry in a1 to offsets 0 and 2 of the destination entry in a4, decrements each copied word by one and by two respectively, then stores four at offset 14 and one at offset 8 of the destination entry before returning.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `apply_bitmask_to_data_table`: Applies a series of immediate-value OR operations to specific byte offsets within memory regions addressed through registers a2, a4, a6, and a7 combined with d0 as an index.
- `frag_ori`: Short code fragment that merges 54 into d5, then merges an address into the memory at a3 (advancing a3), then merges an address into the memory at an offset from a3, then merges an address into the memory at an offset from a4, then merges an address into the stack, then merges an address into the memory at an offset from a5.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_14`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_15`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_16`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `select_data_table_by_index`: Tests a zero-based index in d0 against values from zero to fifteen using a sequence of decrement-and-branch checks.
- `process_entities_and_update_player`: When a global variable exceeds one, iterates through a table of 6-byte entity entries (stride of three words) until a sentinel value of 43690 is found, filtering by a computed range window, resetting or decrementing state fields at offset four, and calling sub-routines for visibility checks.
- `copy_word_blocks_between_buffers_2`: Computes a source offset by multiplying the low nibble of a word at offset 4 of the structure in a0 by two words from the table in a6, then shifts left by 1 and adds to a1.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `update_entity_position_and_state`: Reads a state byte at offset 2 of the entity structure in a0; if it equals 4, initializes position fields from a coordinate pair using modulo-64 wrapping and sets up sprite tile parameters (offsets 8 through 12) relative to a global camera variable.
- `dequeue_and_initialize_object`: Saves registers d0-d1 on the stack, calls a timer routine to get a value in d7 masked with 7, and if that result is zero calls another routine; if it returns non-zero the routine branches away.
- `process_input_and_update_position`: Computes a combined value from two fields of a structure pointed to by a0, looks it up in a table at an absolute address, then enters a loop that reads a bitmask from a hardware register and adjusts the structure's position fields based on directional bits (4, 8, 3), clamping values and resetting when they exceed 32767.
- `mask_bits_and_update_counters`: Masks two bytes at offsets 53 and 69 from a base in a4 with the value 53, then toggles eight bits (one per iteration) in a byte pointed to by a3 using a bit index derived from d3.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `update_object_state_flags`: Checks whether a global variable equals 2, then enters a loop that scans through a table of 16-bit entries looking for the sentinel value 43690.
- `update_sprite_position_with_bounds`: Checks a global variable for values 11 or 5 to perform early calls and conditional returns, then enters a loop that tests a bit in a byte at offset -1 from a4.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `update_sprite_position_with_copy`: Checks if a global variable equals 8 and performs three calls then returns if so, otherwise enters a loop testing a bit in a byte at offset -1 from a4.
- `process_enemy_movement_and_state`: Reads a global state variable and branches on its value: for certain values it copies two 36-byte entries from a source table indexed by that variable into a destination at offset a fixed address, or sets a byte to 128.
- `update_object_state_and_copy`: When a global variable equals 11, copies two blocks of 5 consecutive words each (40 bytes total) from a source computed as the base of the global table plus an offset derived from that variable into a fixed destination at offset a fixed address.
- `update_player_and_blend_mask`: Updates player position and altitude based on joystick input (moving horizontally by 5 units and vertically by 5 units with bounds checking), handles firing state transitions through a global counter, then performs a bitwise blend of 32 longs from a mask table at chip memory address a fixed address against source data at a fixed address using a lookup table at a fixed address.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `update_frame_display_state`: Calls another routine, then stores a global variable's value plus constants 30 and 29 into two byte-sized globals and decomposes the same variable into tens and units digits stored as ASCII-offset bytes.
- `update_sprite_vertical_positions`: Walks a linked list of sprite entries until it finds one with a sentinel value, then enters an infinite loop that adjusts each sprite's vertical coordinate by plus or minus 5 based on flags in the entry's attribute byte and a direction variable.
- `update_directional_counter`: Selects a direction index and flag based on a global variable's value, then loops to adjust two word fields at offsets zero and one of the pointed-to structure by adding or subtracting constants one hundred and one hundred forty-four respectively, wrapping to zero with a flag set when the counter exceeds thirty-two thousand seven hundred sixty-seven.
- `frag_lea_mulu_move_rts`: Short code fragment that loads the address of a location in the code into a6, then multiplies d0 by 5 (unsigned), then loads the address of an indexed entry from a6 into a6, then copies the memory at a6 (advancing a6) to the memory at a0 (advancing a0) (5 times in a row), then returns.
- `scroll_terrain_and_blit_planes`: Reads a global state variable to select a scroll offset, copies terrain data entries between two tables using that offset as an index, then iterates over active terrain segments adjusting their vertical positions.
- `update_terrain_scroll_and_blit`: Copies terrain data entries between two tables indexed by a parameter, then iterates over active terrain segments adjusting their vertical positions based on scroll flags and boundary checks.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `scan_left_bits_rotate`: Adds a global variable to d2, swaps the halves of d2, and tests the upper word as a bit count.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_right_bits_rotate_store`: Adds a global variable to d3, swaps the halves of d3, and tests the upper word as a bit count.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_right_bits_rotate_reset`: Adds a global variable to d3, swaps the halves of d3, and tests the upper word as a bit count.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_right_bits_rotate_store2`: Adds a global variable to d2, swaps the halves of d2, and tests the upper word as a bit count.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `dispatch_scroll_config_by_state`: Compares a global state variable at offset 176 against 3 and 6, branching to different code paths for each match or returning if neither matches.
- `process_terrain_scroll_and_input`: Initializes scroll fields at offsets 0 and 2 of a structure, masks offset 0 with a bitwise AND of negative thirty-two, then loops over terrain rows advancing each row's counter by two until it exceeds a global row count.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `update_position_with_input`: In an infinite loop, selects a pointer based on a global state variable equaling six, then adjusts the value at that pointer by five depending on bits two and three of d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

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
- `load_disk_side_data`: Masks d0 to 2 bits, uses it as an index into a table at chip address to select one of four entries, then calls another routine to look up the corresponding data.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns, then copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines in sequence that each advance a command-stream entry via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator, restores registers, and returns.
- `process_sprite_command_type_3`: Reads a word from the command stream at a global pointer (offset a fixed address), advancing past the two-byte header.
- `dispatch_sprite_command_word`: Reads the next 16-bit word from a command stream via a global pointer, advancing past its two-byte header.
- `process_sprite_command_type_1`: Reads a word from the command stream at a global pointer (offset a fixed address), advancing past the two-byte header.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `process_sprite_command_stream`: Reads the next word from a command stream pointed to by a global pointer, advancing past the two-byte header.
- `restore_chipset_registers_from_table`: Masks the low two bits of d0 to select an index into a small table at a fixed address, reads words from offsets 18 and 16 of the selected entry, and writes them to the custom chip DMACON and INTENA registers respectively, then returns.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
