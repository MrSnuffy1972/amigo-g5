# Game 5280 (Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05280). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (862176 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 73 raw-word lines |
| Functions named and described | pass, 138 of 138 named (0 author symbols), 138 of 138 described (55 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 909 of 909 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3322 of 3323 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 344147 |
| code | 13574 |
| data | 503427 |
| padding | 4 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf:bootblock | 1 | 19 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf boot-block load | 1 | 107 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2980 | 104 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 217 | 24 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: custom-format (non-DOS) disk, 1634 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: the boot block reads 345088 bytes from disk offset 467456 to an address (found statically); recovered as a unit
- runtime segment an address: 872 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 37 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: 1 logged loads cover 345088 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: blocks 2-755 (bytes 1024-387072) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.89)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: blocks 758-912 (bytes 388096-467456) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.40)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf: blocks 1587-1649 (bytes 812544-844800) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf:bootblock

- `boot_block_init`: Opens graphics.library, stores its copilot list pointer into the COP1JMP hardware register, enables DMA via DMACON, fills an IOStdReq structure with chip memory addresses and a length of an address bytes, issues a DoIO request to load data, disables DMA again, then jumps to the loaded program at address a fixed address.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][u].adf boot-block load

- `open_graphics_library_init_copper`: Opens the graphics.library, saves its library structure pointer into a global variable, installs a custom coprocessor instruction list by writing its address to the coprocessor load register and jumping to it, then allocates 320 by 200 chip memory via an offset call through the library.
- `frag_cmpi_bne_bra`: Short code fragment that compares d1 with 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_subq_bne_bra`: Short code fragment that copies 65536 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_movea_jsr_cmpi_bne_bra`: Short code fragment that copies 32800 to a fixed memory address, then copies the memory at an offset from a6 to a fixed memory address, then copies a6 to a1, then copies a fixed memory address to a6, then calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `copy_longwords_to_chip_memory`: Clears a long word at address zero, then copies long words from chip RAM starting at address a fixed address to chip RAM starting at address a fixed address in a loop until the source pointer reaches a fixed address.
- `frag_lea_bsr_tst_bpl_rts`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then tests the memory at a5, then branches if the last result was not negative, then returns.
- `call_library_functions_via_pointers`: Calls a function through a pointer at offset -240 from the structure in a6, then increments a counter starting at one until a null byte is found at successive offsets from the pointer in a5.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_frame_update_pipeline`: Calls five sub-routines in sequence to perform level initialization, object state updates, terrain scroll setup, additional terrain scrolling, and sprite blitting via copper.
- `dispatch_level_init_state`: Reads a global state variable at offset 292 and branches to initialization or update logic based on whether it equals 0, 1, 2, or 4.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_terrain_tile_blit`: Divides the input word in d0 by 4 and, if the quotient is less than 18, computes a byte offset as (bitwise-NOT of the low 2 bits mod 4) times 640 added to the pointer in a0, then calls another routine with the quotient and that address.
- `configure_blit_for_four_planes`: Checks a global variable against values 4 and 7 to select a bitplane control word, then disables DMA, waits for any in-progress blit, and configures the blitter registers for a four-chip-plane blit with modulo-4 addressing.
- `update_object_states_and_blt`: Depending on a global flag, either iterates over a table of 48 entries (stride 34 bytes) dispatching type handlers for active objects or clears and reinitializes object slots, then computes source and destination chip-memory addresses from lookup tables indexed by the phase counter and performs four blit transfers using the Amiga custom chipset blitter registers to copy graphics data between chip memory regions.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_handler`: Reads a 16-bit type field at offset 8 of the structure in a0 and branches to one of several handlers based on its value: if less than 3 it falls through to a separate path, otherwise it compares against values 61, 64, 70, 71, and 72, branching to distinct handler routines for each match.
- `update_terrain_scroll_state_2`: Updates a terrain scroll state machine by reading a 16-bit state index at offset 10 of the structure in a0, branching on its value to compute new scroll offsets and speed parameters via calls to scale_speed_by_state_divisor and scale_and_compute_deltas, then writing updated values back into the structure fields at offsets 0, 2, 4, 5, and 10.
- `scale_speed_by_state_divisor`: Reads a 16-bit state index at offset 10 of the structure in a0, computes a divisor as twice that value plus 16, shifts d0 left by 4 bits, and divides the result by the divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `compute_scroll_offset_and_blt_terrain`: Maps a speed value in d1 through a descending threshold table to set a 16-bit state index at offset 10 of the structure in a0, then calls two scroll-update routines and an expand-bitmask routine.
- `update_scroll_and_blit_terrain_2`: Updates global scroll position values based on a state index, computes horizontal and vertical offsets using multiplication by 40 and division via a helper routine, then performs four copper-synchronized blit operations to copy terrain rows from chip memory to the display, advancing source and destination pointers by 32768 bytes each iteration while waiting for the copper to reach a specific instruction.
- `initialize_terrain_scroll_state`: Calls another routine, then checks a global mode variable at offset 180; if it equals 1, stores two global words from offsets 16A and 168 into a local structure, clears its word at offset 4, decrements the global counter at offset 134 by 10, sets offset 20 of that structure to 91, and calls another routine.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_transitions`: Performs a series of Amiga blit operations to render screen transitions or effects, configuring copper-list-driven DMA for sprite-like overlays with 4-pixel-wide source data repeated across multiple passes.
- `update_scroll_and_blit_terrain`: Updates global scroll position values based on a state index, computes horizontal and vertical offsets using multiplication by 40 and division by 10, then configures the blitter with specific control registers and mask words to copy a terrain tile block.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_terrain_block_copper`: Sets up the blitter with a function code of 4042 and full first/last-word masks, then loops four times copying from a source pointer offset by 40000 bytes into two destination pointers, advancing each by 8000 bytes per iteration.
- `expand_tile_row_to_bitplanes`: Loops over rows of source tile data pointed to by a4, copying 16-bit words into four interleaved bitplane destination buffers in a0 at offsets spaced 8192 bytes apart, writing a zero terminator word after each group of five source words.
- `compute_scroll_offset_and_copy_block`: Computes a horizontal scroll offset from a global tile-column variable by masking with 15, subtracting 16, negating, and masking with 31, then uses that value to index into a table via multiply-by-20 for the source pointer in a6 and multiply-by-40 for a destination offset added to a chip-memory base derived from two global scroll variables.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `emit_four_rows_with_spacing`: Saves all data and address registers, then calls another routine four times in succession to process four rows.
- `convert_nibbles_to_ascii_digits`: Shifts four bits from register d0 into the carry and then into register d1, repeating this eight times so that each pair of source bits populates successive low nibble positions of d1.
- `process_terrain_tile_row_data`: Triggers a format error trap (vector 13) early in execution.
- `dispatch_level_setup_index`: Divides a global level index at offset 176 by three, stores the quotient at offset 184, then uses a chain of decrement-and-branch comparisons on the original index to jump to one of twelve setup handlers (indices 0 through 11), each of which configures parameters such as a pointer, dimensions, and a score value via code fragments before returning.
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
- `initialize_sprite_from_type_table`: Clears the 16-bit field at offset 26 of the sprite structure in a1, then dispatches on the type word at offset 8: types below 2 and types not matching four specific values cause an immediate return, while recognized types jump to handler blocks that call another routine to store default dimensions (32768 at offset 26 and 16 at offsets 28 and 30) from a type table.
- `initialize_entry_from_type_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of the structure in a1, then reads a type index from offset 14, shifts it left by 3 to form an offset into a table, and copies two words from that table into offsets 16 and 22 of the structure.
- `copy_entry_fields_and_adjust_counters`: Copies the words at offsets 0 and 2 from the entry in a1 into the corresponding fields of the entry in a4, then decrements the word at offset 0 and the word at offset 4 of the destination by one and two respectively.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `write_bitmask_data_words`: Writes a sequence of immediate values to memory using ori instructions at various offsets from registers a2, a4, a6, and a7 with an index in d0.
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
- `update_blt_sprite_composite_2`: Updates a global state variable through conditional transitions, computes source chip-memory addresses from a lookup table indexed by a phase counter and destination addresses from another offset, then programs the Amiga blitter in a four-iteration loop to copy sprite frame data with copper-synchronized DMA waits between each iteration.
- `copy_word_blocks_between_buffers_2`: Computes a source offset from the low nibble of a word at offset 4 of the structure in a0 multiplied by two values from the table in a6, then adjusts a1 by that byte offset.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `update_enemy_spiral_positions`: Updates spiral movement positions for up to 48 enemy entries by calling a table-clearing routine and an index-selection routine, then iterates through each active entry computing new coordinates using sine/cosine-style lookup tables indexed by a phase counter.
- `decrement_timer_store_result`: Saves registers d0 and d1 on the stack, calls a timer routine, masks the returned value with 7, and if nonzero branches away.
- `update_display_and_copy_table`: Masks two bytes at offsets 53 and 69 of a table indexed by d0 with value 53, toggles bits in a byte pointed to by a3 eight times using a bit index from d3, adds 1638 to four consecutive words below the pointer in a6, then either copies 120 words from a fixed source table into a destination or reads two words from one of several small tables selected by a global variable and stores them into two global locations.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `render_blt_copper_list`: Checks a global state variable, performs a linked-list traversal using sentinel values, then computes source and destination addresses from lookup tables indexed by a phase value.
- `blits_animation_frames`: Selects animation frame parameters based on a global state variable, then performs four copper-synchronized blit operations using DMA to copy sprite graphics from chip memory to a destination buffer, advancing source and destination pointers by 32768 bytes each iteration.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Computes source chip-memory addresses from a global state index and a lookup table, then programs the Amiga blitter in a four-iteration loop to copy sprite frames (each 64 pixels wide) from one set of bitplane addresses to another, advancing both source and destination by 32768 bytes per iteration.
- `update_blast_effect_animation`: Manages a multi-phase animation state machine driven by a global phase counter, copying sprite descriptor blocks from a source table into a working buffer at chip address a fixed address, then programs the Amiga blitter in a four-iteration loop to draw animated frames from two chip-memory sources onto a destination plane.
- `update_blt_sprite_frame`: Updates a global animation state variable through various conditional transitions, computes source and destination chip memory addresses for sprite frames based on the current state and other global parameters, then programs the Amiga blitter with specific mode and control registers to DMA-copy four consecutive 64-byte word rows from the computed source address to the computed destination address.
- `update_blt_sprite_composite`: Reads a global state variable and branches: if it equals 5, shifts a block of longwords downward by two positions in chip memory, calls another routine twenty times, then performs a bitwise blend loop over 32 pixels selecting between two source buffers via a mask.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `initialize_terrain_scroll_state_2`: Reads a global state variable and branches on its value, calling terrain scroll helper routines to copy 80-byte terrain data blocks into a working area at a fixed table address.
- `update_terrain_scroll_state`: Copies two 80-byte terrain data blocks indexed by a parameter into a working area, then conditionally copies additional blocks based on a global counter's low nibble.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `scan_left_with_rol_carry`: Adds a global variable in a4 to d2, swaps d2, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_right_with_rol_carry`: Adds a global variable in a5 to d3, swaps d3, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_right_with_ror_carry`: Adds a global variable in a5 to d3, swaps d3, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_left_with_ror_carry`: Adds a global variable in a4 to d2, swaps d2, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `initialize_terrain_scroll_parameters`: Compares a global word variable against values 3 and 6, branching to different code paths on each match or returning if neither matches.
- `render_terrain_scroll_rows`: Updates a terrain scroll state by incrementing a 16-bit counter at offset 20 of the structure in a0, then loops over four rows computing source and destination chip-memory addresses from lookup tables indexed by a global mode variable.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `blit_sprite_tiles_via_copper`: Checks a global state variable; if it is not six, modifies a flags word through a pointer, calls another routine multiple times, then computes source and destination chip-memory addresses from lookup tables indexed by the state.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `load_descriptor_block_into_globals`: Selects an entry from a table of four longword pointers at absolute address a fixed address using the low two bits of d0 as an index, then calls another routine to validate it.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 255 to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `advance_descriptor_pointer_return_three`: Loads a global pointer from one fixed address and compares it against a global index; if within bounds it advances the pointer by 2, reads a word, stores the new pointer back, and returns 3 in d0 when that word is zero.
- `frag_lea_andi_subi_add_move_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 72 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 3 into d0, then loads 5 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_descriptor_pointer_return_two`: Loads a global pointer from a different fixed address than its sibling routines and compares it against the same global index; if within bounds it advances the pointer by 2, reads a word, stores the updated pointer back, and returns 2 in d0 when that word is zero.
- `frag_lea_andi_subi_add_move_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 84 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 2 into d0, then loads 4 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_descriptor_pointer_return_one`: Loads a global pointer from yet another fixed address and compares it against the same global index; if within bounds it advances the pointer by 2, reads a word, stores the new pointer back, and returns 1 in d0 when that word is zero.
- `frag_lea_andi_subi_add_move_moveq_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 50 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 1 into d0, then loads 3 into d1, then loads 2 into d2, then loads 45 into d4, then jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `advance_descriptor_entry_pointer`: Loads a global pointer from a fixed address into a0, reads a 16-bit index from the global variable at a fixed address, and compares it against the word at (a0).
- `frag_cmpi_bne_moveq_move_bra`: Short code fragment that compares d0 with 36, then branches if the last result was not zero, then loads 0 into d0, then loads 1 into d1, then loads 2 into d2, then copies 224 to d3, then loads 64 into d4, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_move_bra_2`: Short code fragment that compares d0 with 40, then branches if the last result was not zero, then loads 0 into d0, then loads 2 into d1, then loads 2 into d2, then copies 894 to d3, then loads 64 into d4, then jumps to another point in the code.
- `parse_ascii_digit_dma_descriptor`: If the low byte in d0 is between 48 and 52 inclusive, it indexes a word table at a global address using (d0 minus 48) times two to load a value into d3, sets up d0 as 0, d1 as 6, d2 as 2, and d4 as 64, then branches to shared code that calls an advance-descriptor routine and writes DMA control fields including the loaded value clamped to a minimum of 124.
- `set_dmacon_intena_from_index`: Masks the low two bits of d0, scales by four to index into a table in program memory, and writes the word at offset eighteen of the selected entry to the DMACON register and the word at offset sixteen to the INTENA register, then returns.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
