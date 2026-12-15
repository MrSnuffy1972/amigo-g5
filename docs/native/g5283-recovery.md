# Game 5283 (Thunder Blade (1989)(U.S. Gold)(US)[budget][0948]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05283). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4329400 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 81 raw-word lines |
| Functions named and described | pass, 157 of 157 named (0 author symbols), 157 of 157 described (72 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1302 of 1302 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3602 of 3603 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1680364 |
| code | 14452 |
| data | 836438 |
| padding | 2 |
| unused | 1798144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)(US)[budget][0948].adf:bootblock | 1 | 13 | 3 |
| Thunder Blade (1989)(U.S. Gold)(US)[budget][0948].ipf#adf:bootblock | 1 | 13 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2999 | 107 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 181 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 397 | 26 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)(US)[budget][0948]/Thunder Blade (1989)(U.S. Gold)(US)[budget][0948].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: AmigaDOS; T1.0-39.1: Unformatted*; T40.0-40.1: AmigaDOS; T41.0-66.1: Unformatted*; T67.0-79.1: Unformatted)
- runtime segment an address: 886 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 97 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 319 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement, 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)(US)[budget][0948].adf:bootblock

- `branch_to_code_and_trap`: Unconditionally branches forward over three subsequent instructions, then loads the address of a location four bytes ahead into a0, stores that pointer into a global variable at offset 128, and executes a trap instruction.
- `frag_lea_movem_move_eor_dbra`: Short code fragment that loads the address of a location in the code into a1, then copies several registers to or from memory, then copies d2 to the memory at an offset from a0 (2 times in a row), then loads the address of a location in the code into a3, then exclusive-ors d1 into the memory at a3 (advancing a3), then loops back while counting down d0.
- `frag_cmp_beq`: Short code fragment that compares d6 with the memory at a3, then branches if the last result was zero.

### Thunder Blade (1989)(U.S. Gold)(US)[budget][0948].ipf#adf:bootblock

- `store_address_and_trigger_trap`: Loads a PC-relative address into a0, stores that value into a global variable at absolute address 128, then executes a trap instruction number 0.
- `frag_lea_movem_move_eor_dbra_2`: Short code fragment that loads the address of a location in the code into a1, then copies several registers to or from memory, then copies d2 to the memory at an offset from a0 (2 times in a row), then loads the address of a location in the code into a3, then exclusive-ors d1 into the memory at a3 (advancing a3), then loops back while counting down d0.
- `frag_cmp_beq_2`: Short code fragment that compares d6 with the memory at a3, then branches if the last result was zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_frame_update_and_cycle_counter`: Calls four subroutines in sequence, then tests a global word at offset 374; if it is zero the routine returns early.
- `dispatch_game_state_update`: Reads a global state variable and branches to different logic paths based on whether it equals zero, one, two, or four.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `dispatch_scroll_and_blit`: Divides the low word of d0 by 4 and compares the quotient to 18; if less, it calls a blitter copy routine with that quotient and an address computed from the remainder bits scaled by 640 added to a0, then conditionally calls another routine when the quotient is nonzero.
- `copy_four_bit_planes_loop`: Checks a global variable for values 4 or 7 to select a blitter size word, then disables DMA, waits for the blitter to become idle, and configures the blitter with full first- and last-word masks.
- `update_blt_chip_registers`: Computes source, destination, and mask chip-memory addresses based on a global wave index and a lookup table, then programs four Amiga blitter channels with those pointers and transfer parameters in a loop of four iterations, waiting for the DMA to become idle between each setup before re-enabling it at the end.
- `find_minimum_object_field_value`: Checks a global flag to select one of three search modes over a table of 48 entries each 34 bytes apart.
- `dispatch_object_type_handler`: Reads a 16-bit type field at offset 8 of the structure pointed to by a0 and branches to one of several handlers based on its value, handling values below 3 separately and dispatching on specific type codes otherwise.
- `compute_scroll_speed_and_offset`: Computes a scroll speed value by selecting a base offset from a table indexed by a phase counter, then adjusts it based on game state flags and difficulty settings.
- `scale_value_by_divisor`: Reads a word at offset 10 of the structure in a0, doubles it, and adds 16 to form a divisor.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `select_scroll_phase_and_blt`: Selects a scroll phase value (0 through 15) by comparing a speed parameter in d1 against a descending series of thresholds, storing the result at offset 10 of the structure in a0.
- `render_tilemap_layer_blits`: Checks game state flags at offsets 4 and 14 of the structure in a0, returning early if conditions are not met, then increments a global phase counter and selects source tile addresses and destination chip-memory offsets from lookup tables based on that phase.
- `select_scroll_phase_and_base`: Checks a game-mode flag, optionally initializes a scroll structure from two global values, then selects a base pointer and speed offset from a lookup table indexed by a phase value derived from the mode and player input.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_explosion_frame_sprites`: Selects sprite dimensions and source offsets from a global frame counter and a difficulty flag, then performs two blit passes via the copper to draw explosion or effect frames onto the display.
- `update_scroll_and_blit`: Updates global scroll offsets by calling a helper that reads a scroll index from offset 20 of a caller structure and adjusts horizontal and vertical scroll values via table lookups, then clamps two pairs of global values (at offsets 296 and 300) to a maximum of 28 or resets them to zero if negative.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_scroll_offset_chunk`: Reads a scroll index from offset 20 of the caller's structure, adjusts global horizontal and vertical scroll offsets by table entries indexed by that value, then clamps the resulting pixel offsets to screen boundaries with early exits if they go out of range.
- `blt_copy_four_bit_planes`: Disables DMA by writing to DMACON, waits for blitter idle via DMACONR, then configures the blitter with a 16-bit first-word mask and a minterm function of 2544 (A AND B OR C) and copies four chunks of data from a source buffer in a5 to a destination buffer in a4, advancing both pointers by 32768 bytes between each chunk using the modulo value passed in d0.
- `blit_word_to_five_bitplane_layers`: Uses the Amiga blitter to copy a block of 16-bit words from a source buffer into five separate destination bitplane layers spaced 32768 bytes apart, repeating the blit operation five times with each pass advancing both source and destination pointers by that spacing.
- `expand_sprite_tile_planes`: Loops through 60 source words at the pointer in a4, copying each word into five separate destination planes spaced 8000 bytes apart from the base in a0, with each successive group of 5 offset by an additional stride held in d7, writing a zero terminator after every group of four plane copies.
- `compute_sprite_tile_offset`: Reads two global word variables, divides each by 16, and combines them into a base address in a2 (the first scaled by 64, the second doubled).
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `format_hex_and_print_punctuation`: Saves all data and address registers, calls a hex-conversion routine four times to process successive nibbles of a value, then calls another routine twice with d1 set to 32 (space) and 44 (comma) respectively, before restoring all registers and returning.
- `convert_binary_to_hex_ascii`: Shifts a 32-bit value formed by register d0 (upper word) and d1 (lower word) left one bit at a time, extracting each 4-bit nibble into d1, then converts each nibble to its ASCII character by adding 48, adjusting by an additional 7 for values above 9 to produce hexadecimal digits A through F. The routine ends with a trap instruction.
- `trigger_trap_exception_d13`: Executes a single trap instruction with vector number 13 (13), passing through the current value in d0 unchanged; called from three other routines.
- `dispatch_level_setup_index`: Divides a global counter at offset 176 by 3, stores the quotient back to offset 184, then uses the original value as an index into a chain of twelve branches.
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
- `spawn_entities_from_spawn_queue`: If a game-mode flag does not equal 2, scans up to 48 entity slots of 34 bytes each and marks expired ones (type field at offset 8 below a threshold) with sentinel value 255.
- `scan_struct_array_for_sentinel`: Loops up to 48 times over a table of structures spaced 34 bytes apart, checking the word at offset 8 of each.
- `initialize_entity_from_type_table`: Clears the 16-bit field at offset 26 of the structure in a1, then dispatches on the type word at offset 8: types below 2 fall through to a large block that performs blitter DMA transfers using chip memory addresses derived from lookup tables; type 61, 70, 71, or 72 branch to separate handlers.
- `initialize_structure_from_index_table`: Stores 32768 at offset 26 and 16 at offsets 28 and 30 of the structure in a1, then uses the word at offset 14 as an index (shifted left by 3) to look up two values from separate tables and stores them at offsets 16 and 22.
- `copy_fields_and_initialize_structure`: Copies the source structure in a4 into the destination in a1 by transferring words at offsets 0, 2, and 14, then decrements the word at offset 0 by one and the word at offset 4 by two.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `disable_interrupts_test_bits`: Raises the processor interrupt priority level to 7, then writes immediate values into several memory locations via pointers in registers a2, a4, a6 and a7 at various offsets.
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
- `select_data_table_by_index`: Tests a zero-based index in d0 against values from zero through fifteen using a sequence of decrement-and-branch checks.
- `update_blt_scroll_and_sprites`: Updates a global frame counter cycling through three states, iterating over a linked list of sprite descriptors (stride 6 bytes, sentinel value) to select visible entries within a horizontal window and trigger per-sprite blitter operations.
- `copy_strided_word_blocks`: Computes a source offset by masking the low nibble of the word at offset 4 in a0, multiplying it by two values from the descriptor in a6, and shifting left by one, then adds that to a1.
- `copy_word_blocks_with_stride`: Copies 5 consecutive words from the source in a1 to the destination in a2, then advances the destination pointer by 64 bytes.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `update_blt_screen_scroll`: Updates a global state variable cycling through values zero to two, then computes source and destination chip memory addresses based on that state and a scroll offset from a nearby table.
- `update_scroll_and_store_result`: Saves registers d0 and d1 on the stack, calls a scrolling routine whose return value in d0 is masked with 7, and branches away if the result is nonzero.
- `select_and_copy_data_by_mode`: Checks a global mode variable against values 2, 5, and 8 to select one of three table offsets.
- `update_blt_sprite_display`: Checks a global state variable, performs a linked-list traversal using sentinel values of -21958, then configures the Amiga blitter in copy mode to transfer four rows of sprite data from chip memory to a display buffer at address a fixed address, using DMA wait synchronization between each row transfer.
- `render_blt_copper_sprite_layer`: Depending on a global state variable, either shifts two longwords into a circular buffer via array-shift calls or renders four sprite layers using the chipset blitter and copper.
- `shift_array_elements_forward`: Saves the first two longwords at the array in a0, then shifts all subsequent elements forward by one position over 14 iterations.
- `frag_move_dbra_rts`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `blit_scroll_frames_via_blt`: Updates a global frame counter with wraparound at three, conditionally resets it to negative ten and writes a value of ninety-one into a structure field when the counter equals one, then selects source and destination chip-memory addresses and a size from lookup tables based on the counter value.
- `render_blt_sprite_frames`: Manages a global frame counter with wraparound at three, conditionally resets it to negative ten and writes ninety-one into a structure field.
- `update_blt_sprite_display_2`: Manages a state machine via a global variable, copying sprite descriptor data into a display table at address a fixed address in two-word chunks with 64-byte stride when the state equals 11.
- `render_blt_planes_with_mask`: Checks a global state variable; if it equals five, performs a 32-longword bitwise blend of two source bitmaps through a mask buffer using the Amiga blitter hardware.
- `blend_bitmaps_with_mask_loop`: Loops 31 times, performing a bitwise blend at each iteration: it ANDs the destination longword with the complement of the mask from a1, ANDs the source longword with the mask, and ORs the two results into the destination.
- `frag_lea_adda_move_addi_rts`: Short code fragment that loads the address of a fixed memory address into a3, then adds an address to a3, then copies 18176 to d0, then adds 401 to d0, then copies d0 to the memory at an offset from a3, then returns.
- `shift_array_elements_backward`: Saves the first two longwords at the array in a0, then shifts elements backward by two longwords per iteration over 14 iterations, moving each pair of longwords to a position eight bytes earlier.
- `perform_blt_screen_scroll`: Calls four subroutines in sequence, checks a global word at offset 374 and returns early if it is zero, otherwise cycles a three-state frame counter.
- `transition_display_planes_and_scroll`: Checks a global game-state variable against several values; for state zero it copies display-plane descriptor structures from a source table into a destination table, then computes a scroll speed and offset by calling helper routines.
- `update_blt_display_planes`: Copies four display-plane descriptor structures of forty bytes each from a source table indexed by a parameter into a destination table, then computes a blit configuration based on a global state variable and writes to custom chip DMA control registers to set up the Agnus blitter for display plane rendering.
- `setup_blt_display_planes`: Shifts five 16-bit words right by one in each of four structures pointed to by a0 through a3, propagating the carry bit into bit 15.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `rotate_and_count_set_bits`: Adds a global value to d2, swaps to get the upper word, and if nonzero enters a loop that rotates d0 left by 1 each iteration.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `scan_rightward_for_bit`: Adds a base address in a5 to an offset in d3, swaps the halves of d3, and tests the result; if zero it exits.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_leftward_for_bit`: Adds a base address in a5 to an offset in d3, swaps the halves of d3, and tests the result; if zero it exits.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `scan_rightward_alternate_registers`: Adds a base address in a4 to an offset in d2, swaps the halves of d2, and tests the result; if zero it exits.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_and_pack_pointer`: Adds a constant of 5000 to two coordinate values in d6 and d4, then compares them.
- `set_scroll_phase_by_game_state`: Compares a global game-state variable against values 3 and 6, branching to different code paths for each match or returning if neither matches.
- `update_terrain_scroll_and_blt`: Updates a terrain scroll phase counter, computes a vertical scroll offset by selecting a base value from a table indexed by game state and adjusting it based on speed flags, then performs four copper-wait-and-BLT loops to copy terrain rows from chip memory to the display using blitter DMA with move mode 32 and function code 4042.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `initialize_hardware_via_timer_calls`: Checks that a global word at offset 374 equals 6 and exits if not.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_timed_data_transfer_state_2`: Saves all registers, reads a source pointer and an index from the argument block in a0, then uses the index shifted left by 3 to look up a destination pointer at offset 4 and a masked 24-bit value at offset 0 of a table entry.
- `initialize_peripherals_and_poll_loop`: Saves registers a0 through a3, loads pointers to CIAA, CIAB, and a custom chip register block, calls another routine for initial setup, then runs a loop of 7 iterations calling a second routine each time.
- `configure_cia_timer_and_wait`: Reads the CIAB Control Register A, sets bit 3 while preserving bits 7-6, and writes it back.
- `initialize_timed_data_transfer_state`: Calls a helper routine to obtain a value, stores source and destination pointers and a byte count into a structure pointed to by a3, divides the input by 6000 to compute a frame-related quotient stored at offset 2 and remainder at offset 8 of that structure.
- `copy_bytes_from_rom_buffer`: Copies a count of bytes (d0 minus 1) from a source buffer at absolute address 51200 plus an offset read from the structure at a3+8, writing them sequentially to a destination pointer stored at a3+12.
- `frag_move_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then calls another routine (2 times in a row), then adds 1 to the memory at an offset from a3, then jumps to another point in the code.
- `dispatch_timed_actions_by_direction`: Tests bit 0 of d0 to choose between two subroutines, then shifts d0 right by 1 and compares the result against a value at offset 0 of the structure in a3.
- `initialize_flash_rom_and_verify_signature`: Writes initialization values to hardware registers through offsets in a0, including setting offset 32 to 51200 and configuring timer-related fields at offsets 150, 156, and 158.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 4 of the memory at a2, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `fall_through_entry_18`: Entry point part-way through straight-line code: runs one instruction (addq.w) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_nop_bset_bsr_btst_bne_rts`: Short code fragment that clears bit 1 of the memory at a1, then clears bit 0 of the memory at a1, then pauses for one no-operation step (3 times in a row), then sets bit 0 of the memory at a1, then calls another routine, then tests bit 5 of the memory at a2, then branches if the last result was not zero, then returns.
- `frag_bclr_bra`: Short code fragment that clears bit 2 of the memory at a1, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 2 of the memory at a1, then jumps to another point in the code.
- `reset_ciab_port_and_poll_pra`: Writes 127 then 119 to the CIAB Peripheral Data Register B with three NOP delays between writes.
- `frag_bsr_bra_movem_move_movea_adda`: Short code fragment that calls another routine, then jumps to another point in the code, then saves registers on the stack, then copies 749 to d2, then copies 51200 to a1, then copies a1 to a0, then adds 16 to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_command_stream_3`: Processes a sprite command stream by reading a byte at offset 29 of the structure in a0, multiplying it by 18 to index into a command table, and dispatching based on the sign of a state byte at offset 37.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_dma_position`: Computes a sprite's horizontal position by combining fields at offsets 15, 16, 27, 20, 24, and 26 of the structure in a0 through table lookups and multiplication, then writes the result as a word to offset 6 of the DMA read buffer (chip RAM a fixed address plus an offset from byte 38).
- `fall_through_entry_19`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_sprite_table_index`: Reads a byte at offset 1 of the structure in a0, adds 2, and compares it with the byte at offset 6.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_4`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_5`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `process_sprite_command_stream_2`: Decrements a countdown byte at offset 17 of the sprite structure in a0 and returns if it is nonzero; otherwise it masks the flags byte, reads a command byte from a stream pointed to by a3 plus a word offset from the structure, and dispatches based on whether the byte is below or above certain thresholds.
- `process_sprite_command_stream`: Reads bytes from a command stream pointed to by a1, storing two bytes into a global structure at offsets 168 and 169 and incrementing a word counter at offset 5342.
- `reset_stream_position_state`: When a flag at offset 36 of the structure addressed by A0 is clear, it resets a counter field, sets a state byte to two and stores a value into a global.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `decrement_counter_and_write_dma`: Multiplies a value from a register by ten, then, when a counter byte at offset 37 of the structure addressed by A0 is nonzero, decrements that counter.
- `clear_and_set_globals_2`: It clears several global variables and writes fixed values into two more of them.
- `write_table_data_to_slot`: Calculates an offset from the low two bits of d1 multiplied by 40 to index into a global structure, then writes the byte from d0 at offset 29 and copies a word and a longword from a table indexed by d0 times 18 into offsets 30 and 32 of that slot.
- `frag_move_andi_lsl_addi_lea_movea_rts`: Short code fragment that copies a0 to the stack, then masks d0 with 255, then shifts d0 left by 3, then adds 256 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies the top of the stack to a0, then returns.
- `fall_through_entry_20`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `decrement_counter_and_write_dma_2`: Called by decrement_counter_and_write_dma, this 13-instruction routine is reached via a PC-relative LEA address-taken pattern.
