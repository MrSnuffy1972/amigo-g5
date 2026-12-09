# Game 6270 (hyperion (1992)(black legend)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06270). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 50 raw-word lines |
| Functions named and described | pass, 154 of 154 named (0 author symbols), 154 of 154 described (35 by rule, 100 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 124 of 124 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 500340 bytes, 111 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6115 of 6154 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 64000 |
| code | 24394 |
| data | 424683 |
| padding | 2507 |
| unused | 385536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Hyperion (1992)(Black Legend).adf:MAIN | 1 | 188 | 36 |
| Hyperion (1992)(Black Legend).adf:TITLE | 1 | 155 | 3 |
| Hyperion (1992)(Black Legend).adf:WRITER | 1 | 155 | 3 |
| Hyperion (1992)(Black Legend).adf:bootblock | 1 | 10 | 1 |
| Hyperion (1992)(Black Legend).adf:TITLE#unpacked | 1 | 0 | 0 |
| Hyperion (1992)(Black Legend).adf:CODE (raw code file, load address unknown) | 1 | 5491 | 108 |
| Hyperion (1992)(Black Legend).adf:DATA (raw code file, load address unknown) | 1 | 155 | 3 |

## Cases handled

- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:MAIN: Double Action 1.0 (xfd) stream found by ancient scan (2084 -> 2816 bytes) but only 0 of 2 sampled windows are in reference RAM: not used
- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:TITLE: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 (xfd), 247472 -> 339968 bytes), 150 of 150 windows confirmed in reference RAM, loaded at an address: recovered as u4
- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:WRITER: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (3760 -> 16384 bytes) but only 1 of 3 sampled windows are in reference RAM: not used
- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:CODE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:DATA: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hyperion (1992)(black legend)/Hyperion (1992)(Black Legend).adf:TITLE: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 434804 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware` (MAIN): Sets up custom hardware registers and initializes memory by copying a block of code from one location to another, then jumps to the copied code. Kind: disk hardware check. Pass path: CIAB_PRB sequence and CIAA_PRA modification suggest a disk drive or media verification check; successful pass would continue to the jumptable call.

## Functions


### Hyperion (1992)(Black Legend).adf:MAIN

- `initialize_hardware`: Sets up custom hardware registers and initializes memory by copying a block of code from one location to another, then jumps to the copied code.
- `frag_movea_move_sub_cmpa_bcs_subq_bne_b`: Short code fragment that copies a location in the code to a1, then copies a location in the code to d0, then subtracts a1 from d0, then compares a0 with a1, then branches if the carry flag is set, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_adda_move_subq_bne_bra`: Short code fragment that adds d0 to a0, then adds d0 to a1, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then subtracts 4 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subq_move_lea_moveq_jmp`: Short code fragment that subtracts 1 from d6, then copies d6 to d3, then loads the address of a location in the code into a6, then loads 8 into d4, then jumps to the address in a4.
- `frag_move_dbra_lea_bra`: Short code fragment that copies d6 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_lea_jmp`: Short code fragment that loads 3 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_addi_bra`: Short code fragment that adds 6 to d6, then jumps to another point in the code.
- `frag_moveq_lea_jmp_2`: Short code fragment that loads 10 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_moveq_bra`: Short code fragment that loads 16 into d4, then jumps to another point in the code.
- `initialize_and_process`: Initializes multiple pointers using pc-relative addressing and processes data through a loop that shifts bits and updates a global variable.
- `frag_cmp_bcs_beq_lea_jmp`: Short code fragment that compares d6 with 6, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_lea_jmp`: Short code fragment that loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_beq_lea_moveq_jmp`: Short code fragment that compares d6 with 2, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then loads 1 into d4, then jumps to the address in a4.
- `frag_moveq_jmp`: Short code fragment that loads 2 into d4, then jumps to the address in a4.
- `frag_moveq_bra_2`: Short code fragment that loads 3 into d3, then jumps to another point in the code.
- `frag_moveq_tst_beq_bra`: Short code fragment that loads 1 into d3, then tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_lea_bra`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra_2`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bcs_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_lea_jmp_2`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_moveq_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads 8 into d4, then loads 10 into d3, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_lea_bra`: Short code fragment that adds d6 to d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d6, then branches if the last result was not zero, then loads 7 into d4, then loads 2 into d2, then jumps to another point in the code.
- `frag_moveq_move_lea_jmp`: Short code fragment that loads 8 into d4, then copies 130 to d2, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_movea_adda_move_dbra_bra`: Short code fragment that adds d2 to d6, then copies a2 to a6, then adds d6 to a6, then copies the memory just below a6 (moving a6 down) to the memory just below a2 (moving a2 down), then loops back while counting down d3, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 7 into d3, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 4 into d3, then jumps to another point in the code.
- `frag_moveq_cmp_bcs_beq_bra`: Short code fragment that loads 2 into d3, then compares d6 with 1, then branches if the carry flag is set, then branches if the last result was zero, then loads 3 into d3, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `frag_lsl_beq_roxl_dbra_jmp`: Short code fragment that shifts d5 left by 1, then branches if the last result was zero, then rotates d6 left through the extend flag by 1, then loops back while counting down d4, then jumps to the address in a6.
- `frag_cmpa_beq_move_roxl_bra`: Short code fragment that compares a0 with a1, then branches if the last result was zero, then copies the memory just below a0 (moving a0 down) to d5, then copies d5 to the memory at an offset from a3, then rotates d5 left through the extend flag by 1, then jumps to another point in the code.
- `copy_and_compare_bytes`: Copies bytes from two source addresses to a destination while comparing addresses and performing conditional operations based on comparison results.
- `frag_move_movea_jmp`: Short code fragment that copies d0 to the memory just below a2 (moving a2 down), then copies a location in the code to a2, then copies 33280 to the memory at an offset from a4, then copies 49152 to the memory at an offset from a4, then jumps to the address in a2.
- `frag_move_subq_bne_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d2, then copies the memory just below a0 (moving a0 down) to d1, then copies d1 to the memory just below a2 (moving a2 down), then subtracts 1 from d2, then branches if the last result was not zero, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d1, then copies the memory just below a0 (moving a0 down) to d2, then jumps to another point in the code.

### Hyperion (1992)(Black Legend).adf:TITLE

- `initialize_title_screen`: Initializes title screen data by copying a sequence of bytes from a source buffer to a destination, then performs bit-shifting operations on a register while storing results to memory locations.
- `shift_and_store`: Shifts bits in a register right by one position and stores the least significant byte to a memory location, then returns.
- `shift_and_loop`: Shifts a value in a register right by one bit and loops until the register becomes zero, calling another routine when the shift operation results in zero.

### Hyperion (1992)(Black Legend).adf:WRITER

- `process_bit_data`: Processes bit data by shifting values in a register and storing bytes to memory locations, with conditional operations based on the shifted values.
- `shift_and_store_2`: Shifts bits in a register right by one position and stores the least significant byte to a memory location, then returns.
- `shift_and_loop_2`: Shifts a value in a register right by one bit and loops until the register becomes zero, calling another routine when the shift operation results in a non-zero value.

### Hyperion (1992)(Black Legend).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Hyperion (1992)(Black Legend).adf:CODE (raw code file, load address unknown)

- `initialize_display_and_audio`: Initializes display control registers and audio channel pointers, clears a memory region, and sets up vertical blanking synchronization.
- `decrement_timer_check_thresholds`: Decrements a global timer word each call; when it reaches zero, resets it to 25 and checks a level index against a table of thresholds.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `increment_bcd_entry_fields`: Loops over 24 entries of stride 12 bytes starting at a global address, adding 16 to the word at offset 6 of each entry unless it equals 160.
- `decrement_bcd_entry_fields`: Loops over 24 entries of stride 12 bytes starting at a global address, subtracting 256 from the word at offset 2 and 16 from the word at offset 6 of each entry when nonzero.
- `increment_bcd_digits_in_words`: Loops over words pointed to by a0 for d7 iterations, extracting three nibbles from each word and from the corresponding word at a1, incrementing each nibble in the a0 word if it differs from the matching nibble in the a1 word.
- `decrement_bcd_digits_in_words`: Loops over words pointed to by a0 for d7 iterations, extracting three nibbles from each word, decrementing each nonzero nibble by one in its respective position.
- `dispatch_level_by_slot_number`: Reads a 16-bit slot number from a global variable and dispatches through a switch of ten cases (values 1 through 10) to set specific memory locations.
- `copy_and_accumulate_data`: Copies data from input buffer to a destination table while accumulating values and updating global counters.
- `check_offset_match_set_flags`: Computes an address by adding two global word offsets to a base address, then compares the 16-bit value at that address against 20.
- `copy_word_pairs_into_indexed_tables`: Loops reading index bytes from a table at a1 until a zero terminator is found.
- `frag_subq_bmi_rts_move_not_beq`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was negative, then returns, then copies 2 to a fixed memory address, then inverts a fixed memory address, then branches if the last result was zero, then copies 47 to a fixed memory address, then returns, then copies 39 to a fixed memory address, then returns.
- `update_scroll_state_and_process_entities`: Decrements a global counter and resets it to 4 when it goes below zero.
- `update_direction_byte_from_flag`: Reads a 16-bit global variable, shifts it right by one, adds 64, and stores the result as a byte to a global direction byte.
- `initialize_scroll_state_from_data`: Tests the byte at a1; if zero, calls another routine to fetch the next data pointer, stores 1 as the first byte through that pointer, saves the updated pointer and the second byte into global variables for scroll source and offset, then clears two global counter words.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a2, then copies 7 to d1, then copies 9 to d0, then clears the memory at a2 (advancing a2), then loops back while counting down d0, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d1, then returns.
- `frag_move_addq_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then adds 3 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `build_bitplane_masks_from_entries`: Sets display control fields in a structure pointed to by a6, clears 30 longwords at a global bitmap buffer, then iterates over a table of entries checking type and coordinate bounds.
- `process_object_collision`: Checks collision between object pairs using coordinate comparisons and updates object state variables.
- `process_collision_data`: Iterates through collision detection entries, compares object coordinates with reference data, and updates global variables when conditions are met.
- `find_matching_value_in_table`: Loops through a table of values starting at a fixed address, comparing each value with the input in register d0.
- `update_game_objects`: Processes game object coordinates and updates their positions based on calculated values, with conditional logic affecting object behavior and audio playback.
- `update_game_objects_2`: Processes game object coordinates and updates their positions based on calculated values, with conditional checks on object boundaries and a global counter.
- `process_four_entity_lists_if_nonzero`: Tests four entity list headers for a nonzero count word; for each nonempty list it loads the corresponding velocity table pointer into a3 and calls another routine to process that entity list.
- `process_entity_list_and_check_count`: Loops over entities at a0 reading a count from the first word, loading velocity components from a global table into d4-d6, then for each entity with a zero flag calls another routine to process it.
- `process_second_entity_list`: Loads an entity list pointer from a fixed global address and processes entities in the same pattern as another routine: reads a count, loads velocity components from a global table, iterates calling a processing routine for each entity with a zero flag, then runs a second pass.
- `check_active_groups`: Examines five global word counters spaced 422 bytes apart and for each non-zero counter, invokes a shared routine to update associated data entries.
- `update_position_and_bounds`: Updates position coordinates and checks boundary conditions for multiple data entries, clearing flags and modifying global state when conditions are met.
- `frag_lea_tst_beq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at a0, then branches if the last result was zero, then calls another routine, then returns.
- `move_entities_and_draw_list`: Reads an entity count from the structure at a0, decrements a lifetime word and clears the count if it reaches zero.
- `frag_lea_move_subq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a5, then copies the memory at a0 (advancing a0) to d7, then subtracts 1 from d7, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then returns.
- `update_tile_graphics`: Updates graphics data for a tile based on coordinates and a lookup table, with different behaviors depending on the lower four bits of the x coordinate.
- `update_entity_position_and_bounds`: Adds velocity components from registers d4, d5, d6 and a table value to position fields at offsets 2, 4, 6 and 14, 16 of the structure in a0.
- `copy_sprite_data_to_buffers`: Checks a global flag and returns if nonzero.
- `copy_sprite_data_to_buffer`: Checks a global flag and returns if nonzero.
- `frag_move_lea_addq_cmpi_bne_subi_rts`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 10, then branches if the last result was not zero, then subtracts 10 from the memory at an offset from a0, then adds 1 to the memory at a0, then returns.
- `frag_move_lea_subq_tst_bge_addi_rts`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then subtracts 1 from the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the comparison was greater or equal, then adds 10 to the memory at an offset from a0, then subtracts 1 from the memory at a0, then returns.
- `increment_counter_with_wrap`: Copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 10, then branches if the last result was not zero, then subtracts 10 from the memory at an offset from a0, then adds 1 to the memory at a0, then returns.
- `decrement_counter_with_wrap`: Copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then subtracts 1 from the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the comparison was greater or equal, then adds 10 to the memory at an offset from a0, then subtracts 1 from the memory at a0, then returns.
- `add_decimal_digits_to_counter`: Sets a global word to 1, then extracts five nibbles from d0 (bits 0-3, 4-7, 8-11, 12-15, 16-19) and adds each as a decimal digit to successive byte positions in a multi-digit counter starting at a fixed address.
- `copy_four_sprite_rows_to_buffer`: Checks a global flag and returns if nonzero.
- `initialize_pointer_table_entries`: Loads a base address into a0 and calls another routine seven times with different long addresses in d0, storing results through the pointer table.
- `frag_move_swap_addq_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then adds 8 to a0, then returns.
- `copy_words_to_strided_buffer`: Copies a long from a hardware register to a global variable and a byte from another register to a second global, then tests the second global; if it is nonzero, sets it to 1 and returns.
- `copy_strided_words_to_buffer`: Stores a 32-bit global value and an 8-bit global value into two fixed memory locations, then loops copying 16-bit words from a source table with a stride of 34 bytes per entry into a contiguous destination buffer starting at address 5000, until the source pointer reaches the end of the table.
- `copy_vertex_data`: Copies vertex data from a source table to a destination table, processing 8 rows of 8 elements each with a fixed offset between rows.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 99 into d7, then loads 39 into d6, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d6, then loads 39 into d6, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d6, then loops back while counting down d7, then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 23 into d7, then copies an address to d0, then copies d0 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then adds an address to d0, then loops back while counting down d7, then returns.
- `frag_lea_move_moveq_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 199 to d7, then loads 0 into d0, then copies d0 to the memory at a0 (advancing a0), then adds 160 to d0, then loops back while counting down d7, then returns.
- `compute_division_lookup_table`: Computes a lookup table of quotients by performing signed division of a global value shifted left by 8 bits divided by an incrementing divisor, storing each quotient sequentially.
- `sort_entries_by_key_field`: Sorts entries in an array by their key field using a selection-sort-like algorithm that compares words at offset 6 and swaps entire 34-byte records when a smaller value is found.
- `clear_chip_memory_regions`: Fills three separate memory regions with constant values, writing the word 75 into 2399 consecutive words, then writing the same word into 3199 consecutive words, and finally clearing 1279 bytes to zero.
- `initialize_audio_channel_registers`: Initializes audio DMA and control registers by writing specific values to various offsets in a structure, including configuring audio channel settings and updating global variables.
- `frag_lea_adda_move_addq_cmpi_bne_clr_rt`: Short code fragment that loads the address of a fixed memory address into a0, then adds a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then adds 2 to a fixed memory address, then compares a fixed memory address with 16, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `update_wrapped_counter_from_byte_a6`: Updates a 16-bit counter based on the difference between a byte from a structure and a stored previous value, applying wrapping logic when the counter exceeds 360.
- `update_wrapped_counter_from_byte_a6b`: Updates a second 16-bit counter based on the difference between a byte from a structure and a stored previous value, applying wrapping logic when the counter exceeds 360.
- `update_matrix_components_3`: Performs matrix multiplication operations on values loaded from memory, calculating intermediate results through multiplication and bit shift.
- `update_matrix_components`: Performs matrix multiplication operations on values loaded from memory, calculating intermediate results through multiplication and bit shifting operations, then stores the final results to global variables.
- `update_matrix_components_2`: Reads three joystick positions via POTGOR lookups, computes an affine transform, stores a scroll offset from a table indexed by a counter, then checks for a fire-button press to set a flag and decrement a countdown timer; when the timer expires it increments a phase counter.
- `frag_lea_move_mulu_cmpi_blt_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then multiplies d0 by 12 (unsigned), then copies 0 to an indexed entry from a0, then compares a fixed memory address with 19, then branches if the comparison was less, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_move_mulu_cmpi_bgt_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then multiplies d0 by 12 (unsigned), then copies 3072 to an indexed entry from a1, then compares a fixed memory address with 6, then branches if the comparison was greater, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `clamp_counters_at_thresholds`: Clamps two 16-bit global counters to zero based on specific 32-bit threshold values, resetting each counter when it has the wrong sign for its corresponding threshold constant.
- `check_threshold_and_setup_scroll_layers`: Reads four words from a structure in Chip memory, subtracts 75 from each, averages them by summing three and dividing by two, then compares the result against a negated global threshold.
- `frag_tst_bne_beq_bsr_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then copies 1 to a fixed memory address, then calls another routine, then clears a fixed memory address, then returns.
- `decrement_timer_check_fire_button`: Decrements a global timer word and if the result is negative, checks bit 6 of the CIAA_PRA register for a fire button press before returning.
- `update_fragment_positions`: Iterates through an array of fragment entries, updating their positions and states based on calculated values.
- `process_object_coordinates`: Processes object coordinates by reading from a data structure, applying transformations based on lookup tables, and writing transformed values to hardware registers for rendering.
- `update_projectile_positions`: Updates projectile coordinates based on velocity values and performs boundary checks, decrementing lifecycle counters and clearing inactive projectiles.
- `initialize_effect`: Decrements a counter at offset 14 of a structure pointed to by a0.
- `setup_rendering_params`: Configures rendering parameters for a graphical object based on input coordinates and global state, then performs multiple hardware register writes to initialize display list entries.
- `compute_affine_transform_components`: Reads four 16-bit values from a structure pointed to by a1 and multiplies them with coefficients in registers d3 through d6, computing cross-product differences and sums.
- `toggle_display_mode_flags`: Tests a word flag in a global structure; if nonzero it clears that flag, writes values 0, 40, 80, and 120 at successive offsets within the structure, and sets a global variable to an address.
- `transform_scene_geometry_data`: Calls a transformation subroutine three times on values from global variables, storing each pair of results into consecutive global word arrays.
- `frag_lea_adda_movem_add_asr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds a fixed memory address to a0 (2 times in a row), then copies several registers to or from memory, then adds d0 to d1, then adds d1 to d2, then adds d2 to d3, then shifts d3 right by 2, then copies d3 to a fixed memory address, then returns.
- `approach_target_with_step_limit`: Reads two signed 16-bit values from global variables, takes their absolute values, sums them, and shifts right by 2 to compute a step count.
- `filter_and_transform_entries`: Processes a table of 34-byte entries by applying a three-component offset to the first three words of each entry, then filters entries based on coordinate thresholds and copies valid entries to a new table.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `conditional_object_update`: Checks a global variable for zero value and branches to a section of code when the condition is met.
- `copy_structure_data`: Copies structure data to an array element after verifying the element is empty, then advances to the next array element.
- `initialize_blitter_and_accumulate`: Checks five table slots for emptiness; if one is free it stores a global count and another global value into it, then programs the Amiga blitter via hardware registers in a6 with control, dimensions, pointers, and start values.
- `update_sprite_frames`: Processes five sprite entries, updates animation frames using table lookups, accumulates displacement values, and manages audio playback based on sprite positions.
- `update_distance_value`: Calculates a distance approximation using coordinate differences and square root computation, then adjusts a value based on comparison with the result.
- `compute_square_root_approximation`: Computes an approximation of the square root of a value using bit manipulation and iterative refinement techniques.
- `update_wrapping_counter`: Reads a 16-bit counter from a structure, looks up a value from a table using the counter as an index, computes a scaled difference based on two other values from the structure, and updates the counter based on comparison results.
- `accumulate_scaled_displacements`: Reads two pairs of 16-bit values from a structure, multiplies them by fixed-point coefficients, and accumulates the resulting displacements into word fields of another structure and two global variables.
- `update_maze_patrol_entities`: Processes an array of entity structures with a fixed stride, updating positions and states while skipping entries marked with a specific type value.
- `update_camera_and_render_view`: Updates camera position with wrapping at 200-unit boundaries, calculates a depth value from nearby objects, configures display coprocessor registers for rendering, transforms and renders entity coordinates into a buffer, then performs visibility checks on scene elements against the camera viewport bounds.
- `initialize_display_and_copy_entities`: Checks four global word variables for zero to select a data pointer, then configures the display coprocessor by writing copper list addresses and control values into the structure at a6.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a5, then loads 34 into d7, then calls another routine, then returns.
- `frag_lea_moveq_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a5, then loads 20 into d7, then calls another routine, then returns.
- `initialize_render_state`: Sets up initial rendering parameters including bounding box coordinates and viewport dimensions.
- `initialize_rendering_state`: Sets up initial rendering parameters including bounding box coordinates and viewport dimensions.
- `initialize_rendering_state_2`: Sets up initial rendering parameters including bounding box coordinates and viewport dimensions.
- `compute_bounding_box`: Compares coordinate values from input registers with stored bounds, updates maximum and minimum values based on comparisons, calculates differences between coordinates, and stores the resulting values into global variables while performing clamping operations.
- `clamp_four_coordinate_values`: Tests each of four coordinate registers (d3, d3 again after swap, d2, d2 again) for negative or exceeding a threshold (199 for the first pair, 319 for the second), calling a clamping routine when out of range and swapping results back via exg.
- `clamp_and_store_coordinates`: Clamps input coordinates against a maximum bound of 319, stores the clamped value in a global variable, and performs coordinate-based calculations involving subtraction, multiplication, division, and addition before returning modified values.
- `calculate_distance`: Performs distance calculation using coordinate differences and division operations, returning the result or zero if input is negative.
- `compute_projection`: Computes a projection value based on coordinate differences and division operations, returning the result or zero if input exceeds limit.
- `calculate_offset`: Calculates an offset value using coordinate differences and division operations, returning the result or zero if input is negative.
- `find_bounding_box_from_indices`: Reads a count from the list in a0, then loops that many times reading index pairs from a table at a1 to find the maximum and minimum values at offsets 2 and 0 of each entry.
- `transform_points_by_matrix`: Loops d0 times applying a 2D affine transformation to points from tables at a6 and a0.
- `execute_advanced_matrix_operations`: Carries out advanced matrix calculations involving multiple data sources and registers, storing results in memory locations.
- `lookup_table_entry_by_index`: Doubles the index in d0 and uses it to read a word from a table at a global address.
- `test_polygon_winding_order`: Loops over polygon descriptors pointed to by a0, loading three vertex indices from each descriptor.
- `scale_coordinates_by_table_lookup`: Loops d7 times reading x and y values from parallel arrays at two global addresses, along with a scale index.
- `perspective_scale_coordinates`: Loops d7 times reading x and y values from two global arrays plus a depth index.
- `transform_coordinate_pairs`: Loops over pairs of 16-bit values read from two source tables, scaling each by a multiplier register divided by a depth value formed from a third table entry plus an offset register, then adding separate x and y offsets before writing the resulting coordinate pair to a destination buffer.
- `transform_and_project_objects`: For each of six objects, linearly interpolates two coordinate values based on a reference constant of 1400 and copies remaining fields from source to destination structures with a stride of 28 bytes.

### Hyperion (1992)(Black Legend).adf:DATA (raw code file, load address unknown)

- `decode_bitstream`: Processes a bitstream by shifting bits right and storing bytes to memory locations, with conditional operations based on bit values and register contents.
- `load_and_shift_value`: Loads a long word from a pointer in a0, extracts the low byte, stores it as a word in a5, sets the condition code register to 16, then performs a right rotate through carry on the loaded value while decrementing a counter in d3 until zero.
- `shift_and_accumulate`: Shifts bits in a register right by one position and accumulates the least significant bit into a counter, repeating this process a specified number of times before returning.
