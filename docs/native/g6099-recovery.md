# Game 6099 (carcharodon - white sharks (1991)(demonware)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06099). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921822 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 18 raw-word lines |
| Functions named and described | pass, 184 of 184 named (0 author symbols), 184 of 184 described (65 by rule, 95 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2677 of 2677 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5942 of 5943 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1972 |
| code | 21190 |
| data | 895388 |
| padding | 200 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf:bootblock | 1 | 62 | 6 |
| logged disk load from Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf boot-block load | 1 | 249 | 8 |
| logged disk load from Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf boot-block load | 1 | 149 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5473 | 156 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |

## Cases handled

- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: the boot block reads 1024 bytes from disk offset 366592 to an address (found statically); recovered as a unit
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: the boot block reads 2048 bytes from disk offset 800256 to an address (found statically); recovered as a unit
- runtime segment an address: 2667 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 10 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 displacement, 1 branch displacement, 1 immediate+address, 1 immediate
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: 2 logged loads cover 3072 bytes of the image
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: blocks 2-715 (bytes 1024-366592) hold a BK: ByteKiller stream (365568 -> 72040 bytes)
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: blocks 718-1562 (bytes 367616-800256) hold a BK: ByteKiller stream (432640 -> 32430 bytes)
- carcharodon - white sharks (1991)(demonware)[cr qtx]/Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf: blocks 1573-1759 (bytes 805376-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy -0.00)
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf:bootblock

- `initialize_chip_and_enable_interrupts`: Calls another routine, then sets fields at offsets 36 and 40 of the structure in a1 to fixed addresses and offset 44 to 2048.
- `frag_move_lea_moveq_dbra_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 127 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_chip_and_jump_to_code`: Clears a longword at chip RAM address 8192, then copies 256 longwords from chip RAM at a fixed address to the same 8192 location using a loop.
- `frag_move_bra`: Short code fragment that copies 32767 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_lea_cmpa_bne_jmp`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory just below a0 (moving a0 down), then compares a1 with a0, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `load_and_execute_chip_program`: Sets fields in a structure pointed to by a1 (offsets 28, 36, 40, 44) with values 2, 2048, a fixed address, and a fixed address respectively, then calls an OS library function through a negative offset from the library base in a6.

### logged disk load from Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf boot-block load

- `unpack_and_validate_bitmapped_data`: Scans a buffer in a0 for a marker word 17545, then reads two header values via a helper subroutine: one provides an index (bits 8-15, must be less than 11) and the other is accumulated as a checksum seed.
- `combine_masked_shifted_values`: loads two longwords from a buffer, masks both with d7, shifts the first left by one bit, and returns the bitwise OR of the results.
- `update_input_state_from_joystick`: Reads d0 as an input parameter, pulses CIAA_PRA bits 7, 3, and then clears bit 3 to strobe a joystick.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `set_bits_and_loop`: Clears bits 1 and 0 of a byte at the address in a1, sets bit 0 of that same byte, and executes a loop that decrements d0 from 3584 to zero.
- `decompress_chunk_to_chip_buffer`: Reads three header words from the packed stream (checksum seed, compressed size, uncompressed size), sets the output pointer in a global variable at offset 8466, then decodes tokens in a loop: literal bytes are copied directly to the chip-memory output buffer, while match tokens copy a previously decoded run of bytes using an offset and length read from the bit stream via two helper calls.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Carcharodon - White Sharks (1991)(Demonware)[cr QTX].adf boot-block load

- `frag_move_clr_rts`: Short code fragment that copies an address to the memory at an offset from a5, then copies 33728 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 33280 to the memory at an offset from a5, then returns.
- `forbid_and_save_state`: Calls exec Forbid, then calls a library-opening stub and saves four state values from the returned structure and a global variable into global memory locations.
- `restore_state_and_permit`: Restores four previously saved state values back into the structure in a5 at offsets 128, 150, and 154, setting bits 15 and 14 on two global words before writing them.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `initialize_color_values`: Loads the constant an address into d0 and writes its upper and lower words to two global word locations.
- `frag_bsr_movea_btst_bne_rts`: Short code fragment that calls another routine, then copies an address to a0, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_move_tst_beq_bsr_bra_rts`: Short code fragment that clears d0, then clears a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `dispatch_handler_command`: Dispatches on the byte in d0: value 1 copies a byte from the pointer in a0 into a byte at offset 4 of a global variable, value 2 stores 255 at offset 0, value 3 clears that same byte, and any other value calls another routine.
- `update_glyph_position`: Calculates a memory address based on two global variables, calls another routine to copy data, and updates the position variables with increment and wraparound logic.
- `frag_lea_moveq_move_subi_cmpi_blt_adda`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies d1 to d0, then subtracts 32 from d0, then compares d0 with 40, then branches if the comparison was less, then adds 320 to a0, then subtracts 40 from d0, then jumps to another point in the code.
- `frag_adda_move_dbra_rts`: Short code fragment that adds d0 to a0, then copies 7 to d0, then copies 40 to d1, then copies 42 to d2, then copies the memory at a0 to the memory at a1, then adds d2 to a1, then adds d1 to a0, then loops back while counting down d0, then returns.
- `copy_glyph_with_optional_mirror`: Maps a character to a glyph row like the other glyph routines and copies eight bytes into the destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_timer_flags_and_update_state`: Reads a 16-bit flag word from offset 30 of the structure in a6 and tests bits 7, 8, 9, and 10.
- `compute_shifted_patterns_update_mask`: Reads a 16-bit global value at 734, computes a combined pattern by OR-ing it with itself shifted left by 1, then stores that combined value at offset 150 of the structure in a6 and the same value shifted left by 7 at offset 154.
- `update_shark_data`: Updates shark-related data structures based on global state flags, writing coordinates, dimensions, and status values to memory locations offset from a6.
- `initialize_pointer_table_and_jump`: Loads a base pointer from a global variable, stores it and derived offsets into multiple global variables and entries of a local table at PC-relative addresses, then performs an indirect jump through the last table entry.
- `update_shark_flags`: Reads the CIAA_PRA register to determine joystick fire-button states, combines them with existing control bits at offset 12 of the structure in a6, and updates a global state variable through conditional logic that increments or clears directional flags based on button presses.
- `fill_arrays_with_or_values`: Computes a stride from d0 by adding 15 and shifting right 4, fills two parallel arrays with cumulative values in a loop of 4 iterations, then performs nested loops that OR five consecutive words from the source array at a4 and store the result into five positions in the destination array at a3.
- `initialize_level_data_and_clear_globals`: Clears multiple global word variables, calls a routine whose return value is stored then XORed with a constant, then loops over two nested iterations (10 rows of 8 bytes each, then 20 rows of 8 bytes) reading bytes from a data pointer via a subroutine and advancing the pointer.
- `run_main_game_frame_update_loop`: Contains nested loops that repeatedly call numerous sub-routines for entity position updates, timer decrements, input processing, level data parsing, scene state dispatching, and display buffer tile copying, with branching controlled by global flags including bit 7 of a status word and a scene-state variable at offset 426.
- `frag_lea_move_moveq_andi_addi_lsr_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then loads 6 into d1, then copies d0 to d2, then masks d2 with 15, then adds 38 to d2, then copies d2 to the memory just below a0 (moving a0 down), then shifts d0 right by 4, then loops back while counting down d1, then returns.
- `update_game_state_variables`: Updates various game state variables based on conditional checks involving input values and bit testing, with multiple branching paths that modify counters, toggle flags via XOR with an inverse mask, and set timer values to constants like 10 or 46.
- `update_shark_position_and_render`: Reads a value from offset 4 of the structure in a6, shifts right by 8, masks to 9 bits, and checks bounds against 24 and 230.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `write_fixed_structure_fields`: Stores eleven predefined 16-bit constants to fixed offsets (142 through 150 and 256 through 266) in the structure pointed to by a6, then returns.
- `copy_tile_data_to_display_buffer`: Checks a flag at offset 318 of a global variable; if not equal to 1, it loads a source pointer from offset 390, indexes into it using a value at offset 314 shifted left by 6, then copies 31 words from the source into a destination at offset 142 of the structure pointed to by offset 386, advancing the destination by 2 bytes each iteration while skipping every other word.
- `compute_coordinates_and_set_display`: Computes screen coordinates by multiplying d3 shifted left 2 with a product of d4 and 9840, adds a base address, then conditionally writes position values to offsets 80, 84, and 88 in the structure at a6 while setting display control words at offsets 64, 66, 70, and 102.
- `frag_move_addi_btst_bne_rts`: Short code fragment that copies 7682 to the memory at an offset from a6, then adds 78848 to d1, then tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then copies d1 to the memory at an offset from a6, then copies 7682 to the memory at an offset from a6, then returns.
- `frag_lea_clr_move_eor_dbra_bra_rts`: Short code fragment that loads the address of a location in the code into a0, then clears d0, then copies an address to d1, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies 17559 to d0, then jumps to another point in the code, then returns.
- `calculate_position_and_update_display`: Validates that d0 is less than 304 and d1 is less than 190, computes tile-based coordinates using a global offset and multiplication by 410, then writes the resulting position and control values to offsets 80, 84, 88, 100, and 102 in the structure at a6 after waiting on bit 6 of offset 2.
- `process_input_and_update_state`: Processes input values by adding a global variable to d1, rotating and shifting to compute coordinates multiplied by 410, combines with a byte from offset 12 of a0, then writes position and control data to multiple offsets in the structure at a6 or sets state flags if bit 6 is already set.
- `update_timers_and_dispatch_events`: Decrements multiple global word-sized countdown timers and triggers specific state changes or event dispatches when they reach zero.
- `manage_timers_and_states`: Manages multiple timers and game states by decrementing counters at various global variable offsets, updating flags based on conditions, setting timer values to constants like 200 or -1, and modifying state variables when countdown timers reach zero.
- `process_entity_entries_in_table`: Loads a fixed address into a0 and sets d5 to 21 as a loop counter.
- `process_entity_spawn_and_update`: Processes an entity structure pointed to by a0: increments a per-type counter, checks whether the type threshold matches, optionally queues spawn data into a linked list, copies position and velocity fields into an output buffer, triggers collision or event handling via subroutines when certain flags at offsets 48, 49, 58, and 74 are set, and updates global timers and state variables accordingly.
- `update_entity_table_positions`: Loops over 21 entity entries starting at a table base, skipping inactive ones (negative word at offset 2), applying per-entity velocity to position fields, checking screen boundary overlap against global camera coordinates with offsets 125 horizontally and 39 vertically, and either spawning or despawning entities by copying data to a scratch buffer and calling subroutines.
- `find_empty_slot_and_store_entity`: Loads a fixed address into a3 and sets d7 to 29 as a loop counter.
- `process_counters_and_spawn`: Loads a global counter into d7 and iterates over a table of 6-byte entries starting at an absolute address, skipping zero-count entries.
- `frag_lea_moveq_add_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 23 into d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `update_object_data`: Searches through a table of 18 entries at a fixed address for one with a negative first word, then copies coordinate pairs from d2 and d3 plus eight longwords from a2 into the found entry, sets a byte to -1 at offset 35, and conditionally shifts a byte left by 2 if a global variable equals 2.
- `spawn_projectile_with_direction`: Validates that the horizontal coordinate in d2 exceeds 40 and falls within a range derived from a global offset, then searches a table of up to ten 44-byte entries at a fixed address for one whose first word is negative.
- `clear_globals_and_tail_dispatch`: Clears eight global word variables to zero, sets two others to -1, writes 384 into a field at offset 150 of the structure in a6, then zeroes sixteen 16-bit entries spaced eight bytes apart starting at chip memory.
- `frag_lea_move_tst_bmi_movem_bsr_dbra_rt`: Short code fragment that loads the address of a fixed memory address into a0, then copies 29 to d5, then tests the memory at a0, then branches if the last result was negative, then copies several registers to or from memory, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d5, then returns.
- `spawn_entity_from_coordinates`: Checks that a global counter at offset 532 is at most 5 and another flag at offset 290 is zero.
- `process_queued_entities_and_jump`: Loads a fixed address into a4 and tests bit 6 at offset 2 of the structure in a6.
- `spawn_objects_by_scene_state`: Checks two global flags and a game-state variable at offset 426, then loads a pointer from a global at offset 368 and branches on a scene-state value at offset 342.
- `dispatch_scene_state_handler`: Tests several global flags for early exit conditions: if a word at offset 282 is nonzero, or a word at offset 678 equals 3, or bit 0 of the byte at offset 679 is set, or bit 7 of the byte at offset 629 is set, it returns without action.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `spawn_entities_from_trigger_zones`: Reads coordinates from globals at offsets 270 and 272, subtracts various fixed offsets, loads pointers from different fields of the structure in a0, and calls another routine multiple times to create entities at those positions.
- `frag_tst_bne_move_subi_bpl_clr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then subtracts 105 from d2, then subtracts 57 from d3, then tests d3, then branches if the last result was not negative, then clears d3, then jumps to another point in the code.
- `frag_cmpi_blt_move_movea_bra`: Short code fragment that compares d3 with 143, then branches if the comparison was less, then copies 143 to d3, then copies the memory at an offset from a0 to a2, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `create_entity_at_fixed_offset`: Checks that a flag at offset 290 is zero, reads coordinates from globals at offsets 270 and 272, subtracts 105 and 39 respectively, loads a pointer from offset 48 of a0 into a2, sets the flag at offset 290 to 7, calls another routine to create an entity, then writes the value 10 as a byte at offset 13 of the returned structure.
- `spawn_three_entities_at_offsets`: If a global state variable is zero, reads two coordinate globals, subtracts three different fixed offsets, and calls an entity-creation routine three times, setting byte 13 of each returned entity to 5; then sets the state variable to 7.
- `spawn_entity_ring_pattern`: If a global flag is zero, reads two coordinate globals seven times, subtracts fixed offsets to form positions in a ring pattern, calls an entity-creation routine for each, and assigns type values of 5 or 6 with sequential indices from negative one to three on each result.
- `spawn_entity_ring_pattern_2`: If a global flag at offset 290 is zero, reads two coordinate globals and spawns twelve entities in a ring pattern by calling an entity-spawn routine twelve times with offsets ranging from -147 to -87 horizontally and -49 to -29 vertically relative to the base coordinates.
- `spawn_entity_after_coordinate_offset`: Tests a global word at offset 290 and branches back if nonzero, otherwise reads two coordinate globals from offsets 270 and 272, subtracts 97 and 39 respectively into d2 and d3, loads a pointer from offset 60 of the structure in a0, sets the global word at offset 290 to 2, calls another routine with those coordinates, and stores byte value 3 at offset 13 of the structure in a1.
- `find_and_modify_object`: Searches through an array of 21 objects starting at a fixed address to find one matching boundary criteria based on two global variables, then either decrements a word counter at offset 32 of the found object or increments a byte in a separate table indexed by a value at offset 13.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32768 to d0, then copies 1279 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then loads the address of a fixed memory address into a0, then copies 767 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (subi.b, subi.b, subi.b) and then falls through into the code that follows, with no return of its own.
- `parse_level_data_from_compressed_buffer`: Reads a compressed level data block from chip memory at a fixed address, decompressing string tokens terminated by sentinel values into multiple indexed tables at a fixed address, a fixed address, a fixed address, and a fixed address.
- `resolve_pointer_indices_in_structure`: Processes multiple structures by reading index values from fields at various offsets, multiplying them by strides (44, 98, 32, or 8 bytes), adding base addresses from global pointers at offsets 356, 388, 516, and 544, and writing the resolved addresses back into the same fields.
- `initialize_structure_fields`: Writes fixed 16-bit constants to offsets 142, 144, 146, 148, 256, 264, and 266 of the structure in a6, then clears the 16-bit words at offsets 258 and 260 before returning.
- `update_scroll_and_copy_data`: Computes a difference between two global variables to adjust a counter at offset 522 within bounds, then uses that counter to index into a table at chip memory offset 7136 with stride 208, copying long values from d2 and d3 into four sub-entries.
- `frag_tst_bne_movea_move_add_lea_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies a0 to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `process_script_command_word`: Reads a 16-bit command word from the buffer in a0 and dispatches on it: stores values to global offsets such as 314, 318, 270, 592, or compares against 1000 to set a timer at offset 262 with a flag at offset 578; one case writes to hardware register 152 of the structure in a6 as either 63000 or 62090 depending on whether the loaded word is zero; another checks a flag at offset 684, clears it, stores a0 and returns.
- `scan_table_entries_for_negative_flag`: Loads a base address into a1 and sets a counter to 21, then loops checking whether the 16-bit word at offset 2 of each entry is negative; if so it calls another routine and returns.
- `update_random_sequence`: Updates a pseudo-random number sequence by computing the difference between a global variable and a table entry indexed by a value from the input structure, then increments or resets counters in two tables based on whether that difference is below 50.
- `frag_move_btst_bne_rte`: Short code fragment that copies 8 to the memory at an offset from a6, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `read_cia_keyboard_data`: Saves d1, reads the CIAA serial data register, sets bit 6 of the CIAA control register A, clears the serial data register, then restores the control register.
- `dispatch_joystick_key_presses`: Reads and clears a global byte holding the latest joystick or keyboard code, then dispatches based on its value: codes 69 and 64 are handled separately, while codes in the range 80 to 95 (excluding 82 and 87) are routed through a secondary check of another global word before calling one of four paired handler routines selected by the specific code.
- `decrement_first_timer_and_signal`: Loads a global data block address into a0, reads a byte at offset 9 as a counter, decrements it, and returns immediately if the result is negative.
- `decrement_second_timer_and_signal`: Loads a global data block address into a0, reads a byte at offset 11 as a counter, decrements it, and returns immediately if the result is negative.
- `decrement_third_timer_and_signal`: Loads a global data block address into a0, reads a byte at offset 13 as a counter, decrements it, and returns immediately if the result is negative.
- `decrement_counter_and_dispatch`: Reads a byte at offset 14 and a counter byte at offset 15 of a global data block, decrements the counter, and returns immediately if it goes negative.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 7 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 9 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_tst_beq_addi_clr_rts`: Short code fragment that copies 10 to a fixed memory address, then copies 700 to a fixed memory address, then copies 12 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 6 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 8 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 4 to a fixed memory address, then copies 140 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 5 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 11 to a fixed memory address, then copies 600 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 6 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies 2 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_10`: Short code fragment that copies 12 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `check_flags_and_adjust_counter`: Loads the address of chip memory offset 2048 into a0, writes 42 to offset 752 in a global variable, sets d7 to 21, then tests the word at offset 2 of a0 for a negative value and branches if so.
- `frag_lea_ext_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then sign-extends d0, then copies 40 to an indexed entry from a1, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then copies 50 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 65488 to a fixed memory address, then copies 3 to a fixed memory address, then calls another routine, then returns.
- `check_shark_collision_state`: Tests several global flags for specific conditions (nonzero counter, zero flag, bit 7 set) and branches accordingly; when a game-state variable equals 3 it sets another global to 16, increments a counter by 8, and calls two sub-routines that copy sprite tile data from a table into a display buffer using loops of 21 and 34 iterations respectively.
- `check_shark_collision_state_2`: Tests several global flags for specific conditions (nonzero counter, zero flag, bit 7 set) and branches accordingly; when a game-state variable equals three it sets a timer to sixteen, increments a score counter by eight, and calls subroutines to render digits and update display values.
- `frag_lea_move_tst_bmi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 21 to d5, then tests the memory at an offset from a0, then branches if the last result was negative, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d5, then returns.
- `clamp_copy_and_store_block`: Clamps the value in d3 between 0 and 165, sets bit 0 of a global variable, stores d2 into another global, then copies 49 words from a source pointer retrieved via a global structure at offset 32 into the buffer pointed to by a0 using a dbra loop.
- `render_digit_display_values`: Loops 7 times to write digit glyphs into a display buffer by extracting nibbles from a global value and calling another routine for each.
- `copy_pattern_data_rows`: Doubles d0 twice to multiply the index by 4, reads a long address from a lookup table at program memory offset 24886, adds it to chip memory base offset 768 to form a source pointer.
- `update_shark_ai_state`: Updates a global state variable using a cyclic counter logic with specific bit checks, then iterates through a table of up to four entries to select an index based on a threshold comparison.
- `setup_render_from_table_a`: Uses d2 as an index shifted left by 3 into a table at chip memory offset an address to load two pointers, reads two words from the first pointer and combines them with shifts and adds.
- `setup_render_from_table_b`: Uses d2 shifted left by 3 to index a table at chip memory offset an address, loading a pointer from offset 4.
- `setup_render_from_table_c`: Uses d2 shifted left by 3 to index a table at chip memory offset an address, loading two pointers from offsets 0 and 4.
- `decompress_tile_map_data`: Calls a decompression routine, then iterates 37 times reading width and height pairs from a source table at a fixed address, expanding each tile row into a destination buffer at a fixed address while building a pointer index table at a fixed address.
- `unpack_level_geometry_data`: Iterates over multiple object groups reading width and height pairs from a source table, expands each into a padded word array with sentinel values, copies two large byte blocks to fixed chip memory addresses, then processes three more objects using the same expansion pattern and stores the resulting pointers.
- `initialize_level_parameters_from_table`: Clears several global word variables at offsets 298, 306, 308, 470, and 460, sets globals at offset 286 to 2 and offset 288 to 17, then loops four times reading a byte from a table pointed to by a0, using it as an index into a jump table to call one of four initialization subroutines.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `dispatches_parameter_from_buffer`: Reads a byte from the buffer in a0 and dispatches to different handlers based on its value, storing results into global variables at offsets 286, 288, 290, 332, 338, 340, or 470.
- `initializes_global_parameter_defaults`: Reads a byte from the buffer in a0, sign-extends it to a word, and stores it in the global variable at offset 460.
- `frag_moveq_dbra_rts`: Short code fragment that loads 255 into d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `initialize_shark_entity_state`: Initializes a shark entity by selecting one of two template tables based on a global flag, copying 179 bytes into a working buffer, then performing a multi-key comparison loop over up to twelve entries with six-byte keys.
- `initialize_shark_data`: Swaps two memory blocks via a temporary buffer at a global pointer, clears a large table, then unpacks tile data from a source array using bit-shifting into an intermediate buffer.
- `initialize_game_state`: Calls another routine, then stores multiple fixed word values into the structure pointed to by a6 at offsets 256, 258, 260, 264, 266, 146, 148, 142, 144, and 150 (twice), and clears the word at offset 384 before returning.
- `build_copper_display_list_from_data_2`: Loops 12 times reading two-word entries from a table pointed to by a4, computing chip memory addresses scaled by 210 and adding a global offset, then fills a display control structure at a6 with copper list pointers (advancing through three parallel source tables) and control words for each iteration.
- `build_copper_display_list_from_data`: Waits for bit 6 of the flag at offset 2 in a6 to clear, then initializes display control fields in the structure at a6 including offsets 150, 70, 64, 66, 80, 76, 84, 100, 98, and 102.
- `build_object_grid_from_templates`: Clears a 4831-long word array at a fixed address, then iterates over 11 groups of 8-byte descriptors passed via a0, counting non-negative entries per group to determine how many objects each group contains.
- `frag_bsr_beq`: Short code fragment that calls another routine, then branches if the last result was zero.
- `update_collision_map`: Reads two words from a data table via a0 to compute coordinates, derives a bit-mask position, and ORs that mask into five byte offsets (1, 43, 85, 127, 169) of a map entry computed from a global base address.
- `frag_move_lsl_moveq_sub_bclr_bne_addq_b`: Short code fragment that copies d3 to d1, then shifts d1 left by 1, then loads 15 into d2, then subtracts d0 from d2, then clears bit 3 of d2, then branches if the last result was not zero, then adds 1 to d1, then tests bit d2 of an indexed entry from a0, then returns.
- `generate_pseudo_random_number`: Reads a 16-bit global variable, multiplies it by two different constants (20077 and 16838), combines the results into a 32-bit value with an additive constant of 12345, stores it back to the same global variable, then divides the upper word by the divisor in d2 and returns the quotient shifted left 16 bits ORed with the remainder.
- `process_shark_animation_data`: Processes shark animation data by updating frame pointers, performing bit manipulation on display buffers at a fixed address and a fixed address, and calculating rendering parameters based on input coordinates from a lookup table.
- `setup_render_parameters`: Computes a map address from a row value multiplied by 210 added to a global base, adjusts column coordinates in d0 and d1, performs bit rotation and shift operations, then writes display parameters into the structure at a6 including offsets 64 through 100 with computed addresses and fixed constants.
- `read_keyboard_byte_to_buffer`: If CIAA interrupt flag bit 3 is set, reads a byte from the keyboard serial data register, negates and rotates it right by one, stores it into a circular buffer via a pointer and count pair, then sets a word at offset 156 of the structure in a6 to 8.
- `process_joystick_input_and_update`: Reads a 16-bit joystick port value, adjusts horizontal and vertical coordinate globals by a speed factor with clamping (horizontal between 146 and 415, vertical between 45 and 224), then packs the two coordinates into a single long word with an offset of 2176 added to the combined value.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (btst.l, btst.l) and then falls through into the code that follows, with no return of its own.
- `initialize_shark_entity_data`: Loops three times, copying a byte from a table into offset 12 of an entity structure at successive addresses, reading two words as coordinates, calling a helper routine, and loading additional parameters from a data pointer.
- `initialize_entity_slots_and_find_nearest`: Loops 4 times writing a handler byte from a table into successive offsets of a structure at address 800, calling another routine each iteration; if bit 6 of offset 2 in the structure in a6 is clear it zeroes fields at offsets 70, 98, and 100 then calls another routine.
- `update_entity_targeting`: Iterates through a table of entities to find the closest valid target based on coordinate distance, stores the result in the current entity's structure, and calculates steering vectors towards that target if one is found.
- `process_entity_ai_targeting`: Iterates over a table of entity structures, copying position data into an output buffer and decrementing a global counter when an entity's state equals 16384.
- `clear_render_buffers`: Loads a base pointer from a global variable, stores a byte from offset 950 into another global, then scans 128 bytes starting at offset 952 to find the maximum signed value.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6 (4 times in a row), then copies 15 to the memory at an offset from a6, then copies 64 to a fixed memory address, then clears a fixed memory address, then returns.
- `update_shark_positions`: Increments a global frame counter and resets it to zero when it reaches 6, then checks four shark objects by testing each one's active flag at offset 3; for each active shark it calls a position-update subroutine with the object descriptor and the corresponding screen-position slot in the structure pointed to by a6 (at offsets 160, 176, 192, and 208).
- `update_shark_position`: Reads the low nibble at offset 2 of the object structure in a4 to select a movement mode: type 0 subtracts the byte at offset 3 from the word at offset 22, clamping it to a minimum of 113; type 1 adds that byte and clamps to a maximum of 856; either result is written to offset 6 of the structure in a5.
- `process_shark_object_data`: Reads a 4-byte object entry from a table indexed by a long offset, extracts a high-nibble type index and low-nibble action code from the second byte, then loads position and state fields from two data tables using the type index scaled by 30.
- `process_object_entry_dispatch`: A short routine that calls another routine to process a shark object data entry, reading a 4-byte record from a table indexed by a long offset and extracting a type index and action code from it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_copper_list_registers`: Stores the constant 430 into a global variable, then loads register d0 with 7, d1 with 7785, d2 with 22 (halved to 11), and sets address registers a0, a1, and a2 to fixed memory addresses.
