# Game 5275 (Thunder Blade (1989)(U.S. Gold)[0393]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05275). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4389852 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 77 raw-word lines |
| Functions named and described | pass, 157 of 157 named (0 author symbols), 157 of 157 described (73 by rule, 80 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 967 of 967 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3680 of 3681 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1711253 |
| code | 15024 |
| data | 2663573 |
| padding | 2 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[0393].adf:bootblock | 1 | 157 | 9 |
| Thunder Blade (1989)(U.S. Gold)[0393].ipf#adf:bootblock | 1 | 157 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2994 | 105 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 154 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 219 | 26 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[0393]/Thunder Blade (1989)(U.S. Gold)[0393].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[0393]/Thunder Blade (1989)(U.S. Gold)[0393].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-67.1: Unformatted*; T68.0-79.1: Unformatted)
- Thunder Blade (1989)(U.S. Gold)[0393]/Thunder Blade (1989)(U.S. Gold)[0393].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpc01): 872 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 53 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[0393]/Thunder Blade (1989)(U.S. Gold)[0393].adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Thunder Blade (1989)(U.S. Gold)[0393]/Thunder Blade (1989)(U.S. Gold)[0393].ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[0393].adf:bootblock

- `frag_lea_move`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32767 to the memory at an offset from a0 (2 times in a row), then copies 3840 to the memory at an offset from a0, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address.
- `copy_boot_code_and_jump`: Disables interrupts by setting the status register to 2000, sets the stack pointer to 80000, then copies 512 longwords from a PC-relative source table to absolute address 80 in chip memory using a dbra loop.
- `init_display_and_disk_drive`: Clears chip memory at a fixed address, copies a pattern table to display bitplane memory at a fixed address, initializes game state fields in the structure pointed to by a0, toggles the disk drive via CIA registers, calls two subroutines for delay and palette setup, then jumps to a custom chip register.
- `frag_move_bsr_bra`: Short code fragment that copies 3840 to the memory at an offset from a0, then calls another routine, then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies 4296 to d0, then loops back while counting down d0, then returns.
- `frag_move_btst_beq_andi_bra`: Short code fragment that copies 8 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then tests bit 0 of d0, then branches if the last result was zero, then masks the memory at an offset from a2 with 251, then jumps to another point in the code.
- `unpack_bitplane_tiles_verify_checksum`: Toggles bits in a hardware register at offset 256 of a2, then waits for bit 5 of a status port to clear.
- `frag_movea_move_addq_lsr_dbra_rts`: Short code fragment that copies a4 to a5, then copies the memory at an offset from a6 to d1, then adds 1 to d1, then copies d1 to the memory at an offset from a6, then shifts d1 right by 1, then copies d1 to the memory at an offset from a6, then loops back while counting down d7, then returns.
- `wait_for_bit_toggle`: Waits for bit 6 of a global variable to become zero, then waits for it to become one, and performs two empty loops before returning.

### Thunder Blade (1989)(U.S. Gold)[0393].ipf#adf:bootblock

- `frag_lea_move_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32767 to the memory at an offset from a0 (2 times in a row), then copies 3840 to the memory at an offset from a0, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address.
- `copy_boot_code_and_jump_2`: Disables interrupts by setting the status register to 2000, sets the stack pointer to 80000, then copies 512 longwords from a PC-relative source table to absolute address 80 in chip memory using a dbra loop.
- `clear_chip_mem_init_game_state`: Clears chip RAM from address a fixed address onward, copies an 11-by-8-word sprite or tile table into a second chip memory region at stride 104 bytes per row, then initializes game state fields in the structure pointed to by a0 including scroll offsets, boundary values, and a pointer to a data table.
- `frag_move_bsr_bra_2`: Short code fragment that copies 3840 to the memory at an offset from a0, then calls another routine, then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_dbra_rts_2`: Short code fragment that copies 4296 to d0, then loops back while counting down d0, then returns.
- `frag_move_btst_beq_andi_bra_2`: Short code fragment that copies 8 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then tests bit 0 of d0, then branches if the last result was zero, then masks the memory at an offset from a2 with 251, then jumps to another point in the code.
- `unpack_chip_ram_bitplanes`: Toggles bits 2 and 0 of the hardware register at a2+256, calls a routine, then waits until bit 5 of the status register in a1 clears.
- `frag_movea_move_addq_lsr_dbra_rts_2`: Short code fragment that copies a4 to a5, then copies the memory at an offset from a6 to d1, then adds 1 to d1, then copies d1 to the memory at an offset from a6, then shifts d1 right by 1, then copies d1 to the memory at an offset from a6, then loops back while counting down d7, then returns.
- `wait_for_bit_toggle_2`: Waits for bit 6 of a global variable to become zero, then waits for it to become one, and performs two empty loops before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_frame_subsystems_and_count`: Calls four subroutines that update terrain scroll state, boss state and rendering, initialize terrain scroll and blit, and update blitter sprite display.
- `update_terrain_scroll_state`: Checks a global game-mode variable and branches to different handlers for modes zero, one, two, or four; otherwise it returns.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_tile_blit_by_index`: Divides d0 by 4 and compares the result against 18; if below that threshold, calls another routine with the quotient and a computed address formed from the remainder (masked to 2 bits, multiplied by 640) added to a0.
- `setup_bitplane_blit_registers`: Checks a global game-mode variable and selects a blit size accordingly (shifting a value left by 6 bits and OR-ing with a constant, or using a fixed size).
- `update_boss_state_and_render_3`: Updates boss state by iterating over a 48-entry object table (stride 34 bytes), checking each entry's type field against values 255 and 61 or matching an index, and dispatching state handlers.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_state_handler`: Reads a 16-bit state word at offset 8 of the structure in a0 and dispatches through a series of comparisons: if below 3 it branches to one handler, otherwise it checks for values 61, 64, 70, 71, or 72 and branches to the corresponding handler for each match.
- `manage_terrain_scroll_state`: Manages terrain scroll state by computing vertical offsets based on boundary checks against structure fields, applying directional adjustments of 144 or 72 units, and updating a global counter.
- `scale_speed_by_difficulty_divisor`: Reads a word at offset 10 of the structure in a0, doubles it and adds 16 to form a divisor; shifts d0 left by 4 bits to produce a scaled value.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `map_speed_to_blt_scroll`: Maps a speed value in d1 through a series of threshold comparisons to set a difficulty or level word at offset 10 of the structure in a0, then configures and executes four Amiga blitter passes using chip memory source and destination addresses derived from lookup tables indexed by a state variable, with blit dimensions read from a table at offset 19500.
- `update_terrain_scroll_blitter`: Checks a global state variable and conditionally returns early, then updates scroll offset values based on that state before configuring the Amiga blitter with specific source, destination, and mask pointers from chip RAM tables.
- `initialize_terrain_scroll_and_blit`: Calls a setup routine then returns if a global game-mode variable at offset 184 equals 1; otherwise it loads scroll parameters from globals into a local structure, adjusts a vertical counter by subtracting 10, and calls another routine.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_scrolls`: Performs multiple blit operations using the Amiga custom chips, configuring bitplane fetch modes, modulo registers, and DMA control to copy screen data from chip memory to bitmap destinations with vertical offsets incremented by 32768 bytes per iteration across four passes.
- `render_terrain_scroll_block`: Checks a global flag; if set, computes horizontal and vertical scroll offsets by dividing a value by 10, enables DMA, waits for the blitter to finish, then configures the blitter with a fill pattern and modulo values derived from the offset.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_four_bitplane_chunks_dma`: Clears a global variable, then performs four blits using the Amiga custom chip DMA blitter: each blit copies one chunk from a source area offset by 40000 bytes from a base pointer in a2 to two destination pointers derived from a1, advancing both source and destination by 8000 bytes per iteration across five iterations.
- `copy_word_rows_to_bitplane_buffer`: Loops copying 16-bit words from a source table pointed to by a4 into a destination bitplane buffer pointed to by a0, writing each word at offsets 0, 8192, 16384, and 24576 bytes apart (four bitplanes), then zeroing the word at offset 32768 from the current row start.
- `compute_scroll_offset_and_copy_tiles`: Computes a scroll offset from two global word variables (dividing one by 16, multiplying by 64 for a base at chip RAM offset a fixed address, and adding twice the other shifted right by 4), then derives a tile-row index from the low nibble of the first variable modulo 32.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `format_and_emit_four_numeric_values`: Saves all registers on the stack, calls a binary-to-ASCII conversion routine four times in succession to convert four 16-bit values into digit strings, then calls a character-output routine twice with byte values 32 and 44 (space and comma) as separators, before restoring all registers and returning.
- `convert_binary_to_ascii_digits`: Shifts two 16-bit values left by one bit four times each, extracting bits into the low nibble of d1 via the extend flag.
- `compute_scaled_scroll_offsets`: Triggers a trap (vector 13) after performing its work.
- `dispatch_level_setup`: Divides a global counter at offset 176 by three, stores the quotient back to offset 184, then uses the original value as an index into a twelve-way branch table.
- `frag_lea_move_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 416 to a fixed memory address, then copies 928 to a fixed memory address, then copies 3500 to a fixed memory address, then clears d0, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 416 to a fixed memory address, then copies 928 to a fixed memory address, then copies 4500 to a fixed memory address, then copies 1 to d0, then jumps to another point in the code.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 1104 to a fixed memory address, then copies 112 to a fixed memory address, then copies 0 to a fixed memory address, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a2, then copies 2 to d0, then jumps to another point in the code.
- `frag_lea_move_clr_bra_2`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 416 to a fixed memory address, then copies 992 to a fixed memory address, then copies 3000 to a fixed memory address, then clears d0, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 600 to a fixed memory address, then copies 416 to a fixed memory address, then copies 992 to a fixed memory address, then copies 5500 to a fixed memory address, then copies 1 to d0, then jumps to another point in the code.
- `frag_lea_move_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a0, then copies 960 to a fixed memory address, then copies 112 to a fixed memory address, then copies 0 to a fixed memory address, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a2, then copies 2 to d0, then jumps to another point in the code.
- `frag_lea_move_clr_bra_3`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 352 to a fixed memory address, then copies 992 to a fixed memory address, then copies 3000 to a fixed memory address, then clears d0, then jumps to another point in the code.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 352 to a fixed memory address, then copies 992 to a fixed memory address, then copies 3600 to a fixed memory address, then copies 1 to d0, then jumps to another point in the code.
- `frag_lea_move_bsr_bra_3`: Short code fragment that loads the address of a location in the code into a0, then copies 815 to a fixed memory address, then copies 112 to a fixed memory address, then copies 0 to a fixed memory address, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a2, then copies 2 to d0, then jumps to another point in the code.
- `frag_lea_move_clr_bra_4`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 288 to a fixed memory address, then copies 992 to a fixed memory address, then copies 3000 to a fixed memory address, then clears d0, then jumps to another point in the code.
- `frag_lea_move_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 500 to a fixed memory address, then copies 800 to a fixed memory address, then copies 3000 to a fixed memory address, then loads 1 into d0, then jumps to another point in the code.
- `frag_lea_move_bsr_bra_4`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies 112 to a fixed memory address, then copies 0 to a fixed memory address, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a2, then copies 4 to d0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then copies a2 to a fixed memory address, then returns.
- `frag_move_cmpi_beq_clr_addq_bra`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `spawn_sprite_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `initialize_sprite_type_entry`: Clears the 16-bit field at offset 26 of the structure in a1, then branches on the type word at offset 8: if less than 2 it falls through to a large handler that configures Amiga blitter DMA registers for sprite rendering; otherwise it dispatches to specific sub-handlers for types 61, 70, 71, and 72.
- `initialize_entry_from_type_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of the structure pointed to by a1.
- `copy_entry_fields_and_adjust`: Copies the source structure in a1 into the destination in a4 by transferring words at offsets 0, 2, and 14 to offsets 0, 2, and 4 respectively.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `set_hardware_register_values`: Writes immediate constants to several Amiga custom chip registers via indexed addressing through a4, a6, and a7 with offset d0.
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
- `update_boss_state_and_render_2`: Manages a multi-phase state machine for a boss entity, advancing through attack patterns including sprite animation frame selection from a lookup table based on the current phase and a global counter.
- `copy_variable_width_blocks`: Computes a source offset in a1 by multiplying the lower four bits of a word at offset 4 in a0 by two values from the structure in a6.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `update_blt_sprite_display_2`: Updates a global counter, computes Blitter source and destination chip-memory addresses based on that counter and a speed variable, then loops four times to configure the Blitter for a 4042 function (copy with masking), transferring sprite data from a fixed chip-memory region to a dynamic destination while advancing both pointers by 8192 bytes per iteration.
- `decrement_and_check_sprite_timer`: Saves registers d0 and d1 on the stack, calls another routine to decrement a global timer counter, then masks the result with 7; if nonzero it branches away.
- `update_hardware_registers_and_copy_table`: Masks two words at offsets 53 and 69 of a structure in a4 with value 53, toggles bits in a byte pointed to by a3 using a bit index from d3, adds 1638 to four consecutive words below the stack pointer in a6, then either copies 120 bytes from a fixed source table into a destination computed from a global variable or reads two values from a selected sub-table and stores them into two global variables.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `update_blt_sprite_planes`: Reads a global state variable; if it equals 2, enters a loop scanning a table for a sentinel value of negative 21974 and writes sorted values into a word array at offset a fixed address.
- `blits_sprite_frames_via_blitter`: Selects sprite frame offsets and dimensions from lookup tables based on a global state variable, then performs four consecutive 32x4 pixel blit operations using the Amiga custom chip blitter to copy sprite data from chip memory to screen memory.
- `frag_move_dbra_rts_3`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Selects sprite frame offsets and source/destination addresses based on a global animation state variable, then programs the Amiga blitter to copy four consecutive 4-word-wide sprite frames from chip memory to a display buffer using a custom BLT function code with full word masks.
- `update_explosion_animation_state`: Manages an explosion animation state machine using a global phase counter that cycles through multiple phases, copying sprite frame data from a source table into a display buffer via word-by-word transfers in a loop of three iterations.
- `update_boss_state_and_render`: Manages a multi-phase state machine for a boss entity, advancing through attack patterns including sprite animation frame selection from a lookup table, then performs four copper-synchronized blit operations to draw the selected frames onto the screen at computed positions.
- `update_blt_sprite_compositing`: Updates a global state variable each frame and selects source chip-memory addresses, a vertical offset, and a sprite index based on that state.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `blit_four_bitplane_chunks`: Increments a global frame counter (wrapping at 3), then selects source and destination chip-memory pointers from lookup tables indexed by a computed plane offset derived from the frame counter and other global state.
- `initialize_terrain_scroll_state`: Checks a global state variable against several values; for state zero, it resets two fields, copies terrain data blocks from a source table into a destination buffer via helper calls, then computes a horizontal offset based on the low nibble of the state and configures an Amiga blitter with specific modulo and mask registers to perform a terrain scroll operation.
- `copy_terrain_data_update_blit`: Copies terrain data blocks from a source table indexed by a parameter into a destination buffer, then iterates over sub-entries calling two helper routines per entry.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `scan_bits_left_to_right`: Adds a4 to d2, extracts the upper 16-bit word as a loop counter, and shifts d0 left one bit per iteration; if the carry is set it decrements a counter in d4, and when that counter reaches zero it loads a table address into a2 and sets d0 to 32768.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_bits_right_to_left`: Adds a5 to d3, extracts the upper 16-bit word as a loop counter, and shifts d1 right one bit per iteration; if the carry is set it decrements a counter in d5, and when that counter reaches zero it stores d7 into a global variable at 31762 and restores a0 from the stack.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_bits_right_with_table`: Adds a5 to d3, extracts the upper 16-bit word as a loop counter, and shifts d1 right one bit per iteration; if the carry is set it decrements a counter in d5, and when that counter reaches zero it loads a table address into a3 and sets d1 to 1.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_bits_right_store_global`: Adds a4 to d2, extracts the upper 16-bit word as a loop counter, and shifts d0 right one bit per iteration; if the carry is set it decrements a counter in d4, and when that counter reaches zero it stores d7 into a global variable at 31762 and restores a0 from the stack.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `set_fragment_scroll_offsets`: Checks a global variable for values three or six; if it equals three, sets two fields at offsets 2 and 20 of a structure to 512 and 152 respectively and calls another routine, otherwise returns.
- `render_terrain_blt_rows`: Updates terrain scroll state by calling manage_terrain_scroll_state and advance_terrain_scroll_row, then selects source and destination chip-memory addresses from a lookup table based on a global mode index.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `update_blt_sprite_display`: Updates a global state variable (cycling through values 0-2), conditionally resets it, then configures the Amiga blitter with specific control registers and performs four DMA-synchronized block transfers using computed source and destination chip-memory pointers derived from lookup tables indexed by the current state.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `pulse_hardware_timing_signals`: Writes 127 to the CIA B parallel register, clears bit 3, then enters nested loops that toggle bits 2 and 0 of the same register while calling subroutines and decrementing a global counter.
- `frag_move_dbra_rts_4`: Short code fragment that copies 8192 to d0, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `initialize_hardware_registers_and_poll`: Calls another routine, then writes fixed constants to offsets 150, 158, 126, 32, and 36 of the structure in a0.
- `frag_andi_ori_bsr_rts`: Short code fragment that masks the memory at an offset from a2 with 252, then merges 1 into the memory at an offset from a2, then calls another routine, then returns.
- `deinterleave_packed_bitmap_data`: Reads 1536 longwords from a chip memory source table starting at absolute address c802, masks each with an address to extract alternating bits, combines two masked values per iteration, and writes the results as longwords to the buffer in a5.
- `adjust_bit1_loop_call`: Stores d4 into a global word, halves it and subtracts another global value; if the difference is zero it returns immediately.
- `reset_state_and_pulse_hardware_register`: Writes 7f to the byte at offset 256 of a2, clears bit 3, sets bit 1, calls another routine, then enters a loop that clears bit 0, sets bit 1 of the same byte, calls another routine, and repeats while bit 4 of the byte at address a1 is set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `load_descriptor_block_into_globals`: Selects an entry from a table of four longword pointers using the low two bits of d0, calls another routine to validate it, and if nonzero stores the pointer and derived addresses into five global variables at absolute addresses 6d49a through 6d4aa by adding offsets 0, 4, 8, and 12 from the block.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 255 to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `advance_linked_list_and_dispatch`: Loads a global pointer from one address into a0 and reads a 16-bit index from another global variable; if the index is not below the word at a0, it advances a0 by 2, reads a word from that position into d0, stores the updated pointer back to the global, then tests d0: if negative it branches away, if nonzero it branches to a different path, otherwise it sets d0 to 3 and branches to a shared tail.
- `frag_lea_andi_subi_add_move_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 72 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 3 into d0, then loads 5 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_second_list_and_dispatch`: Loads a global pointer from one address into a0 and reads a 16-bit index from another global variable; if the index is not below the word at a0, it advances a0 by 2, reads a word from that position into d0, stores the updated pointer back to the global, then tests d0: if negative it branches away, if nonzero it branches to a different path, otherwise it sets d0 to 2 and branches to a shared tail.
- `frag_lea_andi_subi_add_move_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 84 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 2 into d0, then loads 4 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_third_list_and_dispatch`: Loads a global pointer from one address into a0 and reads a 16-bit index from another global variable; if the index is not below the word at a0, it advances a0 by 2, reads a word from that position into d0, stores the updated pointer back to the global, then tests d0: if negative it branches away, if nonzero it branches to a different path, otherwise it sets d0 to 1 and branches to a shared tail.
- `frag_lea_andi_subi_add_move_moveq_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 50 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 1 into d0, then loads 3 into d1, then loads 2 into d2, then loads 45 into d4, then jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `advance_linked_list_entry_pointer`: Loads a global pointer into a0, reads a 16-bit index from a global variable, compares it with the word at a0, and if not below increments a0 by 2 and reads the next word.
- `frag_cmpi_bne_moveq_move_bra`: Short code fragment that compares d0 with 36, then branches if the last result was not zero, then loads 0 into d0, then loads 1 into d1, then loads 2 into d2, then copies 224 to d3, then loads 64 into d4, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_move_bra_2`: Short code fragment that compares d0 with 40, then branches if the last result was not zero, then loads 0 into d0, then loads 2 into d1, then loads 2 into d2, then copies 894 to d3, then loads 64 into d4, then jumps to another point in the code.
- `configure_dma_from_character_table`: If the low byte of d0 is between 41 and 52 inclusive, masks d0 to seven bits, subtracts 48, doubles the result to index into a word table at a global address, and loads that word as the DMA length.
- `set_dmacon_intena_from_index`: Masks the low two bits of d0, scales by four to index into a table of Amiga custom register pairs, and writes the word at offset eighteen to DMACON and the word at offset sixteen to INTENA, then returns.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
