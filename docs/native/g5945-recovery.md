# Game 5945 (alien legion (1989)(gainstar)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05945). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (925104 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 105 raw-word lines |
| Functions named and described | pass, 149 of 149 named (0 author symbols), 149 of 149 described (37 by rule, 93 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3374 of 3374 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4178 of 4178 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2343 |
| code | 15472 |
| data | 18627 |
| padding | 854 |
| unused | 887808 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Alien Legion (1989)(Gainstar)[cr].adf:AlienLegion | 2 | 79 | 3 |
| Alien Legion (1989)(Gainstar)[cr].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 355 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 207 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1028 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 70 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 332 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1490 | 42 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 598 | 33 |

## Cases handled

- runtime segment an address: 308 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 132 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 871 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 30 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 239 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1312 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 399 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk02) and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Alien Legion (1989)(Gainstar)[cr].adf:AlienLegion

- `unpack_packed_stream_entry`: Program entry routine that sets up pointers for unpacking a packed stream into chip RAM at address 40000, reads control bits from the packed data via the depacker bit-reader subroutines to decide between literal bytes and back-reference copies, and loops until the output buffer is filled.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Alien Legion (1989)(Gainstar)[cr].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_hardware_and_jump_to_chip_code`: Disables all interrupts by writing 32767 to the interrupt enable, interrupt request, and DMA control registers, then calls a subroutine, sets the coprocessor first instruction location to a fixed address, clears the bitplane control register to zero, re-enables DMA with value 34783 in the DMA control register, and calls another subroutine.
- `clear_audio_registers`: Waits until bit 6 of the DMA control register is clear, then writes maximum values to the interrupt enable and interrupt request registers.
- `process_coordinates_and_compare_bounds`: Calls a validation routine, stores the returned pointer in a global, then calls two subroutines that each return three words stored into separate global structures.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d7, then returns.
- `validate_division_result`: Extends a word value in d0 to long, divides it by 22, and compares the quotient with 79.
- `toggle_bit_and_verify_disk`: Loads a table address via PC-relative lea, masks a global word with 3 to index into it, reads the byte at that offset, and conditionally clears or sets bit 2 of the byte based on whether a separate global word is zero.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to a fixed memory address, then copies 32767 to the memory at an offset from a6 (2 times in a row), then copies the memory at an offset from a6 to a fixed memory address, then copies 33296 to the memory at an offset from a6, then returns.
- `setup_dma_interrupts`: Loads the custom chip base address into a6, reads two words from program memory, sets bit 15 of each to enable DMA and interrupts, and writes them to the interrupt enable and DMA control registers.
- `configure_disk_controller`: Initializes disk controller registers by clearing the disk length, setting the audio disk control, writing a sync value, and setting the disk path pointer.
- `process_data_blocks`: Clears a global counter, then iterates up to 10 blocks starting at address 1280, scanning for a word value of 17545 as a delimiter.
- `write_processed_data`: Loads a table base address from a PC-relative location, indexes into it using a global word shifted left by 4, and retrieves a pointer and a flag.
- `read_joystick_input`: Reads a global word masked to 2 bits as an index into a table at offset 2506 in program memory.
- `frag_move_lea_moveq_and_bset_rts`: Short code fragment that copies 255 to a fixed memory address, then loads the address of a location in the code into a0, then loads 3 into d1, then masks d1 with a location in the code, then sets bit 7 of an indexed entry from a0, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `manage_input_state`: Uses a global word masked to 2 bits as an index into a table at offset 2506.
- `frag_lea_moveq_and_move_cmpi_bne_rts_ad`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d1, then masks d1 with a location in the code, then copies an indexed entry from a0 to d0, then compares an indexed entry from a0 with 79, then branches if the last result was not zero, then returns, then adds 1 to an indexed entry from a0, then clears bit 1 of d0, then jumps to another point in the code.
- `update_input_counter`: Uses a global word masked to 2 bits as an index into a table at offset 2506.
- `validate_index_against_table`: Computes a table pointer by masking a global word with 3 and adding it to a PC-relative base, then compares the byte at that address against 79.
- `frag_bclr_move_bsr_bset`: Short code fragment that clears bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then sets bit 0 of d0, then copies d0 to a fixed memory address.
- `frag_move_subq_bne_rts`: Short code fragment that copies d0 to the stack, then copies 3072 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_audio_volumes`: The routine writes zero to four global variables and then writes zero to the four audio channel volume registers AUD0VOL through AUD3VOL, effectively silencing all audio channels.
- `disable_dma_and_audio`: Clears a global word, sets four audio volume registers to zero, and writes a value to the DMA control register to enable specific channels.
- `update_audio_channels`: Saves all registers, checks a global flag; if nonzero it increments a channel counter and when it reaches 6 resets it to zero.
- `configure_audio_dma`: Updates audio and DMA parameters by reading from tables and structures, performing calculations, and calling another routine multiple times to update hardware registers.
- `update_dma_parameters`: Reads a structure from a table, extracts an index from a byte, and uses it to fetch data from another table to update various fields in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_system_and_main_loop`: Clears INTREQ, INTENA, and DMACON, then zeroes 26 consecutive global bytes in a loop.
- `handle_raster_interrupt_update`: Reads INTREQR and checks bit 5; if set and a global flag is nonzero, it clears that flag and calls eight subroutines in sequence to update scroll position, countdown timers, bitfield counters, and object interactions.
- `frag_bsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `clamp_scroll_and_shift_entries`: Clamps a global scroll offset between 40 and 104, computing the delta from the previous value.
- `spawn_and_configure_object_entry`: Checks a global counter against a threshold at offset a fixed address; if below, it scans an array of 12-byte records for a matching entry, then reads configuration data from a structure pointed to by a global pointer.
- `append_entry_to_table`: Checks if a global counter is below 18; if so, stores registers d1 through d5 into a 24-byte record at the address in a5, clears the zeroed fields, writes -1 as a terminator word, advances a5 by 24 bytes, and increments the counter.
- `process_projectile_collisions`: Iterates over two arrays of 18-byte entries (projectiles at one global pointer, sprites at another), testing each projectile with type field equal to 1 for collision against sprites whose type is between 41 and 44 using bounding-box checks from lookup tables and a bitplane hit test.
- `compute_sprite_position_and_score`: Clears a global word, checks if offset 24 of the structure in a4 equals 31 and conditionally clears offset 32.
- `tick_multi_digit_countdown_timer`: Decrements a global tick counter and when it reaches -1, resets it to 49 and performs a cascading decrement across five word-sized fields in a global block (units base-10, tens base-6, hundreds base-10, thousands base-60, ten-thousands base-10), wrapping each digit on overflow.
- `frag_lea_move_bsr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a2, then copies the memory at a0 (advancing a0) to d7, then calls another routine, then adds 1 to a1, then loops back while counting down d6, then returns.
- `frag_movea_clr_move_addi_cmpi_blt_rts`: Short code fragment that copies a1 to a4, then clears d4, then copies an indexed entry from a2 to an indexed entry from a4, then adds 10 to d7, then adds 40 to d4, then compares d4 with 320, then branches if the comparison was less, then returns.
- `format_value_as_two_digits`: Saves registers, divides the input in d0 by 1000 unsigned, extracts the quotient and remainder as separate words, and calls another routine twice (via a code fragment) to process each word.
- `frag_moveq_divu_move_ext_swap_bsr_subq`: Short code fragment that loads 2 into d1, then divides d0 by 10 (unsigned), then copies d0 to d7, then sign-extends d0, then swaps the halves of d7, then calls another routine, then subtracts 1 from a1, then loops back while counting down d1, then returns.
- `adjust_bitfield_and_counter`: Clamps the input in d0 to 1019 and stores it into two global word variables, then divides by 20 and compares the quotient with a second global counter.
- `process_object_interactions_and_tile`: Iterates through an array of 24-byte object structures, applying boundary checks against screen coordinates stored in global variables to update a collision counter or modify specific object properties.
- `spawn_entry_in_24_byte_table`: Decrements a 16-bit countdown variable at offset 1146 when nonzero and returns; otherwise checks a type value at offset 1216 (must be between 13 and 15 inclusive), verifies a flag at offset 1148 is zero, then writes a record into the next free slot of a table pointed to by offset 1224 using 24-byte stride.
- `filter_entities_by_screen_bounds`: Iterates over a 24-byte-per-entry entity table starting from a global pointer (wrapping to a second buffer when the end is reached), reads each entity's type and position, adjusts the x-coordinate by a scroll delta, and copies entries that pass visibility checks (x within bounds from a lookup table at an absolute address, y between -40 and 168) into a destination buffer.
- `dispatch_entity_type_handlers`: Loops over a table of 24-byte entries starting from a global pointer, decrementing a countdown field at offset 8 in each entry.
- `iterate_and_dispatch_entity_behaviors`: Loops over a 24-byte-per-entry entity table from a global pointer, loading each entry's type and fields into registers.
- `update_projectile_state_machine`: Reads a 16-bit state field at offset 10 of the structure in a0 and dispatches through it: for states 1, 2, or 3 it sets animation frame, direction, and spawn-count fields; for state 0 or negative values it resets the entity.
- `spawn_entity_from_template`: Checks that a type field in d3 matches an expected value and that the sign word at offset 14 of the structure in a0 is negative, then sets that word to 4.
- `advance_entity_frame_state`: Reads a frame index from offset 10 of the structure in a0, looks up a byte from a table indexed by that value, and increments the frame index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_run_main_loop`: Sets up the Amiga coprocessor first instruction address in COP1LCH, enables DMA channels via DMACON with value 34783, and enables interrupts via INTENA with value 49184.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_andi_beq_rts_lea`: Short code fragment that calls another routine, then masks d0 with 16, then branches if the last result was zero, then returns, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads the address of a location in the code into a4, then loads the address of a location in the code into a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_bra`: Short code fragment that merges 66 into d5, then copies a fixed memory address to d6, then jumps to another point in the code.
- `frag_jsr_movem_bsr_move_rte`: Short code fragment that calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `clear_audio_and_blt_registers`: Waits until bit 6 of the DMA control request register is clear, then writes 32767 to DMACON, INTENA, and INTREQ to disable all DMA and interrupts.
- `store_blt_consecutive_pairs`: Loops four times, each iteration storing the low word of a0 into offset 2 and the high word (after swap) into offset 6 of an entry in a table at a fixed address.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 31 into d0, then copies 384 to d1, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies an address to the memory at a1, then returns.
- `fill_table_via_subroutine_calls`: Runs an outer loop 16 times.
- `fill_table_from_word_source`: Reads 16-bit words sequentially from a source buffer pointed to by a0, passes each word through a helper routine that returns a result in d4, and stores that result as a 32-bit long into a destination table at global address a fixed address.
- `frag_moveq_bsr_bra`: Short code fragment that loads 0 into d4, then loads 0 into d2, then calls another routine, then loads 4 into d2, then calls another routine, then loads 8 into d2, then jumps to another point in the code.
- `clamp_and_shift_nibble_value`: Copies d0 into d1, shifts right by d2, masks to the low 4 bits, then checks whether d5 is zero.
- `render_five_sprite_entries`: Loops five times, each iteration loading a longword from a table indexed by the loop counter and calling another routine to process it, then advancing a destination pointer by 898 bytes per iteration.
- `render_score_digits_and_remainder`: Reads three bytes sequentially from the string at a6, converting each to its font glyph via a character lookup routine.
- `format_number_as_digits`: Loops 3 times, each iteration sign-extending d5, dividing it unsigned by 10, extracting the high word of the quotient, adding 48 to convert to an ASCII digit, and calling a lookup routine that searches a character string for a match.
- `lookup_character_and_copy_font_block`: Searches a 36-character string for a match with the character in d0; if not found within 32 characters it defaults to index 37.
- `frag_bsr_beq_cmpi_bne_rts_subi_bpl`: Short code fragment that calls another routine, then branches if the last result was zero, then compares a fixed memory address with 224, then branches if the last result was not zero, then returns, then calls another routine, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was not negative, then returns.
- `read_joystick_direction_state`: Checks a global flag byte; if nonzero it sets a direction variable to 2 and returns.
- `read_keyboard_and_dispatch_key`: Calls a keyboard matrix reader and checks if the result is not -1.
- `read_keyboard_matrix_row`: Checks bit 3 of the CIAA interrupt control register; if clear it returns -1.
- `unpack_chunk_with_checksum`: Copies a block of 9833 longwords from a source table at a fixed address into chip RAM at a fixed address, then reads a header from a descriptor table to obtain the output pointer (relative to a fixed address), a checksum value, and a control word.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_entity_state_machine`: Processes an entity state machine using a 16-bit counter at offset 10, a direction/animation value at offset 6, and a sub-timer at offset 12 of the structure in a0.
- `spawn_entity_on_timer_expiry`: Decrements the 16-bit counter at offset 14 of the structure in a1 and, when it goes negative, calls another routine for a random value masked to 4 bits and adds it to d1 before storing back.
- `frag_move_clr_rts`: Short code fragment that copies 30 to the memory at a0, then copies 2 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `advance_animation_frame_pointer`: Tests the word at offset 10 of the structure in a0; if zero, it reads the frame index at offset 12, looks it up in a PC-relative table, and if the entry is zero defaults to index -2 with the first table value.
- `advance_animation_frame_index`: Clears the word at offset 6 of the structure in a0, reads the frame index at offset 12, and looks it up in a table via a base address loaded from a global pointer.
- `spawn_entity_or_update_timer`: Sets the word at offset 8 of the structure in a0 to 1 and decrements d3; if d3 is non-negative it stores d3 into offset 6 and returns, otherwise it checks whether the type field at offset 0 equals 45 or a global flag is nonzero and skips spawning.
- `frag_move_andi_roxl_eori_rts`: Short code fragment that copies d1 to the stack, then copies a fixed memory address to d1, then copies d1 to d0, then masks d1 with 7, then rotates d0 left through the extend flag by d1, then exclusive-ors 44005 into d0, then copies d0 to a fixed memory address, then copies the top of the stack to d1, then returns.
- `check_tile_collision_flags`: Computes two tile-map addresses from coordinates in d1 and d2 combined with byte offsets from a lookup table indexed by the word at offset 0 of the structure in a0, then scans rows of 42-byte map entries checking bit 13 of the word at offset 2 for each tile.
- `move_object_and_check_bounds`: Clears the word at offset 8 of the structure in a0, calls a collision-checking subroutine, then tests d7 (horizontal movement).
- `update_fragment_timers_and_dispatch`: Iterates a linked list of 24-byte fragment structures, decrementing a timer at offset 8 and reloading it from a table when it reaches zero.
- `frag_move_add_cmpi_blt_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds the memory at an offset from a0 to d0, then compares d0 with 336, then branches if the comparison was less, then copies 65521 to d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_sub_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `update_fragment_position_and_timer`: Sets a global flag to one, toggles a word at offset 16 of the structure in a0, and if it becomes zero increments a counter at offset 14 wrapping at 40, then adds a signed byte from a lookup table indexed by that counter to the position field at offset 2.
- `compact_active_entity_list`: Walks the entity table pointed to by a global pointer, counting entries whose type word is non-negative and whose second word is between 0 and 351.
- `compose_chip_memory_data_words`: Computes a chip memory address by combining a base with an optional offset and a scaled global index, then reads two coordinate globals adding constants 136 and 45 respectively.
- `frag_move_addq_swap_adda_rts`: Short code fragment that copies a0 to d6, then copies d6 to the memory at a1, then adds 4 to a1, then swaps the halves of d6, then copies d6 to the memory at a1, then adds 4 to a1, then copies d5 to the memory at a0 (advancing a0), then copies d4 to the memory at a0 (advancing a0), then adds 128 to a0, then returns.
- `compose_byte_pair_from_inputs`: Builds a 16-bit result in d4 starting with bit 0 of d1, conditionally sets bit 2 if bit 8 of d2 is set, then combines shifted values of d2 and d1 into d5 as a secondary output.
- `update_cutscene_animation_state`: Manages a multi-state animation sequence using a state machine indexed by a global variable, cycling through frames stored in two lookup tables via a countdown timer.
- `handle_audio_dma_transfer`: Checks a global flag and the DMA audio request bits in DMACONR; when an audio channel is requesting service it sets up a display-list entry with sprite data from a table, enables DMA with bit 15 set, polls INTREQR until the transfer completes, then waits 39 iterations before clearing the request and appending a move instruction to the list.
- `verify_checksums_patch_table`: Sums three separate 32-bit tables (35, 10, and 184 entries respectively) via checksum comparisons; if all three match expected values the routine returns, otherwise it writes the byte value 127 into every other word of a 40-entry table at a fixed address.
- `frag_lea_move_neg_suba_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65409 to d1, then negates d1, then subtracts an address from a0, then copies 40 to d0, then copies d1 to the memory at a0, then adds 70 to a0, then loops back while counting down d0, then returns.
- `copy_sprite_data_range`: Copies sprite graphic data from a source table at a fixed address into a destination buffer pointed to by a1, iterating over a range of indices derived from D0 and D1 (each shifted right by 4).
- `set_sprite_and_bpl_positions`: Loops four times writing a chip-memory address from a global variable plus increments of 9984 into the BPL1PTH register and consecutive SPR path-high registers, also storing each value as two words into a table in chip RAM.
- `combine_display_bitmaps_with_or`: Calls one of two sub-routines based on whether a global flag at chip memory address 1050 is zero or nonzero, then loads the Chip and Kickstart base addresses into a6 and a5.
- `read_keyboard_and_dispatch_key_2`: Calls a routine that checks CIAA interrupt control bit 3 for pending keyboard data.
- `frag_lea_move_bsr_btst_seq_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a6 to d0, then calls another routine, then tests bit 7 of the memory at a5, then sets d2 if the last result was zero, then copies d2 to the memory at an offset from a4, then returns.
- `frag_lea_move_bsr_btst_seq_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a6 to d0, then calls another routine, then tests bit 6 of the memory at a5, then sets d2 if the last result was zero, then copies d2 to the memory at an offset from a4, then returns.
- `extract_collision_flags_from_word`: Tests bits 9 and 1 of a 16-bit value in d0, storing each result as a byte (0 or -1) at offsets 2 and 3 of the structure pointed to by a4.
- `poll_cia_keyboard_serial_data`: Checks bit 3 of the CIAA interrupt control register; if clear it returns -1 in d0.
- `tick_display_scroll_counter`: Writes 32767 to the bitplane position register, decrements a global countdown by one, and when it reaches zero reloads it with 1000 then toggles a direction flag while incrementing or decrementing a scroll offset by 273 each tick.
- `initialize_display_lists_and_clear_flags`: Stores the value 50 (decimal) into two bytes in chip memory at offsets a fixed address and a fixed address, then calls a display-list building routine four times with different destination pointers stored at global offsets 1170, 1178, 1174, and 1182, alternating between Y-coordinates 436 and 452 (decimal).
- `build_display_list_for_type_nine`: Clears a long word pointed to by a2, then loops calling a routine that finds the next valid entry.
- `build_display_list_entry_block`: Constructs two 16-bit display-list command words by combining coordinate values from d1 and d2 with flags derived from bit 8 of the y-coordinate and a table lookup via a5, storing them sequentially through a2.
- `find_minimum_priority_entry`: Iterates through a linked list of 24-byte entries starting at a0, skipping entries whose first word is negative or whose bit 14 is set.
- `blit_sprite_rows_to_bitplane`: Iterates over a linked list of sprite descriptors (24 bytes each, terminated by a negative first word), copying the first three words of each descriptor into an output buffer via pointer a0.
- `rasterize_and_blt_sprite_rows`: Clears an 84-byte global bitmask, then iterates over sprite entries pointed to by a0 (each 8 bytes: type word, x-offset word, y-offset word), clamping coordinates against bounds of 21 and 23 pixels and setting bits in the bitmask for each covered pixel row.
- `clear_grid_and_copy_block`: Reads a word from a global variable and stores it into two adjacent globals, then uses scaled offsets to iterate over a 24-by-20 grid of rows and columns, calling a fragment routine for each cell.
- `frag_movem_moveq_move_adda_dbra_rts`: Short code fragment that saves registers on the stack, then loads 3 into d1, then loads 7 into d0, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 48 to a0, then loops back while counting down d0, then adds 9600 to a0, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_lea_adda_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds an address to a0, then copies 370 to d0, then adds 1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_adda_move_subq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds an address to a0, then copies 370 to d0, then subtracts 1 from the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_addq_move_btst_bne_rts_clr_cmpa_bg`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns, then clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the comparison was greater, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_hardware_and_jump_to_chip_code_2`: Disables all interrupts by writing 32767 to the interrupt enable, interrupt request, and DMA control registers, then calls a subroutine to set up chip memory.
- `initialize_game_and_load_resources`: Fills low memory with a self-reference, disables interrupts, loads graphics and sound resources via helper routines, checks the right joystick button, initializes game variables including player coordinates and dimensions, and calls chip code to set up the initial game state.
- `initialize_audio_and_check_state`: Writes 32767 to INTREQ, INTENA, and DMACON to clear pending interrupts and enable DMA, then calls a helper four times.
- `poll_keyboard_serial_port`: Checks bit 3 of the CIAA interrupt control register and exits if clear.
- `frag_move_subi_bpl_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not negative, then returns.
- `copy_pattern_data_to_buffer`: Reads a global word value, clamps it to a maximum of 3, then computes an offset into a source table.
- `update_game_state_counters`: Initializes game state variables by calling subroutines to load coordinate and dimension data, then runs a timed loop that decrements a counter from 9000 while polling CIAA_PRA for fire button input.
- `validate_division_result_2`: Sign-extends the word in d0 to long, divides it unsigned by 22, and compares the quotient with 79.
- `conditionally_execute_disk_operations`: Reads a word from a PC-relative table location into d1 and branches if it is zero.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies the memory at an offset from a6 to a fixed memory address, then copies 33296 to the memory at an offset from a6, then returns.
- `setup_dma_interrupts_2`: Loads the custom chip base address into a6, reads two words from program memory at offsets 1276 and 1278, sets bit 15 of each value, and writes them to the INTENA and DMACON registers.
- `initialize_disk_operations`: Clears DSKLEN, writes to INTREQ, ADKCON, DSKSYNC, and DSKPTH to configure the disk subsystem.
- `process_data_blocks_2`: Clears a global counter, then iterates up to 10 times through memory blocks searching for the marker value 17545.
- `decode_and_store_data`: Loads an index from a global word, shifts it left by 4 to address a table entry, and checks a flag at offset 4.
- `frag_move_nop_rts`: Short code fragment that copies 255 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 135 to a fixed memory address, then returns.
- `check_flag_and_copy_bytes`: Clears a byte at a fixed address, calls another routine that may set it, then compares the byte with the value 104 (the letter h).
- `clear_chipmem_and_copy_data`: Clears 4096 longwords at chip memory address 20480, copies 32 bytes from a table into chip memory at 21480, then copies 90 bytes from chip memory at a fixed address back to 20480, and calls another routine.
- `decode_disk_tracks_via_dma`: Writes 32720 to DMACON to enable disk DMA channels and sets CIA B data direction register to all outputs.
- `frag_move_bsr_rts`: Short code fragment that copies 33296 to a fixed memory address, then copies 255 to a fixed memory address, then calls another routine (4 times in a row), then copies 32767 to a fixed memory address, then returns.
- `load_disk_data_with_unpacking`: Configures disk registers including INTREQ, ADKCON, DSKSYNC, DSKPTH, and DSKLEN, then polls bit 1 of the disk interrupt request register until set.
- `decode_disk_and_start_motor`: Fills a chip-RAM buffer at address 1106 with alternating bit patterns, then loops 1536 times decoding nibbles from a source table at 20480 by masking with a fixed address, inverting, shifting, and conditionally clearing bit 31 based on the previous output byte's LSB.
- `frag_bclr_btst_beq_rts`: Short code fragment that clears bit 4 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_btst_beq_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bset_bclr_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bset_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bsr_rts`: Short code fragment that clears bit 2 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_rts`: Short code fragment that sets bit 2 of a fixed memory address, then calls another routine, then returns.
- `frag_move_nop_bsr_rts`: Short code fragment that copies 127 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 119 to a fixed memory address, then calls another routine, then returns.
- `frag_move_nop_bsr_rts_2`: Short code fragment that copies 127 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 111 to a fixed memory address, then calls another routine, then returns.
- `frag_move_nop_bsr_rts_3`: Short code fragment that copies 127 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 103 to a fixed memory address, then calls another routine, then returns.
- `frag_move_nop_rts_2`: Short code fragment that copies 255 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 135 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 3072 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d7 to the stack, then copies 61440 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
