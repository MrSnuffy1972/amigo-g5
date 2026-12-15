# Game 5286 (Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05286). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (919344 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 73 raw-word lines |
| Functions named and described | pass, 138 of 138 named (0 author symbols), 138 of 138 described (48 by rule, 60 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1791 of 1791 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3498 of 3499 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 344147 |
| code | 14798 |
| data | 474893 |
| padding | 2 |
| unused | 85504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf:bootblock | 1 | 19 | 1 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf boot-block load | 1 | 107 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2980 | 88 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 223 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 169 | 10 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: custom-format (non-DOS) disk, 1579 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: the boot block reads 345088 bytes from disk offset 467456 to an address (found statically); recovered as a unit
- runtime segment an address: 1581 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 47 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 162 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: 1 logged loads cover 345088 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: blocks 2-98 (bytes 1024-50688) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.65)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: blocks 100-755 (bytes 51200-387072) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.89)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: blocks 758-912 (bytes 388096-467456) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.40)
- Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump]/Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf: blocks 1587-1594 (bytes 812544-816640) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf:bootblock

- `boot_init_and_jump_to_game`: Opens graphics.library, copies its coprocessor start address into COP1LCH, enables DMA via DMACON, jumps the coprocessor to a custom instruction list at offset 6504 in chip RAM, then fills fields of an IO request structure (type 2, low-length an address, amount an address, io-length an address) and issues it with DoIO. After enabling DMA again via DMACON, it jumps to the game code at chip RAM address an address.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Ackerlight][t +1 Ackerlight][b dump].adf boot-block load

- `open_library_init_copjmp`: Opens a library, saves its value at offset 154 from offset 140, installs a COPPER instruction list by writing to the copjump register, calls two subroutines, then polls CIAA port bit 6 and POTGOR for input.
- `frag_cmpi_bne_bra`: Short code fragment that compares d1 with 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_subq_bne_bra`: Short code fragment that copies 65536 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_movea_jsr_cmpi_bne_bra`: Short code fragment that copies 32800 to a fixed memory address, then copies the memory at an offset from a6 to a fixed memory address, then copies a6 to a1, then copies a fixed memory address to a6, then calls another routine, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `copy_longwords_to_chip_memory`: Clears a long word at absolute address zero, then copies long words from the source at a fixed address to the destination at a fixed address in a loop until the source pointer reaches a fixed address, and finally jumps to an absolute address at a fixed address.
- `frag_lea_bsr_tst_bpl_rts`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then tests the memory at a5, then branches if the last result was not negative, then returns.
- `calculate_string_length`: Calls a function via a pointer at an offset from a structure in a6, increments a counter in a loop until a null byte is found at an offset from a pointer in a5, and then calls another function via a pointer at a different offset from the structure in a6 before returning.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_update_sequence`: Calls five sub-routines in sequence to handle game-mode dispatching, object state updates, scroll initialization, terrain scrolling, camera parameters, and sprite blitting.
- `dispatch_frame_by_game_mode`: Reads a global mode variable at offset 124 and dispatches to different code paths for values zero, one, two, or four; otherwise returns immediately.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_scroll_and_blit_by_index`: Shifts the input word in d0 right by 2 to obtain an index and, if it is less than 18, calls another routine with that index and a computed address formed from the lower two bits of d0 multiplied by 640 plus the base pointer in a0.
- `blit_four_chip_planes_2`: Selects a BltCon0 size value based on a global variable (using a shifted value from another global or a constant), then disables DMA, waits for any in-progress blit, configures the Blt module registers for a four-chip-plane bitplane blit with modulo-4 addressing, and loops four times writing each plane's data to BltAdat while advancing the depth pointer by 32768 bytes per iteration, before re-enabling DMA.
- `update_object_states_and_refresh_blt`: Depending on a global flag, either iterates over a table of 48 entries (stride 34 bytes) dispatching type handlers for matching entries, or clears a field at offset 6 in each entry and then reactivates selected ones by writing to that field.
- `scan_object_table_for_minimum_field`: Tests a global flag and, depending on its value, iterates over a table of 48 entries (stride 34 bytes) to find the entry with the smallest 16-bit value at offset 0 or offset 4 among active entries whose state word at offset 8 is not -1 and whose field at offset 6 is zero.
- `dispatch_object_type_handler`: Reads a 16-bit type field at offset 8 of the structure in a0, branches to a low-type handler when it is less than 3, otherwise compares against constants 61, 64, 70, 71 and 72 to branch to one of five type-specific handlers, or returns if no match.
- `update_camera_scroll_state_3`: Updates camera scroll state by reading phase indices and position values from a structure in a0, computing vertical and horizontal scroll offsets using constants such as 144, 72, and 5488, then calls scale_speed_by_phase_divisor twice to derive speed components and scale_and_compute_deltas to compute final pixel deltas for terrain blitting.
- `scale_speed_by_phase_divisor`: Reads a 16-bit phase index from offset 10 of the structure in a0, multiplies it by 2 and adds 16 to form a divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `compute_blt_scroll_offsets`: Maps a speed value in d1 through a series of threshold comparisons to set a phase index word at offset 10 of the structure in a0, then computes source and destination chip-memory addresses for four Amiga blitter passes based on camera scroll state values and a mode counter.
- `update_camera_scroll_state_2`: Updates camera or scroll state variables based on a mode index (0 through 4), adjusting vertical offsets by constants like 5400, 4976, and 1.
- `initialize_frame_scroll_state`: Calls a camera scroll update routine and returns if a global mode variable at offset 180 equals 1; otherwise it stores two global values into a local structure, decrements a counter at offset 136 by 10, sets a field to 91, calls another routine, then computes a source pointer from a global base in a4 using a value at offset 13E multiplied by 40.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `render_blt_screen_fill`: Configures the Amiga blitter with DMA enabled to perform multiple bitplane fill passes using fixed source data, then disables DMA upon completion.
- `update_camera_scroll_state`: Updates camera or scroll state variables based on a mode index (0 through 4), adjusting vertical offsets by constants like 5400, 4976, and 1616, and reading mouse movement from the joystick register.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `blit_four_chip_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the copper-friendly bitplane blit registers (BLTCON0 set to 2544 for 4 planes of first-to-last line mode, full-word masks, source and destination modulo from d0) and copies four consecutive chip-memory blocks of size d1 each, advancing both the source pointer (a5 or a4) and destination pointer (a4) by 32768 bytes per iteration.
- `blit_terrain_bitplanes_to_chip`: Uses the Amiga blitter to copy four bitplane chunks of terrain data: it sets up blitter mode registers for a word-fill pattern, then loops five times copying from chip memory at two source addresses (separated by 40000 bytes) into a destination buffer, advancing each pointer by 8000 bytes per iteration and setting the transfer size from a row count.
- `copy_word_table_to_chip_planes`: Loops copying 16-bit words from a source table into four chip bitplane regions, advancing the destination pointer by a fixed stride each iteration and writing a zero terminator word at offset 16384 bytes past each plane's start.
- `compute_scroll_offset_and_select_tile`: Computes a chip-memory address from two global scroll variables (one shifted right by 4 then multiplied by 64, the other shifted right by 4 and left by 1) stored into a2, derives a tile index from the low nibble of one global variable, selects a per-index entry from a table via a6, adds an offset to a pointer loaded from another global plus 1602 in a0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `emit_formatted_character_sequence`: Saves all data and address registers, then calls another routine four times in succession.
- `convert_binary_to_ascii_digit`: Shifts bits from registers d0 and d1 into the carry flag eight times to extract a nibble, then converts it to an ASCII character by adding 48.
- `process_bitmask_scroll_entries`: Triggers a format error trap immediately upon entry, returning whatever value is in d0.
- `load_mission_layout_data`: Reads a global mission index at offset 374, divides it by three to store a sub-index at offset 388, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 370, camera or scroll bounds into offsets 450 and 496, an altitude or depth value into offsets 494 and 496, and a terrain or object data length into offset 454.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_entities_from_queue`: If a global mode flag is not 2, loops over a 48-entry table with stride 34 bytes and marks entries whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as inactive by setting the type to 255.
- `clear_entry_field_across_table`: Loops up to 48 times over a table with stride 34 bytes, checking the word at offset 8 of each entry for the value 255.
- `initialize_entity_from_type_table`: Clears the 16-bit field at offset 26 of the structure in a1, then compares the type word at offset 8 against thresholds and specific values (61, 70, 71, 72), branching to different handlers for each match or returning if none match.
- `initialize_entry_from_index_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of the structure in a1, then uses the word at offset 14 shifted left by 3 as an index into a table to load two words into offsets 16 and 22.
- `copy_entry_and_decrement_counters`: Saves a1 into a4, calls another routine which if it returns non-zero branches away, otherwise copies two words from offset 0 and offset 2 of the entry in a4 to offsets 0 and 2 of the entry in a1, decrements each copied word by one and two respectively, stores four at offset 14 of the destination entry, and sets the word at offset 8 to one.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `set_bitfield_data_words`: Writes a series of immediate byte and word values into memory at fixed offsets from registers a2, a4, a6, and a7 using ori instructions.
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
- `render_blt_sprite_frames`: Updates a global state variable with wraparound at three, processes a linked list of sprite entries by testing each entry's Y coordinate against a computed vertical window and advancing animation frames via a table lookup, then programs the Amiga blitter to copy four rows of sprite data from chip memory into a display buffer using word-shift mode with horizontal incrementing source and destination pointers.
- `copy_word_blocks_between_buffers_2`: Computes a source offset from the low nibble of a word at offset 4 of the structure in a0 multiplied by two fields pointed to by a6, then dispatches on the value at offset 0 of that structure (1 through 6) to copy that many consecutive words per iteration from the computed source into the destination in a2 with a stride of 64 bytes between rows.
- `copy_word_blocks_between_buffers`: Loops for the count in d7, copying 5 consecutive words from the source pointed to by a1 into the destination pointed to by a2 at offsets 0, 2, 4, 6, and 8.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `render_sprite_frame_blt`: Selects sprite animation frames based on a global state variable, computes source chip-memory addresses from a lookup table, and performs four Amiga BltMe blits with custom mode registers set to 32 and control word 4042 to copy sprite graphics into the display buffer.
- `validate_and_copy_spawn_entry`: Saves registers d0-d1 on the stack, calls a timer routine whose result is masked to 3 bits in d7, and if that mask is nonzero branches away.
- `initialize_display_parameters_2`: Masks two byte fields at offsets 53 and 69 (indexed by d0) with 53, toggles eight bits in a byte pointed to by a3 using d3, adds 1638 to four consecutive words before a6, then either copies 120 words from a fixed table into a buffer at offset 50 of the structure selected by a global variable or reads two scaled values from one of several small tables based on that same global variable.
- `initialize_display_parameters`: Checks a global mode variable and selects a table offset of zero or sixteen bytes accordingly.
- `update_blt_sprite_pointers`: Reads a global state variable and branches on its value; for one state it performs a linked-list traversal using sentinel values, then increments or wraps the state counter.
- `blits_sprite_frames_via_copper`: Selects source chip-memory addresses and a destination address based on a global state variable, then programs the blitter with custom chip registers to copy four consecutive 32-pixel-wide rows from two chip memory regions to a third region in a loop of four iterations.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_to_vram`: Updates a global frame counter with wraparound, selects source chip-memory addresses and destination offsets from lookup tables based on the current frame index, then programs the Amiga blitter to copy four consecutive sprite frames (each 8000 bytes apart in chip memory) into video RAM using a fill pattern of 4042.
- `update_blt_sprite_frames`: Manages a global state variable with wraparound at 12, copying sprite frame data from a source table into a destination buffer in two-word chunks across multiple iterations.
- `update_blt_sprite_animation`: Updates a global state variable through a series of conditional transitions, then copies sprite data entries from a table indexed by that state into a destination buffer.
- `update_blt_sprite_compositing`: Updates a global state variable through several conditional branches that compute a sprite Y offset and an animation frame index from lookup tables, then programs the Amiga blitter for four passes of 32-long masked source blending using custom bit-counts and mask registers, with DMA wait between passes.
- `blend_pixels_with_mask`: Loops 32 times, each iteration performing a bitwise blend of a source long from the table at chip address a fixed address and a mask long from a1 using the formula (mask AND dest) OR (NOT mask AND source), then stores the result to the output buffer pointed to by a0.
- `initialize_terrain_scroll_state`: Reads a global state variable and branches on its value; for certain values it copies terrain data blocks from a source table into a working buffer using repeated blit calls, then computes scroll offsets based on the lower nibble and sign of the state variable.
- `update_terrain_scroll_state`: Copies terrain data blocks from a source table into a working buffer, then reads a global state variable to compute scroll offsets and blit parameters for different game states.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `shift_left_count_bits`: Adds a global variable in a4 to d2, extracts the upper 16-bit count, then loops that many times rotating d0 left by one bit.
- `shift_left_overflow_store`: Adds a global variable in a5 to d3, extracts the upper 16-bit count, then loops that many times rotating d1 left by one bit.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `shift_right_count_bits`: Adds a global variable in a5 to d3, extracts the upper 16-bit count, then loops that many times rotating d1 right by one bit.
- `shift_right_overflow_store`: Adds a global variable in a4 to d2, extracts the upper 16-bit count, then loops that many times rotating d0 right by one bit.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `initialize_camera_scroll_parameters`: Checks a global state variable against values 3 and 6, branching if matched or returning otherwise.
- `update_camera_scroll_state_4`: Updates camera scroll state by reading phase indices and position values from a structure in a0, computing vertical and horizontal scroll offsets based on a global mode variable, then configures four Amiga blits using DMA to copy terrain rows from chip memory to screen with calculated source and destination addresses across four iterations.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `blit_sprite_frames_to_vram_2`: Checks a global state variable; if it equals six, stores zero into two adjacent globals and returns.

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
- `allocate_and_initialize_block`: Masks a selector value to two bits, scales it by four, and indexes into a table at a global address to obtain an entry pointer.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `read_next_table_entry_type_three`: Loads a pointer from a global variable into a0 and reads a 16-bit index from another global variable into d0, then compares the index against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 72 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 3 into d0, then loads 5 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `read_next_table_entry_type_two`: Loads a pointer from a global variable into a0 and reads a 16-bit index from another global variable into d0, then compares the index against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 84 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 2 into d0, then loads 4 into d1, then loads 255 into d2, then loads 64 into d4, then jumps to another point in the code.
- `read_next_table_entry_type_one`: Loads a pointer from a global variable into a0 and reads a 16-bit index from another global variable into d0, then compares the index against the word at the pointer.
- `frag_lea_andi_subi_add_move_moveq_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then masks d0 with 127, then subtracts 50 from d0, then adds d0 to d0, then copies an indexed entry from a1 to d3, then loads 1 into d0, then loads 3 into d1, then loads 2 into d2, then loads 45 into d4, then jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `advance_linked_list_pointer`: Loads a pointer from a global variable into a0 and reads a 16-bit word from another global variable into d0.
- `frag_cmpi_bne_moveq_move_bra`: Short code fragment that compares d0 with 36, then branches if the last result was not zero, then loads 0 into d0, then loads 1 into d1, then loads 2 into d2, then copies 224 to d3, then loads 64 into d4, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_move_bra_2`: Short code fragment that compares d0 with 40, then branches if the last result was not zero, then loads 0 into d0, then loads 2 into d1, then loads 2 into d2, then copies 894 to d3, then loads 64 into d4, then jumps to another point in the code.
- `parse_digit_character_parameter`: Checks whether the byte in d0 is an ASCII digit between 48 and 52 inclusive; if not, it saves registers and calls another routine.
- `set_disk_drive_geometry`: Masks the lower two bits of d0 to select one of four entries in a table at address a fixed address, then writes the word at offset 18 of that entry to DMACON and the word at offset 16 to INTENA.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_disk_boot_parameters`: Saves all registers, checks whether a0 points to address 6D000; if so it copies 176 bytes from a local table into a global buffer at 7EE00 using a byte-copy loop.
- `frag_ori_bset_move_addq_bclr_rts`: Short code fragment that merges 120 into a fixed memory address, then sets bit 7 of a fixed memory address, then copies d0 to the stack, then copies a fixed memory address to d0, then adds 3 to d0, then clears bit d0 of a fixed memory address, then sets bit d0 of a fixed memory address, then copies the top of the stack to d0, then returns.
- `decode_and_load_disk_sectors`: Loops over tracks counted by d1, calling a drive-seek routine and then scanning a buffer at 49152 for up to 10 sector headers marked by the two-byte value 17545.
- `boot_drive_seek`: Boot loader drive set-up: selects drive zero, motor on, steps to the requested cylinder and side.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_disk_drive_hardware`: Writes values to the custom chip ADKCON, DSKSYNC, DSKLEN, DSKPTH, and DMACON registers to configure disk drive DMA and timing.
- `boot_step_to_next_track`: Boot loader: switches side or steps one cylinder in.
- `boot_drive_off`: Boot loader: stops the motor and deselects the drive.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.
