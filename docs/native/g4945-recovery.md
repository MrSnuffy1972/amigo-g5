# Game 4945 (Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04945). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902528 top-level bytes in 30 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 169 of 169 named (0 author symbols), 169 of 169 described (27 by rule, 123 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 253 of 253 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 533888 bytes, 150 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6018 of 6070 instructions identical in start and length, 4 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 13544 |
| code | 20314 |
| data | 684031 |
| padding | 3903 |
| unused | 180736 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:SIMPMAIN2.EXE | 2 | 79 | 3 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:AGILE | 2 | 79 | 3 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:FILE.EXE | 2 | 79 | 3 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 400 | 9 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address (raw code file, load address unknown) | 1 | 4470 | 117 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address (raw code file, load address unknown) | 1 | 953 | 33 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (50688 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (20480 -> 65152 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (38912 -> 137984 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (17408 -> 47232 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (52288 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (19456 -> 65152 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (49664 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (27712 -> 64384 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (30208 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (12288 -> 47488 bytes)
- runtime segment an address: 174 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:SIMPMAIN2.EXE: ByteKiller 2.0 (xfd) stream found by ancient scan (1224 -> 2560 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:AGILE: ByteKiller 2.0 (xfd) stream found by ancient scan (62276 -> 131072 bytes) but only 0 of 33 sampled windows are in reference RAM: not used
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:FILE.EXE: ByteKiller 2.0 (xfd) stream found by ancient scan (1140 -> 1088 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- 3 never-loaded region(s), 401280 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:SIMPMAIN2.EXE

- `unpack_bitstream_to_chip_memory`: Reads three header longwords from a table to obtain the packed source offset, output size, and checksum seed, then loops decoding the compressed bitstream into chip RAM at address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:AGILE

- `unpack_bitstream_to_chip_memory_2`: Reads three header longwords from a table to obtain the packed source offset, output size, and checksum seed, then loops decoding the compressed bitstream into chip RAM at address a fixed address.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:FILE.EXE

- `unpack_bitstream_to_chip_memory_3`: Reads control bits from a packed bit stream using two helper routines (one for bit-buffer refill, one for multi-bit reads) and decodes them into literal bytes or back-references with offset and length, writing the result byte-by-byte downward into chip memory starting at address a fixed address.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_3`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_level_state_handler`: A large routine with no instruction listing available; it is entered from outside the static flow, calls one unnamed subroutine, and touches no hardware registers according to the provided facts.
- `initialize_chipset_and_jump_boot`: Raises the interrupt priority mask, sets the supervisor stack pointer to chip RAM at offset 1280, writes 32767 to the DMA control register, then calls a memory-fill routine twice for chip RAM regions of 12 and 11 longs before jumping to code at chip RAM offset 1280.
- `enable_dma_and_interrupts`: Saves all registers, installs a vector handler address into the supervisor stack pointer at offset 128 of the system vector table, reads DMACONR, INTENAR, and INTREQR from custom chips, ORs each with 32768 to set bit 15, executes a trap 0 call, then writes the modified values back to DMACON, INTENA, and INTREQ before restoring registers and returning.
- `read_joystick_and_copy_input`: Initializes CIA port B for joystick reading by setting directions, disables blitter DMA, waits for the vertical blank interrupt, then polls CIAA port A and CIAB port B to read two joystick directions with a 3009-iteration delay loop between reads.
- `decode_and_display_bitmapped_tiles`: Computes a quotient and remainder by dividing the input value by 11, stores them at offsets 6 and 8 of the structure in a6, then conditionally calls another routine when the quotient matches a stored value.
- `delay_and_set_direction_flags`: Stores the old value at offset 2 of the structure in a6, writes d0 there, then tests bit 4 of the hardware register at offset 3072 from a5 and clears bit 1 if set.
- `hash_string_to_index_value`: Counts the length of a null-terminated string pointed to by a0, storing it at offset 16 of the structure in a6.
- `frag_move_lsr_bsr_rts`: Short code fragment that copies d0 to d1, then copies d1 to d2, then shifts d2 right by 4, then calls another routine, then copies d2 to the memory at an offset from a0, then copies d1 to d2, then calls another routine, then copies d2 to the memory at an offset from a0, then returns.
- `frag_andi_addi_cmp_bcs_rts`: Short code fragment that masks d2 with 15, then adds 48 to d2, then compares d2 with 58, then branches if the carry flag is set, then adds 7 to d2, then returns.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address (raw code file, load address unknown)

- `initialize_level_state_and_clear_screen_2`: Clears numerous fields of the state structure in a6 to zero, copies default values from offsets 290 through 294 into working fields, sets custom registers, initializes linked-list pointers at offsets 120-132, and calls multiple subroutines to set up level rendering and game logic.
- `update_sprite_frame_and_swap_pointers`: Decrements a counter at offset 102 of the structure in a6 when a flag at offset 93 is set, then selects a word from a table indexed by that counter and another index at offset 118.
- `blit_sprite_row_strip`: Reads a word at offset 68 of the structure pointed to by a6, shifts it right by four bits and doubles it to compute a byte count, then loads a pointer from offset 0 of that structure; if the computed count is zero it returns immediately.
- `compute_scroll_offset_and_blit`: Reads two 16-bit scroll position values at offsets 112 and 116 of the structure in a6, selects base pixel coordinates based on whether the first value is negative, adjusts them by a direction factor derived from comparing masked values at offsets 68 and 114, then computes a final screen offset using the horizontal scroll value shifted right by four bits.
- `blit_sprites_via_copper_blt`: Waits for the blitter to be idle by polling DMACONR bit 6, then configures BLTAPTH, BLTDPTH, and BLTSIZE registers to perform multiple single-line transfers of 1 word each from a source table offset by d0 into chip memory at address d1 plus a fixed base.
- `read_joystick_input_state`: Checks a global variable for the magic value a fixed address; if set, reads a word from offset 408 of the structure in a6, otherwise reads JOY1DAT and calls another routine to process it.
- `scramble_d0_bit_permutation`: Masks d0 with 771, derives a shifted copy in d1 by shifting right one and clearing bit 7, then XORs the two values.
- `pack_flags_and_shift_values`: Adds d1 to d2, shifts the sum left by 8 setting bit 1 of d2 on carry, shifts d1 left by 8 setting bit 2 on carry, and tests bit 0 of d0 to set bit 0 of d2.
- `adjust_position_with_wrap_around`: Reads a longword from offset 22 of the structure in a6, doubles it, then tests bit 23 and bit 1 of the result.
- `advance_object_list_pointers`: Tests the sign of a word at offset 222 of the structure in a6 to choose forward or backward traversal direction.
- `advance_object_list_pointers_by_position`: Uses a position value at offset 68 of the structure in a6 to walk through two pairs of linked lists stored at offsets 120/124 and 128/132.
- `frag_lea_moveq_tst_beq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 19 into d2, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `initialize_structure_data`: Writes a fixed pattern into the memory block pointed to by a0: stores 32768 at offsets 0 and 6, copies d0 and d1 into offsets 2 and 4, stores a1 as a longword at offset 8, then zero-fills four longwords and one word from offset 12 through 27.
- `update_object_spawning_and_motion`: Iterates over up to 20 object slots starting from the pointer at offset 128 in the game state structure, checking each slot's flags for visibility and screen-position constraints against the current scroll value at offset 68.
- `dispatch_object_property_commands`: A jump-table dispatcher that reads an opcode from the stream in a1 and branches to one of many handlers.
- `process_sprite_table_entries`: Decrements a byte counter at offset 265 of the structure in a6 if nonzero, clears a word at offset 230, then loops 19 times over a table of 46-byte entries.
- `process_level_transition_and_state`: Copies 22 words and 17 long pointers from a fixed table at chip RAM offset an address into the state structure starting at offset 290, clears eight byte fields (offsets 47 through 56), then branches on the level number at offset 20; when the level is 4 it installs three function pointers at offsets 76, 80, and 84 and initializes position fields.
- `handle_level_state_transition`: Checks a word at offset 26 of the state structure; if nonzero it decrements a BCD timer at offset 95, resets it to 50 on expiry and borrows from the BCD value at offset 28.
- `reset_objects_and_clear_inactive_slots`: Calls another routine 500 times in a loop, then stores a pointer to a data table at offsets 128 and 132 of the state structure in a6.
- `copy_chip_blocks_and_init`: Copies 35972 bytes from chip RAM at address a fixed address to a buffer at a fixed address in ChipStart, calls another routine via the pointer already in a0, then copies 3199 bytes from chip RAM at a fixed address to a buffer at a fixed address.
- `decompress_fire_data_block`: Reads a four-byte magic tag from the input stream via a helper; if it does not match the ASCII string FIRE, copies 120 bytes backward from the source buffer into a local stack frame and returns.
- `frag_moveq_rol_move_dbra_rts`: Short code fragment that loads 3 into d1, then rotates d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `frag_add_beq_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then returns.
- `shift_byte_left_by_count`: Shifts the low byte of d7 left by the number of bits specified in d0, pulling in new bytes from the stack buffer pointed to by a5 when the shifted-out portion becomes zero.
- `frag_moveq_bsr_subq_bpl_rts`: Short code fragment that loads 1 into d0, then calls another routine, then subtracts 1 from d1, then branches if the last result was not negative, then loads 0 into d0, then returns.
- `decode_bytecode_operand_stream`: A recursive bytecode interpreter that reads opcodes from the stream pointed to by a6.
- `process_level_state_machine`: Dispatches on state bytes at offsets 156, 146, 148, and 152 of the structure in a6 to run level logic including copying 32 words from a pointer table, decrementing countdown timers, reading character data from a lookup table indexed by offset 148, toggling a flag at offset 150 via XOR with 16, and calling subroutines for screen processing and animation updates.
- `advance_animation_frame_state`: Tests a byte at offset 262 of the structure in a6 and returns if nonzero.
- `dispatch_dialog_state_machine`: Checks two state bytes at offsets 172 and 176 of the structure in a6, returning if both are zero.
- `process_screen_state_machine`: Checks a state byte at offset 156 of the structure pointed to by a6 and dispatches on its value.
- `process_player_physics`: Processes player horizontal movement based on input bits, updates velocity at offset 222 with acceleration values of 32 or 64, and applies friction when no input is active.
- `initialize_sprite_table_and_process_flags`: Fills a sprite data table at a PC-relative address by writing the constant 26886 into word offsets 4 through 60 in steps of 8, then writes 257 into the remaining interleaved word offsets.
- `compute_sprite_display_addresses`: Reads a pointer from offset 348 of the structure in a6, adds an offset from a2, then computes two screen positions by subtracting a scroll value at offset 68 and adding constants 128 and 52.
- `update_timed_sprite_positions`: Checks a byte at offset 240 against 255 and manages a countdown at offset 241, incrementing and masking offset 240 with 7.
- `check_zone_collision_and_tile_flags`: Checks whether a position value at offset 64 of the structure in a6 plus 8 falls within an X-range from a zone table pointed to by offset 120, iterating entries until past the end pointer at offset 124; on overlap it computes a Y-offset using a signed byte at offset 228, stores the result at offset 67, and sets collision-related fields at offsets 232-236 and 228 accordingly.
- `compute_sprite_y_offset`: Reads a base value from offset 246 and an index from offset 266 of the structure in a6, then branches on flags at offsets 232, 237, and 144 to select among several paths.
- `process_player_state_machine`: A large state handler that reads input bits from d0 and manages multiple state variables at offsets 222 through 276 of the structure in a6.
- `dispatch_bart_state_machine`: Checks a flag at offset 172 of the structure in a6 and returns if set, then uses the signed word at offset 104 as an index into jump tables to dispatch to a sub-handler via tail-jump.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_tst_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `frag_move_addi_tst_bne_lea_addq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then adds 12 to d1, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a1, then adds 8 to d0, then jumps to another point in the code.
- `frag_lea_bsr_move_bset_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies the memory at an offset from a6 to the memory at an offset from a0, then sets bit 15 of the memory at an offset from a6, then returns.
- `frag_lea_move_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies d0 to the memory at an offset from a6, then returns.
- `frag_lea_tst_beq_rts_2`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `spawn_object_on_fire_button`: Tests bit 7 of the byte at offset 145 and checks that a word at offset 266 is zero.
- `frag_lea_tst_bne_move_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was not zero, then copies 6 to the memory at an offset from a6, then returns.
- `frag_lea_tst_beq_rts_3`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `test_flag_and_load_coordinates`: Tests the byte at offset 232 of a6 and branches away if nonzero; otherwise loads words from offsets 64 and 66 into d0 and d1, adds 16 to d1, tests the word at offset 266 for nonzero, and then adjusts d0 by adding 16 before branching onward.
- `frag_lea_subi_bsr_move_bset_rts`: Short code fragment that loads the address of a location in the code into a1, then subtracts 16 from d0, then calls another routine, then copies the memory at an offset from a6 to the memory at an offset from a0, then sets bit 15 of the memory at an offset from a6, then returns.
- `frag_lea_move_bne_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies the memory at a1 to d0, then branches if the last result was not zero, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a6, then returns.
- `initialize_sprite_spawn_slot`: Tests a flag at offset 18 of the structure in a1 and, if zero, compares a value from offset 2 of that structure against a threshold derived from a global variable (offset 64 of the structure in a6, adjusted by 8 or -2 depending on a flag at offset 266).
- `manage_timed_sprite_spawning_and`: Manages multiple timed sprite events by checking flags at offsets 146, 232, 222, 262, and 245 in the structure pointed to by a6.
- `dispatch_player_state_handler`: Reads the byte at offset 20 of the state structure in a6, uses it as an index into a jump table to branch to one of several sub-handlers via an indirect jump.
- `modify_flags_and_copy_table_entry`: Masks a longword through pointer a4, sets bits in a status byte at offset 390 of the structure in a6, toggles a bit in the byte pointed to by a2 with pre-decrement, and ORs a constant into the base of the structure in a6.
- `adjust_position_and_set_state_byte`: Stores the value 5 into a global byte at offset 157 of the structure in a6, then loads a pointer from a PC-relative address and reads a byte from offset 145.
- `adjust_position_and_update_scroll`: Tests bit 3 of d0 and compares d1 against 512; if both conditions are met, adds 16 to d1 and stores it at offset 2 of the structure in a0.
- `decrement_timer_and_reset_counter`: Stores 5 into offset 157 of a6, decrements the byte at offset 214, and if it reaches zero loads a word from a PC-relative table at offset 2, adds 16 to it, clamps it to 400 if it exceeds 528, then reloads the byte at offset 215, shifts it right by 4, adds 1, stores the result back into offset 214, and adds it to offset 215; on carry it increments the byte at offset 170 by 2 before returning zero.
- `update_scroll_and_check_boundary`: Stores 5 at offset 157 of the structure in a6, decrements a byte counter at offset 214, and when it goes negative resets it to 50.
- `frag_cmp_beq_moveq_addq_rts`: Short code fragment that compares d0 with the memory at an offset from a6, then branches if the last result was zero, then loads 0 into d0, then adds 4 to a7, then returns.
- `initialize_table_entry_fields`: Loads a PC-relative address into a0 and another into a1, stores a1 into offset 8 of the structure pointed to by a0, clears the word at offset 16 of that same structure, clears the byte at offset 170 of a6, then compares d0 with the byte at offset 216 of a6 and branches to different code paths depending on whether they are equal.
- `frag_movea_move_bsr_lea_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 32768 to the memory at an offset from a0, then calls another routine, then loads the address of a location in the code into a0, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 1 to the memory at an offset from a6, then copies 150 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies 1280 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then returns.
- `add_bcd_timer_tick`: Lowers the interrupt priority mask, reads the BCD byte at offset 46 of a6, adds 5 using abcd, and stores the result back; if the result exceeds 21 in BCD it subtracts 16 via sbcd to wrap around and increments the byte at offset 41 by 1.
- `frag_addq_rts`: Short code fragment that adds 2 to the memory at an offset from a6, then returns.
- `frag_move_btst_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d2, then tests bit 1 of d2, then branches if the last result was zero, then clears the memory at an offset from a6, then copies 8 to the memory at an offset from a6, then returns.
- `subtract_bcd_with_overflow_check`: Loads a word from offset 180 of a6 into d0 and sets d1 to 1.
- `add_bcd_value_with_checks`: Tests bit 3 of d2; if set, adds d1 to d0 using abcd and compares the result to 80 in BCD, zeroing a word at offset 180 of a6 on match.
- `frag_movea_move_moveq_bsr_addq_rts`: Short code fragment that copies the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to d0, then loads 64 into d1, then calls another routine, then copies a0 to the memory at an offset from a6, then adds 2 to the memory at an offset from a6, then returns.
- `frag_tst_beq_movea_bne_clr_move_subq_rt`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then subtracts 4 from a7, then returns.
- `dispatch_state_by_byte_index`: Computes the absolute difference between a word at offset 2 of the structure in a0 and a word at offset 64 of a6, adds 8 if negative, and returns early if the result is less than 56.
- `dispatch_state_machine_handler`: A large multi-entry dispatch routine reached via PC-relative address.
- `compute_sprite_position_parameters`: Masks d3 to 15 bits and uses it as an index into a PC-relative word table to load a base value, clears the word at offset 230 of a6, copies the word at offset 294 into offset 276, then subtracts the base from the word at offset 64.
- `compute_object_screen_position`: Reads a word from a table indexed by the low nibble of d3, subtracts it from a value at offset 64 of the structure in a6, and if the difference is greater than or equal to zero but not between 0 and 14 inclusive, stores the table value plus 28 at offset 2 of the object in a0 and a value derived from d7 plus 60 at offset 30; otherwise it stores the raw table value at offset 2 and d7 plus 48 at offset 30.
- `initialize_object_with_position_and_lists`: Pushes two arguments on the stack, calls another routine with a table pointer and direction flags, then checks a byte at offset 286.
- `initialize_level_state_and_clear_screen`: Clears numerous fields of the state structure in a6 to zero, copies default values from offsets 290 through 294 into working fields, sets constants at offsets 226 and 274, then calls a subroutine.
- `check_level_transition_triggers`: Iterates up to four entries of a trigger table (each eight bytes: threshold, upper bound, and two action values) comparing against the 16-bit value at offset 64 of the state structure in a6.
- `update_bcd_countdown_display`: When the 16-bit value at offset 64 of the structure in a6 falls within a specific range, this routine initializes a BCD countdown timer (starting from decimal 60 seconds with a frame divider of 50) and sets up display parameters.
- `clear_and_set_sprite_priority_fields`: Calls a search routine for each of 9 entries in a table at offset 396 of a6, advancing by 10 bytes per entry.
- `search_table_and_clear_entry`: Loads a PC-relative table address into a1, sets d1 to 19 as a loop counter, and copies a0 into d2.
- `toggle_bitfield_entries_by_index`: Multiplies d0 by 5 to index into a PC-relative table, then loops 4 times reading a byte offset from that table and toggling bit 0 of the byte at that offset within the structure in a0.
- `search_table_clear_entry_word`: Loads a PC-relative table address into a1, sets d1 to 19 as a loop counter, and copies a0 into d2.
- `configure_blitter_for_display_list`: Extracts the lower nibble of a word at offset 68 of a6 into offset 118, then iterates over 21 display-list entries checking flags and calling a blitter setup routine for qualifying entries.
- `configure_blitter_operations`: Reads source pointer, dimensions, and coordinates from a parameter block in a0, adjusts them against lookup tables for blitter mask selection and clipping, then writes BLTCON0, BLTAMOD, BLTBMOD, BLTCMOD, BLTDMOD, BLTAPTH, BLTBPTH, BLTCPTH, BLTDPTH, and BLTSIZE registers at chip memory base.
- `or_combine_four_word_tables`: Loops 2703 times, reading one word from each of four source tables at offsets 0, 4288, 8416 and 12544 bytes from a base in a1, OR-ing the four values together, and writing the result to a fifth table at offset 10880 bytes from the same base.
- `blit_display_list_entries`: Reads a linked list of blit descriptors from a pointer in a global variable, setting BLTAPTH, BLTDPTH, BLTAMOD, BLTDMOD and BLTSIZE for each entry until a negative long is encountered; after the loop it swaps two pointers in the global structure.
- `initialize_blitter_and_fill_bitmap`: Writes to Custom chip registers to set up blitter DMA (disabling all channels, setting BLTDMOD to 36, BLTDPTH and BLTSIZE), waits for the blitter via DMACONR bit 6, then calls a color-register writer.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 27 into d0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `blit_single_fixed_block`: Disables blithog mode, sets BLTCON0 to 26-bit planemask mode, computes a source address by adding d0 to a fixed base, and triggers a single blit of width 2 pixels and height 25 rows from that source to a fixed destination.
- `render_hud_score_display`: Calls a font-rendering subroutine for the value at offset 43 of the structure in a6, then either clears two bytes per row across eight rows spaced 160 bytes apart (when the level counter at offset 26 is at most 512, a flag at offset 61 is zero, and a stage byte at offset 95 is at least 25) or draws two columns of nibble-mapped graphics from a lookup table into the same eight-row layout.
- `fill_bitplane_mask_and_setup_blitter`: Toggles bits in memory pointed to by a4 and a6-1 using a modified d0, writes d0 to offset 50 of a0, then fills 27 rows of chip memory at 160-byte intervals with either zero or -1 based on a counter at offset 208 of a6.
- `copy_spread_byte_table`: Copies 37 individual byte values from a fixed source table at 40-byte intervals into the buffer pointed to by a1, writing each byte at matching offsets spaced 40 bytes apart in the destination.
- `fill_pattern_rows_with_value`: Calls a helper to clear memory, then checks a global flag; if nonzero it computes a pointer from a table indexed by a counter and writes the value 127 at three offsets (0, 160, 320) in each of several rows spaced 800 bytes apart, looping until the counter reaches zero.
- `blit_with_dma_wait_retry`: Sets up a blit from a fixed source to a fixed destination with width 1 and height 31, then polls DMACONR bit 6; if the blit is still busy it re-issues the same blit setup with a slightly different destination address before returning.
- `blit_selecting_destination_by_flag`: Disables blithog mode, sets BLTCON0 to 26-bit planemask mode, then tests a byte at offset 42 in the global structure; if nonzero it selects one fixed destination address for the blit, otherwise it selects a different one, both with width 1 and height 31.
- `render_sprite_with_font_fallback`: Waits for the blitter, programs BLTCON0, BLTDPTH, and conditionally BLTAPTH based on whether a table entry at index d0 is nonzero, then starts a blit of 6 rows by 4 words.
- `render_font_string_to_bitmaps`: Reads characters from a null-terminated string in a0, converts each to an index into an 8-byte font table, and writes the 8 bytes of pattern data into eight destination rows spaced 160 bytes apart; also contains a second path that decodes nibbles from d0 and renders up to four characters in a loop.
- `copy_two_nibble_font_rows`: Extracts the high and low nibbles of d0, adds 16 to each to form font-table indices, then copies 8 bytes of pattern data from the font table into two sets of eight destination rows spaced 160 bytes apart from a0.
- `init_custom_and_copy_palette`: Disables interrupts and DMA, sets display control, installs a coprocessor list pointer, configures CIA data direction registers and interrupt control, sets two vector table entries, enables DMA with specific channels, calls a sub-routine, then restores the interrupt mask and copies sixteen words from a source table to a destination in chip RAM.
- `toggle_flag_and_call_dispatch`: Tests a global word and if zero inverts it, then makes three calls through fixed absolute addresses passing different address pointers in a0, writes a constant to the result, and jumps to another fixed address with a pointer in a0.
- `initialize_coppper_and_display_registers`: Stores pointers to two data tables into a structure at offsets 12 and 16 of the pointer in a6, fills each with -1, then clears 22 words spaced 46 bytes apart starting from a third table.
- `handle_cia_keyboard_interrupt`: Handles a CIA-A keyboard interrupt by reading the data register, rotating and inverting the scan code into a global byte at offset 147, clearing bit 6 of CIA-CRA, then searching a table of eight entries to set or clear the corresponding bit in a global byte at offset 409 before returning from exception.
- `frag_movem_move_lea_addq_bsr_jsr_rte`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then loads the address of a location in the code into a6, then adds 1 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `check_special_action_condition`: Reads the signed byte at offset 147 of the state structure in a6 into d0; if it is not positive, returns immediately.
- `render_display_list_and_text`: Configures Blitter DMA registers for bitplane display, sets up BLTSIZE and BLTDPTH for screen rendering, then parses a command byte from the input buffer to select between three modes: mode 1 multiplies a value by 160 and adds it to a global offset, mode 2 adds a byte directly to an offset, or default copies font glyph data into chip RAM at 160-byte row intervals.
- `write_chip_color_registers`: Writes five bytes from a source table into chip registers spaced 160 bytes apart, either filling the low nibble (masking with 15) or the high nibble (shifting right by 4 and masking with -16), selecting the half based on bit 0 of d1 and the register offset from d1 shifted right by 1.
- `frag_move_rts_3`: Short code fragment that copies a0 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6 (2 times in a row), then copies 15 to the memory at an offset from a6, then returns.
- `decrement_bcd_digit_counters`: Manages a countdown timer in the structure at a6, reloading and decrementing counters when they reach zero, then loops over 32 entries comparing each source word against its destination word digit by digit in BCD (hundreds, tens, ones), incrementing or decrementing the destination to match the source depending on the sign byte at offset 286.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_disk_command`: Reads two bytes and a 16-bit word from the parameter stream pointed to by a1, pushes a long value onto the stack, and calls a subroutine via bsr.
- `loop_disk_drive_operations`: Calls several subroutines in sequence within nested loops: an outer loop controlled by d2 decrements until negative, and an inner loop increments d1 until it reaches 12.
- `frag_lea_move_ori_andi_rts`: Short code fragment that loads the address of a location in the code into a0, then copies d0 to the memory at a0, then merges 136 into the memory at an offset from a2, then masks the memory at an offset from a2 with 247, then returns.
- `configure_disk_hardware_and_wait`: Sets up disk drive hardware by writing to CIAB_PRB and CIAB_CRA, acknowledging all CIA interrupts, configuring ADKCON, DMACON, and DSKSYNC registers, then checks bit 5 of CIAA_PRA; if set it falls through without looping.
- `decompress_and_verify_block`: Decompresses a block by reading pairs of longwords from a source table indexed by d1 times 1028, masking each with the pattern a fixed address, doubling one and OR-ing with the other to produce output words written to the buffer at a0, accumulating an XOR checksum; if the final word does not match the checksum it rewinds a0 by 512 bytes, calls another routine, and retries.
- `frag_move_andi_beq_rts`: Short code fragment that copies a location in the code to the memory at an offset from a1, then copies 38940 to the memory at an offset from a1 (2 times in a row), then copies the memory at an offset from a1 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a1, then copies 16384 to the memory at an offset from a1, then returns.
- `scroll_screen_by_pixel_difference`: Computes half the difference between a global target value and the value in d0, then loops that many times calling a hardware-register subroutine to scroll the display one pixel horizontally; if the difference is negative it sets bit 1 of the byte at offset 256 from a2 before the loop and clears it afterward.
- `frag_andi_btst_bne_ori_rts`: Short code fragment that masks the memory at an offset from a2 with 251, then tests bit 0 of d0, then branches if the last result was not zero, then merges 4 into the memory at an offset from a2, then returns.
- `set_hardware_registers`: Clears and then sets bit 0 of a byte at an offset of 256 from a pointer, writes two bytes to offsets 1024 and 1280 from that pointer, and then waits in a loop until bit 0 of a byte at offset 2304 is set.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL].adf:an address (raw code file, load address unknown)

- `handle_scene_transition_dispatch`: Begins with a series of unconditional branches that route to different code paths; one path stores a value at a global address then calls a routine with argument 6, another stores and calls with argument 5 then loads data from two fixed addresses and initializes the state structure by storing 500 at offset 4, and a third path re-initializes display resources before branching onward.
- `frag_move_clr_tst_rts_lea`: Short code fragment that copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then tests d0, then returns, then loads the address of a fixed memory address into a7, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `initialize_game_from_title_screen`: Disables interrupts, sets up the stack pointer, and performs initial hardware and display setup.
- `copy_chip_ram_bitmap_regions`: Loads a PC-relative address into a0, sets d0 to 3, and calls another routine.
- `copy_memory_blocks_to_chip_ram`: Copies 2000 iterations of data from the source in a0 to two chip RAM destinations at a fixed address and a fixed address, transferring three fixed-offset longwords (at offsets 8000, 16000, 24000) plus one sequential longword per iteration into each destination.
- `run_level_initialization_sequence`: Loads a PC-relative address into a0 and calls two subroutines in sequence, then stores 500 (decimal) at offset 4 of the structure in a6 and sets byte 24 to true.
- `fade_palette_to_target_colors`: Stores the source pointer from a0 into a structure at offset 12 of a6, sets fields at offsets 20 and 22, then calls routines to copy memory blocks and clear bitmap regions.
- `execute_dialog_command_byte`: Reads command bytes sequentially from a script buffer pointed to by offset 12 of the structure in a6, dispatching on the opcode: opcodes below 3 call a drawing subroutine, opcode 3 stores a byte into the counter at offset 16, opcode 4 loads two bitmap regions via DMA and blitter then resets that counter, opcode 5 sets the active-count field at offset 22 and updates the script pointer then returns.
- `load_and_initialize_display_scene`: Uses d0 as an index into a PC-relative table of three-word entries, reads a pointer and a word from the selected entry, stores that word at offset 32 and the pointer (plus a base address) at offsets 34 of the structure in a6.
- `update_display_list_entry`: Updates a display-list entry pointed to by a5 based on its command byte, incrementing pointers or toggling flags and setting bit 7 of the second list copy at offset 72.
- `blit_sprites_and_copy_bitmaps`: Calls a blit routine twice with 36-by-36 dimensions and mode word 12802, once for the structure pointed to by a6 and once for the substructure at offset 34.
- `frag_move_clr_rts`: Short code fragment that copies d0 to the memory at a5, then clears the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then copies a2 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then returns.
- `process_sprites_and_blit_tiles`: Calls a sprite command processor for the structures at offsets 48 and 74 of the state in a6, then calls a blit routine twice with 36-by-36 dimensions to copy tile data from chip RAM to fast RAM. The second blit uses source and destination pointers offset by 26 bytes.
- `execute_sprite_command_byte`: Reads command bytes from a data stream pointed to by offset 10 of the structure in a5, handling opcodes for decrementing or setting a frame counter at offset 4, setting a delay byte at offset 20, and clearing a flag at offset 18.
- `build_display_list_from_source`: Constructs two display lists in memory starting at a1 and a1+72 by writing header words derived from d1, then looping over d2 entries copying four words each from interleaved offsets (0, 8000, 16000, 24000) in the source at a0 with a stride of 40 bytes; finally stores the two list addresses into a global table indexed by d0 shifted left by 4.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was zero, then returns.
- `frag_move_clr`: Short code fragment that copies a0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6 (2 times in a row).
- `blit_strip_and_wait_dma`: Calls another routine, then performs two blits of 10-by-10 pixels with mode word 12815 from chip RAM to fast RAM at addresses in the a fixed address range.
- `execute_dialog_command_bytecodes`: Reads command bytes from a script buffer pointed to by offset 12 of the structure in a6, dispatching on each opcode: values below 3 call a helper routine, value 3 sets a parameter at offset 8, value 4 calls another subroutine, value 5 stores a count at offset 22 and returns.
- `read_input_and_check_joy_fire`: Calls another routine to get input, stores the result at offset 38 of the structure in a6 if not an escape character (64), then reads bit 7 of CIAA_PRA to update a joystick status byte at offset 24; if the fire button was previously held and is now released it writes a string identifier to a global variable and clears the low word of d0.
- `read_input_without_escape_action`: Calls another routine to get input, stores the result at offset 38 of the structure in a6 if not an escape character (64), then reads bit 7 of CIAA_PRA to update a joystick status byte at offset 24; if the fire button was previously held and is now released it clears the low word of d0 without writing any global identifier.
- `clear_bitmap_memory_regions`: Calls another routine, then loops 2000 times zeroing four-byte values at offsets 8192, 16384, and 24576 from two base pointers in chip RAM while advancing both pointers.
- `adjust_color_palette_entries`: Calls another routine to obtain a source pointer, then loops over 16 four-byte palette entries comparing each byte against the source data and incrementing or decrementing it toward the target value.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `clear_word_lookup_table`: Loads the address of a table at offset 7036 into a0, then loops 16 times writing a zero word at each successive 4-byte-aligned entry, advancing the pointer by 4 each iteration, and returns when the loop counter reaches minus one.
- `frag_asl_move_lea_movea_rts`: Short code fragment that shifts d0 left by 2, then shifts d1 left by 2, then copies a1 to the stack, then loads the address of a location in the code into a1, then copies a location in the code to the memory at a1, then copies the top of the stack to a1, then returns.
- `render_character_tile_bitmaps`: Computes a destination address in chip RAM from two counters at offsets 8 and 10 of the structure in a6, then reads eight bytes of font data indexed by a character code in d0.
- `initialize_display_and_clear_bitmaps`: Clears fields in the game state structure, sets up a COPPER list by copying 32 bytes from one chip RAM location to another, then configures custom registers including DMACON, INTENA, BPLCON0 for display mode, DIWSTRT/DIWSTOP for window position, DDFSTRT/DDFSTOP for disk read timing, and COP1LCH for the coprocessor.
- `frag_clr_move_andi_lsl_bchg_st_rts`: Short code fragment that clears d1, then copies a fixed memory address to d0, then copies d0 to d1, then masks d1 with 65520, then shifts d1 left by 8, then copies d1 to the memory at a6, then flips bit 7 of d0, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `handle_vertical_blank_interrupt`: Checks a global flag and returns if already set, otherwise saves registers and decrements two countdown timers in the structure at a fixed base address.
- `blit_three_strips_via_dma`: Saves a5 on the stack, sets DMACON to 33792 to enable DMA, configures blitter first-word-low and last-word-low masks to 65535, writes d0 into BLTAMOD and d1 into BLTDMOD, sets BLTCON0 to 2544 with BLTCON1 cleared, then calls a helper routine three times advancing both a0 and a1 by d3 and d4 between calls.
- `blit_sprite_strip`: Stores source pointers and a counter into a structure at offsets 80, 84, and 88 of the base register, then returns.
- `frag_move_rts`: Short code fragment that copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5 (2 times in a row), then copies d2 to the memory at an offset from a5, then returns.
