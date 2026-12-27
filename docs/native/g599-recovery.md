# Game 599 (rick dangerous ii (1990)(micro style)[cr pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00599). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (947238 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 76 raw-word lines |
| Functions named and described | pass, 311 of 311 named (0 author symbols), 311 of 311 described (72 by rule, 72 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6112 of 6112 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12800 bytes, 52 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9478 of 9491 instructions identical in start and length, 4 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 26647 |
| code | 58174 |
| data | 418502 |
| padding | 11 |
| unused | 443904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf:bootblock | 1 | 34 | 1 |
| logged disk load from Rick Dangerous II (1990)(Micro Style)[cr PDX].adf boot-block load | 1 | 212 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2093 | 65 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6096 | 177 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 11264-11776 (code never loaded by a reference run) | 1 | 33 | 2 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 209408-209920 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 216576-217088 (code never loaded by a reference run) | 1 | 102 | 10 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 224768-226304 (code never loaded by a reference run) | 1 | 44 | 5 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 231936-232960 (code never loaded by a reference run) | 1 | 38 | 4 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 233472-236544 (code never loaded by a reference run) | 1 | 128 | 3 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 237056-239104 (code never loaded by a reference run) | 1 | 308 | 12 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 240640-241152 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 241664-242176 (code never loaded by a reference run) | 1 | 34 | 7 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 244224-245760 (code never loaded by a reference run) | 1 | 337 | 9 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 249856-250880 (code never loaded by a reference run) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: custom-format (non-DOS) disk, 888 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 903 of the 903 PCs the canonical run logged (66202 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 65536 of its 66202 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address (play-deep-routesrp): 1638 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 4473 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 11264-11776 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 209408-209920 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 216576-217088 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 224768-226304 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 231936-232960 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 233472-236544 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 237056-239104 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 240640-241152 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 241664-242176 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 244224-245760 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 249856-250880 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-deep-routesrp) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-deep-routesrp)): both forms recovered; writer: not identified statically (indirect store)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: 12 logged loads cover 18432 bytes of the image
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: 61 track-loaded blocks found in recovered runtime segments and classified through them
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 26-27 (bytes 13312-14336) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.56)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 29-29 (bytes 14848-15360) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 31-31 (bytes 15872-16384) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.76)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 35-35 (bytes 17920-18432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.99)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 415-415 (bytes 212480-212992) outside the filesystem hold data, not code (opcode density 0.020, entropy 3.62)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 419-419 (bytes 214528-215040) outside the filesystem hold data, not code (opcode density 0.047, entropy 2.86)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 428-429 (bytes 219136-220160) outside the filesystem hold data, not code (opcode density 0.023, entropy 5.80)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 484-484 (bytes 247808-248320) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.75)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 494-494 (bytes 252928-253440) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.80)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 497-883 (bytes 254464-452608) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 54 bytes, added as run-time units
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 4 never-loaded region(s), 3584 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 202240 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf:bootblock

- `initialize_boot_environment`: Allocates memory, configures a structure with specific values, and enters a loop that calls a routine via a pointer from the structure and updates the structure's offset until a specific byte is non-zero, finally jumping to a pointer in a global variable.

### logged disk load from Rick Dangerous II (1990)(Micro Style)[cr PDX].adf boot-block load

- `expand_bitstream_control_sequence_2`: Copies a byte from a buffer to another location, then enters a loop that decrements a counter and calls another routine.
- `call_routine_return_argument`: Calls a routine at a fixed address and returns the argument unchanged.
- `expand_bitstream_control_sequence`: Reads a control sequence from a buffer to determine bit counts, which are expanded through repeated additions and shifts, and then copies a specified number of bytes from a source buffer to a destination buffer.
- `parse_bitstream_control_sequence`: Reads a sequence of bytes from a buffer in a3, where each byte is treated as a bit-count that is doubled through repeated additions and conditional branches to determine a final value for d4 and a constant for d0.
- `expand_bitstream_header_data`: Reads a sequence of bit-counts and lengths from a source buffer in a3 to calculate a value for a register and updates a counter in d4 before returning.
- `load_register_values`: Sets register d4 to 5 and register d0 to 3, then branches to another routine.
- `set_register_parameters`: Sets register d4 to 4 and register d0 to 2, then branches to another routine.
- `initialize_register_state`: Sets register d4 to 3 and register d0 to 1, then branches to another routine.
- `expand_bitstream_data`: Reads a sequence of bit-counts and lengths from a source buffer to expand bits into a destination buffer.
- `decompress_bitstream_data_2`: Performs bitstream decompression by reading a sequence of bit-counts and lengths from a table to expand bits into a destination buffer.
- `decompress_bitstream_data`: Reads a length and bit-count from a table to perform bitstream decompression, expanding bits into a destination buffer using a series of shifts and additions.
- `fill_nibble_packed_lookup_table`: Fills 320 table entries, each storing the index's high part shifted left by one and a packed word built from the index's high and low nibbles combined with a fixed constant.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_game_loop`: Serves as the main game loop, repeatedly calling subroutines for player input processing, projectile movement and collision, object table iteration, and state management.
- `set_zero_and_load_address`: Clears register d0 and loads the address of a global variable into a0, then jumps to another routine.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `call_other_routine`: Calls another routine and returns the resulting registers.
- `update_tile_index_mapping`: Saves registers, loads two words from a table into d1 and d2, sets d3 to a constant, loads a pointer into a1, and calls another routine via a branch with link.
- `advance_blitter_cell_copy`: Divides a position by eleven to find a cell and offset, then copies a run of cells with the blitter, advancing until the count is used up.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_interaction_loop`: Loops up to 11 times, each iteration indexing into an object array by multiplying a counter from the stack frame by 1088 and adding it to a base pointer.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine, then returns.
- `compare_globals_then_invoke_handlers`: Compares two global words; if equal it calls another routine and returns its result.
- `store_constant_to_far_address`: Computes an absolute address by subtracting a large offset from the value in d1, writes the constant longword a fixed address to that address, and returns.
- `reset_game_state_variables`: Clears many word variables in memory to zero, sets a few flags to one and one to 256, then zeroes four entries spaced 88 bytes apart in a table pointed to by a6.
- `copy_state_words_to_buffer`: Copies eight word values from game state variables into consecutive words starting at the buffer at 2FD0, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then returns.
- `process_player_input_state`: Reads joystick inputs to update player movement velocity and animation frames, calls a routine to spawn projectiles when fire is pressed, and manages a countdown timer that triggers a state reset upon reaching zero.
- `set_flag_and_play_sound_effect`: Tests bit 7 of d0; if clear it zeroes a global word and returns.
- `spawn_projectile_with_direction`: Plays a sound, marks the projectile active, decrements ammo, sets projectile position from player coordinates and chooses horizontal velocity and sprite based on facing.
- `update_projectile_position_and_collision`: Checks the active flag, computes a screen position from the object's x/y and velocity, calls the collision routine, and updates the stored position or clears the active flag.
- `update_player_movement_and_collision`: Reads joystick input, updates the player's velocity, position and animation, calls the collision routine, and handles death or level transitions.
- `decrement_countdown_return_byte`: Checks a global word; if zero it returns a byte from another global address.
- `frag_tst_bne_rts_move`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies 0 to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `clear_state_and_load_level_data`: Clears a global word at offset 15568 to zero, then tests a global flag; if that flag is zero it calls an external routine with the value from another global plus three as argument, followed by another external call.
- `frag_bsr`: Short code fragment that calls another routine.
- `reset_level_and_reinitialize_objects`: Calls a routine to clear game state variables, then loads a level pointer table entry and advances the pointer past valid entries.
- `scan_table_match_row_flags`: Walks a four-byte-per-entry table pointed to by a global pointer, comparing each entry's low two bits against a global type value and its second byte against a computed row number derived from copper and random registers.
- `frag_tst_bne_move_bsr_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 232 to a fixed memory address, then calls another routine, then jumps to another point in the code, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `load_level_pointer_table_entry`: Saves d0-d1/a0, indexes the table at 54c00 by d0 times eight, stores derived pointers and d1 into globals 6600-6608, 44fa and 4662, restores registers, then calls two routines and returns.
- `count_down_scan_table_words`: Saves d0/a0, reads the word at 125a6, subtracts one, doubles it to index the table at 1466a, then repeatedly calls the routine at 469e while decrementing d0 until it reaches zero, restores registers and returns.
- `clear_bit_seven_in_linked_list`: Indexes into an absolute table at 54c00 using d0 shifted left by 3, reads a word at offset 6 to compute a second offset into the same table, then walks a chain of entries clearing bit 7 of each entry's first byte.
- `advance_pointer_past_valid_entries`: Loads a pointer from a global and walks forward through four-byte table entries, stopping when it reaches an entry whose first byte is zero or whose second byte shifted left by three is greater than or equal to a global word.
- `iterate_object_table_entries`: Returns immediately if a global flag is nonzero, otherwise walks a table of four-byte entries from a global pointer until it reaches a limit computed as a global value plus 200.
- `dispatch_object_byte_to_three_handlers`: Saves d0, reads the byte at a0, and calls one of three routines depending on whether it is 120, 124, or between 1 and 116, then restores d0 and returns.
- `dispatch_object_byte_handlers`: A routine with 54 instructions called by a dispatcher; no pseudo-code or instruction listing is available, so only its call relationship and size are known from the provided facts.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_object_from_template`: Combines two input bytes and stores the result at offsets one and 48 of the structure in a6, then resolves four relative pointers from template data in a1 into absolute addresses stored at offsets 22, 30, 50, and 54.
- `frag_move_bra`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 39 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 40 to the memory at an offset from a6, then jumps to another point in the code.
- `conditionally_reinitialize_object`: Stores a template pointer into the object pointer at offset 30 of the structure in a6, then checks a global variable for value 4; if equal, replaces the pointer with an alternate template, sets the word at offset 14 to 64, clears the words at offsets 34 and 78, stores d0 into offset 0, and branches to initialize_object_from_template.
- `initialize_object_from_template_2`: Calls a scan routine and, if carry is set, initializes the object record in a6 from template data pointed to by a0.
- `frag_move_lea_moveq_bra`: Short code fragment that copies d0 to the stack, then loads the address of a fixed memory address into a6, then loads 5 into d0, then jumps to another point in the code.
- `scan_four_objects_for_zero_state`: Pushes d0, walks up to four 88-byte records from the absolute base 93576, and returns with carry clear if a record word is zero, carry set otherwise.
- `check_object_position_bounds`: Tests whether the word at offset 6 of the structure in a6 is non-negative and less than 296, and whether the word at offset 2 is non-negative and less than 232.
- `reset_two_object_slot_arrays`: Loads a base address into a6 and loops four times calling another routine on each consecutive 88-byte slot, advancing a6 by 88 each iteration.
- `frag_move_tst_beq_movea_cmpa_bclr_rts`: Short code fragment that copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then compares a0 with 0, then branches if the last result was zero, then clears bit 7 of the memory at a0, then copies the top of the stack to a0, then returns.
- `clear_active_flag_and_release_object`: If the word at offset 0 of the structure in a6 is nonzero, zeroes it, then loads a pointer from offset 42.
- `process_object_collision_flags`: Iterates over up to three sub-entries of the object at a0, testing flag bits in each entry's byte 3 and calling collision checks against the player and object tables, clearing bit 7 on failure and returning carry set on collision.
- `check_player_against_screen_bounds`: Returns carry clear if the player position in d0/d1 plus d2/d3 extents lies within the screen bounds at the global coordinate words, otherwise returns carry set; skips check when the pause flag is set.
- `check_player_hits_active_enemy`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `check_two_flags_then_point_in_rect`: Saves d6-d7, tests two global word flags and, if both set, loads two global words into d6/d7 and calls the point-in-rectangle test, returning carry set on hit.
- `check_player_hits_active_enemy_2`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `test_point_inside_rectangle`: Subtracts d0 from d6 and checks the result is non-negative and does not exceed d2, then subtracts d1 from d7 and checks the result is non-negative and does not exceed d3.
- `test_point_in_object_bounds`: If the word at offset 78 of the structure in a2 is nonzero, returns with carry clear immediately.
- `test_offset_rect_overlap`: Tests whether d0 is less than the sum of the word at offset two and the word at offset 38 of a2, and greater than offset two alone.
- `iterate_five_object_slots`: Tests a global word flag and returns immediately if nonzero.
- `process_object_state_transitions`: Reads the object type from offset 0 of the structure in a6, masks it with 60, and dispatches on whether it equals 32, 40, or 44.
- `iterate_four_player_slots`: Loops four times over player slot structures spaced 88 bytes apart starting at a fixed address, calling the per-slot update only when the slot's first word is nonzero.
- `update_player_physics_and_input`: Updates a player slot's velocity, position, collision flags, and animation state from joystick bits and global tables, calling several helper routines and returning when done.
- `check_entity_type_and_flag_bits`: Saves d5, reads the word at offset 2 of a6, masks its low nibble, and if it equals 4 calls a routine then tests the low two bits of a global byte, returning carry set when they are zero and clear otherwise.
- `scan_four_slots_for_free_entry`: Saves d7 and a2, walks four 88-byte slots starting at a global table, and for each active slot with two zero words calls a test routine, setting word 76 to minus one when the test fails.
- `check_object_collision_and_set_flag`: Returns immediately unless a global word at offset 9200 equals 1.
- `frag_move_rts_4`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `start_timer_and_play_sound`: Tests the timer active flag; if zero, sets it to -1, stores 8192 and 25 as timer values, then calls the sound routine with d0=17 and d1=0.
- `stop_timer_and_clear_sound_bit`: If the timer active flag is set, clears it, passes the stored timer value to a conversion routine, calls the sound routine with d0=1, then sets bit 7 at (a0).
- `tick_timer_and_bcd_countdown`: If timer active, decrements the countdown word; when it reaches zero reloads 25, subtracts BCD bytes from the counter via sbcd, and clears the active flag if the timer value is zero.
- `init_five_sprite_slots`: Saves d7/a0/a6, writes 20 to a global, then fills five 88-byte sprite slots from a source table, calling a setup routine per slot, and clears several state words before returning.
- `update_player_and_check_collisions`: Tests two state words, moves five sprite slots by deltas, then runs bounding-box collision checks against obstacles and triggers death or respawn handling before returning.
- `init_shot_velocity_from_player_and_target`: Decrements a cooldown word and returns if nonzero; otherwise calls a sound routine, sets timer and sprite fields, computes velocity deltas from player and target positions, halves them until within four pixels, and stores the result.
- `move_shot_and_check_collision`: Decrements a timer, adds velocity to the shot position, writes the position to a sprite, checks tile collision and a flag bit, and on hit sets a hit marker and clears the active flag.
- `reset_five_sprite_objects_and_report`: Saves d7 and d0-d1, calls the sound routine, then loops five times setting the active word of each 88-byte sprite object to one, decrements the shared counter and returns carry set if it reached zero.
- `scan_tilemap_and_update_collision_state_2`: Saves registers, sets scroll globals, ORs tile attribute bytes from a1 via the table at a0, stores the combined flags, then walks the object.
- `scan_tilemap_and_update_collision_state`: Saves registers, sets scroll globals, ORs tile attribute bytes from a1 via the table at a0, stores the combined flags, then walks the object list testing bounding boxes and updating collision fields.
- `test_rectangle_overlap_bounds`: Saves registers d0 through d7, then checks whether two rectangles overlap by comparing the sum of d4 and d6 against d0, the sum of d5 and d7 against d1, and the sums d0 plus d2 against d4 and d1 plus d3 against d5.
- `scan_objects_for_collision_flag`: Saves registers, builds a lookup table via a call, reads a byte from a1 as an index, tests the mapped byte's bit 1, then walks 44-byte object records checking type bits and calling a collision test, setting bit 1 of a flag word when a hit occurs.
- `scan_terrain_tiles_for_player_collision`: Saves registers, builds a collision bitmask from tile bytes at the level map, then walks the object list checking flagged entries against the player position and sets contact flags and stored coordinates.
- `compute_tilemap_base_pointer`: Loads a base address from an absolute location, adds a global word masked to the upper bits shifted left by 3, then adds another global word shifted right by 3 to produce a final pointer in a1.
- `blit_tilemap_column_strip`: Saves registers, computes a tilemap pointer from 16008 and 16000, stores it and a remainder count, then calls the column blit and fill routines ten times to draw a vertical strip.
- `copy_tilemap_block_and_advance_column`: Saves registers, copies 39 rows of 32 bytes from the source tilemap to the destination buffer, then calls the tile blitter for the current column and advances the column index and source pointer.
- `copy_blocks_and_cycle_buffer_index`: Saves all data and address registers, then copies thirty-eight blocks of eight longs each from one memory region to another, walking both pointers downward by thirty-two bytes per iteration.
- `blit_tile_column_from_tileset`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_eight_sprite_blocks_from_table`: For eight entries, reads a byte from (a0), scales it by sixteen, and copies four longwords from the table at a fixed address into (a1), 28(a1), 60(a1) and 92(a1), advancing a1 by one longword each time.
- `frag_move_andi_jsr_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then masks a fixed memory address with 7, then calls another routine (2 times in a row), then returns.
- `conditionally_adjust_scroll_position`: Checks a global flag and returns immediately if it is nonzero; otherwise reads a global position value, subtracts the low three bits of another global variable from it, and compares the result against thresholds of 155 and 134.
- `advance_scroll_and_refresh_screen`: Advances a global scroll counter by adding a delta to it, clamping to an upper bound stored in another global when the sum exceeds it.
- `retreat_scroll_and_refresh_screen`: Advances a global scroll counter by adding a delta to it, clamping to a lower bound stored in another global when the sum falls below it.
- `advance_byte_counter_mod`: Saves d0, loads the word at the counter address, adds the word at the increment address, masks the result to a byte, stores it back to the counter, restores d0 and returns.
- `clear_object_record_array`: Loops while the word at the address in a6 is non-negative.
- `frag_movem_movea_lea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `draw_active_objects_with_zero_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative.
- `draw_active_objects_with_set_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative.
- `draw_object_tile_with_bank_select`: Reads a bank index from offset 14 of the structure in a6.
- `frag_lea_tst_bmi_beq_add_bra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was negative, then branches if the last result was zero, then adds d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code, then returns.
- `advance_script_stream_pointer`: Steps the script pointer at offset 30 of a6 through command words, handling jump, delay and call opcodes, updating the current command word at offset 14 and returning carry set when a command was consumed.
- `process_animation_frame_sequence`: Reads a pointer at offset 22 of the structure in a6 and returns if it is null.
- `advance_script_stream_pointer_2`: Reads the script pointer at offset 22 of a6, skips zero and marker words, optionally calls a routine for marker entries, loads a count and two signed bytes, advances the pointer and returns with carry set or clear.
- `reset_script_slot_table`: Saves a6, clears the slot count word, stores the table base pointer, then walks fourteen-byte records clearing each first byte until a negative byte ends the loop, restoring a6 and returning.
- `queue_tile_blit_entry`: Checks a global counter against 40 and returns if it is not less than that value, otherwise scans a table of 14-byte entries for the first slot whose status byte is zero.
- `advance_effect_positions_forward`: Walks the fourteen-byte effect slots, adding thirty-two to each active slot's position field and freeing slots whose position passes the limit, decrementing the effect count.
- `retreat_effect_positions_backward`: Walks the fourteen-byte effect slots, subtracting thirty-two from each active slot's position field and freeing slots whose position falls below the limit, decrementing the effect count.
- `reset_sound_channel_state_block`: Writes zero to three bytes and a longword, zero to two words, then sets two words to minus one and one word to six in the sound state block, and returns.
- `frag_move_rts_6`: Short code fragment that copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `increment_score_display_counter`: Pushes d0, loads the word at a fixed address, increments it, clamps it to at most 6, stores it back, sets the word at a fixed address to all ones, then restores d0 and returns.
- `clear_and_copy_text_labels`: Saves registers, checks a global flag and if nonzero calls a blit routine with coordinates 4 and 0.
- `bcd_add_score_and_split_digits`: If the flag word is zero, saves registers, stores d0, adds three bytes of d0 into a buffer with decimal adjust, splits three bytes into nibble digits in memory, restores registers and sets the flag word to all ones.
- `frag_move_bsr_dbra_bra`: Short code fragment that copies a fixed memory address to d1, then copies an address to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bsr_dbra_bra_2`: Short code fragment that copies 20480 to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 65536 to d0, then calls another routine, then loops back while counting down d1, then returns.
- `toggle_flag_and_run_four_step_sequence`: Clears a word flag, sets it to all ones if a status bit is set, then conditionally runs a four-step call sequence with carry checks and finally stores all ones to a global word.
- `frag_movem_bsr_movea_lea_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `decode_rle_byte_stream`: Reads a count from the first longword at a0, then loops that many times.
- `update_scroll_position_from_input`: Initializes scroll globals, checks a display flag and returns early if inactive or a counter is zero.
- `draw_status_bar_if_active`: Returns immediately when the display flag is zero; otherwise saves registers, loads dimensions twelve by twenty-one and a graphic pointer, selects an alternate pointer when the second flag is set and calls the blitter routine.
- `init_level_and_wait_for_input`: Calls setup routines, sets four word variables to minus one, draws a screen region, then polls the input flag and a hardware bit until a key is pressed before calling the exit routine.
- `poll_input_until_key_or_timeout`: Saves d0, d1 and d7, loops up to 175 times calling the input routine and checking the input flag, clearing a word variable, and returns carry set on keypress or clear on timeout.
- `frag_cmpi_bne_bsr_move_bra_rts`: Short code fragment that compares a fixed memory address with 64, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code, then copies an address to a fixed memory address, then calls another routine, then returns.
- `adjust_scroll_table_and_blit_tiles`: Saves registers, calls three subroutines to reset display state, then loops over eight rows of thirty bytes each decrementing every byte in a table at a fixed address.
- `update_high_score_table_and_input_name`: Compares a score against a table of eight entries, shifts existing entries down if the new score is higher, draws the table, and enters a loop to collect a name via joystick input.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_record_from_template`: Reads a 16-bit index from offset 2 of the source structure in a0 and calls another routine to look up an 88-byte record pointer into a2.
- `frag_move_bsr_lea_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then calls another routine, then copies 0 to the memory at a2, then loads the address of the memory at an offset from a0 into a0, then returns.
- `init_object_velocity_and_advance_source`: Reads a word from offset two of a0 into d2, calls the shared setup routine, clears the long at offset twenty-two of a2, copies two words from a0 into a2 offsets ten and twelve, then advances a0 by eight.
- `set_object_pointer_from_offset_table`: Reads a word from offset two of a0 into d2, calls the shared setup routine, adds the word at offset four of a0 to the base at 55400, stores the result at offset thirty of a2, clears the word at offset thirty-four and advances a0 by six.
- `advance_a0_by_script_entry_size`: Tests the word at offset 2 of a0; if zero it calls the routine at a fixed address then advances a0 by 4, otherwise it indexes the table at a fixed address by that word and jumps to the routine at 36982 before advancing a0 by 16.
- `search_for_sentinel_byte`: Iterates through a memory block starting from an offset until a negative byte value is encountered.
- `frag_lea_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_movem_moveq_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then loads the address of the memory at an offset from a0 into a0, then returns.
- `update_entity_positions_and_effects`: Loops over entity records from a0, advances each active record's x and y by velocity or a called routine, then runs effect and sound updates based on the game mode word.
- `frag_move_bsr_lea_adda_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then calls another routine, then loads the address of a fixed memory address into a3, then adds the memory at an offset from a0 to a3, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_lea_rts_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_move_addi_lea_adda_rts`: Short code fragment that copies a0 to a fixed memory address, then adds 4 to a fixed memory address, then copies the memory at an offset from a0 to d2, then loads the address of a fixed memory address into a0, then adds d2 to a0, then returns.
- `frag_movea_rts`: Short code fragment that copies a fixed memory address to a0, then returns.
- `frag_lea_rts_3`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `index_58_byte_record_table`: Multiplies d2 by 88, loads the base address of a record table into a2, adds the product to a2 and returns with a2 pointing at the selected record.
- `initialize_global_values`: Stores two specific longword values into two consecutive global variables.
- `mix_two_global_words`: Reads two 32-bit global variables, rotates the second left by 3 bits, subtracts 7 from it, XORs the result with the first value into the low word of the second variable, and writes both values back to their globals.
- `blit_initial_tile_column_blocks`: Saves registers, sets up source tile data at one fixed address with destination bitplane and mask addresses, calls another routine to blit a single column pair.
- `blit_tile_column_pair_to_bitplanes`: Reads two tile indices from the byte stream at a0, looks each up in the tile table at a5, and copies 40 bytes per tile into four interleaved bitplanes at a1 and the mask plane at a2, advancing pointers and repeating for sixteen rows.
- `blit_screen_with_wrap_check`: Reads a global scroll-offset variable, adds 192 and masks to 8 bits, then compares against the original offset.
- `blit_four_bitplane_block_with_mask`: Returns immediately if d0 is zero; otherwise programs the blitter control and modulo registers and issues four blits copying 8192-byte blocks from a0 to a1, waiting on the blitter busy bit between each.
- `blit_tile_row_offset`: Saves registers, computes a tile source offset from the word at the tile index variable, subtracts 8, scales it, sets a0/a1/a2 to tile, bitmap and mask bases, then calls the blitter routine.
- `blit_tile_column_pair`: Computes a scroll offset from a global word masked to five bits plus 208, scaled by 8, then adjusts source and destination pointers by that offset and calls a routine to blit a pair of tile columns into the bitplane buffers.
- `render_level_tilemap_to_bitplanes`: Clears the tile index variable, then copies 24 rows of 32 tile bytes from the tile table into four bitplanes and a mask buffer, honoring the scroll offset in the scroll variable.
- `run_full_screen_refresh_sequence`: Calls a setup routine, clears several global words, calls additional initialization routines including tilemap column strip blitting and object slot array resetting, then loops repeatedly calling another routine with counter reset checks until the counter is not at end.
- `draw_two_shifted_sprite_frames`: Saves a0-a2, loads two pointers from globals, offsets each by 324 bytes, calls two drawing routines with a2 advanced by two, then restores registers and returns.
- `run_level_initialization_sequence`: Calls a series of sub-routines in sequence to reset object slot arrays, clear global variables, render the tilemap to bitplanes, blit screen blocks with wrap checks, and reset counters.
- `blit_wide_then_narrow_blocks`: Loads two global pointers, adds offsets 324 and 328 respectively, calls a wide-block blit routine on the first pointer, then advances the second pointer by 30 bytes and calls a narrow-block blit routine before restoring registers.
- `blit_four_wide_blocks`: Sets both blit modulo registers to 10, then four times waits for blitter idle and starts a 12303-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_narrow_blocks`: Sets both blit modulo registers to 38, then four times waits for blitter idle and starts a 12289-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_8k_planes_to_screen`: Saves a0/a2, sets blitter control and modulo registers, then four times waits for blitter idle and copies 8192 bytes from chip memory to the screen bitmap, advancing both pointers.
- `draw_tile_block_from_tilemap`: Saves all registers, computes destination bitmap and source tilemap addresses from the descriptor in a0, then for each tile row and column copies 32 bytes of tile graphics into four bitplanes.
- `blit_sprite_tiles_to_bitplanes`: For eight sprite entries, advances the animation frame, reads a 40-byte tile from chip memory and copies it into four interleaved bitplanes plus a mask plane at the pointers stored in each entry.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `manipulate_stack_and_registers`: Performs a series of register and memory manipulations: ORIs zero into d0, decrements a0 by 32, tests bit 2 at the address below a2, adds 67 to a byte in indexed addressing mode off a0, tests bit 0 on the stack below a7, toggles bit 0 of d7, ANDs the byte below a3 with 52, and subtracts 1639 from d5.
- `mask_bytes_and_add_constant`: ANDs three consecutive bytes below a2 with masks 34, 51, and 51 respectively, adds 9209 to a word two bytes below a6, stores a value into a global variable, and returns a combined result in d0 and d1.
- `disable_dma_interrupts_and_clear_buffer`: Writes all bits to DMACON and INTENA to disable DMA and interrupts, then zeroes a large block of memory starting at the buffer address before returning.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_movem_addi_bsr_jsr_move_rte`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `enable_dma_and_interrupts_set_supervisor`: Writes the DMA and interrupt enable masks to the custom chip registers, sets the supervisor bit in the status register and clears all interrupt requests before returning.
- `frag_move_rts_2`: Short code fragment that copies 33856 to a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (2 times in a row), then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `copy_16_colors_shifted_to_color_registers`: Saves d0-d1/a1, stores a0 to a global pointer, then copies 16 words from (a0) into COLOR00 registers, each value shifted left by one, and restores registers.
- `fade_palette_up_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes raises each color's red, green and blue components when above thresholds and writes doubled values to COLOR00.
- `fade_palette_down_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes lowers each color's red, green and blue components when nonzero and writes doubled values to COLOR00.
- `decrement_pointers_and_modify_registers`: Decrements a0 by 32, tests bit 2 at the address below a2, adds 67 to a byte via indexed addressing from a0, tests bit 0 on the stack below a7, toggles bit 0 of d7, ANDs the byte below a3 with 52, and subtracts 1639 from d5.
- `reset_counter_if_at_end`: Saves d0-d1, loads two counters from absolute memory, and clears the first counter when the second minus one is not greater and the values match.
- `call_reset_when_counter_at_end`: Saves d0, loads the second counter minus one, compares it with the first counter, calls the reset routine when not greater, then restores d0 and returns.
- `toggle_six_playfield_bytes`: Flips bit 7 of six longword-addressed bytes in memory, toggling each byte's high bit, then returns to the caller.
- `run_command_list_until_negative`: Saves d0-d1/a0-a1, walks a word list at a0 reading opcode words, and for each non-negative word reads a parameter and pointer then calls the dispatcher; restores registers and returns.
- `blit_tile_column_to_bitplanes`: Saves registers, computes a playfield destination from d0 and d1, then for each byte in the a0 list until a terminator copies eight tile rows into interleaved bitplane offsets and advances to the next column.
- `blit_tile_column_to_bitplanes_2`: Reads tile indices from the byte stream at a0 until a 255 terminator, and for each index copies 32 bytes of tile data from the tile table into four interleaved bitplanes at a1, advancing a1 by one byte per tile.
- `clear_both_playfield_buffers`: Saves a0, loads the two playfield buffer pointers from fixed memory, calls the clear routine on each, then restores a0 and returns.
- `clear_playfield_buffer_32_rows`: Saves registers, then writes 32 rows of 32 zero bytes starting at a0 using a dbra loop over d7, restoring registers and returning.
- `blit_tile_column_to_two_bitplanes`: Copies a 24-row by 16-word tile from the tile data at offset d0 times 1536 into two destination buffers, writing each word to both the first and second bitplane areas 8192 bytes apart.
- `draw_masked_tile_to_four_bitplanes`: Clips the tile at d0,d1 against the screen, then ORs or masked-ORs tile words from a0 into four bitplanes at a1 spaced 8192 bytes apart, advancing 40 bytes per row.
- `draw_masked_tile_with_terrain_mask`: Like the masked tile blitter but also ANDs each tile word with a mask fetched from the terrain buffer at a5, advancing that buffer 40 bytes per row and wrapping after 256 rows.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `disable_cia_interrupts_and_store_value`: BCD-adjusts d0 into d6, stores the value an address into a global variable, then writes 127 followed by 137 to the CIAA interrupt control register at address a fixed address.
- `handle_keyboard_interrupt`: Saves d0, reads the CIA keyboard serial register, and if bit 3 is set, rotates and inverts the byte before storing it in a keymap entry, then updates certain registers and returns from exception; otherwise it returns immediately.
- `process_input_state`: Clears a word in a global variable, reads a byte from a global variable, and evaluates bits within hardware input registers to calculate and store new values into a routine address and a global byte.
- `test_flag_and_branch_or_return`: Tests a word-sized global variable; if it is zero, branches forward past the return instruction into subsequent code, otherwise returns immediately.
- `select_and_register_sound_slot`: Saves all registers, indexes a table at 1c2f0 by d0, and either starts a pending sound via d1 or picks the least-used of four sound slots and records d0 there before calling the sound start routine.
- `update_sound_channel_state`: Calls a routine that returns a base pointer, then checks three global flags at offsets 2, 4, and 6 from that pointer.
- `reset_sound_channels_and_counters`: Saves all registers, clears four channel bytes at offsets 22, 90, 158 and 226 from a base table, calls a sound reset routine, then zeroes several word counters and restores registers.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then jumps to another point in the code.
- `initialize_audio_channel_from_descriptor`: Stores a pointer to a global table and sets two global words (one to 64, one cleared), then indexes into a descriptor table using d0 doubled twice and a secondary table using d1 masked to 2 bits.
- `init_four_player_sprite_slots`: Saves d0, calls a setup routine, writes CIAA and custom chip registers, then fills four sprite slot structures with frame pointers, flags and zeroed fields before returning.
- `process_sprite_channel_commands`: Calls a subroutine, checks a global flag, then ORs four bytes at offsets 22, 90, 158, and 226 of a structure into a global byte; if nonzero it calls a helper routine four times with paired source-data and destination-table pointers.
- `process_sprite_channel_state`: Processes one frame of a sprite channel by first calling two sub-routines, then parsing command bytes from a data stream: values below 200 select a new sprite graphic via a lookup table and set the active pointer, while special codes above 200 set a speed byte, write to a global variable, or deactivate the channel.
- `dispatch_sprite_command_byte`: Reads a command byte from the stream in a3 and dispatches on its value.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `advance_animation_frame_counter`: Decrements a frame delay counter at offset 62 of the structure in a4, and when it reaches zero decrements a secondary counter at offset 63; if that also reaches zero, reads a byte from a data stream pointed to by offset 58, stores its low three bits as the new frame index at offset 62, and computes a base address by shifting the byte right by three, masking with 31, and adding the value at offset 23.
- `check_sprite_table_entry_flag`: Loads the base of a sprite table via a PC-relative address, indexes into it using the byte at offset 64 of the structure in a4 shifted left by three bits and masked to eight bits.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `start_sound_channel_playback`: When the counters at offsets 48 and 51 of a4 are active, decrements the reload counter at offset 50, then programs a custom chip audio channel via a6, sets the sample pointer, period, volume and DMA length from the sound descriptor at a0, and installs the playback interrupt routine.
- `reset_audio_and_dma_registers`: Writes constant values to several audio-related registers and clears several other memory-mapped registers and values in a table.
- `frag_bsr_lea`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then loads the address of a location in the code into a3, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a location in the code into a3.
- `update_sound_slot_playback`: Checks a sound slot's active flag, decrements its counter, calls a helper and a slot callback, then sets period and volume in the audio hardware or clears the slot.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `stop_audio_channel_playback`: Reads a word from the channel structure in a3, sets bit 15, and writes the result to the audio control register at offset 150 of the base in a6.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `advance_audio_channel_position`: Tests whether the word at offset 6 of the structure in a3 is non-negative.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `frag_move_andi_and_lsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 1920, then masks d0 with a fixed memory address, then copies d0 to a fixed memory address (2 times in a row), then shifts d0 right by 7, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `decrement_global_frame_counters`: Reads a word from an absolute address, and if nonzero decrements a second word two bytes later.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 11264-11776 (code never loaded by a reference run)

- `install_trap_handler`: Writes the address of the current routine into a specific memory location and executes a trap to trigger a custom interrupt handler, then enters an infinite loop.
- `copy_self_to_ram`: Disables interrupts and DMA, sets the stack pointer to a high memory location, and copies a block of data from a local source to a destination in high memory before jumping to that destination.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 216576-217088 (code never loaded by a reference run)

- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `adjust_joystick_counter_with_loop`: Saves d2 into d3, calls another routine, then reads a signed word from a local table indexed by twice the value at offset -36 of the structure in a6.
- `poll_fire_button_or_clear_table`: Tests bit 4 of CIAA_PRA (joystick port A at a fixed address); if set, it loops 85 times calling another routine with d0 equal to 3 and d1 equal to -1, then sets d0 to 30.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `set_joystick_direction_bits`: Calls another routine that returns a value in d1; if d1 is negative it skips ahead.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `toggle_joystick_port_bit`: Reads a word from offset -36 of the structure in a6 and uses it as a bit index to clear one bit in CIAB_PRB (port B data register at a fixed address).
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_rts_5`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 224768-226304 (code never loaded by a reference run)

- `clear_active_flags_in_sprite_list`: Saves d0 and a0 on the stack, then indexes into an absolute table at a fixed address using d0 shifted left by three bits to find a word offset.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_cmpa_bne_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then compares a0 with 0, then branches if the last result was not zero, then jumps to another point in the code.
- `search_sprite_list_by_index`: Walks a linked list starting at a0.
- `frag_move_movem_rts`: Short code fragment that copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 231936-232960 (code never loaded by a reference run)

- `initialize_sprite_channel_entries`: Saves d7 and d0–d1 on the stack, calls a routine at an absolute address with d0 set to 24 and d1 cleared.
- `frag_move_ori_rts`: Short code fragment that copies the top of the stack to d7, then merges 1 into the condition codes, then returns.
- `test_rectangle_overlap_condition`: Saves all data registers d0 through d7 on the stack.
- `frag_movem_andi_rts`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 233472-236544 (code never loaded by a reference run)

- `shift_word_and_update_global_counter`: Shifts a word right by one bit in place, then updates a global variable through arithmetic involving shifts by five and three with masking to two bits.
- `blit_tile_column_from_tileset_2`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_sprite_data_blocks`: Reads 8 bytes from the buffer in a0, shifts each left by 4 to index into a table at an absolute address, and copies four longwords from that table into the structure in a1 at offsets 0, 28, 60, and 92.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 237056-239104 (code never loaded by a reference run)

- `empty_region_returns_immediately`: The routine consists of a single return instruction and does nothing else; it is located in a region of the disk image that is never loaded during normal gameplay.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `advance_entries_upward_past_limit`: Loops over a linked list starting at an absolute address, testing each entry's status byte; for positive-status entries it adds 32 to the value at offset 2 and clears the status byte and decrements a global counter when the result exceeds 65740.
- `frag_move_lea_bra`: Short code fragment that copies d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `advance_entries_downward_past_limit`: Mirrors R2 but subtracts 32 from the value at offset 2 of each entry and clears the status byte and decrements a global counter when the result drops below 65400.
- `frag_move_lea_bra_2`: Short code fragment that copies d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `traverse_linked_list_collecting_entries`: Reads a count from the structure in a0, then iterates that many times following a chain of word-offset links starting at offset 1020 within the same structure.
- `frag_move_subq_bne_movem_rts`: Short code fragment that copies d3 to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_moveq_move_bra`: Short code fragment that loads 15 into d1, then copies the memory at a2 (advancing a2) to d2, then jumps to another point in the code.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 241664-242176 (code never loaded by a reference run)

- `store_table_address_in_structure`: Calls another routine with the word at offset 2 of a0, then computes an address by adding the word at offset 4 of a0 to an absolute base and stores that longword at offset 22 of the structure in a2.
- `frag_lea_rts_4`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_move_addi_lea_adda_rts_2`: Short code fragment that copies a0 to a fixed memory address, then adds 4 to a fixed memory address, then copies the memory at an offset from a0 to d2, then loads the address of a fixed memory address into a0, then adds d2 to a0, then returns.
- `frag_movea_rts_2`: Short code fragment that copies a fixed memory address to a0, then returns.
- `frag_lea_rts_5`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `compute_table_address_or_checksum`: Multiplies d2 by 88 (decimal) and adds the result to a base address in a2 to form an indexed pointer, then returns.
- `initialize_global_values_2`: Stores two specific longword values into two consecutive global variables.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 244224-245760 (code never loaded by a reference run)

- `blit_three_memory_blocks_sequentially`: Performs three blitter transfers, each copying 12304 words.
- `init_bitplane_and_display_window`: Writes the bitplane modulo, control, collision, data-fetch and display window registers to set up a full-screen low-resolution playfield.
- `frag_move_rts_3`: Short code fragment that copies 33856 to a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (2 times in a row), then returns.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `process_sprite_coordinate_arrays`: Contains three code paths: the first copies 16 words from a source pointed to by a0 into chip memory at a fixed address, doubling each word and storing the pointer in a global variable.
- `fade_palette_up_by_bit_planes_2`: Copies 16 colors to a buffer, then over 8 passes raises each color's red, green and blue components when above thresholds and writes doubled values to COLOR00.
- `fade_palette_down_by_bit_planes_2`: Copies 16 colors to a buffer, then over 8 passes lowers each color's red, green and blue components when nonzero and writes doubled values to COLOR00.
- `compare_counters_and_clear_flag`: Reads a global word counter into d0 and another global word into d1, decrements d1 by 1, then compares it against the first counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_nop_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (3 times in a row), then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address (2 times in a row), then copies 16271 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_nop_moveq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (3 times in a row), then loads 0 into d0, then returns.
