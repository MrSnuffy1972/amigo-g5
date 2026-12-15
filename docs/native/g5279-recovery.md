# Game 5279 (Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05279). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918496 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 73 raw-word lines |
| Functions named and described | pass, 138 of 138 named (0 author symbols), 138 of 138 described (55 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 908 of 908 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3322 of 3323 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 344147 |
| code | 13574 |
| data | 559747 |
| padding | 4 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf:bootblock | 1 | 19 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf boot-block load | 1 | 107 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2980 | 104 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 217 | 24 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: custom-format (non-DOS) disk, 1744 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: the boot block reads 345088 bytes from disk offset 467456 to an address (found statically); recovered as a unit
- runtime segment an address: 871 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 37 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: 1 logged loads cover 345088 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: blocks 2-755 (bytes 1024-387072) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.89)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: blocks 758-912 (bytes 388096-467456) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.40)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf: blocks 1587-1759 (bytes 812544-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf:bootblock

- `boot_block_load_and_jump`: Opens graphics.library, copies its coprocessor start address into COP1LCH, enables DMA via DMACON, jumps the coprocessor to a loaded COP segment, then fills in an IO request structure with chip memory addresses and calls DoIO to load additional data.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight].adf boot-block load

- `initialize_game_system`: Opens graphics.library, installs a custom coprocessor instruction list by writing its address to the coprocessor load register and jumping to it, then polls joystick port fire buttons via CIAA_PRA and POTGO/POTGOR until one is pressed.
- `frag_cmpi_bne_bra`: Short code fragment that compares d1 with 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_subq_bne_bra`: Short code fragment that copies 65536 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_movea_jsr_cmpi_bne_bra`: Short code fragment that copies 32800 to a fixed memory address, then copies the memory at an offset from a6 to a fixed memory address, then copies a6 to a1, then copies a fixed memory address to a6, then calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `copy_longwords_to_chip_memory`: Clears a long word at absolute address zero, then loads three base addresses into registers: source at a fixed address, destination at a fixed address, and end sentinel at a fixed address.
- `frag_lea_bsr_tst_bpl_rts`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then tests the memory at a5, then branches if the last result was not negative, then returns.
- `parse_null_terminated_string_fields`: Reads two bytes from the buffer in a5 into d0 and d1, multiplies d0 by 5 and d1 by 10, then calls a function via a pointer at offset -240 from a6.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_updates_by_game_state`: Calls five subroutines in sequence to handle game-state dispatch, object table processing, terrain scroll initialization, terrain segment loading, boss entry positioning, and sprite blitting.
- `dispatch_frame_by_game_state`: Reads a global state variable at offset 324 and branches to different handlers for values 0, 1, 2, or 4; otherwise returns.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_fragment_by_type`: Shifts the input word in d0 right by 2 to obtain a type index and checks it is less than 18.
- `configure_bitplane_blit_registers`: Checks a global variable for values 4 or 7 to select a fixed blit size of 9234, otherwise computes the size by shifting a global value left by 6 bits and ORing with 18.
- `update_object_table_and_blt`: Depending on a global flag, either iterates over a table of 48 entries (stride 34 bytes) dispatching type handlers for matching objects, or clears and reinitializes all 48 entries.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_handler`: Reads the 16-bit type field at offset 8 of the object structure pointed to by a0 and branches to one of several type-specific handlers for types below 3, 61, 64, 70, 71, or 72; if the type does not match any of these values it returns without action.
- `compute_boss_state_and_position`: Reads a state index from a global variable and branches on it to compute a vertical position using constants 144, 72, 200 and 32, calling scaling subroutines for intermediate values.
- `scale_value_by_sprite_frame_divisor`: Reads a frame index from offset 10 of the structure in a0, computes a divisor as that index times 2 plus 16, then shifts d0 left by 4 bits and divides the result by the computed divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `select_sprite_frame_and_blt`: Maps a speed value from d1w through a descending threshold table to write a frame index (zero through fifteen) at offset ten of the structure in a0, then selects sprite animation parameters based on a global state variable and blits four rows of sprite data using the Amiga custom chipset by configuring DMA-controlled bitplane blit registers with source, destination, and size derived from lookup tables.
- `update_terrain_scroll_and_blit_2`: Updates terrain scroll offsets using mouse-port movement data, clamps two pairs of global values (resetting negatives to zero or capping at a maximum), then calls a scaling routine and another helper.
- `initialize_terrain_scroll_state`: Calls a setup routine, then checks a global mode variable for value 1.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_tiles`: Configures the Amiga blitter with DMA enabled to copy tile data from chip memory into screen memory using a 4-line vertical repeat loop, then performs a second blit pass with different source offsets and control registers selected by a global state variable, before calling a clamping routine on two pairs of global values.
- `update_terrain_scroll_and_blit`: Updates terrain scroll offsets using mouse-port movement data, clamps two pairs of global values (resetting negatives to zero or capping at 28), then configures and performs a blit with custom DMA registers for terrain tile rendering.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_four_planes_via_bltter`: Configures the Amiga Blitter with a function code of 4042 and full first/last mask words, then loops four times copying a block from chip memory at the address in a2 to two destination addresses offset by 40000 bytes apart, advancing each pointer by 8000 bytes per iteration.
- `copy_word_table_to_strided_planes`: Loops copying 16-bit words from a source table into four destination planes, writing each word at offsets 0, 8000, 16000 and 24000 bytes apart within each plane, then advancing the destination pointer by a stride held in D7 before repeating for the next group of source words.
- `compute_scroll_offset_and_copy_tiles`: Computes a tile offset from two global variables (one shifted right by 4 and multiplied by 64, another shifted right by 4 and left by 1) to form a source address in chip memory at base a fixed address, then derives a secondary index from the low nibble of the first variable modulo 32 to select a sub-table entry (multiplied by 20 for a pointer table and by 40 as a byte offset into a destination buffer).
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `save_registers_and_call_four_subroutines`: Pushes all data registers d0 through d7 and address registers a0 through a6 onto the stack, then calls another routine four times in succession.
- `convert_bitmask_to_ascii_digit`: Interleaves eight bits from d0 and d1 into d1 via paired rotate-left-with-extend instructions, then masks d1 to 4 bits and adds 48 to form an ASCII character.
- `process_bitmask_tile_entries`: Takes a bitmask in d0 and iterates over its set bits, calling a scaling routine that shifts a value left by 6, masks to 16 bits, and divides by a global divisor at offset 256.
- `dispatch_level_setup_index`: Divides a global level index by three to compute a phase number stored at offset 184, then uses a decrement-and-branch chain to dispatch to one of twelve setup handlers indexed zero through eleven.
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
- `initialize_entity_from_type`: Clears the 16-bit field at offset 26 of the structure in a1, then dispatches on the type word at offset 8: types below 2 branch to a shared handler, while types 61, 70, 71, and 72 each jump to their own initialization block; otherwise it returns.
- `initialize_entry_from_type_table`: Sets words at offsets 26, 28, and 30 of the structure in a1 to constants 32768, 16, and 16.
- `copy_entry_fields_and_adjust_counters`: Copies a pointer from a1 into a4, calls another routine to clear an entry field across a table, then branches away if that call sets the condition code.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `disable_interrupts_test_bits`: Raises the processor interrupt priority level to 7, then writes immediate values into several stack-frame and register-indexed memory locations using ori operations with constants 38, 53, 55, and 56.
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
- `update_boss_state_render_frames`: Manages a multi-phase state machine for a boss entity, cycling through phases with different durations and transitions, iterating over a linked list of sprite descriptors terminated by a sentinel value to select visible entries within a horizontal window.
- `copy_variable_width_word_blocks`: Computes a source offset from a masked value in a0 multiplied by two words at a6, then dispatches on the word count stored at offset 0 of a6 (values 1 through 6).
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `update_blt_sprite_display`: Configures Amiga Blitter registers to copy sprite graphics from chip memory into a display buffer, looping four times with vertical offsets.
- `decrement_and_check_sprite_counter`: Saves registers d0-d1 on the stack, calls a routine that returns a value in d0, then masks that value with 7.
- `update_display_and_copy_table`: Masks two bytes in a display buffer indexed by d0, toggles bits in a byte pointed to by a3 eight times using XOR with shifted values from d3, and adds 1638 to four consecutive words below a6.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `render_blt_copper_list`: Selects sprite source and destination chip-memory addresses and a size value from lookup tables indexed by a global state variable, then programs the Amiga blitter with a function code of 4010 and full first/last-word masks to copy four rows of sprites in a loop, waiting for the DMA bit between each transfer.
- `blits_sprite_frames_to_screen`: Selects source chip-memory addresses and sprite dimensions from lookup tables based on a global animation state, then performs four copper-synchronized blit iterations to copy sprite frames into screen memory via the Amiga custom chipset DMA.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Computes source and destination chip-memory addresses based on a global animation state variable, then programs the Amiga blitter with a function code of 4042 to copy four consecutive sprite frames in a loop, advancing both source and destination pointers by 32768 bytes each iteration.
- `update_boss_animation_state`: Manages a multi-phase state machine for a boss entity, cycling through phases 0 to 11 with different durations and transitions, copying sprite data from a source table into a working buffer during certain phases.
- `update_blt_sprite_frame`: Updates a global state variable through a series of conditional transitions, then either copies a 10-word sprite descriptor from a table into a fixed buffer or computes source and destination chip-memory addresses based on the current state and blits four rows using the Amiga blitter with a specific function code.
- `update_blt_sprite_composite`: Updates a global state variable; when it equals five, shifts a 16-entry table of two-word entries downward by one slot, inserts a saved pair at the top, calls another routine nineteen times, then performs a 32-longword bitwise blend (source AND mask OR NOT-mask AND destination) across three chip-memory buffers.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `load_terrain_segment_and_blit`: Branches on a global variable to select terrain parameters, copies one or two 80-byte terrain segments from a source table into a working buffer at a fixed address, then conditionally copies additional segments based on the lower nibble of that variable.
- `copy_terrain_segment_and_blit`: Copies two 80-byte terrain segments spaced 240 bytes apart into a working buffer, then conditionally copies additional segments based on a global counter.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `shift_left_scanning_bits`: Adds a global variable in a4 to d2, swaps the halves of d2, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `rotate_left_scanning_bits`: Adds a global variable in a5 to d3, swaps the halves of d3, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `rotate_right_scanning_bits`: Adds a global variable in a5 to d3, swaps the halves of d3, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `rotate_right_scanning_bits_b`: Adds a global variable in a4 to d2, swaps the halves of d2, and tests the upper word as a loop counter.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `dispatch_boss_entry_position`: Compares a global word at offset 374 against 3 and 6, branching forward on each match or returning if neither matches.
- `update_boss_and_render_layer`: Updates boss state by incrementing a counter, computing vertical position based on state index using constants 144, 72, 200 and 32, advancing terrain scroll by subtracting 192 from a global variable, then configures four Amiga blitter channels with specific source and destination pointers, mask patterns, and sizes to copy graphics data in a loop of four iterations.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `blit_sprite_frames_to_vram`: Selects source chip-memory addresses and destination offsets based on a global state variable, then performs four blits of sprite frames from chip RAM to video memory using the Amiga blitter with a function value of 4042.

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
- `advance_descriptor_pointer_and_test`: Loads a pointer from a global address into a0, reads a word counter from another global variable, and compares it against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 72 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 3 into d0, then loads 5 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_second_descriptor_and_test`: Loads a pointer from a different global address than R3 into a0, reads the same word counter from a shared global variable, and compares it against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 84 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 2 into d0, then loads 4 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `advance_third_descriptor_and_test`: Loads a pointer from yet another global address into a0, reads the same shared word counter, and compares it against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 50 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 1 into d0, then loads 3 into d1, then loads 2 into d2, then loads 45 into d4, then jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `advance_descriptor_pointer_entry`: Loads a pointer from global address a fixed address into a0 and a word counter from a fixed address into d0, then compares the counter against the word at (a0).
- `frag_cmpi_bne_moveq_move_bra`: Short code fragment that compares d0 with 36, then branches if the last result was not zero, then loads 0 into d0, then loads 1 into d1, then loads 2 into d2, then copies 224 to d3, then loads 64 into d4, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_move_bra_2`: Short code fragment that compares d0 with 40, then branches if the last result was not zero, then loads 0 into d0, then loads 2 into d1, then loads 2 into d2, then copies 894 to d3, then loads 64 into d4, then jumps to another point in the code.
- `validate_ascii_digit_lookup`: Checks whether the low byte in d0 is an ASCII digit between 48 and 52, and if so loads a word from a lookup table at address a fixed address indexed by (d0 minus 48) times two into d3, then sets d0 to 0, d1 to 6, d2 to 2, and d4 to 64 before branching to shared setup code; otherwise it returns unchanged.
- `configure_display_interrupt_registers`: Masks d0 with 3 to select one of four entries from a table, then writes word values from offsets 18 and 16 of the selected entry into two Amiga custom chip registers.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
