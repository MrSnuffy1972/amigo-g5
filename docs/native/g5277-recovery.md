# Game 5277 (Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05277). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918592 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 76 raw-word lines |
| Functions named and described | pass, 141 of 141 named (0 author symbols), 141 of 141 described (56 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1223 of 1223 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3614 of 3615 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14824 |
| code | 26928 |
| data | 872736 |
| padding | 8 |
| unused | 4096 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf:bootblock | 1 | 10 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf boot-block load | 1 | 385 | 25 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2994 | 91 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 225 | 23 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf bytes 20480-26112 (code never loaded by a reference run) | 1 | 0 | 0 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf bytes 30208-30720 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 906 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 190 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: bytes 20480-26112 look like code no run loaded: recovered position-independently (load address unknown)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: bytes 30208-30720 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement, 2 immediate
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: 3 logged loads cover 17408 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: 31 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: blocks 2-37 (bytes 1024-19456) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.63)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: blocks 82-461 (bytes 41984-236544) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.74)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: blocks 463-1591 (bytes 237056-815104) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.55)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: blocks 1594-1699 (bytes 816128-870400) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf: blocks 1704-1737 (bytes 872448-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- 2 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf:bootblock

- `frag_movea_move_jsr_clr_jmp`: Short code fragment that copies a fixed memory address to a6, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then calls another routine (2 times in a row), then clears d0, then clears d1, then jumps to another point in the code.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders].adf boot-block load

- `frag_lea_jsr_tst_beq_movea_moveq_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `frag_move_bra`: Short code fragment that copies 255 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (andi.b, addi.w) and then falls through into the code that follows, with no return of its own.
- `decompress_disk_track_data`: Saves all registers, reads a destination pointer, track number, and track count from the parameter block.
- `pulse_cia_port_b_signals`: Initializes CIA port B by setting it to all-ones, clearing bits 7 and 3, then calls a delay routine between each write.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_chip_disk_dma_transfer`: Configures Amiga custom chip registers for a disk DMA transfer: sets ADKCON to 34048, DMACON to 33296, and DSKSYNC to 17545, then calls a delay routine.
- `toggle_cia_bit_and_pulse`: Toggles bit 2 of CIA port B, then tests bit 0 of d0.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a0, then loads 2 into d0, then loads 11 into d1, then calls another routine, then jumps to another point in the code.
- `configure_display_dma`: Processes data from a fixed memory location to update video buffer contents through multiple iterations, managing interrupt enable flags before returning.
- `step_cia_motor_with_track_count`: Sets CIAB_PRB to all-ones, then sequentially clears bits 7, 3, and sets bit 1 with delays between each write.
- `step_cia_port_b_with_count`: Sets bit 2 of CIA port B, then conditionally clears it if bit 0 of d0 is set.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_chip_disk_dma_alt_path`: Configures Amiga custom chip registers for a disk DMA transfer similar to another init routine but with DSKPTH set to a fixed address instead.
- `frag_move_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_bchg_btst_bne_bclr_bsr_bset_rts`: Short code fragment that flips bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_2`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_bsr_bset_bclr_rts`: Short code fragment that calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_3`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_frame_and_dispatch_modes`: Calls four subroutines to dispatch the frame render mode, update sprite display blits, initialize camera position, and update terrain scroll blits.
- `dispatch_frame_render_mode`: Reads a global mode variable at offset 292 and branches to one of several rendering paths (mode 0, 1, 2, or 4), returning if the value does not match.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_bitplane_blit_by_mode`: Shifts a mode value in d0 right by 2 and, if the result is less than 18, calls another routine with that quotient and a byte-plane address computed from the low two bits of d0 (multiplied by 640) plus a base pointer in a0.
- `configure_blt_for_display_mode`: Checks a global variable for display mode; if it is 4 or 7 it uses a fixed blit size of 9234, otherwise it computes the size by shifting another global left by 6 bits and ORing with 18.
- `update_blt_sprite_display`: Updates sprite state flags across a 48-entry table by calling helper routines for scanning and dispatching, then configures the Amiga blitter to copy four rows of sprite graphics from chip memory into display bitmaps using DMA-controlled transfers.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_sprite_state_handler`: Reads a 16-bit state value at offset 8 of the structure in a0 and branches to one of several handlers based on whether it is below 3, equal to 61, 64, 70, 71, or 72; otherwise returns without action.
- `compute_camera_zoom_offset`: Computes a camera or zoom offset value by reading fields from a structure in a0 (including offsets 0, 2, 4, 10), branching on a mode flag to apply different scaling logic, calling a scale-by-divisor routine and a scale-and-compute-deltas routine to derive screen-space deltas, then combining results with constants like 144, 72, and 5440 into a final offset stored in a global variable.
- `scale_value_by_sprite_divisor`: Reads a signed 16-bit value at offset 10 of the structure in a0, doubles it, adds 16 to form a divisor, then left-shifts d0 by 4 bits and divides the result by that divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides unsigned by a global divisor at offset 256, and returns the masked quotient.
- `select_zoom_level_and_blt_sprites`: Compares a 16-bit value at offset 1 of d1 against a descending series of thresholds, storing the matching zoom level (0 through 15) as a word at offset 10 of the structure in a0.
- `update_camera_and_blit_terrain_2`: Updates camera or viewport position variables based on game state, reads mouse movement from the joystick port register, clamps scroll value, then scales and computes deltas for terrain blitting.
- `initialize_camera_position`: Checks a game mode flag at offset 180; if it equals one, reads coordinates from globals into a local structure and calls two subroutines.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits by shifting right and checking the carry.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair at offsets 296 and 300 is reset to zero if negative or clamped to a maximum of 287, and the second pair at offsets 304 and 308 is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_copper_wait_dma_transfer`: Waits for copper DMA idle via DMACONR, then configures the blitter with a 32-color function (970) and performs up to four line transfers between chip memory regions using fixed modulo values.
- `update_camera_and_blit_terrain`: Updates camera or viewport position variables based on game state, reads mouse movement from the joystick port register, clamps scroll values via a helper routine, then enables DMA and blits terrain tile blocks using the Amiga custom blitter with specific modulo and control settings before disabling DMA again.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures bitplane blit registers (BLTCON0 set to 2544 for four planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_terrain_bitplane_block`: Uses the Amiga copper-style blitter to copy four bitplanes of terrain data, performing five iterations that advance source, destination, and mask pointers by 32768 bytes each time.
- `expand_tile_row_to_bitplanes`: Loops over a source table of 16-bit words pointed to by a4, writing each word into four separate bitplane destinations (base pointer in a0 plus offsets of 0, 8192, 16384 and 24576 bytes) while advancing the destination by a stride held in d7 for each successive source word.
- `compute_scroll_offset_and_select_tile`: Computes a horizontal scroll offset from a global variable by extracting its low four bits, subtracting sixteen, negating, and masking to five bits, then uses this value as an index into a tile table via a base address in a6 scaled by twenty and the source bitmap pointer in a0 scaled by forty.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `convert_bitmask_and_print_characters`: Saves all registers, then calls a subroutine four times in succession to process successive portions of a bitmask value.
- `convert_bitmask_to_ascii_digit`: Shifts eight bits from d0 into d1 via alternating rotate-left-extend operations, masks the result to four bits, adds 48 to form an ASCII digit, and if the value exceeds 57 adds 7 to skip past punctuation in the character set.
- `process_bitmask_and_scale_deltas`: Takes a bitmask in d0 and expands it into individual bit flags using four successive shift-and-test operations.
- `load_mission_layout_data`: Reads a global mission index, divides it by three to store a sub-index at offset 184, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 172, camera or scroll bounds into offsets 194 and 198, an altitude or depth value into offset 502 or 504, and a terrain or object data length into offset 198.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_sprite_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `dispatch_sound_effect_type`: Clears the 16-bit field at offset 26 of the structure in a1, then compares the 16-bit value at offset 8 against thresholds and specific constants to branch to one of several handlers; for certain matched values it stores 32767 at offset 26 and 16 at offsets 28 and 30 before returning, otherwise it returns immediately.
- `initialize_entry_from_index_table`: Stores 32768 at offset 26 and the value 16 at offsets 28 and 30 of the structure pointed to by a1, then reads a short index from offset 14 of that structure, shifts it left by 3, and uses the result to fetch two words from a global table at absolute addresses, storing them at offsets 16 and 22 of the structure.
- `copy_fields_and_call_clear`: Copies a pointer from a1 into a4, calls another routine to clear entries in a table, then copies words from offsets 0 and 2 of the structure pointed to by a4 into the same offsets of the structure at a1, decrements each word by 1 and 2 respectively, sets the word at offset 14 to 4 and the word at offset 8 to 1.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `disable_interrupts_test_bit_flags`: Raises the processor interrupt priority level to 7, then writes immediate values into several stack-frame and register-indexed memory locations using ori operations with constants 38, 53, 55, and 56.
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
- `update_sprite_list_and_blt_composite`: Iterates over a linked list of sprite entries terminated by a sentinel value, culling those outside a computed vertical window, decrementing animation counters and resetting them with a bitmask check when they expire.
- `copy_word_blocks_by_stride`: Computes a source offset from the low nibble of a word at offset 4 in a0 multiplied by two words from the descriptor in a6, then loops copying between one and six consecutive words per iteration from the computed source into the destination in a2, advancing the destination by 64 bytes each iteration for the count specified in the descriptor.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `render_sprite_frame_with_blt`: Selects sprite frame data using a state index and animation counter, then performs four Amiga Blitter DMA transfers with mode 4042 to copy the selected sprite graphics from chip memory into a work buffer at a fixed destination address.
- `check_timer_and_store_state`: Calls two subroutines, masks the first result with 7 and branches away if nonzero.
- `copy_table_entries_by_global_index`: Masks two byte fields at offsets 53 and 69 of a structure in a4 using value 53, toggles bits in a byte pointed to by a3 eight times, adds a constant to four words on the stack relative to a6, then selects one of three table addresses based on a global variable being 2, 5, or 8.
- `initialize_display_parameters`: Checks a global mode variable against values 2, 5 and 8 to select a table offset of zero or sixteen bytes.
- `render_blt_copper_sprite_frame`: Performs a sorting pass over a linked list of entries terminated by a sentinel value, then computes source and destination chip-memory addresses based on a global state variable and a scroll offset, and programs the Amiga blitter in four-iteration loop mode to copy sprite frames from a chip-memory table to a display buffer using a fixed function code.
- `blits_sprite_frames_via_copper`: Selects source chip-memory addresses, destination coordinates, and dimensions from lookup tables based on a global state variable, then programs the Copper to wait for vertical blank and issues four Blitter moves to copy sprite frames from one set of chip memory locations to another.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blits_sprite_frames_via_blt`: Selects sprite animation frame offsets from a lookup table based on a global state variable, then programs the Amiga blitter in four-iteration loops to copy five words per row across four horizontal slices from chip memory into a destination buffer, advancing source and destination pointers by 32768 bytes between iterations.
- `update_enemy_state_and_render`: Reads a global state variable and branches through multiple cases: for one case it copies three 48-byte records from a source table into a destination buffer at address a fixed address, for another it sets a byte to 128, and otherwise it increments or resets the state counter.
- `update_blt_sprite_frame`: Updates a global animation state variable through a series of conditional transitions, then copies sprite frame data from a source table into a display buffer using the Amiga hardware blitter.
- `update_blt_sprite_composite`: Updates a global state variable; when it equals five, shifts a chip-memory table upward by two longs over fifteen iterations, inserts two saved values at the bottom, calls another routine nineteen times, then blends thirty-two longs from a mask buffer with a source buffer into a destination buffer using the Amiga blitter in a bitwise select operation.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `render_bitplane_frame`: Computes source and destination chip memory addresses for four bitplanes based on a global state variable, then performs a blit loop to copy data from a source buffer at chip address a fixed address to a destination buffer at a fixed address across four iterations.
- `update_terrain_scroll_blit`: Based on a global game-state variable, selects a source terrain row index and a blit line count, copies two rows of eighty-byte-stride terrain data from a source table into a destination buffer via two helper calls, then optionally advances the destination pointer by additional rows in a loop.
- `update_terrain_scroll_state`: Copies two terrain row structures of eighty-byte stride from a source table indexed by an input parameter into a destination buffer, then reads a global variable to determine scroll direction and magnitude, selects a terrain plane index via a lookup table with adjustments for special conditions, and calls a blit setup routine to configure the display.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each, propagating the carry from a constant seed, across four separate structures pointed to by a0 through a3.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `scan_bits_rol_with_fallback`: Adds a4 to d2, swaps d2, and tests the upper word; if zero it returns immediately.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_bits_ror_with_store`: Adds a5 to d3, swaps d3, and tests the upper word; if zero it returns.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_bits_ror_with_table_load`: Adds a5 to d3, swaps d3, and tests the upper word; if zero it returns.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_bits_ror_with_store_pop`: Adds a4 to d2, swaps d2, and tests the upper word; if zero it returns.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `dispatch_camera_mode`: Reads a global mode variable and branches on it: if equal to three, sets two 16-bit fields at offsets two and twenty of a structure relative to a0 (values five hundred twelve and one hundred fifty-two) then calls the camera update routine; if equal to six, sets the same two fields to values seven hundred sixty-eight and one hundred fifty.
- `update_camera_state_and_blt_scroll`: Updates camera state fields at offsets 0, 2, 4 and 10 of a structure in a0 using a global variable, iterates through terrain rows advancing scroll counters, then configures the blitter with function code 4042 to copy four pairs of chip-memory source regions into destination buffers in a loop of four iterations, incrementing each pointer by 32768 bytes per iteration.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `execute_blit_setup_routine`: A 13-instruction routine called during execution; its decompilation timed out so only the instruction count and call context are known.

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
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns, then copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `process_sprite_command_stream_2`: Reads the next word from a command stream pointed to by a global pointer, dispatches on its value: zero terminates the stream, negative values trigger cleanup (clearing a flag, setting interrupt enable and DMA control registers), and positive values look up a table entry to configure sprite parameters before calling a sprite-allocation routine.
- `dispatch_sprite_command_stream_entry`: Reads the next word from a command stream pointed to by a global pointer, advancing the pointer past it.
- `process_sprite_command_stream_3`: Reads the next word from a command stream pointed to by a global pointer, dispatches on its value: zero terminates the stream, negative values clear move state and configure hardware display registers, and positive values index a table at offset 6d3b8 (after masking with 127 and subtracting 50) to set sprite parameters before calling the sprite command processor.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `process_sprite_command_stream`: Reads the next word from a command stream pointed to by a global pointer, dispatches on its value: zero terminates the stream, negative values disable audio by writing to two custom chip registers, and recognized positive codes configure sprite display parameters (horizontal position, vertical start, mode flags) into a sprite entry selected by the code.
- `configure_hardware_display_registers`: Masks d0 with 3 to select one of four entries from a table at offset 6d3f6, then writes words from offsets 18 and 16 of the selected entry to the DMACON and INTENA custom chip registers respectively.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
