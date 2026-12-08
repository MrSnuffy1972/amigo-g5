# Game 6074 (blastaball (1987)(mastertronic)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06074). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 105 of 105 named (0 author symbols), 105 of 105 described (16 by rule, 74 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2446 of 2446 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3160 of 3160 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 26056 |
| code | 12900 |
| data | 858068 |
| unused | 4096 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blastaball (1987)(Mastertronic).adf:bootblock | 1 | 38 | 1 |
| logged disk load from Blastaball (1987)(Mastertronic).adf boot-block load | 1 | 3122 | 104 |

## Cases handled

- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: the boot block reads 39424 bytes from disk offset 444928 to an address (found statically); recovered as a unit
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: 1 logged loads cover 39424 bytes of the image
- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: blocks 2-629 (bytes 1024-322560) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.61)
- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: blocks 638-868 (bytes 326656-444928) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.76)
- blastaball (1987)(mastertronic)/Blastaball (1987)(Mastertronic).adf: blocks 946-1759 (bytes 484352-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.70)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Blastaball (1987)(Mastertronic).adf:bootblock

- `boot_load_and_jump_to_game`: Saves the incoming boot-block IORequest pointer into a global, resets it via a reset command, clears the background color register, then allocates chip memory in a retry loop until successful.

### logged disk load from Blastaball (1987)(Mastertronic).adf boot-block load

- `boot_initialize_and_enter_game_loop`: Saves register a1 into a global variable, calls two subroutines, saves the stack pointer to a global variable, clears byte at offset 6 in two IORequest structures, then calls a sequence of ten initialization subroutines covering video registers, game state, lookup tables, and color data.
- `frag_move_rts`: Short code fragment that copies 32784 to the memory at an offset from a6, then copies a fixed memory address to the memory at an offset from a6, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then copies 49184 to the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then returns.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_do_i_o_2`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `frag_bsr_lea_move_bra_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a0, then copies an address to d7, then copies an address to d6, then jumps to another point in the code, then calls another routine, then returns.
- `frag_bsr_lea_move_bra`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a0, then copies an address to d7, then copies 11264 to d6, then jumps to another point in the code.
- `issue_disk_read_and_copy_buffer`: Calls another routine to check a status byte, then sets up an IORequest structure with command 2 (disk read), a source address, and a length of 5632 bytes, and issues it via DoIO. On success or error code 28, it copies 5632 words from a fixed memory area into a destination buffer using two nested loops, then increments the source address by 5632 and repeats until all data is transferred.
- `frag_bra_move_bsr_movea_dbra_jmp`: Short code fragment that jumps to another point in the code, then copies a2 to the stack, then calls another routine, then copies the top of the stack to a2, then copies 32767 to d0, then copies 8 to d1, then loops back while counting down d1, then loops back while counting down d0, then jumps to the address in a2.
- `copy_pattern_data_in_nested_loops`: Copies bytes from a source table at a fixed memory address to a destination area using three nested loops: the innermost loop copies 11 bytes, advancing the destination by an additional 29 bytes after each inner block; the middle loop repeats 58 times per outer iteration; and the outermost loop repeats 4 times, advancing the destination by an additional 5632 bytes between outer blocks.
- `initialize_display_and_poll_input`: Loads a source address and count then tail-calls a copy routine; subsequently calls that routine multiple times with different parameters including values 15 and 50, calls another routine, stores 20 into a global byte, loads a table address and calls a setup routine, then clears bit 7 of a global flag.
- `update_digit_display_pair`: Reads two global nibble counters, masks each with 15, stores them back, and computes their difference.
- `frag_cmp_bcc_addi_bra_lea`: Short code fragment that compares d0 with 10, then branches if the carry flag is clear, then adds 48 to d0, then jumps to another point in the code, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `copy_pattern_data`: Calls several subroutines to initialize state, sets bit 0 in a global flag byte, then copies pattern data from a source table using nested loops: the inner loop copies 6 longwords (24 bytes) per iteration for 38 iterations with a 16-byte gap between destination blocks, and the outer loop repeats this 5 times advancing the destination by 8000 decimal bytes each time.
- `initialize_struct_fields`: Sets four word-sized fields at offsets 164, 180, 196, and 212 of the structure in a6 to the value 1, then stores the address of a fixed data table into four long-word pointer fields at offsets 160, 176, 192, and 208.
- `process_collision_data`: Computes an index from d0 by multiplying it by 10, reads word values from a table entry to use as offsets into the structure in a6, and stores computed values (including 64 or 32 depending on whether a0 equals a specific address) into those fields.
- `copy_pattern_data_and_poll_input`: Calls a copy routine with a source address and destination value, sets bit 0 in a global flag byte, calls another initialization routine, then copies 37 rows of 24 bytes each from a source table to a destination area using nested loops with row strides of 16 and 8000 bytes.
- `copy_patterns_swap_bytes_and_poll`: Calls a copy routine with a source address and destination value, sets bit 0 in a global flag byte, calls an initialization routine, then loads pattern data and processes color information.
- `initialize_video_registers`: Saves INTENAR with bit 7 set to a global variable, disables DMA and interrupts by writing 32767 to DMACON and INTENA, saves the old vector and replaces it with another routine's address, clears pending interrupts, then configures BPLCON0, BPL1MOD, BPL2MOD, DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP, BLTAFWM, and BLTALWM registers.
- `copy_memory_block_and_check`: Copies 230 long words from a source table to a destination buffer in a loop.
- `initialize_game_state`: Initializes multiple global variables and data structures: copies tile data from chip RAM into four screen-buffer regions, loads level pointer tables via a decompression routine, clears state bytes, and sets up initial game parameters.
- `update_lookup_table_values`: Reads a byte from a global variable, uses it to compute an index into a lookup table with stride 6, copies two long words from that entry to global variables at offsets a fixed address and a fixed address, then divides 50 by 5, adds the next table word, and stores the result.
- `initialize_game_and_run_main_loop`: Clears bit 0 of a global flag byte, copies 92 longwords from a source table into a global buffer, then copies 2500 longwords from chip RAM at address 3f8f8 into the screen buffer at a400.
- `run_main_game_frame`: Main per-frame routine that increments a frame counter, updates four input counters from a joystick bitfield, copies coordinate pairs into a working table over 16 entries, applies sound effects conditionally based on flag bits, updates two animation phase values with wrapping at 32, calls rendering and collision subroutines, then copies the result structure back to global memory.
- `frag_move_clr_cmp_bcs_bra_tst_beq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then clears d1, then compares d0 with 5, then branches if the carry flag is set, then copies 2 to d1, then jumps to another point in the code, then tests d0, then branches if the last result was zero, then copies 1 to d1, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `setup_rendering_loop`: Tests bit 7 of a global flag byte and exits if clear, then increments a counter and tests bits 1 and 2 to select between two source addresses.
- `reset_state_and_copy_display_data`: Clears several global variables and specific bits in two status bytes, then copies 92 longwords from a source table into a global buffer using a dbra loop.
- `update_texture_parameters`: Checks bit flags in two global bytes at offsets from a base address; for each byte with bit 7 set and bit 6 also set, increments a counter, masks the low 6 bits, adds the counter, calls two subroutines to process texture data from different source tables, multiplies a global value by 5 times another global, sets flag bits, and clears a longword at a fixed address.
- `validate_joystick_and_wait_release`: Reads two global bytes at offsets 20cd2 and 20cd3, masks each with 15, and returns immediately if both values are below 10; otherwise it calls helper routines to process the inputs and update display buffers, then enters a loop of up to 500 iterations polling for joystick bits 4 or 20 (fire button) to be set, breaking out when either is detected or the counter expires.
- `copy_texture_data`: Adjusts d0 by subtracting 1, masks it to 4 bits, shifts left by 6 to compute an offset into the buffer pointed to by a0.
- `initialize_rendering_parameters`: Sets multiple word-sized fields in the structure at offsets 150, 168, 184, 166, 182, 164, and 180 to specific constants (3, 64, 350, 16382), stores a fixed address into two long-word pointers at offsets 160 and 176, then overwrites offset 150 with the value 32771.
- `adjust_value_store_shifted_result`: Reads two global long words: a velocity-like value and a position-like value.
- `update_character_counters`: Reads a global long word and tests bit 3 of each half-word to decide whether to increment or decrement two separate byte counters at offsets a fixed address and a fixed address, clamping each to zero on underflow or to 32 on overflow.
- `format_score_display`: Reads a global byte value, converts it to decimal ASCII digits (dividing by 10 repeatedly), and writes them along with colon separators into two parallel display buffers.
- `frag_move_cmp_beq_bsr_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_bra_bsr_move`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code, then loads the address of a fixed memory address into a2, then calls another routine, then copies 1 to d0, then calls another routine, then jumps to another point in the code.
- `update_flags_and_counters`: Tests bit 7 of a global flag byte and exits if clear.
- `update_collision_flags`: Computes differences between pairs of position values stored in global variables, calls a direction-table subroutine, then applies multiple conditional checks on the resulting angle and distance to build a flag byte in d5 using bitwise OR, XOR, and clear operations.
- `compute_direction_table_index`: Takes two signed values in d0 and d1, negates each if negative while accumulating a direction offset (16, 8, or 4) in d4, then divides the smaller absolute value by the larger shifted right by 2.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `set_status_bits_conditionally`: Tests bit 7 of a global flag byte and exits if already set, then reads two coordinate globals, subtracts constants 352 and thresholds to check whether they fall within specific ranges.
- `update_timers_and_positions`: First loops 16 times incrementing a counter masked to 2 bits and decrementing timer values (clearing them when negative).
- `frag_move_andi_addi_lsl_roxl_rts`: Short code fragment that copies a fixed memory address to d6, then masks d6 with 72, then adds 56 to d6, then shifts d6 left by 2, then copies a fixed memory address to d6, then rotates d6 left through the extend flag by 1, then copies d6 to a fixed memory address, then masks d6 with 255, then returns.
- `clamp_and_negate_value`: Copies d3 to d0, negates it if negative, then compares against d2 as an unsigned value.
- `process_object_data_structures`: Iterates up to 8 entries of a 20-byte-per-entry structure pointed to by a0, searching for an entry whose pointer at offset 12 holds a value below a global threshold or is zero.
- `normalize_and_store`: Loops twice, reading a 32-bit value from memory at a0, checking its sign bit, negating it if negative (setting a flag), then calling two division subroutines with divisor 1000 to compute a quotient and remainder.
- `frag_moveq_lsl_bcc_add_dbra_rts`: Short code fragment that loads 31 into d3, then loads 0 into d2, then shifts d2 left by 1, then shifts d0 left by 1, then branches if the carry flag is clear, then adds d1 to d2, then loops back while counting down d3, then returns.
- `rotate_and_subtract_loop`: Loops 32 times, rotating d0 left through carry while building a shifted accumulator in d2.
- `copy_and_scale_coordinates`: Copies and scales coordinate data from one memory location to another, then performs a series of operations on global variables and calls other routines with specific parameters.
- `process_collision_data_2`: Processes collision detection parameters by calculating differences between coordinate pairs stored via pointers in a structure passed in a0, performing cross-product and dot-product arithmetic on the results, and storing computed values into a global structure at offset a fixed address.
- `process_object_collisions`: Processes multiple game objects by iterating through each one (advancing pointers by 8 bytes for object data, 4 bytes for position/velocity fields) and checking for collisions against a bitmap grid using a bit-mask lookup table at address 28534.
- `frag_bclr_beq_lea_moveq_move_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then loads 3 into d0, then copies 200 to d1, then calls another routine, then returns.
- `frag_bclr_beq_lea_moveq_move_bra`: Short code fragment that clears bit 0 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then loads 3 into d0, then copies 300 to d1, then jumps to another point in the code.
- `frag_movem_move_lea_bsr_rts`: Short code fragment that saves registers on the stack, then copies 500 to d1, then copies 3 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `update_velocity_with_threshold`: Clears two long words at the pointer in a0 if bit 2 of d6 is set, otherwise if bit 3 is set it reads two signed values from a table indexed by d3, multiplies them by a global scalar, adds them to the existing values at (a0) and 4(a0), takes the absolute value of each 16-bit half, computes the sum of their squares, and stores the results back only if that sum is less than 64.
- `process_coordinate_pairs_sequentially`: Reads sixteen pairs of 16-bit coordinates from consecutive global variables starting at offset a fixed address and calls a shared subroutine for each pair, passing the first word in d0 and the second in d1.
- `apply_bitmasks_to_grid_pairs`: Reads ten coordinate pairs from global variables at offsets starting at decimal 40864 and 40940, passing each pair with a mask constant (363 or 1659) in d5 to a shared masking routine.
- `frag_move_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then jumps to another point in the code.
- `frag_move_bsr_bra_3`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1659 to d5, then jumps to another point in the code.
- `copy_bytes_with_offset_check`: Tests whether a coordinate in d0 is zero and returns if so, otherwise subtracts 8 from both d0 and d1 and calls another routine to compute pointers.
- `mask_grid_bytes_with_condition`: Tests whether d0 is zero and returns if so; otherwise subtracts 8 from both d0 and d1, calls another routine to compute a pointer, then loops four times performing a bitwise AND of d0 with the byte at a base address plus offset.
- `clamp_and_process_coordinate_pairs`: Reads three coordinate pairs from global variables starting at offset decimal 41668 and passes each to a clamping routine that enforces minimum values.
- `clamp_coordinates_and_copy_pairs`: Clamps d0 to a minimum of 701 and d1 to a minimum of 1437, pushes both onto the stack, sets d4 to 40, calls another routine, then restores the original values.
- `copy_byte_pairs_with_index_offset`: Calls another routine to obtain base pointers, then loops 4 times copying two bytes per iteration: one at the base offset and one at a secondary offset held in d4.
- `clamp_coords_call_helper`: Clamps d0 to a minimum of 701 and d1 to a minimum of 1437 by comparing each against its threshold and replacing it if below, then pushes both clamped values onto the stack and calls another routine.
- `mask_and_toggle_grid_bytes`: Calls another routine to get a pointer, then loops 4 times performing a bitwise AND of d0 with the byte at the current pointer and at offset 40 from it.
- `lookup_table_index`: Clamps d0 and d1 to zero if they are below 64 and 160 respectively, then computes an index by dividing each by 16, multiplying the first result by 40, adding the second divided by 8, and uses the remainder of the second divided by 16 masked to 3 bits as an offset into a lookup table at a global address, returning the byte found there in d0.
- `initialize_render_data`: Reads coordinate globals (selecting alternate values if bit 0 of a status flag is set), computes a tile-map offset from them, sets up rendering parameters at offsets 64 through 102 in the structure pointed to by a6, then iterates over a 10-by-20 grid reading tile data through a pointer table and storing source pointers and flags into the structure when specific bits are set.
- `initialize_rendering_parameters_2`: Loops 15 times reading coordinate pairs from three global tables, calls another routine to validate each pair, and on success computes a bitmap address and stores rendering fields (position, color flags with bits set via OR with 4046, pointer offsets, and a value of 514) into the structure at a6.
- `initialize_render_entries_from`: Clears fields at offsets 100 and 96 in the structure pointed to by a6, stores 38 into offsets 102 and 96, then reads coordinate pairs from global variables and calls a grid-offset routine for each.
- `check_ball_position_bounds`: Masks bits 8 through 16 of a value at offset 4 in the structure pointed to by a6, then returns if the result is below 23040 or at or above 59392.
- `calculate_grid_offset`: Reads coordinate globals (selecting alternate values if bit 0 of a status flag is set), adds fixed offsets to d1 and d0 while subtracting the globals, returns zero if either result exceeds its threshold (352 or 182), otherwise computes a grid offset by multiplying the horizontal component by 44, adding the vertical component shifted right by 3 and masked, and returning it in d0.
- `setup_multi_segment_render`: Clears fields at offsets 100, 96, and 102 in the structure at a6, computes two color-like values from d2 by rotating and OR-ing constants, then repeatedly stores position pointers and a flag value of 1987 into the structure and calls another routine five times, advancing the returned pointer by 2000 each iteration.
- `frag_clr_move_ror_ori_lea_mulu_adda`: Short code fragment that clears the memory at an offset from a6, then copies d1 to the memory at an offset from a6 (2 times in a row), then rotates d2 right by 4, then merges 3066 into d2, then copies d2 to the memory at an offset from a6, then loads the address of a fixed memory address into a0, then multiplies d3 by 1302 (unsigned), then adds d3 to a0.
- `process_data_loop`: Stores d0 into offsets 72 and 84 and a0 into offset 80 of the structure at a6, sets a flag word to 10 at offset 64, calls another routine, then loops twice adding 8000 to the returned pointer each time while storing it into offsets 72 and 84 and calling the same routine again before returning.
- `setup_render_parameters`: Clears fields at offsets 100 and 98 in the structure at a6, stores d1 into offsets 96 and 102, computes a rotated color value from d2 and stores it at offsets 64 and 66, then loops four times storing position pointers from d0 and a1 into the structure, calling another routine each iteration, advancing a1 by 186 and d0 by 2000, with an additional offset of 6008 added to d0 when d1 equals 38.
- `set_single_render_entry`: Calls another routine to compute a base value, subtracts 2000 from it (or an additional amount if d1 equals 38), stores the result at offsets 72 and 84 of the structure in a6.
- `copy_structure_data`: Reads two pointers from memory at a0 and a1, adds 124 to the second pointer, then copies long words in a nested loop of 4 outer by 30 inner iterations, advancing the destination by 40 bytes per inner iteration plus an additional 6760 between outer rows, copying data from source to destination structure.
- `frag_move_bsr_add_dbra_rts`: Short code fragment that copies d1 to the memory at an offset from a6, then copies 256 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies d2 to the memory at an offset from a6, then calls another routine, then adds d3 to d0, then loops back while counting down d4, then returns.
- `write_rotated_word`: Reads a 16-bit word from offset 10 of the structure at a6, byte-swaps it, stores the result at offsets 4 and 6 of two global structures, then writes the constant an address as a long word; repeats the same process with the word at offset 12 into a second pair of global locations.
- `test_flag_and_process_bit_fields`: Tests bit 7 of a global byte and branches if set; otherwise calls a routine with d7 set to 7, reads a word from offset 12 of the structure in a6 into d7, loads a pointer to a table, reads a byte at offset 8, and calls another routine.
- `frag_clr_btst_bne_bset_rts`: Short code fragment that clears d0, then tests bit d7 of a fixed memory address, then branches if the last result was not zero, then sets bit 4 of d0, then returns.
- `process_bit_flags`: Reads a byte-swapped word from offset 6 of the structure in a0, tests individual bits to set flags 0 through 3 in d0 based on bit patterns and their shifted-XOR variants, then counts how many of those four flag bits are set using rotate-and-add-extend; if more than three are set it masks d0 with a global word and sets bit 0 at offset 8 of the structure.
- `update_position_and_boundary_flags`: Reads four bytes from offsets 4 through 7 of the structure in a0, calls another routine twice with different axis selectors (0 and 2) to adjust position values.
- `adjust_signed_byte_value`: Subtracts a byte in d1 from a byte in d2, applies conditional negation and bitwise complement based on comparison with 128, sign-extends the result to a word, then adds or subtracts that word from a 16-bit value at the address formed by a0 plus an index in d3.w.
- `initialize_structure_fields`: Clears and sets several word fields in the structure pointed to by a6 (offsets 64, 98, 66, and 62), stores a constant into offset 64, loads two address table pointers, doubles d7 twice as an index, reads a longword from one table via that index into d1, and sets d2 to 4.
- `frag_move_addi_bsr_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at an offset from a6, then copies d1 to the memory at an offset from a6 (2 times in a row), then adds 8000 to d1, then copies 2820 to the memory at an offset from a6, then calls another routine, then loops back while counting down d2, then returns.
- `populate_structure_data_loop`: Loads a longword from a table indexed by a doubled d6 register, stores it along with constants into multiple word fields of the structure at a6 (offsets 64, 80, 76, 84, and 88), then calls another routine in a loop that iterates four times using dbra on d2.
- `execute_sequence_of_calls`: Stores the value 10 into a global byte variable, reads another global byte, doubles it twice as an index into a table to load a pointer into a0, then sequentially writes five different longword constants into a global variable at offset 20ade and calls another routine after each write.
- `frag_clr_addi_subi_bcc_rts`: Short code fragment that clears d1, then adds 1 to d1, then subtracts 10 from d0, then branches if the carry flag is clear, then adds 47 to d1, then adds 58 to d0, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_clr_bra`: Short code fragment that copies a0 to the memory at an offset from a6, then clears the memory at an offset from a6 (2 times in a row), then copies 256 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then jumps to another point in the code.
- `copy_longword_block_to_global`: Copies a block of 56 longwords from the source address in a0 to the global buffer starting at address 20d4a using a dbra loop that increments both pointers, then returns; a second entry point copies only 24 longwords with the same method.
- `process_color_data_decrementing`: Reads three bytes per iteration from the source in a2, multiplies each by a scaling factor starting at 15 and decrementing to 1, combines them via masks and shifts into a 16-bit word stored at a global buffer, calls another routine after each row of 31 entries, and clears four word fields at offsets 168, 184, 200, and 216 of the structure in a6 when done.
- `process_color_data_incrementing`: Reads three bytes per iteration from the source in a2, multiplies each by a scaling factor starting at 1 and incrementing to 16, combines them via masks and shifts into a 16-bit word stored at a global buffer, calls another routine after each row of 31 entries, and loops until the scaling factor reaches 17.
- `frag_move_tst_bne_rts`: Short code fragment that copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_cmp_beq_bsr_bra_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `update_sprite_pattern`: Processes sprite pattern data based on an input control byte, performing bit manipulation (OR, AND with NOT, copy, invert, fill with zero or 255) across rows of a display buffer at stride 40 bytes for up to 5 rows of 7 pixels each, then increments a global row counter.
- `apply_sprite_rle_decompression`: Decodes a run-length-encoded sprite pattern into chip memory at base 41984, writing 5 rows of 40 bytes per sprite across up to 5 sprites.
- `rotate_and_copy_chars`: Loops 8 times, performing bit rotations across two 32-bit values in d0 and d1 to produce a nibble, converts it to an ASCII character (offset by 48, or 55 if greater than 57), then uses the result multiplied by 8 as an index into a table.
- `update_input_timers`: Clears pending interrupts by writing INTREQR to INTREQ, decrements several global timer counters with conditional reloads when they go negative, and reads joystick/mouse movement data from JOY0DAT and JOY1DAT into two structures at offsets 4 and 6 of each structure after byte-swapping the register values.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
