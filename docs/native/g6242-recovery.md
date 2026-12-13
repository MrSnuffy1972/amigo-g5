# Game 6242 (gary lineker's hot-shot! (1990)(gremlin)[cr oracle]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06242). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (993760 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 73 raw-word lines |
| Functions named and described | pass, 249 of 249 named (0 author symbols), 249 of 249 described (58 by rule, 155 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6190 of 6190 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 528404 bytes, 17 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9535 of 9535 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 170426 |
| code | 33990 |
| data | 389733 |
| padding | 2299 |
| unused | 397312 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:fucking | 5 | 230 | 17 |
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks | 1 | 178 | 6 |
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:complete | 2 | 434 | 15 |
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6156 | 131 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 202 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 655 | 23 |
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks#unpacked | 1 | 84 | 5 |
| unit:u0#packproof-None#unpacked | 1 | 1242 | 28 |
| Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:01.oracle (raw code file, load address unknown) | 1 | 325 | 12 |

## Cases handled

- runtime segment an address (play-k3r1s0): 5387 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-menu): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 185 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 446 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gary lineker's hot-shot! (1990)(gremlin)[cr oracle]/Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:fucking: Imploder (xfd) stream found by ancient scan (36360 -> 58688 bytes) but only 1 of 22 sampled windows are in reference RAM: not used
- gary lineker's hot-shot! (1990)(gremlin)[cr oracle]/Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 Pro (xfd), 195380 -> 412672 bytes), 119 of 119 windows confirmed in reference RAM, loaded at an address: recovered as u8
- u0#packproof-None: code lead from fmtread (58688 bytes, hunk exe), 1 of 22 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- gary lineker's hot-shot! (1990)(gremlin)[cr oracle]/Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:01.oracle: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address (play-rs-menu)): both forms recovered; writer: runtime segment an address (play-k3r1s0) +6B6A, runtime segment an address (play-k3r1s0) +6B74, runtime segment an address (play-rs-menu) +4, runtime segment an address (play-k3r1s0) +4
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-menu) and runtime segment an address (play-k3r1s0)): both forms recovered; writer: runtime segment an address (play-k3r1s0) +6B6A, runtime segment an address (play-k3r1s0) +6B74, runtime segment an address (play-rs-menu) +4, runtime segment an address (play-k3r1s0) +4
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 2 displacement
- gary lineker's hot-shot! (1990)(gremlin)[cr oracle]/Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:fucking: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- gary lineker's hot-shot! (1990)(gremlin)[cr oracle]/Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 528404 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:fucking

- `start_fade_command`: Runs a loop that calls a memory freeing function a certain number of times, clears a stored pointer, and returns.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `iterate_and_call_callback_twice`: Clears d5 as an iteration counter, then performs two rounds of setup: each round increments d6, calls a function pointer in a4 with different register arguments (a0 or a2 set from a1, d4 loaded with 1788), and after the second round calls another routine whose result is tested.
- `accumulate_values_via_callback`: Doubles d0 and branches on sign: if negative, reads a count via a helper routine, then loops that many times calling a function pointer in a4 each iteration while reading offsets from another helper and adding the value at a1 into a longword at offset d2 of the table in a3; if positive it calls the helper once.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decompress_backward_bitstream_block`: Decompresses one block of backward-streaming data by reading bytes from the compressed buffer at a0 (decrementing), copying literal runs to the output buffer at a3, and decoding variable-length bit tokens via repeated shift-and-refill sequences that read additional bytes when the accumulator in d1 reaches zero.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_huffman_bitstream_tokens`: Reads bits one at a time from a backward-streaming compressed buffer pointed to by a0, shifting them into d3 via add/extend pairs that refill from bytes below a0 when the carry clears.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_bitstream_huffman_tokens`: Reads bits one at a time from a backward-streaming compressed buffer pointed to by a0, using a Huffman-style decision tree indexed through a lookup table in d3.
- `decode_run_length_tokens`: Reads a token header from a table indexed by d3, then loops reading nibble-count bytes from the compressed stream at a0, shifting each into a 32-bit accumulator in d1 and d6.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks

- `frag_lea_moveq_move`: Short code fragment that loads the address of a fixed memory address into a6, then loads 0 into d7, then copies 32767 to d0, then copies d0 to the memory at an offset from a6 (4 times in a row), then copies 135 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `copy_bytes_and_jump_table`: Raises the interrupt priority to level 4, sets the supervisor stack pointer to chip RAM at address a fixed address, then copies 645 bytes from a local data table into chip RAM starting at a fixed address using a byte-by-byte loop.
- `decode_marker_run_stream`: Reads a byte stream from the pointer in a1 up to address a fixed address, writing decoded bytes into a buffer at absolute address 1024.
- `decode_huffman_compressed_block`: Decodes a Huffman-compressed block by reading variable-length codes from a bit stream, mapping them through a 256-entry lookup table to determine match lengths and offsets for LZ-style back-references, and writing the resulting bytes into a destination buffer that grows downward in memory.
- `save_register_and_branch_mid_routine`: Pops a long word from the stack into d0, stores its low byte in d7 and writes that value as a 16-bit word to the address in a5, then sets the CCR to sixteen.
- `extract_bitwise_value_from_stream`: Reads d1 bits from a bit stream in d0 by shifting right one bit at a time; when a bit is zero it calls another routine to fetch the next byte, accumulating the result via addx into d2.

### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:complete

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_level_resources_with_dispatch`: Initializes a level structure pointed to by a1 by computing its word count, clearing fields at offsets 208 and 212, then repeatedly calls a dispatch function via a5 with resource type 232 (232) and various source pointers from a data table indexed through a0.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `dispatch_state_machine_step`: Computes an offset by shifting a long-word from offset 224 of the structure in a1 left by 2 and adding a long-word from offset 228, reads a byte from a table indexed by that offset into d2, loads a pointer from offset 296 of a2 into a4, sets d0 to 240, then calls through a5 and branches back to the start of the routine.
- `dispatch_action_code_table`: Computes an index by shifting a long-word at offset 220 of the structure in a1 left by two and adding a long-word at offset 224, reads a byte from a table in a0 at that index into d1, then calls through a5 with d0 set to 240 and a4 loaded from offset 300 of the structure in a2.
- `initialize_structures_with_dispatch_calls`: Increments a counter at offset 224 of the structure in a1, then compares a byte from a table indexed by offset 220 against that counter.
- `initialize_structures_via_dispatch`: Sets a field at offset 616 of the structure in a2 to 1, then repeatedly calls the routine whose address is in a5 with size 232 (232) and various source pointers taken from offsets within the structure in a2 (offsets 216, 220, 220+1000, 148, 248, and 292).
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `poll_input_until_key_pressed_2`: Polls input via command type 16 dispatches, stores the result through a pointer, and loops until the value equals 13, 10, or 12 (Enter/Return keys), then increments a counter at offset 616 of the structure in a2 and tail-jumps out.
- `poll_input_until_key_pressed`: Calls the dispatch routine through a5 with command type 16 and the current input value from the pointer in a1 against the handler at offset 224 of the structure in a2, then checks whether that value equals 13, 10, or 12; if it matches one of those three values it increments a counter at offset 616 of the structure and tail-calls through a6 with d1 set to zero, otherwise it loops back.
- `send_command_batch_via_dispatch`: Conditionally calls the dispatch routine through a5 with command type 12 and argument from offset 604 of the structure in a2 against two different handler pointers at offsets 244 and 252, then repeats the same pattern for offset 608 against handlers at offsets 248 and 256, and finally sends command 12 with the value at offset 632 to the handler at offset 8, before tail-calling through a6.

### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_animation_frames`: Loops over sprite entries, bounds-checks each position against screen limits and clears bit 7 of a status byte if out of range; otherwise selects an animation frame from a lookup table based on a direction index and a global timer value, updating the sprite's graphic pointer and flags including a facing-direction bit derived from whether the timer is even or odd.
- `frag_subq_ori`: Short code fragment that subtracts 2 from d4, then merges 26 into d2, then merges 192 into d2, then merges 166 into d2, then merges 76 into d2, then merges 50 into d2, then merges 216 into d2, then merges 174 into d2, then merges 84 into d2.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_move_movea_cmpa_bne_lea_rts`: Short code fragment that clears bit 4 of a fixed memory address, then copies a0 to the stack, then copies a location in the code to a0, then copies d0 to the memory at a0 (advancing a0), then compares a0 with 18950, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `advance_byte_stream_pointer`: Checks bits 4 and 3 of a status byte in a global variable, exiting early if bit 4 is set or bit 3 is clear.
- `count_active_entries_in_table`: Iterates over a table at an absolute address with entries spaced 22 bytes apart, checking the byte at offset 20 of each entry across 10 inner iterations and 2 outer passes.
- `decompress_bitstream_sprite_data`: Reads a control byte from a stream via a global pointer; if negative it sets bit 3 of the status byte and exits.
- `frag_movem_tst_beq_jsr_bclr_bsr_rts`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then clears bit 7 of a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `init_bitplane_display_table`: If not already initialized (bit 0 of a global flag clear), builds a display table of 8-byte entries with command bytes and XOR-toggled color values in two loops, writes sentinel entries, zero-fills the remainder up to a fixed boundary, calls another routine, then sets bit 0 of that global flag.
- `frag_movem_btst_beq_bsr_move_cmp_rts`: Short code fragment that saves registers on the stack, then tests bit 3 of the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then copies a location in the code to d1, then compares d0 with a location in the code, then restores saved registers from the stack, then returns.
- `update_scroll_offset_and_copy_sprite_data`: Increments a global scroll offset counter, wraps it between 0 and 32 (reversing direction on overflow), then copies sprite pixel data from a source table into four interleaved chip memory bitplane regions using a mask-and-OR blit pattern across 46 rows of 4 words each.
- `blit_background_scroll_strip`: Computes sub-pixel and tile offsets from two global scroll variables, then selects one of three source data tables based on a vertical position value, building blit parameter blocks for up to three copper-synchronized blits that copy background strips from chip memory to the bitplane display buffer using color zero as transparent.
- `render_masked_sprite_columns`: Computes column and row offsets from a global scroll value, builds a bit mask shifted by a sub-value of that same variable, then loops over columns calling a masked blit routine to draw sprite data into display planes spaced 9408 bytes apart.
- `blit_masked_sprite_bitmaps`: Loops over rows of source bitmap data pointed to by a0, shifting each long-word left by the amount in d5 and masking it with d1, then OR-ing the lower 16 bits into the destination word at offset 9408 from a1 and the upper 16 bits into the word at a1.
- `copy_bmm_planes_and_scroll_bitmaps`: Contains an inner loop that copies four words from consecutive source addresses into four display-plane destinations spaced 9408 bytes apart, advancing the destination by 42 bytes each iteration and looping d7 times.
- `apply_bitmask_to_display_planes_2`: Loops d7 times, reading two long-words from a source table in a0 each iteration.
- `frag_move_lea_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `update_sprite_array_entries_conditionally`: Loops twenty-one times over a table of twenty-two-byte entries starting at a fixed address.
- `compare_coordinates_against_thresholds`: Compares a global variable against the constant 4660 and returns immediately if equal; otherwise reads two word values from offsets 0 and 2 of the structure in a0, subtracts corresponding global threshold words, applies negation and further subtractions with additional global constants, and sets d7 to 1 or 0 depending on whether all computed results are non-negative.
- `copy_sprite_data_from_global_table`: Copies four long-words from a global data table indexed by two PC-relative offset values into a local buffer at absolute address 4054, then copies another four long-words from the same source into a second buffer at 4078.
- `convert_number_to_decimal_digits`: Takes a 32-bit value in d0, divides it by 100 to extract the hundreds digit, then divides the remainder by 10 to extract the tens digit, and packs each non-zero digit as an ASCII character (adding 27) into successive bytes of d1, building a two-digit decimal representation with leading zeros suppressed.
- `or_mask_data_into_hardware_registers`: Loads a base address from a global pointer at offset 48820 in chip memory, adds an offset of 9032 to it, then loops nine times reading longwords from a table via a1 and OR-ing each value both into the running destination pointer (advancing by 4) and into a fixed location 376 bytes past the base address, thereby writing mask or configuration data to custom chip registers.
- `update_sprite_direction_velocity`: Reads a direction index from bits 0-3 of the status byte at offset 12 of the sprite structure in a0, looks up X and Y velocity components from a direction table indexed by that value, adds them to the position fields at offsets 0 and 2, and sets bit 7 of the status byte to mark the sprite as moving; resets the status byte and the field at offset 6 when no valid direction is found.
- `match_object_against_active_list`: Iterates over an active object table using a 22-bit bitmask, computing absolute differences between X and Y coordinates of two objects and subtracting per-object size thresholds to test for overlap.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `iterate_objects_checking_proximity`: Loops over 22 object slots starting from a global base address, skipping inactive or flagged objects, and for each active one masks the byte at offset 12 with 240 then tests its coordinate against boundary words in a local structure, calling helper routines to classify position and set flags based on proximity.
- `initialize_sprite_table_and_run_frame`: Sets two global variables to 464 and 560, calls a background routine, then selects one of two values based on a global flag.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (cmpm.b) and then falls through into the code that follows, with no return of its own.
- `initialize_all_sprite_positions_and_run`: Calls a background routine, then loops 21 times over a table of 22-byte sprite entries writing a conditional Y-coordinate value (48 or 880) at offset 8 and the constant 560 at offset 10 in each entry.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 21 into d0, then copies the memory at an offset from a0 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `reset_object_positions_in_loop`: Loops 21 times over an array of objects starting from a global base address, skipping any whose byte at offset 20 is nonzero; for each active object it saves coordinates from offsets 8 and 10, calls a helper routine, and if the result is less than 9 clears fields at offsets 6, 12, and 13 then restores the saved coordinates and assigns a type value to offset 4 based on which object slot is being processed.
- `update_ball_trajectory_flags`: Updates the trajectory state flags at offset 12 of a ball structure by computing parabolic or linear deflection offsets based on screen boundaries and player position, then sets directional bits (2, 3, or 5) in the status byte at offset 13 if the ball crosses specific vertical thresholds.
- `update_projectile_flight_state`: Evaluates the flight state of a projectile structure pointed to by a0, exiting early if bit 7 of the status byte at offset 13 is set.
- `check_object_boundary_proximity`: Compares two 16-bit fields at offsets 0 and 2 of the structure in a0 against corresponding global values, computing absolute differences.
- `build_two_sprite_pair_layouts`: Takes two 12-byte source entries indexed by d0 and d1, copies three longs from the first entry into a destination buffer, then ORs shifted field values (left by 11 bits) from the second entry into that same buffer.
- `build_bitmask_from_coordinate_ranges`: Clears a global variable, then reads a word value from another global and compares it against thresholds of 384 and 800.
- `classify_relative_position_octant`: Computes the signed differences between two coordinate pairs (d1 minus offset 0 of structure in a0, and d2 minus offset 2), then determines which of ten directional sectors the displacement falls into by comparing absolute values with doubling and quartering.
- `check_proximity_and_set_flags`: Compares the x-coordinate at offset 0 of the structure in a0 against two boundary words from the structure in a1, setting or clearing bits 2 and 3 at offset 12 based on whether the distance exceeds 24.
- `find_closest_active_entity_first_group`: Loops over 10 entities of stride 22 starting from a table base, skipping the entity matching a global pointer and any with a nonzero flag byte at offset 20.
- `find_closest_active_entity_second_group`: Identical logic to R1 but iterates over a different table of 10 entities at a different base address, storing the best-match pointer into a separate global variable.
- `swap_sprite_coordinate_pairs`: Clears a global variable, then loops 21 times over a table of 22-byte entries swapping the first word (offset 0) with the word at offset 8 in each entry.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 21 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `compute_weighted_axis_distance_to_global`: Computes the absolute horizontal and vertical distances from the coordinate pair at offsets 0 and 2 of the structure in a0 to two global reference coordinates.
- `compute_weighted_axis_distance_to_local`: Computes the absolute horizontal and vertical distances from the coordinate pair at offsets 0 and 2 of the structure in a0 to two PC-relative reference coordinates.
- `compute_weighted_axis_distance_between`: Saves d1 on the stack, then computes the absolute horizontal and vertical distances between the coordinate pairs at offsets 0/2 of the structures in a0 and a1.
- `copy_word_table_and_store_globals`: Copies sixteen words from a source table at chip address a fixed address into a destination area starting at 1336, advancing the source by one word and the destination by two words each iteration.
- `initialize_match_state_variables`: Stores its own address into a global variable, sets the COP1LC high register to 3378, then calls several sub-routines in sequence including initialization of chip memory tile maps and loading of map block data.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address, then returns.
- `frag_move_addq_cmpi_bne_moveq_bra`: Short code fragment that copies a location in the code to d0, then adds 1 to d0, then compares d0 with 5, then branches if the last result was not zero, then loads 0 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move`: Short code fragment that copies the memory at a3 (advancing a3) to d6, then copies the memory just below a0 (moving a0 down) to d6, then copies the memory at a3 (advancing a3) to the memory just below a6 (moving a6 down), then copies the memory just below a0 (moving a0 down) to the stack.
- `frag_move_lsl_lea_clr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 left by 1, then copies a location in the code to a fixed memory address, then loads the address of a location in the code into a0, then clears a fixed memory address (2 times in a row), then shifts d0 left by 1, then copies a location in the code to a fixed memory address, then returns.
- `initialize_chip_memory_tile_maps`: Stores a pointer to a local table into a global variable, then clears a block of 9407 longwords at chip address a fixed address to zero.
- `load_next_map_block_from_stream`: Reads a word count from a global pointer in a2, advancing or wrapping the pointer through a table.
- `load_paired_entity_data_blocks`: Calls another routine twice to obtain two index values, then uses each index shifted left by 3 as an offset into a pointer table at a fixed address.
- `copy_sprite_data_by_index_list`: Reads bytes sequentially from the buffer in a1 until a negative byte is encountered.
- `fill_bitmask_rows_to_four_planes`: Reads a byte from the buffer in a1, and if non-negative uses it as an index into a global table (shifted left by 3) to fetch a byte value.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `advance_first_pair_index_wrapping`: Loads a long-word from offset 4 of a structure pointed to by a0, adds 18 to it, and compares against 28830; if equal it resets the value to 28686.
- `advance_second_pair_index_wrapping`: Loads a long-word from offset 12 of a structure pointed to by a0, adds 18 to it, and compares against 28830; if equal it resets the value to 28686.
- `frag_bchg_beq_move_rts`: Short code fragment that flips bit 0 of a fixed memory address, then branches if the last result was zero, then copies 29126 to the memory at an offset from a1, then returns, then copies 29134 to the memory at an offset from a1, then returns.
- `frag_move_lsl_movea_lea_bra`: Short code fragment that copies a location in the code to d0, then shifts d0 left by 2, then copies a location in the code to a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_movea_lea_bra`: Short code fragment that copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `copy_word_data_to_four_planes`: Copies groups of four 16-bit words from a source table (indexed by a global offset in d0) into a destination buffer at offset 676 from a global base pointer, replicating each word into four plane locations spaced 9408 bytes apart.
- `infinite_wait_loop`: Contains an unconditional infinite loop with no memory accesses, register modifications, or subroutine calls; execution never exits this routine once entered.
- `frag_moveq_move_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies a location in the code to d0, then subtracts d0 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then returns.
- `process_entity_collisions_direction`: Loops over an entity pointer table, comparing each entity's direction field against a cycling counter and checking specific entities by address; on match, updates global direction flag bytes using bitwise operations on a direction byte from offset 13 of the entity structure, sets movement state bytes to 255, stores the colliding entity pointer into globals, and clears several related global words.
- `compute_direction_and_aspect_ratio_2`: Loops through a linked list following pointers indexed by a counter until a zero terminator is found, calling a comparison routine at each step.
- `compare_and_update_position_pair`: Compares two 16-bit values in d3 and d4 against a pair stored at offset 4 of a global table.
- `find_nearest_entity_and_compute_direction`: Iterates over up to 10 entries in a linked list, calling sub-routines to compute weighted axis distances and compare positions, tracking the entry with the smallest distance value (initialized to 32767).
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.l) and then falls through into the code that follows, with no return of its own.
- `compute_direction_and_aspect_ratio`: Computes the difference between d1 and d3 to determine horizontal direction (setting bit 3 or 2 of a flags byte) and the difference between d2 and d4 for vertical direction (bit 1 or 0).
- `update_scroll_offset_and_clamp`: Subtracts a velocity value from an accumulator at offset 66 of a global block, then adds that velocity to a position variable at offset 64.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (7 times in a row), then returns.
- `update_scroll_velocity_from_input`: Clears two accumulator bytes, calls another routine, then multiplies a speed byte at offset 26 by a direction byte at offset 28 and adds the product to the first accumulator.
- `apply_bitmask_to_display_planes_3`: Validates a global variable against several range checks and, if valid, computes a row count and selects a source bitmask table entry; then loops over that many rows, reading two 16-bit mask words per row from the source table and applying them via AND/OR/rotate operations to three parallel display plane buffers at offsets 0, 9408, and 18816 bytes apart, advancing through each buffer by 42 bytes per iteration.
- `frag_lea_moveq_cmpa_beq_bclr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 21 into d0, then compares a0 with a location in the code, then branches if the last result was zero, then clears bit 7 of the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `find_nearest_matching_entity_by_type`: Copies the first word from the input structure in a0 to a global variable, initializes a minimum distance of 1000, then loops over 10 entities of stride 22 starting at a table.
- `find_nearest_matching_entity_skipping`: Similar to R6 but additionally skips the entity whose pointer matches the input structure in a0.
- `copy_four_bytes_sum_buttons`: Reads four consecutive bytes from a global table, copies them individually to a five-byte buffer starting at offset 34804 in memory, then stores the sum of those four bytes plus one into the fifth byte of that buffer.
- `clamp_and_set_camera_position`: Clears a global flag, then checks if a0 points to one of two specific data blocks.
- `classify_direction_from_entity`: Copies coordinates from the input structure in a0 into a global working area at offset 12 of a scratch buffer, clears the type byte at offset 12, loads two coordinate words from the input, calls a relative-position classification routine, then looks up the resulting octant byte through a translation table to produce a final direction value in d2.
- `classify_direction_from_global`: Same structure as R8 but loads the two coordinate words from fixed global addresses instead of from the input structure.
- `clear_flag_and_run_frame`: Clears a global variable at offset 4666 to zero, then calls several subroutines in sequence.
- `update_sprite_edge_flags`: Reads a pointer from a global variable, clears a counter at offset 4534, then masks byte 6 of the sprite structure to keep only its upper nibble.
- `reset_accumulators_and_run_frame_pipeline`: Clears five global bytes at fixed addresses to zero, then calls eight subroutines in sequence followed by two more routines.
- `update_entity_states_and_proximity_flags`: Loops over 21 entities of stride 22.
- `iterate_sprite_update_loop`: Loops 21 times over a table of 22-byte sprite structures starting from a global address.
- `frag_cmpi_bgt_bclr_blt_rts`: Short code fragment that compares the memory at an offset from a0 with 69, then branches if the comparison was greater, then clears bit 2 of the memory at an offset from a0, then compares the memory at an offset from a0 with 858, then branches if the comparison was less, then clears bit 3 of the memory at an offset from a0, then returns.
- `adjust_camera_scroll_boundaries`: Clears a global flag, then sets a horizontal scroll boundary to 400 or 520 depending on whether a global coordinate exceeds 464.
- `initialize_input_and_difficulty`: Calls a subroutine to set flags, loads a PC-relative address into a0, calls two subroutines (one reads joystick hardware), masks the result to 2 bits and adds decimal 9, then stores it as a byte at offset 31786.
- `set_flag_and_run_subsystems`: Sets bit 7 of a global variable, then clears two separate global variables to zero.
- `assign_sprite_direction_states`: Loops 21 times over a table of 22-byte structures, checking whether each entry matches a global reference address.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `manage_camera_state_and_select_source`: Sets bit 0 of a global flag, clears another global byte, then based on bits 1 and 2 of the flag selects one of three constant values into a global word.
- `clear_entity_direction_flags`: Loops twenty-one times over a table of twenty-two-byte entity entries, and for each entry whose status byte at offset thirteen has bit seven clear and which does not match two specific global pointers, masks the direction byte at offset twelve with 240 to zero its lower nibble.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `process_player_input_and_update_state`: Checks if the player has kicked the ball by comparing the current direction against adjacent directions, then updates the ball's position and velocity based on the kick power and direction.
- `update_entity_state_flags`: Checks a global byte flag and a bit in a status word at offset 1683, then compares the entity pointer in a0 against a stored pointer to decide which state transition to perform.
- `update_camera_position`: Reads two coordinate pairs from a table at offset 2498, computes bounding-box margins of plus or minus 6 pixels, then sets horizontal and vertical target flags based on whether the object falls within defined screen regions.
- `advance_entity_selection_timer`: Tests a global byte and returns if nonzero; otherwise increments a counter at offset 47047 in a global variable, and when that counter exceeds 3 calls another routine to find the closest active entity.
- `update_active_entity_state`: Checks a global flag and exits if clear; otherwise increments a countdown counter at a global address, and when it exceeds three, calls another routine to find the closest active entity from a separate table.
- `apply_bitmask_to_display_planes`: Reads a 16-bit counter from a global variable; if nonzero, uses it as an offset into a table at absolute address and loops 32 times, each iteration reading three longwords of mask data.
- `frag_move_lsl_add_bra`: Short code fragment that copies a location in the code to d0, then shifts d0 left by 3, then adds a location in the code to d0, then jumps to another point in the code.
- `clear_entity_data_block_fields`: Computes an offset by multiplying a global word value by 9, calls another routine three times to load paired entity data blocks, then scales the result by 32 and writes four zero longwords at offsets 0, 4, 8, and 12 from the computed base within a table starting at a fixed address.
- `run_main_game_loop`: Runs an infinite loop that initializes display plane buffers by copying tiles and blending overlays, copies joystick state into a buffer, shifts indexed graphics data for bitplane rendering, and polls joysticks with a handler call each iteration.
- `select_and_blend_bitplane_data`: Computes an offset into a global table by reading a word from a global variable and shifting it left by 3, then tests bit 6 of d0 to branch: if clear, adds one offset and clears a flag byte; if set, adds a different offset, sets the flag byte to 1, shifts the offset left by 5, indexes into another table, and calls a subroutine to blend data.
- `poll_joystick_and_call_handler`: Reads two words from the pointer in a2, sets bit 7 of a hardware register at absolute address, then tests that same bit; if clear it decrements d1 and branches back if still non-negative.
- `copy_tiles_and_blend_overlays`: Copies 199 groups of four words from a source table at a fixed address into three interleaved destination buffers spaced apart, using nested loops.
- `or_bytes_from_indexed_table`: Reads a byte from the buffer in a1; if negative it returns.
- `initialize_match_statistics_display_2`: Clears a large block of memory starting at a fixed address, then initializes multiple statistics tables by calling a helper routine with var.
- `initialize_match_statistics_display`: Clears a large block of memory starting at a fixed address, then initializes multiple statistics tables by calling a helper routine with various parameters (counts, values, masks) to set up player or team data structures.
- `write_bcd_digit_pairs_to_buffer`: Divides d1 unsigned by 10, adds 27 to both the quotient and remainder, and stores each as a byte at the buffer pointed to by a global pointer.
- `compare_and_accumulate_stats`: Calls a helper routine twice to obtain two values in d1 and d2, shifts indices d4 and d5 left by 5, then calls a copy routine with pointers derived from those indices and a global base pointer.
- `accumulate_stats_in_structure_entry`: Adds d1 to a word at offset 22 of a structure indexed by d0, adds d2 to a word at offset 24, and stores the difference at offset 28.
- `select_entries_and_format_stats`: Reads two word indices from a table indexed by a global value, sets corresponding bits in a bitmask register, calls a helper routine twice per iteration if both bits were clear, then copies four string pointers to fixed destinations.
- `copy_longwords_and_compare_ranges`: First copies 15 longwords from the buffer in a1 to the buffer in a2 using a loop.
- `copy_bytes_from_char_table`: Adds 27 to d0, masks to 6 bits, shifts left by 3, and uses the result as an offset into a table referenced via a global pointer.
- `store_word_nine_offsets_loop`: Loops d0 times: each iteration stores the 16-bit value from d1 at nine offsets (0, 42, 84, 126, 168, 210, 252, 294, and 336) from a0, then sets d1 to -1 and advances a0 by 2 bytes.
- `lookup_value_in_comparison_table`: Reads a word from a global variable, shifts it left by 4 to index into a table, then compares that value against pairs of words in the table for up to 4 entries.
- `frag_clr_moveq_lea_dbra_rts`: Short code fragment that clears a fixed memory address, then loads 31 into d0, then loads the address of a location in the code into a0, then loads the address of the memory at an offset from a0 into a0, then loads 13 into d1, then clears the memory at a0 (advancing a0), then loops back while counting down d1, then loops back while counting down d0, then returns.
- `run_main_game_loop_sequence`: Clears a global variable, sets bit 0 in it, writes to the COP1LCH hardware register, then enters a repeated sequence of clearing memory regions, calling lookup and copy fragments, reading from a table via a helper routine, and storing results.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 9406 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0.
- `copy_words_from_indexed_table`: Reads a byte from the buffer in a1; if negative it returns.
- `process_indirect_dispatch_entry`: A 24-instruction routine entered via an address taken from a table and called by one other routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `shift_word_tables_both_directions`: Shifts 32 words forward by 4 bytes in the first table at a PC-relative address, saving and re-storing the original first word at the end.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `shift_word_tables_conditional`: Conditionally on the zero flag, writes value 2 to a global byte and shifts 32 words forward by 4 bytes in a table at a PC-relative address, saving and re-storing the original first word.
- `process_display_list_entries`: Calls a helper routine to fill a byte table, then reads a word from offset 6 of a structure in a5, shifts it right by 1, and loops that many times calling two indirect function pointers loaded from global variables.
- `fill_byte_table_incrementing_values`: Reads a word from a structure indexed by d0 through a5 plus offset 8, adds 44 to it, then writes that byte into 13 locations spaced 12 bytes apart starting at an absolute address.
- `copy_word_blocks_to_four_planes`: Copies words from a source table to two destination areas in a tiled pattern, writing each word at four offsets separated by decimal 9406 bytes.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d3, then masks d3 with 143, then branches if the last result was not zero, then returns.
- `frag_adda_move_bpl_rts_bsr_lea_bra`: Short code fragment that adds an address to a0, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was not negative, then returns, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_adda_bra`: Short code fragment that adds a location in the code to a0, then jumps to another point in the code.
- `replicate_byte_across_four_planes`: Reads a single byte from a table at an absolute address indexed by d0 shifted left by 3, then writes that same byte into 6 locations spaced decimal 42 bytes apart in the buffer pointed to by a0.
- `compute_scroll_adjusted_positions`: Loads a pointer from a global address, reads two words at offsets 0 and 2, subtracts the words at offsets 16 and 18 respectively, then subtracts 4 from each result.
- `blend_bitmask_into_display_planes`: Computes a pixel position from two global scroll offsets, clamping each to a maximum, then calculates a byte offset into a display buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `reset_audio_and_dma_registers_2`: Writes constant values to several audio-related registers including period and volume for four channels, clears DMA control, and zeroes four memory locations in a table at fixed offsets.
- `reset_audio_and_dma_registers`: Writes constant values to several audio-related registers and clears several other memory-mapped registers and values in a table.
- `initialize_audio_channel_pointers`: Calls a routine once, loads the address of the Custom chip registers into a6, then sequentially loads three PC-relative addresses (at offsets 512, 546, and 580) into a3, calling a subroutine after each load to process an audio channel.
- `process_audio_channel`: Checks channel state, decrements a counter, processes audio data through a function call, and updates various audio parameters based on comparison results.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `decrement_counter_write_audio_dma`: Reads a word from the address in a3, ORs it with 32768, and writes the result to offset 150 of the structure in a6.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `manage_audio_channel_state`: Tests the sign of a word at offset 6 of a3; if negative it decrements that counter and writes the word at offset 0 ORed with 32768 to offset 150 of a6, or when the counter reaches zero it complements it and writes words from offsets 2 and 4 of a3 to offsets 156 and 154 of a6.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_two_counters_clear_byte`: Reads a word from a PC-relative address and branches if it is zero.
- `initialize_sprite_entity`: Reads sprite definition data from a table indexed by a global word, computes scaled position and size values using fixed-point multiplication, writes them into an entity structure including Custom chip register offsets for display control, sets interrupt enable and DMA control registers, stores a handler pointer, and clamps a counter field to a maximum of 64.
- `process_sprite_command_stream`: Processes a command byte stream for an entity structure in a4, handling special commands (stop, set global variable, set sound volume) and dispatching sprite sub-commands via a lookup table; when a new sprite is activated it sets display priority, copies position data, computes a scroll offset from a multiplication table, and initializes animation frame timers and repeat counters.
- `dispatch_sprite_command_bytes`: Reads a command byte from the stream in a3 and dispatches on its value: values below 136 are masked to 3 bits, used as an index into a table, and resolve to an address stored at offset 14 of the structure in a4.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `advance_sprite_animation_frame`: Tests bit 6 of a flags byte at offset 64 of the structure in a4, then decrements two countdown bytes at offsets 62 and 63; when both reach zero it reads a byte from the buffer pointed to by offset 58, advances that pointer, stores the low 3 bits into offset 62 as a new sub-frame counter, and computes a frame index by shifting the byte right by 3, masking to 5 bits, and adding the value at offset 23.
- `check_sprite_flag_and_set_byte`: Loads a byte from offset 64 of the structure in a4, shifts it left by 3 and masks to 8 bits to index into a table at a PC-relative address.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `update_animation_frame_timer`: Decrements a frame timer at offset 48 of the structure in a4; when it reaches zero, reloads it from offset 49, decrements a repeat counter at offset 51, advances a position accumulator at offset 54 by a velocity from offset 52, clamps the result to 0–64, and calls a routine to reset audio and DMA registers.

### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:bollocks#unpacked

- `store_exception_vector_and_trap`: Loads the address of a PC-relative data location into a0, stores that pointer to the global variable at offset 132 in the supervisor base page, then executes trap number 1 and returns.
- `initialize_video_and_copy_display_buffer`: Disables interrupts, sets COP1LCH to 32767, DDFSTRT/DIWSTRT for display geometry, DMACON to enable DMA, then copies a display buffer from chip RAM at a fixed address into three interleaved planes in fast RAM starting at a fixed address using a loop of 4011 iterations with stride 9407 words between planes.
- `frag_cmpi_bne_clr_tst_moveq_jsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then calls another routine, then jumps to another point in the code.
- `wait_for_counter_and_call_routines`: Waits in a loop until a global word counter wraps around by adding 2 and comparing equal, then calls a routine at a fixed address with argument 1.
- `copy_joystick_and_sum_buttons`: Reads four bytes from consecutive PC-relative addresses, copies them individually to a global buffer starting at a fixed address.

### unit:u0#packproof-None#unpacked

- `frag_movem_move_bsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a7 to a fixed memory address, then calls another routine (4 times in a row), then copies a fixed memory address to a7, then restores saved registers from the stack, then returns.
- `save_chip_registers_and_disable_dma`: Calls another routine, opens graphics.library via exec.OldOpenLibrary and saves the library pointer, calls exec.Forbid and exec.SuperState saving the result.
- `restore_chip_registers_and_reenable`: Calls another routine, then restores INTENA, INTREQ, DMACON and ADKCON from saved global values with bit 15 set.
- `run_frame_update_loop`: Waits until bit 1 of the vertical horizontal position status register is clear, then calls several subroutines for display blitting, sprite row updates, collision data, transform matrix computation, and audio.
- `display_blitter_message_screen`: Sets up BltCon0, BltApth and BltSize registers for a blit of 1111 words from a fixed source.
- `frag_move_clr_swap_rts`: Short code fragment that copies an address to a fixed memory address, then copies 2 to a fixed memory address, then clears a fixed memory address, then copies an address to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then copies 2967 to a fixed memory address, then returns.
- `blit_sprite_rows_with_loop`: Sets up BltCmod to 46 and BltCon0/BLT1LCH registers, then loops 22 times over rows.
- `update_position_and_fill_array`: Adds a delta value to a global position word and wraps it within bounds of 720 (subtracting or adding 720 as needed).
- `swap_pointers_and_clear_sprite_bits`: Swaps two longword pointers at a PC-relative location and updates related fields at another structure with the old value plus 44.
- `update_collision_data`: Loops 80 times, computing scaled screen coordinates from object positions using a lookup table, stores valid pointer-bit pairs into an output buffer, and sets bit flags in sprite bitmaps based on depth thresholds.
- `compute_transform_matrix_elements`: Advances three global index variables (decrementing one by two, another by four, incrementing a third by four), then loads six word values from a lookup table at even offsets using those indices masked to the range zero through 1022.
- `initialize_graphics_resources`: Initializes graphics data tables by copying and negating word values, clears chip memory buffers at addresses a fixed address and a fixed address, allocates a 200-by-320 chunk via CreatePool, creates a bitmap layer with dimensions 200 wide by 320 tall, loads font data from a table of strings using the graphics library, and sets up pointer tables for sprite or tile data.
- `frag_bset_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then calls another routine, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_lea_cmpi_bne_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a3, then compares the memory at a3 with 1, then branches if the last result was not zero, then returns.
- `initialize_audio_channels`: Initializes audio channel data structures by clearing memory, calculating addresses based on offsets, and setting up audio hardware registers with predefined values.
- `frag_lea_tst_beq_move_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address, then copies 15 to a fixed memory address, then clears the memory at a0, then returns.
- `update_audio_and_check_triggers`: Configures four audio channels by writing channel numbers (1, 2, 8, 4) to a global variable and calling a setup routine for each with its data table, hardware register address at a fixed address-a fixed address, and state pointer.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `process_sprite_animation_frame`: Processes sprite animation data by reading frame indices from lookup tables, calculating display properties including horizontal offsets and color registers, then writes DMA control values to configure blitter operations for rendering.
- `update_audio_channels`: Updates audio channel registers for four sound channels based on state transitions and data pointers, writing channel addresses and lengths to hardware registers.
- `frag_lea_adda_neg_rts`: Short code fragment that loads the address of a location in the code into a0, then adds the memory at an offset from a0 to a0, then loads the address of a location in the code into a6, then adds the memory at a6 to a0, then negates the memory at a0, then returns.
- `mix_two_sample_buffers`: Checks two separate count fields in a structure; if a count is non-zero and its corresponding internal counter is zero, it initializes the counter and performs a loop that averages two 32-byte sample buffers into a third destination buffer by adding a bias of 128 to each sample and using a wrapping index.

### Gary Lineker's Hot-Shot! (1990)(Gremlin)[cr Oracle].adf:01.oracle (raw code file, load address unknown)

- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `initialize_audio_parameters`: Sets up audio channel parameters by writing specific values to hardware registers, initializes volume and period settings for four audio channels, and performs arithmetic operations to calculate updated parameter values.
- `reset_audio_channels_and_clear_table`: Loads the custom chip base address into a6, writes fifteen to each of four audio period registers at offsets 150, 166, 182, and 198, then zeroes four volume registers at offsets 168, 184, 200, and 216.
- `process_audio_channel_2`: Checks channel state, decrements a counter, processes audio data through a function call, and updates various audio parameters based on comparison results.
- `advance_audio_channel_period`: Tests the signed repeat counter at offset 6 of the structure in a3; if non-negative it ORs bit 15 into the period word from offset 0 and writes it to the audio period register at offset 150, then decrements the counter.
- `frag_move_add_rts_2`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `advance_audio_channel_with_stop_check`: Tests the signed repeat counter at offset 6 of the structure in a3; if non-negative it decrements the counter and, when still nonzero, ORs bit 15 into the period word from offset 0 and writes it to the audio period register at offset 150.
- `decrement_counters_and_flip_sign_2`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits_2`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_counters_and_clear_flag`: Reads a 16-bit word from a PC-relative address into d0 and branches if it is zero.
- `initialize_player_structures`: Stores a global pointer, sets control words to 64 and 0, looks up source data from two indexed tables using the input in d0, then branches to another routine with parameters including negative one, 64, and zero.
