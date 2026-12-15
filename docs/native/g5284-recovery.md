# Game 5284 (Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05284). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918592 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 76 raw-word lines |
| Functions named and described | pass, 141 of 141 named (0 author symbols), 141 of 141 described (54 by rule, 62 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1223 of 1223 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3614 of 3615 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14859 |
| code | 26928 |
| data | 872701 |
| padding | 8 |
| unused | 4096 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf:bootblock | 1 | 10 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf boot-block load | 1 | 385 | 25 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2994 | 91 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 225 | 23 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf bytes 20480-26112 (code never loaded by a reference run) | 1 | 0 | 0 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf bytes 30208-30720 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 906 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 190 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: bytes 20480-26112 look like code no run loaded: recovered position-independently (load address unknown)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: bytes 30208-30720 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement, 2 immediate
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: 3 logged loads cover 17408 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: 31 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: blocks 2-37 (bytes 1024-19456) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.63)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: blocks 82-461 (bytes 41984-236544) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.74)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: blocks 463-1591 (bytes 237056-815104) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.55)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: blocks 1594-1699 (bytes 816128-870400) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf: blocks 1704-1737 (bytes 872448-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.28)
- 2 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf:bootblock

- `frag_movea_move_jsr_clr_jmp`: Short code fragment that copies a fixed memory address to a6, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then calls another routine (2 times in a row), then clears d0, then clears d1, then jumps to another point in the code.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b dump].adf boot-block load

- `frag_lea_jsr_tst_beq_movea_moveq_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `frag_move_bra`: Short code fragment that copies 255 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (andi.b, addi.w) and then falls through into the code that follows, with no return of its own.
- `decompress_disk_track_data`: Saves all registers, reads a destination pointer, track number, and track count from the parameter block in a0.
- `pulse_cia_port_b_with_delay`: Sets all bits of CIA port B to output, then selectively clears and sets individual control lines (bits 7, 3, 1, 0, 2) with delay calls between each change.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_chip_disk_dma_transfer`: Configures Amiga custom chip registers for a disk DMA transfer: sets ADKCON to 34048, DMACON to 33296, and DSKSYNC to 17545, then calls a delay routine.
- `toggle_cia_bit_and_pulse`: Flips bit 2 of CIA port B, then tests bit 0 of d0; if clear, it clears bits 1 and 0 of port B, calls a delay routine, sets bit 0 of port B, and calls another delay routine before returning.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a0, then loads 2 into d0, then loads 11 into d1, then calls another routine, then jumps to another point in the code.
- `configure_display_dma`: Processes data from a fixed memory location to update video buffer contents through multiple iterations, managing interrupt enable flags before returning.
- `pulse_cia_port_b_with_delay_2`: Sets all bits of CIA port B to output, then selectively clears and sets individual control lines (bits 7, 3, 1, 0, 2) with delay calls between each step.
- `step_cia_port_b_with_count`: Sets bit 2 of CIA port B, then conditionally clears it if bit 0 of d0 is set.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_disk_dma_chip_registers`: Configures Amiga custom chip registers for a disk DMA transfer: sets ADKCON to 34048 and DSKSYNC to 17545, then calls a delay routine.
- `frag_move_rts_2`: Short code fragment that copies 16384 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_bchg_btst_bne_bclr_bsr_bset_rts`: Short code fragment that flips bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_2`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_bsr_bset_bclr_rts`: Short code fragment that calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_3`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_systems_check_counter`: Calls five other routines in sequence, then tests a global word variable at offset 374 for zero and branches to another location if it is zero.
- `update_camera_position_and_blit_2`: Updates camera position by reading speed from offset 10 of the structure in a0, computing scaled deltas via helper routines, then adjusts vertical position based on bit 6 of a global variable and writes the result to a table at offset 634 of another structure.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_tile_blit_by_type`: Shifts the input word in d0 right by 2 to obtain a tile type index and returns if it is 18 or greater.
- `blit_four_chip_planes_2`: Checks a global variable for values 4 or 7 to select a fixed blit size of 9234, otherwise computes the size from another global shifted left by 6 bits and ORed with 18.
- `update_object_states_and_blt_sprites`: Updates a table of 48 object entries (stride 34 bytes) by either scanning for matching type or player index to dispatch handlers, or clearing and reinitializing fields based on a global phase counter.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_handler`: Reads the 16-bit type field at offset 8 of the object structure pointed to by a0 and branches to the corresponding handler: types below 3 go to one shared path, while types 61, 64, 70, 71, and 72 each branch to their own dedicated routine; otherwise it returns.
- `update_camera_position_and_blit`: Updates camera position by reading speed from offset 10 of the structure in a0, computing scaled deltas via helper routines, then adjusts vertical and horizontal offsets based on terrain state flags stored at offsets within the structure.
- `compute_scaled_offset_from_speed`: Reads a 16-bit speed value at offset 10 of the structure pointed to by a0, doubles it and adds 16 to form a divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `select_sprite_frame_and_blit`: Selects a sprite frame index by comparing a speed value against a descending series of thresholds, storing the result at offset 10 of the structure in a0.
- `update_camera_scroll_and_blit_2`: Updates camera or scroll position variables based on game state, clamps values using a helper routine, then performs a Blitter fill operation to render the updated view.
- `initialize_scroll_and_select_tile`: Calls another routine and returns immediately if a global mode variable equals 1; otherwise it stores two global word values into a local structure at offsets 0 and 2, clears offset 4, decrements a global counter by 10, sets offset 20 to 91 decimal, and calls a third routine.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_fill`: Performs Blitter DMA operations to fill or copy screen regions, using copper-wait synchronization loops that poll DMACONR until bit 14 clears.
- `update_camera_scroll_and_blit`: Updates camera or scroll position variables based on game state, clamps values using a helper routine, then performs a Blitter fill operation with DMA synchronization to render terrain tiles at computed screen offsets.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `dma_copy_bitplane_block`: Uses the Amiga blitter in a loop of five iterations to copy four bitplanes, each of width 64 pixels and height determined by a counter, from a source buffer at an offset of 40000 bytes from the destination pointer to the destination buffer.
- `unpack_tile_row_to_bitplanes`: Loops through a source table of 16-bit words pointed to by a4, unpacking each word into four separate bitplane destination buffers (pointed to by a0 and advanced by a stride in d7) at offsets spaced 8000 bytes apart, writing the extracted bits as zero-terminated entries per plane.
- `compute_scroll_offset_and_copy_tiles`: Computes a horizontal scroll offset from two global variables, selects a row of tile pointers from a table indexed by that offset, and adjusts a source pointer accordingly.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `print_space_comma_characters`: Saves all data and address registers on the stack, then calls another routine four times in succession.
- `convert_binary_to_hex_digit`: Shifts bits from d0 and d1 left four times using roxl with immediate value 1, accumulating a nibble in d1.
- `trigger_divide_by_zero_exception`: Executes a trap instruction 13 (divide by zero) and returns the unchanged value in d0.
- `load_mission_layout_data`: Reads a global mission index at offset 374, divides it by three to store a sub-index at offset 388, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 370, camera or scroll bounds into offsets 450 and 496, an altitude or depth value into offsets 494 and 496, and a terrain or object data length into offset 454.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_objects_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `initialize_object_from_type_table`: Clears the 16-bit field at offset 26 of the structure in a1, then branches on the type word at offset 8: types below 2 fall through to a large handler that configures Amiga blitter DMA for four passes; types 61, 70, 71, and 72 each branch to their own initialization block.
- `initialize_entry_from_type_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of the structure in a1, then reads a word from offset 14, shifts it left by 3 to form an index, and loads two words from a table using that index into offsets 16 and 22 of the structure.
- `copy_entry_and_set_active`: Copies two words from offset 0 and offset 2 of the source entry in a1 into offsets 0 and 2 of the destination entry, decrements both the word at offset 0 and the word at offset 4 (which is first loaded from offset 14 of the source), then sets the word at offset 14 to 4 and the word at offset 8 to 1.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `apply_bitmask_via_ori_tests`: Applies a series of ori operations to set specific bits in registers sr, a2, a4, and memory locations at offsets from a6, a7, and a4 indexed by d0.
- `frag_ori`: Short code fragment that merges 54 into d5, then merges an address into the memory at a3 (advancing a3), then merges an address into the memory at an offset from a3, then merges an address into the memory at an offset from a4, then merges an address into the stack, then merges an address into the memory at an offset from a5.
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
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `select_data_table_by_index`: Tests a zero-based index in d0 against values from zero to fifteen using a sequence of decrement-and-branch checks.
- `process_entity_list_and_blt_sprites`: Iterates over a linked list of entities terminated by a sentinel value, updating each entity's state field through conditional branches that reset or decrement it, then programs the Amiga blitter in a four-iteration loop to copy sprite frame data from chip memory into a display buffer using word-width transfers with incrementing source and destination pointers.
- `copy_word_blocks_between_buffers_2`: Computes a source offset by masking the low nibble of a word at offset 4 of a0, multiplying it by two words from a parameter structure in a6, and adding to a1.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `render_entity_sprite_frames`: Processes an entity type check, computes sprite pixel coordinates from a global offset using modulo-64 wrapping with bit-field packing into word-sized x/y positions, then loops four times issuing Amiga blitter DMA transfers to copy sprite tile data from chip memory at chunked source addresses into a destination framebuffer, configuring the blitter for a specific logic function across each iteration.
- `dequeue_and_initialize_object`: Saves registers d0 and d1 on the stack, calls a helper that returns a value in d0, masks that value with 7 into d7, and branches away if the result is nonzero.
- `update_display_and_copy_table`: Masks bytes at two offsets from a4 indexed by d0, toggles bits in a byte pointed to by a3 using d3, adds a constant to four words below a6, then conditionally either copies 120 words from a fixed table into memory at an offset derived from a global variable or reads a word from one of several small tables and stores it doubled into two global variables.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `render_blt_copper_sprite_frame`: Checks a global state variable, performs a sorting pass over a linked list of entries terminated by a sentinel value, then computes source and destination chip-memory addresses from lookup tables indexed by a sprite index and issues five Blitter DMA transfers to copy sprite data from one chip memory region to another using the blitter with custom control word 4042.
- `blits_sprite_frames_via_copper`: Selects source chip-memory addresses, destination coordinates, and dimensions from lookup tables based on a global state variable, then programs the Copper to wait for vertical blank and execute four consecutive blits per frame using a fixed bitplane pattern.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Configures the Amiga blitter for a four-iteration loop, copying sprite frame data from chip memory to a destination buffer using word widths read from a lookup table indexed by a global animation state variable.
- `update_boss_animation_state`: Manages a state machine for a boss enemy using a global counter, copying sprite animation frame data from a source table into a display buffer via word-sized memory moves.
- `update_boss_state_machine`: Manages a state machine for a boss entity using a global variable, copying a 10-word descriptor from a table into a display buffer when in a specific terminal state.
- `update_blt_sprite_composite`: Updates a global state variable through several conditional branches that compute sprite Y-offsets and frame indices, then programs the Amiga blitter in copy mode with mask enabled to composite a source sprite from chip RAM onto a destination buffer using a lookup table for pixel data.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `blit_four_chip_planes_3`: Disables DMA, waits for any in-progress blit to finish, then configures copper-friendly bitplane blit registers with a function value of 4010 in the control word and full first-to-last-word masks.
- `initialize_terrain_scroll_state`: Checks a global state variable against several values; when it equals zero, copies terrain data blocks from a source table at offset a fixed address into a working buffer at a fixed address using scaled row offsets derived from a speed value read at offset 10 of a structure, then calls camera update and terrain scroll blit routines.
- `update_terrain_scroll_blits`: Copies terrain data blocks from a source table into a working buffer, then computes horizontal scroll offsets based on a global state variable and sets up Blitter DMA registers (BLTCON0, BLTCON1, BLTSIZE, BLTAPTH, BLTDMOD, BLTAMOD, BLTAFWM, BLTALWM) to perform bitplane blits for the scrolling terrain display.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `scan_right_for_set_bit`: Adds a global variable to d2, swaps to get the high word as a bit count, then loops rotating d0 left by one and testing for carry.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_right_for_set_bit_alt`: Adds a global variable to d3, swaps to get the high word as a bit count, then loops rotating d1 left by one and testing for carry.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_left_for_set_bit`: Adds a global variable to d3, swaps to get the high word as a bit count, then loops rotating d1 right by one and testing for carry.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_left_for_set_bit_alt`: Adds a global variable to d2, swaps to get the high word as a bit count, then loops rotating d0 right by one and testing for carry.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `dispatch_terrain_scroll_mode`: Compares a global word variable at offset 374 against 3 and 6, branching to different code paths if it matches either value, otherwise returning.
- `render_terrain_blt_rows`: Updates a camera or scroll structure by incrementing a speed field, masks a global variable, and iterates through terrain rows using a counter to adjust vertical offsets.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `unknown_dispatched_routine`: Called by another routine via a jump through a fragment that moves an address to a register and then jumps.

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
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `process_display_command_stream`: Reads the next 16-bit command from a global command stream using a pointer stored at a global address, returning if the stream has no more data.
- `process_display_command_stream_2`: Reads the next 16-bit command from a global stream using a pointer at a global address, dispatching on the command value: negative values clear DMA control and interrupt enable registers and reset the stream pointer, zero calls a routine with type two, and positive values index a table at offset eighty-four of a base address to load parameters before calling a display object creation routine with those parameters.
- `process_display_command_entry`: Reads the next 16-bit command word from a global command stream using a pointer stored at a global address, comparing it against a stream limit.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `processes_display_command_stream`: Reads 16-bit commands from a global stream using a pointer at a global address, dispatching on the command value: negative values set DMA control to seven and interrupt enable to zero; value 36 sets channel one with address decimal 224; value 40 sets channel two with address decimal 894; values 41 through 52 look up an address from a table at a fixed offset and use channel six.
- `write_dmacon_intena_from_table`: Masks d0 with 3 to select one of four entries from a table at a fixed address, scaling the index by 4 bytes per entry.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
