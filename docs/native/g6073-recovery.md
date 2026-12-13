# Game 6073 (black shadow (1987)(crl)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06073). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901600 top-level bytes in 53 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 76 of 76 named (0 author symbols), 76 of 76 described (10 by rule, 63 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3010 of 3010 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3807 of 3807 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 731194 |
| code | 13532 |
| data | 96064 |
| padding | 12682 |
| unused | 48128 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Black Shadow (1987)(CRL).adf:BLACK.O | 1 | 3729 | 66 |
| Black Shadow (1987)(CRL).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 9 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Black Shadow (1987)(CRL).adf:BLACK.O

- `allocate_bitmaps_initialize_graphics`: Opens graphics.library, allocates five chip-RAM memory blocks of sizes an address, 38550, 39556, 4692 and 83672 bytes, then carves each block into sub-pointers at fixed offsets.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_game_data`: Sets multiple global variables to initial values including a timer set to 1000, coordinate defaults, and clears a 200-byte block.
- `load_back1_file`: Opens the file DF0:back1 using the DOS library, reads its contents into a buffer pointed to by a global variable with a size of 9060 bytes, then closes the file.
- `load_pod_anim_file`: Opens the file at the path referenced by a string constant using the DOS library, reads up to 6750 bytes into a buffer whose address is stored in a global variable, then closes the file handle and returns zero on success, or jumps to an error handler if the open fails.
- `load_lgirl_file`: Opens the file DF0:lgirl using the DOS library, reads its contents into a buffer pointed to by a global variable with a size of 6800 bytes, then closes the file.
- `load_ships_files`: Opens and loads two files sequentially: first DF0:SHIPS2 into one buffer at 800 bytes, then DF0:ships into another buffer also at 800 bytes.
- `load_rboy_file`: Opens the file DF0:RBOY using the DOS library, reads its contents into a buffer pointed to by a global variable with a size of 6800 bytes, then closes the file.
- `load_crl_file`: Opens the file DF0:CRL using the DOS library, reads its contents into a buffer pointed to by a global variable with a size of 40000 bytes, then closes the file.
- `load_jj_file`: Opens the file DF0:JJ using the DOS library, reads its contents into a buffer pointed to by a global variable with a size of 40000 bytes, then closes the file.
- `load_sound_effect_files`: Opens and loads four sound files sequentially: DF0:BANG1 at 3772 bytes, DF0:BIGBANG at 10264 bytes, DF0:LAZER2 at 1502 bytes, and DF0:SHIPSOUND at 7492 bytes.
- `load_weapon_sprite_files`: Opens and loads three files sequentially: DF0:BOMB.G at 160 bytes, DF0:LAZER at 160 bytes, and DF0:ROCKET at 160 bytes.
- `load_crater_graphics_file`: Opens the file DF0:CRATER.G via the DOS library, reads up to 160 bytes into a global buffer, then closes the file and returns zero; otherwise it branches to an error handler.
- `load_alien_explorer_graphics`: Opens the file DF0:ALIENEXPL.G via the DOS library, reads up to 640 bytes into a global buffer, then closes the file and returns zero; otherwise it branches to an error handler.
- `load_eight_alien_graphics_files`: Sequentially opens and reads eight files from DF0:ALIEN1.G through DF0:ALIEN8.G, each time reading up to 640 bytes into a successive global buffer and closing the file; if any open fails it branches to an error handler.
- `load_explosion_graphics_data`: Opens and reads two files from DF0:, LEXPLO.G and REXPLO.G, each up to 2560 bytes into separate global buffers, closing each file after reading; if the first open fails it branches to an error handler.
- `load_box_and_damage_data`: Opens and reads two files from DF0:, BOX and DAMDATA, reading up to 4710 bytes into one global buffer and up to 2080 bytes into another, closing each file after reading; if the first open fails it branches to an error handler.
- `load_graphics_files_from_disk`: Opens and reads fourteen graphics files (CROSS.G, HEADERCOCK.G, HEADERSHIP.G, JOYSTICK.G, MOUSE.G, PBLUE1-4.G, PRED1-4.G, TICK.G) from DF0: into memory buffers pointed to by global variables, storing each file's size before reading its contents and closing the file handle after each read; if any file open fails it branches to an error handler.
- `frag_movea_lea_moveq_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then loads 31 into d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns, then loads 255 into d0, then returns.
- `blit_background_pattern`: Waits for the blitter to be free, claims it via an own-blitter call through a function pointer table, then performs four bit-block transfers from a source buffer (advancing by 28928 bytes each iteration) to a destination buffer (advancing by 28800 bytes), using a fixed BLTCON0 of 2544 and a BLTSIZE of 12812 pixels.
- `setup_graphics_rendering`: Calls the background rendering routine twice with different source buffers and tile indices, then calls two sprite-drawing subroutines at fixed screen positions.
- `rotate_mask_bitwise_transform`: Applies bit-rotated masks derived from two source tables to a destination buffer using AND, OR, and EOR operations across nested loops of 16 words each, processing up to four blocks per pass.
- `swap_cop_registers`: Swaps three pairs of global pointer values by exchanging their contents, then waits twice for the vertical blank bit in VPOSR to clear before writing two swapped pointers into coprocessor high-word registers at offsets 128 and 132 of the custom chip base.
- `update_counter_value`: Reads a direction word from a global variable; if non-negative it increments a byte counter and reverses direction when the counter reaches 16, otherwise it decrements and reverses when the counter drops below zero.
- `process_bitmap_data`: Selects one of three data tables based on a mode byte in a global variable, then iterates through entries reading width, height, and a signed counter from each entry.
- `update_joystick_input`: Reads JOY0DAT and JOY1DAT hardware registers, updates two-axis position variables for each port with boundary clamping (horizontal range 63 to 242, vertical range 100 to 180), applies velocity decay when no directional input is active, checks CIAA_PRA bit 6 for mouse-driven horizontal movement on the first axis, and sets global flags or resets a counter when fire buttons are pressed.
- `configure_blitter`: Checks bit 6 of DMACONR to test blitter ownership, calling another routine via a library vector if the blitter is not owned.
- `call_blt_clear`: Library stub: loads its arguments and the graphics library base, calls BltClear and returns its result to the caller.
- `decompose_counter_into_digits`: Reads a counter from a global variable, loads a base pointer and sets up six pointers spaced by 8000 bytes apart, then repeatedly divides the counter by 1000, 100, 10, and 1, calling another routine with each quotient and an incrementing digit index from 1 to 4, followed by two calls with zero for indices 5 and 6.
- `bitwise_combine_pixels`: Loops 15 times from index 14 down to 0, reading a source byte from a table indexed by d0 shifted left 4 plus the loop counter.
- `bitwise_merge_pixels`: Loops 15 times from index 14 down to 0, reading a source byte from a table indexed by d0 shifted left 4 plus the loop counter.
- `decompose_counter_with_guard`: Checks a global flag and returns immediately if nonzero; otherwise reads a counter from a global variable, sets up six pointers spaced by 8000 bytes apart, then repeatedly divides the counter by 1000, 100, 10, and 1, calling another routine with each quotient and digit indices 33 through 36, followed by two calls with zero for indices 37 and 38.
- `advance_scroll_and_check_visibility`: Advances a scroll offset by 2 pixels per call; once it exceeds 40, stores the current position into saved-coordinate globals, resets the offset to zero, selects one of three sprite tables based on a global mode byte, and iterates through entries testing whether each bounding box overlaps a computed screen region.
- `composite_bitplane_with_xor_mask`: Clears two global 16-bit variables to zero and returns; otherwise stores a stride value, computes source coordinates adjusted by 20 minus half the stride, calls another routine to fill a buffer, then loops over rows and columns applying a rotated XOR mask from a lookup table against chip memory data using AND and OR operations across 4 row groups of 16 words each.
- `update_scroll_position_and_check`: Updates a global scroll position by adding 2, then checks if it exceeds 40; if so, resets the position and iterates through a table of rectangular regions to test whether the current coordinates fall within any region's bounds.
- `composite_second_bitplane_xor_mask`: Clears two global 16-bit variables at offsets 2988 and 2990 to zero and returns; otherwise stores a stride value, computes source coordinates adjusted by 20 minus half the stride, calls another routine to fill a buffer, then loops over rows and columns applying a rotated XOR mask from a lookup table against chip memory data using AND and OR operations across 4 row groups of 16 words each.
- `update_sprite_data_table`: Loops eight times over a table of ten-word entries, reading x and y coordinates from a source data block indexed by each entry's offset field, storing them into the entry, adding scroll deltas to the coordinates, and cycling a sub-index through four states; when the active flag reaches one it clears the entire entry, and when it reaches three it resets the sub-index and sets the flag to two.
- `check_object_collisions`: Evaluates collision conditions between game objects by testing bounding-box overlaps against multiple object tables selected via a camera-type flag, setting a global collision flag to 1 and a result variable to -1 when any overlap is detected.
- `load_and_read_next_file`: Selects a filename from three disk paths based on a global counter, opens it via the DOS library, reads its contents into a buffer, and closes the file.
- `open_and_read_welcome_file`: Opens the file DF0:WELCOME2 through the DOS library, reads its contents into a buffer at a global address with size an address, then closes the file.
- `configure_audio_dma_channels`: Checks three global flags and for each nonzero flag configures one Amiga audio channel by setting its pointer to an offset within a data block, writing period, length, and volume registers, enabling DMA via DMACON, and clearing the flag.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 3 to d2, then copies 127 to d0, then copies 127 to d1, then pauses for one no-operation step (3 times in a row), then loops back while counting down d1, then loops back while counting down d0, then loops back while counting down d2, then returns.
- `process_first_bitplane_layer`: When an active flag is nonzero, iterates over four rows of sixteen words each, reading mask and data from separate source tables and applying a bit-rotate-based AND/OR composite to write into a chip memory plane at a computed offset.
- `process_second_bitplane_layer`: Similar to the first layer processor but gated by an additional global enable check before its own active flag.
- `apply_xor_bitwise_composite`: Loops sixteen times reading words from a source buffer, rotates them by a bit offset stored in d0, ANDs the result with data at one chip memory plane offset, XORs that against another plane offset, and ORs the final value into a third destination plane.
- `render_masked_bitplane_block`: Returns immediately if a height parameter in d1 is at least 200.
- `update_collision_coordinates_2`: Calls a setup routine, then checks two global flags; if both are zero it returns immediately.
- `update_collision_coordinates`: Updates collision coordinates by subtracting eight from x and y values, sets flags, and calls another routine with calculated parameters.
- `reset_audio_channel_pointers`: Writes zero to the first word of three global audio data pointers, stores each pointer into the corresponding Amiga audio channel location register (AUD0LCH, AUD1LCH, AUD2LCH), and sets each channel's length register (AUD0LEN, AUD1LEN, AUD2LEN) to two.
- `manage_vertical_scroll_position`: Calls a setup routine, then checks two global flags; if both are zero it returns immediately.
- `update_vertical_scroll_position`: Checks a global flag and returns if nonzero, then checks two other flags; when conditions are met it copies x and y coordinates from globals (subtracting 2 from y), sets state flags, then decrements the y coordinate by 6 each call; if y drops below zero the active flag is cleared, otherwise it calls another routine to render a block at the updated position with width and height parameters of zero.
- `check_object_coordinate_collisions`: Iterates over eight entries in a table of ten-byte records, comparing two global coordinate pairs against each entry's position expanded by plus or minus sixteen in both axes.
- `process_sprite_list_by_mode`: Reads a global scroll offset and a mode byte; selects one of three sprite descriptor tables based on whether the mode is 1, 2, or other; iterates through entries checking for valid dimensions and visibility flags, validates that computed y-coordinates are between 0 and 183, then dispatches each sprite to either another routine for type 32 or a block-rendering routine for type 16 with calculated offsets.
- `process_dual_bitplane_word_blocks`: Saves registers, then runs two identical nested loops each processing four rows of twenty-four words.
- `render_layered_bitplane_entries`: Loops eight times over a table of entries at offset 2882, each 10 bytes wide, reading x and y coordinates and calling another routine to fill a buffer using a pointer from a second table; then loops again over the same entries checking a per-entry flag to select between two source pointer tables, validates that y is non-negative and less than 200, and calls a block-rendering routine with parameters from each entry.
- `read_joystick_input`: Reads a 16-bit value from either the JOY0DAT or JOY1DAT hardware register depending on a parameter, stores the low and high bytes into two global byte variables, then compares current values against previously stored ones with a threshold of 5 and sets or clears bits 0, 1, 8, and 9 in a result word accordingly.
- `render_background_layers_and_hud`: Waits for blitter ownership via DMACONR, then loops five times copying graphics tile data from a source buffer to a destination using BLTAFWM, BLTAPTH, BLTDMOD, BLTSIZE and other blitter registers with modulo of thirty-two and control word zerox9f0.
- `render_two_background_layers`: Loads a pointer from a global variable into a1, sets d0 to 7, d1 to 50, reads a word from a global at offset 26898 into d2, and calls another routine; then loads a second pointer from another global into a1, sets d0 to 50, d1 to 26, reads a word from a global at offset 26902 into d2, and calls the same routine again before returning.
- `setup_blitter_dma`: Configures Amiga blitter DMA registers by setting source pointer (BLTAPTH), destination pointer (BLTDMOD), modulo values, control word (BLTCON0 to 2544), and size (BLTSIZE), then loops 4 times advancing both pointers by fixed offsets while polling DMACONR bit 6 for blitter completion, calling another routine via a function pointer before and after the loop.
- `iterate_and_render_sprite_entries`: Loads a pointer to a table of entries starting at a global address; loops while the first word of each entry is nonzero, reading x from offset 2 and y from offset 4, setting d3 and d2 to zero and d4 to 15, then calls another routine with source and destination pointers loaded from globals before advancing the pointer by 6 bytes to the next entry.
- `update_position_flags_2`: Selects a data table based on a global byte value, then iterates over entries checking coordinate offsets against a global reference and a threshold of 200.
- `update_position_flags`: Sets a global flag to 1, then walks a linked list of 6-byte entries until finding one with a zero type field; compares two global coordinate values against thresholds derived from input coordinates in d2 and d3 (offset by 48), setting bits 0 through 3 in a flags word, then stores the flags and incremented coordinates into the found entry.
- `move_entities_by_direction`: Iterates over a table of 6-byte entries, each with a direction code and two coordinate words; adjusts coordinates by plus or minus 2 based on the direction value (1 through 10 covering eight directions), then in a second pass checks each entry's x-coordinate against thresholds 58 and 250 and y-coordinate against 0 and 190, calling another routine when an entity is out of bounds.
- `frag_movea_move_beq_lea_bra_rts`: Short code fragment that copies a0 to a1, then copies the memory at an offset from a1 to the memory at a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then copies the memory at a1 to d0, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `copy_graphics_tile_data`: Computes a source address from a base pointer using two input parameters scaled by 40 and 640 respectively, then copies 32 rows of 4 longwords each (128 bytes per row) with a destination stride of 40 bytes between rows and a source stride of 8000 bytes between blocks, repeating for 4 blocks in a nested loop.
- `configure_blitter_display_operations`: Runs three sequential loops (255, 22, and 3 iterations) that set up blitter registers for bit-map transfers with varying dimensions and offsets, then call a blit routine via a graphics library vector to copy bitmap data from source pointers to destination addresses using the loaded blitter configuration.

### Black Shadow (1987)(CRL).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_cmp_bne_lea_bra`: Short code fragment that copies a location in the code to d0, then copies a location in the code to d7, then compares d7 with 1, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_cmp_bne_lea_bra`: Short code fragment that compares d7 with 2, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `iterate_entity_table_entries`: Loads a base address from a PC-relative pointer, advances past two words, then reads five 16-bit fields (d2 through d7) from successive offsets in the current entry.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lea_beq_bra`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a location in the code into a1, then copies the memory at a1 to d1, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `read_joystick_hardware_registers`: Clears d1, copies two input values from d2 and d3 into d4 and d5 after adding 48 to each, then reads two 16-bit values from fixed memory-mapped addresses at offsets a206 and a208 (CIAA joypad registers) into d6 and d7.
- `frag_cmp_blt_bset_bge_bra`: Short code fragment that compares d6 with d4, then branches if the comparison was less, then sets bit 0 of d1, then compares d7 with d3, then branches if the comparison was greater or equal, then sets bit 3 of d1, then jumps to another point in the code.
- `frag_cmp_ble_bset_move_addi_rts`: Short code fragment that compares d7 with d5, then branches if the comparison was less or equal, then sets bit 2 of d1, then copies d1 to the memory at a1 (advancing a1), then adds 16 to d2, then adds 16 to d3, then copies d2 to the memory at a1 (advancing a1), then copies d3 to the memory at a1, then returns.
