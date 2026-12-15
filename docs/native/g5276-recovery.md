# Game 5276 (Thunder Blade (1989)(Mindscape)(US)[cr Melnok]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05276). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (923760 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 80 raw-word lines |
| Functions named and described | pass, 147 of 147 named (0 author symbols), 147 of 147 described (59 by rule, 77 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1489 of 1489 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3930 of 3931 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 34177 |
| code | 29022 |
| data | 857997 |
| padding | 4 |
| unused | 2560 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf:bootblock | 1 | 11 | 1 |
| logged disk load from Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf boot-block load | 1 | 32 | 4 |
| logged disk load from Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf boot-block load | 1 | 119 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2999 | 93 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 313 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 396 | 25 |
| Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf bytes 23040-28672 (code never loaded by a reference run) | 1 | 53 | 1 |
| Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf bytes 32768-33280 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: the boot block reads 1024 bytes from disk offset 0 to an address (found statically); recovered as a unit
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: the boot block reads 20992 bytes from disk offset 781312 to an address (found statically); recovered as a unit
- runtime segment an address: 910 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 218 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 353 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: bytes 23040-28672 look like code no run loaded: recovered position-independently (load address unknown)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: bytes 32768-33280 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement, 1 immediate
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: 4 logged loads cover 28160 bytes of the image
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: 40 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 2-41 (bytes 1024-21504) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.81)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 86-844 (bytes 44032-432640) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.96)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 854-1471 (bytes 437248-753664) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.83)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 1473-1521 (bytes 754176-779264) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.58)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 1524-1524 (bytes 780288-780800) outside the filesystem hold data, not code (opcode density 0.020, entropy 3.21)
- Thunder Blade (1989)(Mindscape)(US)[cr Melnok]/Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf: blocks 1567-1759 (bytes 802304-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- 2 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf:bootblock

- `load_boot_disk_sectors`: Sets up two DoIO disk-read requests via the Exec base in a6: the first reads 1024 bytes from sector 0 of track 112 into chip memory at a fixed address, and the second reads 20992 bytes starting at sector 192 on track 117 into chip memory at a fixed address.

### logged disk load from Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf boot-block load

- `load_disk_sectors_set_vector`: Performs two DoIO disk reads: the first transfers 12800 bytes from sector 0 of track 96 into chip memory at a fixed address, and the second transfers 2048 bytes from sector 1024 on track 80 into chip memory at a fixed address.
- `frag_move_bra`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address, then copies 8192 to the status register, then jumps to another point in the code.
- `frag_lea_move_sub_bne_jsr_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2048 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_ori_subi_jsr_move_jmp`: Short code fragment that merges 124 into the memory at an offset from a4, then subtracts 36 from d0, then calls another routine, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 20992 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf boot-block load

- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_frame_and_check_mode`: Calls four subroutines in sequence, then tests a global variable at offset 350; if it is zero the routine returns.
- `dispatch_scene_render_mode`: Reads a global mode variable and dispatches to different rendering paths based on its value (zero, one, two, or four).
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_bitplane_copy_by_index`: Shifts the index in d0 right by 2 and checks it is less than 18; if so, calls a blitter copy routine with that quotient and computes a source buffer address from the remainder (masked to 2 bits, multiplied by 640) added to a base pointer in a0.
- `configure_blitter_four_chunk_copy`: Checks a global mode variable; if it equals 4 or 7 uses a fixed blitter size of 9234, otherwise computes the size by shifting a global value left by 6 and OR-ing with 18.
- `update_blt_copper_display`: Updates a global wave counter, scans 48 entity slots for active entries matching specific types or a target ID, then configures four Blitter channels with calculated source and destination chip memory pointers.
- `find_minimum_entity_field_value`: Checks a global flag; if nonzero it scans 48 entity slots of stride 34 bytes, skipping inactive or type-255 entries, and finds the minimum unsigned value at word offset 0, setting a result register to -1 if any match is found.
- `dispatch_entity_type`: Reads a 16-bit type field at offset 8 of the structure pointed to by a0 and compares it against constants 3, 61, 64, 70, 71, and 72, branching to the corresponding handler for each match.
- `compute_camera_position_offset`: Computes a camera or viewport position offset by branching on a global mode variable, reading signed 16-bit values from offsets within the structure in a0, and applying conditional adjustments with constants such as 144, 72, and 96.
- `scale_value_by_divisor`: Reads a signed 16-bit value from offset 10 of the structure in a0, doubles it, and adds 16 to form a divisor; shifts d0 left by 4 bits to form a numerator.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `select_terrain_layer_and_blt`: Selects a terrain layer index (0 through 15) by comparing a 16-bit value from d1 against a descending series of thresholds, storing the result at offset 10 of the structure in a0.
- `render_terrain_blt_sequence`: Checks a global state variable against thresholds using values from a structure, then performs four blit operations via the Amiga copper to draw terrain strips.
- `initialize_terrain_scroll_parameters`: Branches on a global mode variable at offset 124; when equal to 1, stores two global values into a local structure and decrements a counter at offset 134 by 10.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_scroll_frames`: Performs two Amiga blit operations controlled by a global state variable.
- `update_terrain_scroll_and_blit`: Updates terrain scroll state by clamping two pairs of global values (resetting negatives to zero, capping at 28), then computes a blit destination address from a segment index and calls the terrain tile block blitter routine.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Computes source and destination addresses for a terrain tile block by indexing into lookup tables using a segment index from the caller's argument structure, adjusting for horizontal and vertical scroll offsets with wrapping.
- `blt_copy_four_bit_planes`: Disables DMA, waits for any in-progress blit to finish, then configures the blitter to copy four chunks of 32768 bytes each from a source buffer (in a5) to a destination buffer (in a4) using BLTCON0 value 2544 (copy mode with all four bit-planes enabled), full first and last minterm masks, and the blit modulo set to the caller-supplied D0 value.
- `blit_four_channel_block`: Configures the Amiga blitter with a line mode of 4042 and sets all four channel modulo registers to a value derived from a word in d6.
- `unpack_word_table_to_bitplanes`: Reads 16-bit words sequentially from a source table pointed to by a4 and scatters them into four separate bitplane destination buffers in A0, writing each word at successive offsets of 8192 bytes within its plane, with the loop repeating until all entries are distributed.
- `compute_scroll_offset_and_copy_data`: Computes a scroll offset from two global variables, derives a source pointer into a table at a fixed address and a destination pointer offset within a buffer, then copies data in a loop of 36-byte chunks across three rows using byte-by-byte moves with four-byte pointer increments.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `call_conversion_routine_six_times`: Saves all data and address registers on the stack, calls another routine four times in succession, then sets d1 to 32 and calls a scaling routine, sets d1 to 44 and calls that same scaling routine again, and finally restores all registers before returning.
- `convert_binary_to_bcd`: Shifts a 32-bit value formed by combining d0 and d1 left four times, then extracts the low nibble of d1, adds forty-eight to it, and if the result is fifty-four or greater adds seven more.
- `scale_position_and_expand_bitmask`: Calls a camera offset computation routine, then scales a value in d0 by shifting left 6 bits, masking to 16 bits, and dividing by a global divisor at offset 256.
- `load_mission_layout_data`: Reads a global mission index at offset 374, divides it by three to store a sub-index at offset 388, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 370, camera or scroll bounds into offsets 450 and 496, an altitude or depth value into offsets 494 and 496, and a terrain or object data length into offset 454.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_objects_from_spawn_table`: If a global mode variable is not 2, loops over a table of 48 structures spaced 34 bytes apart and marks any whose type at offset 8 is not 62 and whose position word at offset 0 is below a computed threshold as free by setting the type to 255.
- `clear_structure_fields_conditionally`: Loops 48 times over a table of structures spaced 34 bytes apart, checking if the word at offset 8 equals 255.
- `initialize_object_from_type`: Clears a 16-bit field at offset 26 of the structure in a1, then compares the type word at offset 8 against several constant values and branches to different handlers for each match.
- `initialize_structure_from_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of a structure in a1.
- `copy_fields_and_call_helper`: Copies the pointer in a1 into a4, calls another routine, and branches away if it returns non-zero.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `set_interrupt_mask_test_bits`: Raises the interrupt priority level to 7, then sets individual bits in several global byte and word variables via indexed offsets from a4, a6, a7 and the stack pointer using constants 38, 53, 54, 55 and 56.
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
- `update_sprite_state_and_blit`: Updates a global state variable through a multi-state machine, iterating over a sprite descriptor table to reset or decrement per-entry counters, then programs four Amiga blitter channels with source and destination chip-memory addresses selected from lookup tables based on the current state and animation frame, performing repeated blit passes in a loop.
- `copy_strided_word_blocks`: Computes a source offset by masking the low nibble of a word at offset 4 of the structure in a0, multiplying it by two values from the descriptor in a6, and adding the result to a1.
- `copy_word_blocks_with_stride`: Copies 5 words (10 bytes) from the source pointer in a1 to the destination pointer in a2, then advances the destination by 64 bytes and repeats this process for a count specified in d7.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `render_blt_sprite_frame_2`: Selects sprite data via table lookups, initializes four Amiga blitter channels with specific mode and control registers, then loops four times issuing DMA waits while advancing source and destination pointers by 8000 bytes each iteration to transfer sprite graphics into chip memory.
- `save_two_words_to_structure`: Saves registers d0 and d1 on the stack, calls another routine that returns a value in d0, masks that value with 7, and branches away if the result is nonzero.
- `configure_display_based_on_mode`: Checks a global mode variable against values 2, 5, and 8 to select a base address from a table.
- `render_blt_copper_wait`: Checks a global state variable and returns if not equal to 2, otherwise enters a loop scanning a table for sentinel values.
- `render_blt_sprite_frame`: Based on a global state variable selecting sprite parameters (source offset, destination offset, and animation frame), it programs the Amiga blitter to copy four 4-pixel-wide vertical slices from chip memory to another chip memory region, using copper-wait synchronization between each slice transfer.
- `shift_array_elements_forward`: Saves the first two longwords of an array pointed to by a0, then shifts all subsequent elements backward by one position in a loop that runs 14 times.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_sprite_frames_via_blt`: Selects source and destination chip-memory addresses and a blt size based on a global animation frame counter, then programs the Amiga blitter to copy four consecutive sprite frames using a 32-pixel horizontal stride between lines.
- `render_blt_frame_with_state_dispatch`: Dispatches on a global state variable: for certain states it copies sprite data into a chip-memory table via word moves, then programs the Amiga blitter with a copy mode to transfer four rows of sprite graphics from a source plane to a destination address selected by the current state and an animation frame index.
- `update_blt_sprite_display_2`: Manages a state machine via a global variable, selecting sprite data from a lookup table based on the current state and additional conditions, then configures the Amiga blitter to copy two rows of five words each from chip memory to a display buffer using custom DMA and blitter registers.
- `update_blt_sprite_display`: Performs a 32-longword bitwise blend between two source buffers using a mask table, or configures four Blitter DMA passes to copy sprite data from chip memory to a destination buffer based on a global state variable and lookup tables.
- `blend_pixels_with_mask`: Loops 31 times to perform a bitwise blend operation on longwords from three sources: a destination buffer at a0, a mask table at a2, and a control mask at a1.
- `frag_lea_adda_move_addi_rts`: Short code fragment that loads the address of a fixed memory address into a3, then adds an address to a3, then copies 18176 to d0, then adds 401 to d0, then copies d0 to the memory at an offset from a3, then returns.
- `shift_array_elements_backward`: Saves the first two longwords of an array pointed to by a0, then shifts all subsequent elements forward by one position in a loop that runs 14 times.
- `blit_four_sprite_frames`: Updates a global frame counter that cycles through values zero to two, then selects source and destination chip-memory addresses from lookup tables based on the current frame index and a secondary state variable.
- `configure_display_mode_and_blit`: Branches on a global mode variable to set viewport parameters, copies display data blocks between source and destination tables indexed by a computed offset, then configures the Amiga blitter with specific control registers and performs a DMA-synchronized bitblt operation using copper-wait synchronization.
- `update_blitter_display_config`: Copies two 80-byte blocks of display data between tables indexed by a parameter, then conditionally processes entries based on a global flag.
- `configure_blitter_display_buffers`: First performs a serial right-shift across five 16-bit words in structures pointed to by a0 through a3, propagating carry bits between words.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `rotate_and_check_word_boundary`: Adds a value from a4 to d2, swaps the upper and lower words of d2, and tests if the upper word is zero.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_right_bit_pattern`: Adds a base address to an offset in d3, swaps the halves, and tests for zero.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_left_bit_pattern`: Adds a base address to an offset in d3, swaps the halves, and tests for zero.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_right_bit_pattern_alt`: Adds a base address from a4 to an offset in d2, swaps the halves, and tests for zero.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `select_handler_and_compute_ratio`: Adds a constant of 5000 to values in d6 and d4, then compares them for equality; if equal it loads a default address into a0 and returns.
- `set_scroll_state_and_call_terrain_blt`: Compares a global variable against constants 3 and 6, branching to other code on a match or returning if neither matches; otherwise it writes the values 512 and 152 into offsets 2 and 20 of a structure reached via a PC-relative address, calls another routine, then overwrites offset 2 with 768 and offset 20 with 150.
- `render_terrain_blt_rows`: Updates a terrain scroll state by incrementing a counter, calling a camera offset routine and a terrain scroll advance routine, then loops over four rows to set up Amiga blitter registers with source and destination chip-memory pointers and a function code of 4042, performing four blit transfers per row while waiting for DMA readiness between each.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `initialize_disk_command_buffer`: Checks that a global state word equals 6, then builds a command structure by writing offset values into fields at offsets 2, 4, and 0 of a local buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_move_jsr_bra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to a1, then copies the memory at a0 (advancing a0) to d0, then copies a1 to a0, then calls another routine, then jumps to another point in the code, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_disk_drive_system`: Saves the incoming pointer into a global structure, checks a status byte at offset 44, and if it equals -1 sets it to -2 then loops over three disk drives storing each drive index at offset 20 of the structure.
- `unpack_disk_sector_header`: Multiplies an index in d0 by 6 to address a table entry, reads a 32-bit value from the table, and stores it at offset minus 4 from a4.
- `frag_move_moveq_cmp_beq_dbra_rts`: Short code fragment that copies the memory at an offset from a4 to d4, then loads 3 into d1, then compares d4 with an indexed entry from a4, then branches if the last result was zero, then loops back while counting down d1, then loads 255 into d1, then returns, then copies d1 to the memory at an offset from a4, then loads 0 into d1, then returns.
- `initialize_disk_drive_units`: Loops with a counter in d5 starting at 3, storing it at offset 20 of a4.
- `poll_hardware_with_retry_loop`: Saves the byte at offset 27 of the structure in a4, then enters a loop that clears bit 1 of the register at a6, sends value 61440 via a subroutine call twice, and tests bit 7 of that register; if bit 7 is set it sets bit 1, sends the value again twice, and retries using d1 as a countdown.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a6, then branches if the last result was not zero, then returns.
- `frag_move_and_ori_rts`: Short code fragment that copies a fixed memory address to d4, then masks d4 with 192, then merges 8 into d4, then copies d4 to a fixed memory address, then copies 127 to a fixed memory address, then returns.
- `frag_move_moveq_addq_bclr_ori_andi_and`: Short code fragment that copies the memory at an offset from a4 to d4, then loads 255 into d1, then adds 3 to d4, then clears bit d4 of d1, then merges 249 into the memory at a5, then masks the memory at a5 with 135, then merges 120 into the memory at a5, then masks the memory at a5 with 127, then masks the memory at a5 with d1, then returns.
- `frag_bsr_tst_bne_move_rts`: Short code fragment that calls another routine, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then calls another routine (3 times in a row), then returns.
- `frag_move_and_lsr_btst_beq_rts`: Short code fragment that copies d7 to d6, then masks d7 with 255, then copies d7 to a fixed memory address, then shifts d6 right by 8, then copies d6 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_btst_beq_bra_rts`: Short code fragment that copies 2863 to d7, then calls another routine, then tests bit 4 of the memory at a6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then copies 0 to an indexed entry from a0, then returns.
- `frag_ori_bra`: Short code fragment that merges 2 into the memory at a5, then jumps to another point in the code.
- `frag_andi_bclr_nop_bset_move_bsr_rts`: Short code fragment that masks the memory at a5 with 253, then clears bit 0 of the memory at a5, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a5, then copies 2863 to d7, then calls another routine, then returns.
- `compute_track_and_sector_index`: Divides a position counter at offset 22 of a4 by 11 to get a track value.
- `seek_track_to_target_position`: Reads a target track from offset 20 of a4 and compares it with the current track at offset 32 plus twice that index.
- `configure_floppy_disk_controller`: Writes to Amiga custom chip registers to set up the floppy controller: DSKLEN to 16384, DSKSYNC to 17545, DSKPTH from a pointer at offset 12 of a4, then configures ADKCON in two steps, enables DMA via DMACON, sets INTREQ to request interrupt 2, and writes DSKLEN twice more before calling a subroutine.
- `frag_move_btst_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was zero, then copies 2 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.
- `decode_mfm_sector_from_track`: Scans a raw MFM track buffer pointed to by offset 12 of a4 for the sync pattern 17545, up to 11 sectors.
- `copy_bytes_with_remaining_count`: Copies bytes from a source pointer at offset 8 of the structure in a4 to a destination pointer at offset 10, decrementing a remaining count stored at offset -4 each iteration.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_scroll_and_entity_timers`: Sets bit 1 in CIAA_PRA, writes 1920 to INTENA, then adds a byte from a table to a global scroll counter at offset 164 of a structure; on carry it toggles a direction flag at offset 170 and writes either 0 or 128 into a bitmap buffer indexed by a position counter at offset 167.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_dma_and_blitter_position`: Computes an offset into custom chip registers from a byte at offset 38 of the structure in a0, then updates DMA control and blitter position values for multiple sprite or object entries.
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_wrapped_byte_index`: Reads a byte from offset 1 of the structure in a0, adds 2 to it, and compares the result against the byte at offset 6; if they are not equal it branches away.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `process_command_stream_opcode`: Decrements a countdown byte at offset 17 of the structure in a0 and returns if it is not yet zero, otherwise masks the flags byte with decimal 80 and reads the next opcode byte from a command buffer pointed to by a3 plus a word offset stored at offset 2.
- `process_command_stream_bytes`: Reads bytes from a command stream pointed to by a1, storing two of them into offsets 168 and 169 of the structure in a3 and incrementing a 16-bit counter at offset 5342.
- `reset_stream_position_state`: When a flag at offset 36 of the structure addressed by A0 is clear, it resets a counter field, sets a state byte to two and stores a value into a global.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `decrement_counter_and_write_dma`: Multiplies a value from a register by ten, then, when a counter byte at offset 37 of the structure addressed by A0 is nonzero, decrements that counter.
- `clear_and_set_globals_2`: It clears several global variables and writes fixed values into two more of them.
- `write_table_entry_to_slot`: Uses the low two bits of d1 multiplied by 40 to select one of four 40-byte slots in a global table, clears byte at offset 36, stores d0 as a byte at offset 29, then reads a word and a longword from a lookup table indexed by d0 times 18 into offsets 30 and 32 of the selected slot, and finally writes -1 as a word to offset 36.
- `frag_move_andi_lsl_addi_lea_movea_rts`: Short code fragment that copies a0 to the stack, then masks d0 with 255, then shifts d0 left by 3, then adds 256 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies the top of the stack to a0, then returns.
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `clear_bits_in_four_bytes`: Clears bit (d0 AND 7) in each of four consecutive bytes at offsets -1 through -4 relative to a5, reading back each byte from a0 at the corresponding negative offset after clearing.

### Thunder Blade (1989)(Mindscape)(US)[cr Melnok].adf bytes 23040-28672 (code never loaded by a reference run)

- `initialize_hardware_and_clear_globals`: Begins with 46 no-op instructions (ori.b #0,d0), then writes -1 as a word to an absolute address, clears four bytes at spaced global addresses separated by 40 bytes each, writes -1 as a word to another absolute address, and returns.
