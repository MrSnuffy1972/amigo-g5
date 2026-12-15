# Game 5285 (Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05285). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918592 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 76 raw-word lines |
| Functions named and described | pass, 141 of 141 named (0 author symbols), 141 of 141 described (54 by rule, 56 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1223 of 1223 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3614 of 3615 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14859 |
| code | 26928 |
| data | 873213 |
| padding | 8 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf:bootblock | 1 | 10 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf boot-block load | 1 | 385 | 25 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2994 | 91 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 225 | 23 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf bytes 20480-26112 (code never loaded by a reference run) | 1 | 0 | 0 |
| Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf bytes 30208-30720 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 906 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 190 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: bytes 20480-26112 look like code no run loaded: recovered position-independently (load address unknown)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: bytes 30208-30720 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement, 2 immediate
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: 3 logged loads cover 17408 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: 31 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 2-37 (bytes 1024-19456) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.63)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 82-461 (bytes 41984-236544) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.74)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 463-1591 (bytes 237056-815104) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 1594-1699 (bytes 816128-870400) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.41)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 1701-1701 (bytes 870912-871424) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.86)
- Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump]/Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf: blocks 1704-1737 (bytes 872448-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.54)
- 2 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf:bootblock

- `frag_movea_move_jsr_clr_jmp`: Short code fragment that copies a fixed memory address to a6, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then calls another routine (2 times in a row), then clears d0, then clears d1, then jumps to another point in the code.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr VF - Beyonders][b2 dump].adf boot-block load

- `frag_lea_jsr_tst_beq_movea_moveq_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `frag_move_bra`: Short code fragment that copies 255 to d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (andi.b, addi.w) and then falls through into the code that follows, with no return of its own.
- `decompress_disk_track_data`: Saves all registers, reads a destination pointer, track number, and track count from the parameter block.
- `initialize_ports_and_pulse_disk_select`: Sets CIA port B to all ones, then clears bits 7 and 3 individually with a delay call after each write.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_chip_disk_dma_transfer`: Configures Amiga custom chip registers for a disk DMA transfer: sets ADKCON to 34048, DMACON to 33296, and DSKSYNC to 17545, then calls a delay routine.
- `toggle_cia_bit_and_pulse`: Toggles bit 2 of CIA port B, then tests bit 0 of d0.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a0, then loads 2 into d0, then loads 11 into d1, then calls another routine, then jumps to another point in the code.
- `configure_display_dma`: Processes data from a fixed memory location to update video buffer contents through multiple iterations, managing interrupt enable flags before returning.
- `initialize_disk_drive_hardware`: Sets CIA port B data register to all-ones, then sequentially clears bits 7 and 3 while calling a delay routine after each change.
- `pulse_cia_port_b_with_count`: Sets bit 2 of CIA port B, then conditionally clears it if bit 0 of d0 is set.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_adk_and_disk_dma`: Writes the ADKCON register to select drive readiness input as an interrupt source and DSKSYNC to set sync patterns.
- `frag_move_rts_2`: Short code fragment that copies 16384 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_bchg_btst_bne_bclr_bsr_bset_rts`: Short code fragment that flips bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_2`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
- `frag_bsr_bset_bclr_rts`: Short code fragment that calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding_3`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 4608 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_update_subsystems`: Calls five subroutines in sequence to handle frame rendering mode selection, object state updates with blitting, terrain rendering state initialization, terrain scroll frame rendering, and a terrain state handler dispatch.
- `dispatch_frame_render_mode`: Reads a global mode variable at offset 124 and branches to one of several rendering paths based on its value (0, 1, 2, or 4), returning otherwise.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_entity_blit_by_type`: Extracts a type index from the upper bits of d0 and checks it against 18.
- `blit_four_bitplane_layers`: Checks a global game-state variable and exits early if it equals 4 or 7, otherwise computes a bitplane blit control word by shifting a difficulty value left by 6 bits and OR-ing with 18.
- `update_object_states_and_blt`: Iterates over a table of 48 entries (stride 34 bytes) either matching by an index or clearing fields depending on a global flag, dispatching to type handlers for active objects.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_code`: Reads a 16-bit type code at offset 8 of the object structure pointed to by a0 and branches to one of several handlers based on its value, falling through to return if the code is below 3 or does not match any known case.
- `compute_entity_screen_offset`: Reads a mode selector from a global variable and branches into one of three paths: a depth-based screen offset calculation using perspective scaling via a called helper, a simple subtraction of two fields from the structure in a0, or a proximity check against a threshold at offset 10 of the structure that selects between two vertical offsets (positive or negative 72).
- `scale_coordinate_by_depth_divisor`: Computes a perspective scale factor by reading a signed 16-bit depth value at offset 10 of the structure in a0, doubling it and adding 16 to form a divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `select_entity_scale_and_blt_terrain`: Selects a scale level from one to fifteen by comparing a vertical position value against a descending threshold table, storing the result at offset ten of the entity structure in a0.
- `render_terrain_blt_copper_sync`: Checks a global state variable and an entity structure's flags, optionally returns early, then sets up four Amiga blitter channels with mode 32 (copy) and function 4042 to transfer terrain tile data from chip memory to the display bitmap in a loop of four iterations.
- `initialize_terrain_rendering_state`: Calls another routine and returns if a global mode variable at offset 180 equals 1, otherwise stores scroll values from two global variables into a local structure, decrements a counter at offset 134 by 10, sets a field at offset 20 to 91, calls another routine, then reads a flag from offset 126 and a base pointer from offset 118 to set up chip-plane addressing.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_transitions`: Performs Amiga chipset blit operations to render screen transitions or effects, configuring copper wait synchronization via DMACON and BLTCON registers before executing block copies.
- `render_terrain_and_update_camera`: Renders terrain tile blocks by calling a blit helper with scroll offsets, clamps camera-related global values (offsets 296 and 300) to a maximum of 28 via a clamp routine, and reads the mouse port from JOY0DAT.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_terrain_via_copper_blt`: Sets up the Amiga custom chips for a copper-synchronized blit by writing DMA control, bit-plane mode, and BLT control registers, then waits for vertical blank via the DMA configuration read.
- `copy_tile_row_to_bitplane_buffer`: Loops copying 16-bit words from a source table pointed to by a4 into a destination bitplane buffer pointed to by a0, writing each word at offsets 0, 8000, 16000, and 24000 bytes apart (four bitplanes), then advancing the destination pointer by a stride held in d7 before repeating with the next group of source words.
- `compute_scroll_offset_and_copy_tiles`: Computes a scroll offset from two global coordinate variables (dividing each by 16, scaling one by 64 and the other by 2) to form a source address at chip RAM base a fixed address, then derives a tile-row index from the low nibble of the first coordinate modulo 32, selects a pointer table entry scaled by 20 bytes, and adjusts a destination pointer (from a global structure plus offset 1602) by that index times 40.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `format_four_hex_digits_with_separators`: Saves all data and address registers, then calls a hex-digit conversion routine four times to produce four hexadecimal digit characters.
- `convert_binary_to_hex_digit`: Shifts bits from d0 into d1 across eight rotate-with-extend pairs, then masks d1 to its low 4 bits and adds 48 to produce an ASCII character.
- `process_entity_with_trap_guard`: Executes a single trap instruction (vector 13) which acts as a guard or breakpoint, then returns the current value in d0.
- `load_mission_layout_data`: Reads a global mission index at offset 374, divides it by three to store a sub-index at offset 388, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 370, camera or scroll bounds into offsets 450 and 496, an altitude or depth value into offsets 494 and 496, and a terrain or object data length into offset 454.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_sprite_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `initialize_sprite_from_type`: Clears the word at offset 26 of the structure in a1, then compares the type field at offset 8 against several constants (3, 61, 70, 71, 72) and branches to corresponding handlers; for one matched case it sets offsets 26, 28, and 30 to 32767, 16, and 16 respectively via a helper call before returning.
- `initialize_entry_from_index`: Sets the words at offsets 26, 28, and 30 of the structure in a1 to 32768, 16, and 16 respectively.
- `copy_entry_and_decrement_counters`: Saves a1 into a4, calls another routine which may branch away if non-zero, then copies words from offsets 0 and 2 of the source entry in a4 to offsets 0 and 2 of the destination entry in a1.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `write_bitmask_data_words`: Writes a series of immediate constants into memory locations relative to registers a2, a4, a6, a7, and the stack using d0 as an index.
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
- `process_boss_state_and_blit`: Processes a boss state machine by iterating over a table of entries (stride 6 bytes, sentinel value) to trigger sprite animations via helper routines, then computes source and destination chip-memory addresses based on the current state and blits four sprite frames using the Amiga blitter in a loop with eight-byte address increments per frame.
- `copy_word_blocks_between_buffers_2`: Computes a source offset from a masked value in a0 and multiplies by two parameters at offsets 0 and 2 of the structure in a6, then adds that offset to a1.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `render_sprite_frame_blt`: Computes source and destination chip-memory addresses for sprite frames based on a global state index, then programs the Amiga blitter with a 4042 function to copy four rows of sprite data from chip memory into a display buffer, waiting for the blitter between each row.
- `dequeue_and_copy_sprite_data`: Saves registers d0-d1 on the stack, calls a timer routine and masks its return value with 7; if the result is nonzero it branches away.
- `initialize_display_parameters_2`: Masks bytes at offsets 53 and 69 of a table indexed by d0 with value 53, toggles bits in a byte pointed to by a3 eight times using a bit position from d3, adds 1638 to four consecutive words below the pointer in a6, then either copies 120 words from a fixed source table into a destination or reads two words from one of several small tables selected by a global variable and stores them into two global locations.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `update_blt_sprite_pointers`: Manages a global state variable that cycles through several values, computing source and destination chip-memory addresses for four blitter transfer passes based on the current state and a speed or difficulty parameter.
- `blits_sprite_frames_via_copper`: Selects sprite frame offsets and animation parameters based on a global state variable, then programs the Amiga Copper to perform four blit operations that copy sprite graphics from chip memory to a destination buffer using custom DMA and blitter registers.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Computes source and destination chip-memory addresses for sprite frames based on a global animation state variable, then programs the Amiga Blitter to copy four consecutive 4-word-wide sprite rows from a source bitmap area to a destination display buffer using a loop of four BLT transfers with DMA wait synchronization.
- `render_boss_sprite_frames`: Selects sprite animation frame indices and chip-memory source/destination addresses based on a global boss state variable, then programs the Amiga blitter to copy four rows of sprite data from chipset memory to the display using a loop that waits for blitter idle between each row transfer.
- `update_blt_sprite_animation`: Updates a global animation state variable through a state machine, selects sprite frame indices and chip-memory source/destination addresses based on that state, then programs the Amiga blitter with a function-of-four pattern (4042) and waits for completion.
- `update_blt_mode_and_composite`: Checks a global state variable; if it equals five, shifts a block of 32-bit entries downward by two words across fifteen iterations, inserts two saved values at the top, calls another routine nineteen times, then performs a bitwise blend over thirty-two longs selecting between two chip-memory sources using a mask.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `blit_four_chip_planes_2`: Disables DMA, waits for any in-progress blit to finish, then configures copper-friendly bitplane blit registers with a function-of-2544 value and full first/last-word masks.
- `render_terrain_scroll_frame`: Selects terrain data based on a global mode variable, copies indexed terrain blocks into a working area, computes a horizontal scroll offset using perspective or direction-dependent logic, then programs the Amiga blitter with specific modulo and control registers to shift and draw the resulting terrain strip onto the display.
- `update_terrain_scroll_state`: Copies terrain data blocks indexed by a parameter into a working area, then reads a global variable to determine scroll direction and speed, adjusting offsets and bit-plane flags accordingly.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `shift_bits_left_with_counter`: Adds a global variable to d2, swaps to get the upper word as a loop count, then repeatedly rotates d0 left by one bit and decrements both the count and a second counter in d4.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `shift_bits_left_via_fragment`: Adds a global variable in a5 to d3, swaps to get the upper word as a loop count, then rotates d1 left by one bit per iteration.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `shift_bits_right_with_counter`: Adds a global variable in a5 to d3, swaps to get the upper word as a loop count, then repeatedly rotates d1 right by one bit and decrements both the count and a second counter in d5.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `shift_bits_right_via_fragment`: Adds a global variable in a4 to d2, swaps to get the upper word as a loop count, then rotates d0 right by one bit per iteration.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `dispatch_terrain_state_handler`: Compares a global state variable at offset 176 against 3 and 6, branching forward on each match or returning if neither is found.
- `render_terrain_blt_copper`: Selects sprite and terrain source addresses from a table indexed by a global state variable, adjusts vertical offsets based on the state value, then programs the Amiga blitter for four iterations of a terrain copy using copper-wait synchronization via the DMA control register.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `short_dispatch_stub`: A very small routine of 13 instructions that is called from a fragment involving move-a, move-l, JSR, clear, and jump operations.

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
- `process_type_three_command_queue`: Reads a 16-bit command word from the queue pointed to by a global pointer, advancing past the end if needed.
- `process_type_two_command_queue`: Reads a 16-bit command word from a second queue pointed to by a different global pointer, advancing past the end if needed.
- `process_type_one_command_queue`: Reads a 16-bit command word from a third queue pointed to by another global pointer, advancing past the end if needed.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `process_display_command_queue`: Reads a command word from a global queue using a pointer at a global address, dispatches on it to configure display parameters (sprite mode, scroll offset from a lookup table) and calls a subroutine to apply them via chip registers.
- `set_chip_dma_interrupt_registers`: Masks d0 with 3, scales by 4, and uses it as an index into a table at offset 6 in a fixed address to write two words: one from offset 18 of the entry to DMACON and one from offset 16 to INTENA, then returns.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
