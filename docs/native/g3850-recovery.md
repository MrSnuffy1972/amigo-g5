# Game 3850 (grand prix 500 2 (1990)(microids)(fr)(disk 1 of 2)[cr defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03850). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903680 top-level bytes in 39 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 225 of 225 named (0 author symbols), 225 of 225 described (46 by rule, 149 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 503 of 503 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9918 of 9918 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 554606 |
| code | 43680 |
| data | 81717 |
| padding | 8637 |
| unused | 215040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:gp.prg | 3 | 9391 | 190 |
| Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:intro | 1 | 155 | 3 |
| Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 30 |

## Cases handled

- 9 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- grand prix 500 2 (1990)(microids)(fr)(disk 1 of 2)[cr defjam]/Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:intro: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (4724 -> 65536 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 jump target, 1 immediate

## Cracktros (kept, not protection)

- Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:intro

## Copy protection found

- none found

## Functions


### Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:gp.prg

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `copy_table_entry_to_buffer`: Reads a word from a global variable, multiplies it by four, and compares the result with another global word; if they differ, it stores the new value in that global and copies eight bytes (two longs) from a table indexed by the doubled offset into a fixed buffer address.
- `apply_bitmask_to_copper_list`: Clamps a pixel range defined by d0 and d2 against global bounds, then applies per-bitmask AND/OR operations from two lookup tables to entries in a chip memory region at 32768-byte strides.
- `apply_bitmask_to_hardware_registers`: Masks the low nibble of d0 and d2, uses them as indices into two tables at a2 to build a combined 32-bit mask in d4, then ANDs that mask with four hardware registers at offsets 0, 8192, 16384, and 24576 from a0; it also ORs the complement of d4 masked by d6 into the upper halves of those registers and ORs d7 masked by d4 into the lower halves.
- `blit_bitmask_to_vram`: Computes a chip RAM address from row and column registers, loads two 16-bit mask words from lookup tables, then ORs or ANDs them into the destination word depending on an invert flag in d5.
- `frag_lea_move_tst_bne_or_movem_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d3, then tests d5, then branches if the last result was not zero, then merges d3 into the memory at a0, then restores saved registers from the stack, then returns.
- `frag_not_and_movem_rts`: Short code fragment that inverts d3, then masks the memory at a0 with d3, then restores saved registers from the stack, then returns.
- `frag_move_jmp`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (2 times in a row), then jumps to another point in the code.
- `frag_move_jmp_4`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (2 times in a row), then jumps to another point in the code.
- `frag_move_jmp_5`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (3 times in a row), then jumps to another point in the code.
- `frag_move_jmp_6`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (3 times in a row), then jumps to another point in the code.
- `frag_move_jmp_7`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (4 times in a row), then jumps to another point in the code.
- `frag_move_jmp_8`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (4 times in a row), then jumps to another point in the code.
- `frag_move_jmp_9`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (5 times in a row), then jumps to another point in the code.
- `frag_move_jmp_10`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (5 times in a row), then jumps to another point in the code.
- `frag_move_jmp_11`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (6 times in a row), then jumps to another point in the code.
- `frag_move_jmp_12`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (6 times in a row), then jumps to another point in the code.
- `frag_move_jmp_13`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_14`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_15`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (8 times in a row), then jumps to another point in the code.
- `frag_move_jmp_16`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (8 times in a row), then jumps to another point in the code.
- `frag_move_jmp_17`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (9 times in a row), then jumps to another point in the code.
- `frag_move_jmp_18`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (9 times in a row), then jumps to another point in the code.
- `update_scroll_window_and_clear_borders`: Takes a scroll start and end position in d0 and d1, clamps them against global boundary variables, stores the resulting window coordinates into several globals, then iterates over four entries in a table to clamp each one.
- `render_quad_with_bitmask`: Computes the bounding box of three quads from global coordinate arrays, fills a 40-entry tile buffer with repeated color data, draws edges via a line-drawing subroutine, then loops over scanlines copying edge pairs into a display buffer while optionally applying per-row AND/OR bitmasks through self-modified code.
- `draw_line_between_coordinates`: Swaps coordinate pairs so the first y is less than the second, clamps them against global boundary values, and calls a helper routine to adjust endpoints.
- `iterate_coordinate_pair_toward_target`: Loops by averaging coordinate pairs in registers d0/d2 and d1/d3 (each halved after addition), comparing the new y-value against a target in d4; it updates d2/d3 when moving toward the target or d0/d1 otherwise, repeating until the computed value matches the target or equals it.
- `apply_bitmask_to_sprite_planes`: Reads a source word table, applies a rotate-and-invert bitmask derived from global parameters to four bitplane positions (offset by 32768 bytes each) across eight rows of a sprite structure, using AND to clear and OR to set pixels per a mask selector byte.
- `iterate_sprite_data_blocks`: Reads bytes from a source pointer in a6, storing each nonzero byte into a global variable and calling another routine to process it.
- `prepare_bitplane_scroll_render`: Reads a scroll descriptor table, computes clipped width and height, horizontal sub-pixel shift, and vertical offset for a four-bitplane blit, then stores the resulting parameters into global variables and builds an inline coprocessor-style blit routine in scratch memory before branching to it.
- `composite_bitplanes_with_color_mask_2`: Loops over rows counted by d6, combining four 16-bit color registers (d0 through d3) into a single mask word by ORing them together and inverting it, then applying that mask to four hardware copper wait registers at offsets 0, 8192, 16384, and 24576 from a6 while writing the original color values back, advancing all four source plane pointers by two bytes each iteration.
- `composite_bitplanes_with_color_mask`: Loops over rows counted by d6, combining four 16-bit color registers (d0 through d3) into a single mask word by ORing them together and inverting it, then for each row applies the mask to four bitplane words at offsets 24000, 16000, 8000, and 0 from a6 using AND-then-OR operations.
- `blit_bitplanes_with_color_mask_2`: Combines four color registers in d0 through d3 by ORing them together, inverts the result to form a mask, then for each row counted by d5 applies that mask and the individual color bits to four chip memory planes at offsets 24000, 16000, 8000, and 0 from a6, processing both the low and high words via swap, advancing a6 by 36 bytes per row.
- `blit_bitplanes_with_color_mask`: Loops over rows counted by d6, combining four 16-bit color registers (d0 through d3) into a single mask word, inverting it, and applying it to four bitplanes at offsets 0, 8192, 16384, and 24576 from a6 via AND/OR operations, then advancing a6 by 38 bytes per row.
- `write_bitplane_data_with_mask`: Loops over rows counted by d6, combining four 16-bit color registers (d0 through d3) into a single mask word, inverting it, and applying it to clear then selectively set bits across four bitplane positions at offsets 24000, 16000, 8000, and 0 from a6.
- `transform_data_via_lookup_table`: Validates an index against a count at a base structure, follows a pointer stored in that structure to reach a sub-block, then performs nested loops: for each of three outer iterations and each row, it maps pairs of bytes through a lookup table into a temporary stack buffer, then copies the transformed words back into the source block.
- `blend_bitmask_over_tile_block`: Clears a global bitmask table of 40 bytes, then loops up to 320 times calling two helper routines to obtain a bit index and a block index; for each new (block, bit) pair it sets the corresponding bit in the table and blends that single pixel across a 10-by-10 grid of 4-byte-wide tile rows from a source buffer into a destination buffer using AND/OR masking with a 32-bit mask derived from the bit position.
- `clear_sprite_bitmaps_selectively`: Clears a global bitmask table of ten words, then iterates up to 160 times reading two random values each time to extract a bit index and a row index.
- `set_sprite_bitmaps_selectively`: Clears the same global bitmask table of ten words, then iterates up to 160 times reading two random values each time to extract a bit index and a row index.
- `decode_cpv2_chunk_data`: Checks for a magic identifier at the start of a buffer pointed to by a stack argument, copies eight longwords to a destination pointer, then reads a sub-table offset.
- `wrap_coordinates_and_check_counters`: Decrements d1 by one; if it was not one, adds 40 to a2 and returns.
- `initialize_display_buffer_from_source`: Reads a pointer from a global address plus offset two, adds it to a base address to locate source data, then loops 32 times copying four longs and zeroing eight words into a destination buffer with stride 8; after the loop it sets three global words to 160, 100, and 0, and two more globals to -1.
- `frag_movem_jsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `validate_and_store_coordinates`: Clamps two global coordinate values (one to a maximum of 319, the other to 199) and writes them back.
- `shift_and_combine_bitplanes`: Processes pixel data by shifting values based on a global variable, combining results through bitwise operations, and updating multiple memory locations.
- `copy_object_data_to_buffer`: Reads a destination pointer and element count from a global source descriptor, then copies structured data elements into four planes at offsets 0, 8000, 16000, and 24000 of the destination buffer, advancing the destination by 40 bytes per element.
- `store_object_data_to_buffer`: Stores the source pointer from a0, an element count from d4, and a control flag from d5 into a global descriptor at a fixed address.
- `initialize_display_and_sprites`: Clears a global flag, initializes display hardware by writing values to chip-memory registers in a loop of 35 iterations, then processes up to three sprite descriptors from the stack.
- `frag_clr_tst_beq_addq_bra_rts`: Short code fragment that clears d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code, then returns.
- `copy_and_clear_four_planes`: Loops nine times copying four long-words from planes at offsets 24000, 16000, 8000, and 0 of the source in a0 into the destination buffer pointed to by a1, then overwrites all four source planes with the value in d0.
- `frag_move_dbra_rts`: Short code fragment that copies d1 to the stack, then copies 9 to d1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then copies the top of the stack to d1, then returns.
- `load_disk_data_and_verify`: Clears two global status words, resets a byte in a chip memory area, then issues three DoIO calls through the exec library: one to reset, one to read 512 bytes from disk at address a fixed address into a buffer, and one to start.
- `configure_dma_channels`: Issues three DoIO calls through the exec library using an IO request structure: first a reset command (command 5), then a read of 512 bytes from disk address 40960 into a buffer, and finally a start command (command 4).
- `manage_dma_operations`: Sets a global flag to -1, calls exec.Permit, then executes a nested delay loop of 32 iterations each containing an inner loop of 65536 iterations.
- `pulse_ciab_port_b_bits`: Saves all registers, then repeatedly calls another routine with argument 10 in d0 and modifies the CIAB port B data register at address a fixed address.
- `initialize_system_resources`: Saves all registers, opens the dos.library by calling exec.OpenLibrary and stores the result in a global variable.
- `open_read_and_close_file`: Opens a file by name using mode 1004 (read), stores the resulting file handle in a global variable, reads data into a buffer at a global address with a given length from another global, then closes the file handle and returns zero.
- `close_file_handle`: Loads a file handle from a global variable and closes it via the DOS Close function, then pushes five arguments (two -1 sentinels, two global values, and a zero) onto the stack and calls another routine before restoring registers and returning -1.
- `load_disk_file_and_setup_display`: Checks a global flag and validates a disk identifier string against 'DISK' with suffix 'A' or 'B', then opens, reads 1004 bytes from, and closes the file via DOS library calls.
- `xor_toggle_memory_block`: Saves all registers, then computes a start address from a global base pointer and an end address by adding a length stored at offset 10 of the structure.
- `register_object_in_slot`: Clamps a size parameter in d1 to a maximum of 63 if it exceeds the range, then dispatches on a slot index in d0 (0 through 3) to one of four fixed memory regions.
- `configure_dma_interrupt_channel`: Loads the custom chip base address into a0, then selects one of four channels based on d0.
- `setup_audio_interrupts`: Installs one interrupt server for the timer (interrupt 5) with priority 9 and four custom-chip audio interrupt handlers (vectors 7 through 10, each at priority 100), storing their saved old vectors in global variables.
- `update_object_counter`: Checks a global flag and returns if nonzero.
- `update_audio_channels`: Updates audio channel settings based on global variable states, writing volume, period, and length values to custom hardware registers for four audio channels.
- `reset_audio_dma_on_stop`: Loads the Custom chip base address, checks a global state variable: if it equals negative one the routine exits; if zero it clears another global word, writes 128 to DMACON at offset 154 and 1 to INTENA at offset 150, then conditionally calls an audio update routine if a flag is nonzero.
- `frag_subq_move_moveq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then copies 128 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `enable_dma_channel_two`: Loads the custom chip base address into a0, reads a status word from a global variable at offset 15774, and skips if it is not zero or 65535.
- `frag_subq_move_moveq_rts_2`: Short code fragment that subtracts 1 from a fixed memory address, then copies 256 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `enable_dma_channel_four`: Loads the custom chip base address into a0, reads a status word from a global variable at offset 15776, and skips if it is not zero or 65535.
- `frag_subq_move_moveq_rts_3`: Short code fragment that subtracts 1 from a fixed memory address, then copies 512 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `check_and_reset_dma_state`: Loads the base of custom chip registers into a0, reads a word from a global variable and compares it against -1; if not equal to -1 or 0, branches away.
- `frag_subq_move_moveq_rts_4`: Short code fragment that subtracts 1 from a fixed memory address, then copies 1024 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `install_and_remove_interrupt_handlers`: Calls exec.SetIntVector four times to install handler addresses from global pointers at interrupt levels 7, 8, 9, and 10, then calls exec.RemIntServer once to remove the interrupt server for level 5 using a pointer from a global variable.
- `render_track_segment_rows`: Initializes scroll window boundaries and bitmask state, then loops over track segment rows computing screen coordinates from two pointer tables scaled by a speed factor.
- `process_collision_grid`: Processes two separate grid tables indexed by a global selector word.
- `clear_bitmask_in_table_entry`: Computes an address into a table of 40-byte entries indexed by two parameters on the stack, creates a bitmask from one parameter's low nibble, and if the corresponding bit is set in the word at that entry, clears it from the word at offset 32768 of the same entry; otherwise returns without modifying memory.
- `update_hud_display_values`: Initializes a display parameter block with fixed defaults (width 20, height 200), then iterates over a table of entries checking visibility flags and calling a text-rendering routine for each visible entry.
- `scatter_bytes_to_bitplane_layout`: Reads a pointer from a global index into a source table, then copies 32 bytes from offset 8 of that source structure to a destination buffer pointed to by another global variable, scattering each byte to positions spaced at offsets 0, 32768, 16384, and 24576 across four interleaved planes repeated eight times.
- `update_racer_speed_and_steering`: Updates a single racer structure pointed to by a0: decays speed at offset 0 (clamped to 0–10000), adjusts lateral velocity at offset 4 (clamped to -20–20), computes the heading angle into offset 6 using a track-curvature lookup table and calls two helper routines for angular interpolation, then derives a drift value at offset 8 from speed and lateral velocity.
- `update_object_position_and_state`: Advances an object's position by calling trigonometric helpers, checks whether it has passed a boundary distance, and if so increments a lap counter at offset 60, wraps a track-index field at offset 10 using a global bound, recycles the object into a free-slot table, then recomputes interpolated coordinates via cross-product and dot-product calls.
- `update_position_data`: Reads position coordinates from memory, performs vector arithmetic operations including multiplication, subtraction, and addition with fixed-point scaling, then stores the results to global variables.
- `process_input_coordinates`: Loads input coordinates, performs vector arithmetic with fixed-point scaling, stores results to globals, calculates differences between input values, and updates a counter based on comparison results.
- `calculate_wrapped_index_offset`: Increments the input index in d0 by 1 and compares it against a global bound; if within range it keeps the incremented value, otherwise wraps it to 0.
- `poll_input_buttons_set_flags`: Calls another routine to read input hardware, then tests six different button codes (219, 225, 215, 228, 229, 226, 227) by passing each to a collision-check routine.
- `build_and_sort_entry_table`: Iterates over a source table with 1024-byte stride, building 8-byte entries in a destination buffer containing an index counter, a word from offset 38 of each source record, and a combined value from offsets 10 and 12.
- `update_position_flags`: When the word at offset 40 of the structure in a0 equals 1, computes a wrapped difference between two track indices via helper calls, halves the result, and sets three global flag words based on whether the value falls within -10 to 9 or outside that range.
- `frag_tst_bpl_addi_bra_cmp_bmi_subi_rts`: Short code fragment that tests d0, then branches if the last result was not negative, then adds 720 to d0, then jumps to another point in the code, then compares d0 with 720, then branches if the last result was negative, then subtracts 720 from d0, then jumps to another point in the code, then returns.
- `frag_jsr_cmp_bmi_subi_rts`: Short code fragment that calls another routine, then compares d0 with 361, then branches if the last result was negative, then subtracts 720 from d0, then returns.
- `multiply_two_values_by_scale`: Calls another routine to compute a scaled value from d1, then multiplies two input values (d0 and d1) by that result using signed multiplication, shifts each product right by 14 bits, sign-extends both results into d0 and d1, and returns.
- `frag_move_lsl_lea_movea_rts`: Short code fragment that copies a0 to the stack, then copies d0 to d1, then shifts d0 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then shifts d1 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then copies the top of the stack to a0, then returns.
- `lookup_angle_from_ratio`: Takes two signed values, records their signs and magnitudes, normalizes them by shifting until below 32768, swaps if needed so the larger is first, computes a ratio via unsigned division shifted left by 8, looks up the result in a table, then applies sign corrections (subtracting from 180 or 360) and wraps negative results by adding 720.
- `compute_cross_and_dot_products`: Calls another routine to get scaled values from d0 and d1, then computes two products: a cross-product-like value (d2*d0 - d3*d1) and a dot-product-like value (d3*d1 + d2*d0), each shifted right by 14 bits.
- `compute_rotated_vector_components`: Calls another routine to get scaled values from d0 and d1, then computes two rotated components: one as (d3*d0 - d4*d1) shifted right by 14 bits into d3, and the other as (d4*d1 + d3*d0) shifted right by 14 bits into d4.
- `scale_and_divide_pair`: Sign-extends two 16-bit values in d0 and d2, shifts each left by 8 bits, then divides both by the divisor in d1 using signed division.
- `project_sprites_sort_draw_list`: Loops over sprite structures, computes screen positions via projection helpers, clamps depth-based size values to a range of 0–89, writes each visible sprite as a 14-byte entry into an output buffer with a type field, then bubble-sorts the entries by depth key.
- `process_collision_detection`: Tests collision between two game objects using vector arithmetic and scaling, updates object states based on collision results, and modifies movement parameters for both objects.
- `process_object_collisions`: Checks for collisions between a primary game object (from a global pointer) and all other objects of type 1 in an array, using cross-product and dot-product calculations with distance thresholds.
- `check_object_collision_state`: Checks whether two indexed objects from separate tables overlap by computing their bounding boxes with coordinate offsets and size shifts, then if a collision is detected and a state flag at offset 40 equals 1, it sets that flag to 3, clears fields at offsets 50 and 52, and writes direction-dependent values to offsets 54 and 56 based on the sign of the value at offset 14.
- `check_collision_with_indexed_target`: Performs the same bounding-box overlap test between two indexed objects as a similar routine, but additionally reads an index from a global variable, multiplies it by 1024 to locate a target structure, checks that offset 40 of that structure equals 1, and on collision sets that field to 3, clears offsets 50 and 52, and writes values to offsets 54 and 56 based on the sign at offset 14.
- `update_sprite_state_and_render`: Updates sprite parameters including position, size, and clipping values in global memory based on input data indexed by a type field, then conditionally calls the blit rendering routine.
- `process_menu_input_and_scroll`: Initializes display state by copying eight longwords of configuration data, loading sprite layouts for player and HUD elements, then enters a main loop that reads input via a region-matching routine and dispatches on the returned code (0 through 10) to toggle scroll flags, adjust horizontal and vertical offsets, trigger screen redraws, or set mode selectors in global variables.
- `select_race_view_and_cycle_camera`: Loads the motorcycle selection screen file, initializes the display with camera position data copied from a 32-byte structure, then enters a loop that reads input and updates camera scroll offsets.
- `update_scroll_and_process_input`: Calls several setup routines, writes eight long-word constants to a buffer at offset EE4E, initializes display state, and clears a counter that resets when it reaches 25.
- `update_frame_and_scroll_state`: Calls several sub-routines, writes seven longword values into a global buffer at a fixed address, then updates two global horizontal and vertical scroll offsets by adding or subtracting doubled velocity values from a camera structure.
- `configure_player_sprite_layouts`: Calls another routine with a global pointer and a text address, then sets up sprite descriptor fields (indices, horizontal positions, vertical coordinates) for two sprites based on a game-state flag that selects between two character codes.
- `configure_alternate_sprite_layouts`: Calls another routine with a global pointer and a text address, then uses a game-state flag to select between two index values.
- `render_table_driven_sprite_strip`: Calls another routine with a global pointer, then loads a pointer to a table at offset 40424 and iterates up to 12 times using a counter compared against a global limit.
- `configure_hud_sprite_layouts`: Positions multiple HUD sprites by writing sprite indices, horizontal positions, and vertical offsets into a global sprite descriptor structure through repeated calls to a sprite placement routine, with conditional branching on player-count flags to lay out either one or two sets of player-related sprites including lap counters and position indicators.
- `find_matching_region_index`: Loops through a table of rectangular regions pointed to by a0, reading a count from the first word then iterating over four-word entries containing bounding box coordinates.
- `run_text_entry_input_loop`: Initializes display state by calling two subroutines with global pointers, then a third routine with a data address, and a fourth; computes a lap number from a counter value (dividing by 352) and a position within that lap, clamps it against a table at a fixed address, writes the resulting digit characters into text buffers, and calls a blit routine three times to draw them at different vertical offsets.
- `initialize_dma_channels_and_clear`: Calls a DMA channel configuration routine four times with indices zero through three, saving and restoring all registers around each call.
- `clear_audio_flags_and_setup_interrupts`: Saves all registers, clears a global word at offset 13740, calls a routine that installs timer and custom-chip audio interrupt handlers, restores registers, then clears four consecutive global words starting at offset 41894 before restoring registers again and returning.
- `initialize_audio_system`: Calls a DMA channel configuration routine four times with channel indices 0 through 3, then clears a global variable and calls another routine to install interrupt handlers for audio system operations.
- `update_audio_period_registers`: Reads two source values from data tables, passes each through a scaling routine, and stores the results in global variables.
- `compute_scaled_position_adjustment`: Divides a 32-bit input in d0 by 2000 to get a quotient used as an index into a branch table selecting one of five divisors (9, 11, 16, 25, or 40), then subtracts the resulting scaled value from 400 and adjusts a global variable in d7 toward the computed target by moving it halfway plus one in the appropriate direction.
- `process_sprite_list_entries`: Reads a sprite count from a table indexed by a global track index, then loops over each entry computing interpolated screen coordinates (x, y, depth) using a scale factor and fixed-point arithmetic.
- `render_road_segment_strip`: Looks up the current depth value in a global variable against a series of thresholds to select a road segment index and its near/far boundary pair, then computes a perspective scale factor by dividing 256 times the offset within that band by the band width.
- `frag_jsr_move_lea_rts`: Short code fragment that calls another routine, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then calls another routine (2 times in a row), then returns.
- `process_race_frame_state`: Calls several sub-routines for input and audio, then checks two global flags.
- `load_disk_data_and_verify_2`: Sets a global flag to -1, then calls an I/O routine with parameters from global variables and checks a status word.
- `initialize_hardware_register_sequence`: Loads address dd08 into a0, writes the values 4, 5, 0, 1, 2, and 3 as consecutive 16-bit words through that pointer, then stores -1 (as a word) to a global variable at ebc a.
- `reset_race_state_variables`: Calls three sub-routines for audio setup, sprite deinterleaving, and hardware initialization, then clears multiple global word and long variables in the range from offset 13778 to 13966, setting several to -1 and others to zero.
- `run_frame_update_loop`: Calls five sub-routines in sequence, then checks a global flag; if nonzero it sets another global to -1, calls a delay routine with a fixed address argument, clears the flag, and calls an I/O routine with two global parameters.
- `process_race_frame_update_cycle`: Calls five sub-routines for input, audio, and game-state updates, then conditionally configures a camera descriptor with position and dimension values and calls a rendering routine twice with different vertical offsets.
- `toggle_flag_with_recheck_loop`: Calls a collision-check routine with code 80; if it returns nonzero, exits immediately.
- `update_structured_array_states`: Loops over an array of 1024-byte structures starting from a base address, reading a count from a global variable.
- `process_two_player_input_data`: Calls an input-check routine, then for each of two players stores three 16-bit values: either copied from one of two global source tables depending on a mode flag, or obtained by calling a joystick-reading subroutine that returns results in registers d1 through d3.
- `check_input_states_set_registers`: Clears registers d1, d2, and d3 to zero, then tests four button codes by calling a collision-check routine for each.
- `refresh_camera_viewpoint_state`: Copies three words from a global source table into a destination, sets a mode value to 8, and conditionally calls three sub-routines with a pointer to one of two data tables.
- `render_split_screen_views`: Renders two separate viewport regions by copying camera coordinates and blit parameters into a shared descriptor block, calling the scroll renderer and track segment row renderer for each, then conditionally sets up HUD overlay parameters with fixed dimensions (width 17, height from a table field) before calling the display update routine.
- `advance_sprite_sequence_frame`: Checks a global flag and queries code 201; if both pass, sets a state word to minus-one, then increments a frame counter while calling another routine each step.
- `validate_and_copy_entry_table`: Checks two data structures for validity conditions and sets a flag word accordingly.
- `advance_object_rendering_state`: Checks a global flag and, if set, initializes hardware register values for rendering including position offsets of 92 and 91 and a control value of 11.
- `initialize_race_scene_and_start`: Clears a 200-entry display table by writing zeros, all-ones masks, and negative-one values at fixed bitplane strides, then fills two interleaved 10-by-9 grids of 40-byte blocks with alternating top/bottom border patterns.
- `initialize_race_round_display`: Initializes display parameters including position offsets and dimensions, loads sprite data for players one and two, sorts player entries by score, clears screen memory regions, and renders race results text using character codes from a referenced string table.
- `setup_object_rendering_parameters`: Calls another routine with a global pointer and constant an address, then initializes hardware register values including position offsets of 127 and 9.
- `render_race_results_screen`: Sets up a display region with fixed dimensions, draws four horizontal rows of sprites at 13-pixel vertical spacing, then places multiple text labels using character codes from a font table at various screen positions.
- `render_championship_results_screen`: Sets up display parameters for six text elements spaced vertically by 13 pixels, then renders each of them with character codes from '1' through '6'. Iterates five times over a results table at offset C6F0, drawing sprite graphics and converting numeric values to three-digit ASCII strings displayed alongside the sprites.
- `load_all_game_resources`: Loads all game resources from disk by repeatedly calling a file-loading routine with different size, offset, and destination parameters for each asset including images, sounds, music, and data files.
- `set_race_transition_flags`: Calls a sub-routine, then tests two global flags.
- `run_race_main_loop`: Calls initialization and input routines, then checks a global state flag.
- `reset_display_and_timer_state`: Sets a global flag to -1, stores 70000 into a timer variable, clears two pointer fields, then calls a routine that loads a disk file and sets up the display.
- `decompress_and_build_track_data`: Loads compressed data via a decompression routine into a temporary buffer, then decodes RLE-compressed track segments from the main file buffer using a count byte with high-bit run-length encoding.
- `deinterleave_sprite_pixel_planes`: Deinterleaves 97 groups of 60 words each from a source table into a destination buffer, distributing each group of four consecutive source words across four separate planes spaced 8000 words apart and advancing the destination by 10 words per iteration.
- `clear_hardware_sprite_registers`: Loops 97 times writing zero and minus-one values to offsets 24000, 16000, and 8000 from a base address in a chip-memory region, advancing the pointer by 10 words each iteration to clear sprite control data across multiple sprites.
- `initialize_display_bitplane_pointers`: Reads global indices to select entries from a lookup table, writes byte values into a flag array and word values at offset 38 of structures in chip memory, then loops writing the same value at offsets 38 and 1062 of successive 1024-byte blocks.
- `initialize_race_entity_structs`: Sets a global mode selector based on two flag variables, then loops five times to initialize 1024-byte entity structures at consecutive addresses.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 1535 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `configure_blitter_registers_for_transfer`: Waits for DMA readiness by polling DMACONR bit 6, then sets BLTCON0 to 256, clears BLTCON1 and BLTDMOD, writes a caller-supplied value from the stack into BLTDPTH, sets BLTSIZE to 51220, and waits again for DMA readiness.
- `swap_coprocessor_list_pointers`: Waits for DMA readiness, swaps two global pointer variables, then loops four times writing word values from the swapped pointer into a buffer at offset 128 of DMACON while incrementing an address by 8000 each iteration, and finally writes to DMACON with bit 15 set.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine (5 times in a row), then restores saved registers from the stack, then returns.
- `frag_movea_moveq_jsr_move_rts`: Short code fragment that copies 70 to a1, then loads 0 into d0, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a6, then copies the memory at an offset from a6 to a0, then calls another routine (2 times in a row), then returns.
- `frag_movea_move_rts`: Short code fragment that copies an address to a5, then copies a fixed memory address to a fixed memory address, then copies 56980 to a fixed memory address, then copies the memory at an offset from a5 to a fixed memory address, then copies 32800 to the memory at an offset from a5, then copies 1 to a fixed memory address, then returns.
- `handle_vertical_blank_interrupt`: Checks INTREQR bit 5 for a vertical blank flag, increments a global counter, and when a secondary condition is false also increments eight separate global counters; when the first counter reaches 50 it copies one global to another, resets both, and jumps through a pointer on the stack.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 57144 to a fixed memory address, then returns.
- `read_cia_pra_set_fire_flag`: Sets a global word to minus one, then reads the CIAA_PRA register at base address an address and inverts it with a right rotate by one bit.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then jumps to another point in the code.
- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `allocate_memory_and_configure_display`: Calls exec.AllocMem twice to allocate chip memory for bitplane data and a coprocessor list, calls exec.OpenLibrary for graphics.library, fills four coplist entries with word values incrementing by 8000, then programs DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, BPLCON0, DMACON, and clears eight registers at offset 416 of the custom chip region.
- `read_joystick_and_mouse_input`: Reads JOY0DAT and JOY1DAT to decode directional and fire-button states into global flags, checks CIAA_PRA bits 7 and 6 for fire buttons, computes byte differences between current and previous JOY0DAT readings with sign correction, and subtracts half the result from two global accumulators.
- `query_collision_flag_by_code`: Masks the input code to its low byte and compares it against 229; if not equal, returns zero.
- `read_indexed_byte_from_table`: Checks a global index against minus-one, then conditionally queries codes 218, 219, and 217 to select one of three table pointers from a descriptor structure.
- `dispatch_function_via_parameter_table`: Extracts a low nibble and shifted high nibble from the first parameter to compute an offset into a base pointer, looks up a mask value from one table and a function pointer from another indexed by the third parameter, then calls that function with computed pointers at offsets 0, 8000, 16000, and 24000 from the base.
- `frag_and_rts`: Short code fragment that masks the memory at a1 with d3, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts`: Short code fragment that merges d2 into the memory at a1, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_and_or_rts`: Short code fragment that masks the memory at a1 with d3, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts_2`: Short code fragment that merges d2 into the memory at a1, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_and_or_rts_2`: Short code fragment that masks the memory at a1 with d3, then masks the memory at a2 with d3, then merges d2 into the memory at a3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts_3`: Short code fragment that merges d2 into the memory at a1, then masks the memory at a2 with d3, then merges d2 into the memory at a3, then masks the memory at a4 with d3, then returns.
- `frag_and_or_rts_3`: Short code fragment that masks the memory at a1 with d3, then merges d2 into the memory at a2, then merges d2 into the memory at a3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts_4`: Short code fragment that merges d2 into the memory at a1, then merges d2 into the memory at a2, then merges d2 into the memory at a3, then masks the memory at a4 with d3, then returns.
- `frag_and_or_rts_4`: Short code fragment that masks the memory at a1 with d3, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then merges d2 into the memory at a4, then returns.
- `frag_or_and_rts_5`: Short code fragment that merges d2 into the memory at a1, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then merges d2 into the memory at a4, then returns.
- `frag_and_or_rts_5`: Short code fragment that masks the memory at a1 with d3, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then merges d2 into the memory at a4, then returns.
- `frag_or_and_rts_6`: Short code fragment that merges d2 into the memory at a1, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then merges d2 into the memory at a4, then returns.
- `frag_and_or_rts_6`: Short code fragment that masks the memory at a1 with d3, then masks the memory at a2 with d3, then merges d2 into the memory at a3, then merges d2 into the memory at a4, then returns.
- `frag_or_and_rts_7`: Short code fragment that merges d2 into the memory at a1, then masks the memory at a2 with d3, then merges d2 into the memory at a3, then merges d2 into the memory at a4, then returns.
- `frag_and_or_rts_7`: Short code fragment that masks the memory at a1 with d3, then merges d2 into the memory at a2, then merges d2 into the memory at a3, then merges d2 into the memory at a4, then returns.
- `frag_or_rts`: Short code fragment that merges d2 into the memory at a1, then merges d2 into the memory at a2, then merges d2 into the memory at a3, then merges d2 into the memory at a4, then returns.
- `initialize_frame_counter_from_vposr`: If a global counter is zero, reads the VHPOSR register twice to build a 32-bit value and stores it.
- `multiply_signed_sixteen_bit_values`: Tests two global values for negative signs, negates them if needed while tracking sign in a counter, performs four unsigned 16-bit multiplications combining cross-terms of the two operands into a 32-bit result on the stack, and negates the final result if the sign flag was set.
- `load_color_registers_from_palette`: Stores the source pointer in a global variable, then loops 16 times reading a word from the caller-supplied palette array, doubling it, and writing it to consecutive hardware color registers starting at offset 0 of the custom chip base.
- `build_copper_dma_display_list`: Walks a linked structure counting entries with nonzero field at offset 4, then copies 16 words from the old copper list into a new buffer, appends move and wait instructions for each counted entry using values doubled from offsets 0 and 2 of the source structure, terminates the list with two sentinel words, disables DMA by writing to DMACON, and re-enables it after setting the copper pointer.
- `restore_saved_copper_list`: Disables DMA, copies 16 words from a fixed buffer back into the previously saved copper list location pointed to by a global variable, updates the copper pointer and jump address in hardware registers, then re-enables DMA.
- `patch_dma_wait_instructions`: Disables DMA, then iterates over entries from a parameter structure reading a count and flag word, writing doubled 16-bit values into the copper list buffer at an offset of 32 bytes; for each entry it skips ahead by 4 bytes when the flag is zero, and re-enables DMA when all entries are processed.
- `frag_movem_subq_bmi_move_cmp_beq_dbra_r`: Short code fragment that saves registers on the stack, then subtracts 1 from d0, then branches if the last result was negative, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_blitter_transfer_registers`: Sets BLTCON0 to a fixed control value, clears BLTAMOD and BLTDMOD, sets both first-word masks to 65535, loads source and destination pointers from stack arguments into BLTAPTH and BLTDPTH, writes the size word to BLTSIZE, then polls DMACONR until the blitter is idle.

### Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:intro

- `decompress_run_length_data`: Copies bytes from a source table into a working buffer, then reads packed control words and uses them to drive nested bit-counting loops that select offsets and lengths.
- `load_byte_and_set_ccr`: Pops a longword from the stack pointed to by a0 into d0, copies the low byte into d7, stores that word at the address in a5, sets the condition code register to 16 (zero extend), and rotates d0 right through the extend flag by one bit before returning.
- `count_set_bits_in_loop`: Decrements a counter in d1, then loops shifting d0 right one bit at a time.

### Grand Prix 500 2 (1990)(Microids)(Fr)(Disk 1 of 2)[cr Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_ori_move_rts`: Short code fragment that merges 86 into an indexed entry from a0, then merges 0 into d1, then copies a fixed memory address to a fixed memory address, then copies 73536 to a fixed memory address, then returns.
- `read_cia_port_and_set_flag`: Reads byte 3072 from the CIAA area (joystick port), inverts it, rotates right by one to extract a bit index, then if that bit is clear stores 255 into an indexed position of a global table and saves the index to another global variable; otherwise it clears that table entry.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then jumps to another point in the code.
- `frag_movem_jmp_2`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `init_display_and_coplist`: Allocates chip memory for a display buffer and COP instruction list, fills four COP move entries with increasing vertical offsets, then programs custom registers for window position, DMA fetch boundaries, bitplane control, and enables all DMA channels.
- `frag_movem_clr_movea_move_btst_beq_bra`: Short code fragment that saves registers on the stack, then clears a fixed memory address (3 times in a row), then copies an address to a6, then copies the memory at an offset from a6 to d0, then tests bit 1 of d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_btst_beq_move_lsr_eor_bra`: Short code fragment that tests bit 9 of d0, then branches if the last result was zero, then copies 65535 to a fixed memory address, then copies d0 to d1, then shifts d1 right by 1, then exclusive-ors d0 into d1, then tests bit 0 of d1, then branches if the last result was zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `read_joystick_fire_buttons`: Tests bit 8 of d1 and conditionally stores 1 into a global word, then reads CIAA_PRA at address a fixed address to check bit 7.
- `test_bit_and_store_flags`: Tests bit 9 of d0 and branches if clear; otherwise stores a value of negative one into a global word, computes the parity of d0 by shifting right one and XORing with the original, tests bit 0 of that result, and if zero stores negative one into another global word.
- `read_joystick_and_compute_delta`: Tests bit 8 of d1 to set a global flag, reads CIAA_PRA bit 6 to set another flag, then reads JOY0DAT into a global variable.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `frag_cmp_bmi_move_sub_bra`: Short code fragment that compares d1 with 128, then branches if the last result was negative, then copies 255 to d0, then subtracts d1 from d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `clamp_byte_difference`: Reads two consecutive bytes from global memory at offsets 4 and 6, subtracts them, sign-extends the result into d1, then clamps it: if negative and below -127 it is replaced by -255 minus the value, if positive and above 127 it is replaced by 255 minus the value.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `frag_cmp_bmi_move_sub_bra_2`: Short code fragment that compares d1 with 128, then branches if the last result was negative, then copies 255 to d0, then subtracts d1 from d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `frag_asr_sub_clr_btst_bne_move_movem_rt`: Short code fragment that shifts d0 right by 1, then subtracts d0 from a fixed memory address, then clears a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then restores saved registers from the stack, then returns.
- `lookup_table_entry_by_index`: If the low byte of d0 equals 229, sums bytes from a fixed table over a count stored in a global variable, doubles the sum to form a word offset, then ORs a value into that position of a global word array; finally it indexes into another global byte table using the original low byte of d0 and returns the result in d0.
- `lookup_sprite_data_by_index`: Checks whether a global index equals minus one and exits early if so.
- `frag_tst_bne_movem_move_jsr_beq_movea_b`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then copies 217 to d0, then calls another routine, then restores saved registers from the stack, then branches if the last result was zero, then copies the memory at an offset from a1 to a0, then jumps to another point in the code.
- `read_indexed_byte_from_pointer`: Masks a global variable with 127 to get an index, reads a byte from the address pointed to by a1 at that offset into d0, resets the global variable to 65535 and clears another global word, then returns.
- `execute_function_pointer`: Computes an offset from parameters at offsets 8 and 10 of the frame to index into a base pointer at offset 14, then derives three pointers by adding successive increments of 32768.
- `frag_and_rts_2`: Short code fragment that masks the memory at a1 with d3, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts_8`: Short code fragment that merges d2 into the memory at a1, then masks the memory at a2 with d3, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_and_or_rts_8`: Short code fragment that masks the memory at a1 with d3, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `frag_or_and_rts_9`: Short code fragment that merges d2 into the memory at a1, then merges d2 into the memory at a2, then masks the memory at a3 with d3, then masks the memory at a4 with d3, then returns.
- `initialize_frame_counter_from_vposr_2`: If a global counter is zero, reads the VHPOSR register twice to build a 32-bit value and stores it in a global variable.
- `perform_signed_multiplication`: Tests two global signed values for negativity, negating the second if needed and tracking the sign in a counter.
