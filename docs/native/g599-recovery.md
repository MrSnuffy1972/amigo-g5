# Game 599 (rick dangerous ii (1990)(micro style)[cr pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00599). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (947238 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 77 raw-word lines |
| Functions named and described | pass, 284 of 284 named (0 author symbols), 284 of 284 described (60 by rule, 86 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5629 of 5629 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 9216 bytes, 25 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9069 of 9082 instructions identical in start and length, 4 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 27517 |
| code | 59900 |
| data | 415907 |
| padding | 10 |
| unused | 443904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf:bootblock | 1 | 34 | 1 |
| logged disk load from Rick Dangerous II (1990)(Micro Style)[cr PDX].adf boot-block load | 1 | 212 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2093 | 65 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6101 | 177 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 11264-11776 (code never loaded by a reference run) | 1 | 33 | 2 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 209408-209920 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 216576-217088 (code never loaded by a reference run) | 1 | 102 | 9 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 224768-226304 (code never loaded by a reference run) | 1 | 44 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 231936-232960 (code never loaded by a reference run) | 1 | 38 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 233472-233984 (code never loaded by a reference run) | 1 | 128 | 3 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 237056-239104 (code never loaded by a reference run) | 1 | 308 | 1 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 241664-242176 (code never loaded by a reference run) | 1 | 34 | 5 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 244224-245760 (code never loaded by a reference run) | 1 | 337 | 5 |
| Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 249856-250368 (code never loaded by a reference run) | 1 | 20 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: custom-format (non-DOS) disk, 888 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 903 of the 903 PCs the canonical run logged (66202 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 65536 of its 66202 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc01): 1370 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 4258 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 11264-11776 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 209408-209920 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 216576-217088 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 224768-226304 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 231936-232960 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 233472-233984 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 237056-239104 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 241664-242176 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 244224-245760 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: bytes 249856-250368 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: 11 logged loads cover 14848 bytes of the image
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: 66 track-loaded blocks found in recovered runtime segments and classified through them
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 26-27 (bytes 13312-14336) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.56)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 29-29 (bytes 14848-15360) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 31-31 (bytes 15872-16384) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.76)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 35-35 (bytes 17920-18432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.99)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 415-415 (bytes 212480-212992) outside the filesystem hold data, not code (opcode density 0.020, entropy 3.62)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 419-419 (bytes 214528-215040) outside the filesystem hold data, not code (opcode density 0.047, entropy 2.86)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 428-428 (bytes 219136-219648) outside the filesystem hold data, not code (opcode density 0.020, entropy 6.47)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 458-458 (bytes 234496-235008) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.17)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 460-461 (bytes 235520-236544) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.29)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 484-484 (bytes 247808-248320) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.75)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 494-494 (bytes 252928-253440) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.80)
- rick dangerous ii (1990)(micro style)[cr pdx]/Rick Dangerous II (1990)(Micro Style)[cr PDX].adf: blocks 497-883 (bytes 254464-452608) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 54 bytes, added as run-time units
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 2 never-loaded region(s), 2048 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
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

- `run_main_gameplay_loop`: Main game loop that repeatedly reads joystick input, updates player movement with collision detection, iterates object entries for projectiles and enemies, scans event table entries, and checks a global state variable to branch between normal gameplay, level transition (when the state equals 69), or a wait-for-button-release sequence.
- `set_zero_and_load_address`: Clears register d0 and loads the address of a global variable into a0, then jumps to another routine.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `call_other_routine`: Calls another routine and returns the resulting registers.
- `update_tile_index_mapping`: Saves registers, loads two words from a table into d1 and d2, sets d3 to a constant, loads a pointer into a1, and calls another routine via a branch with link.
- `advance_blitter_cell_copy`: Divides a position value by eleven to find a cell index and offset, then loops copying runs of cells via blitter calls, advancing the position until the count is exhausted.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_level_object_collisions`: Loops over objects indexed by a counter multiplied by 1088, checking each object's active flag at offset 1088 and testing collision conditions against a bitmask.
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
- `set_audio_dma_control`: The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable.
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
- `sync_dirty_flag_and_dispatch`: Compares two global words; if they are equal it calls another routine and returns its result.
- `store_constant_to_far_address`: Computes an absolute address by subtracting a large offset from the value in d1, writes the constant longword a fixed address to that address, and returns.
- `reset_game_state_variables`: Clears many word variables in memory to zero, sets a few flags to one and one to 256, then zeroes four entries spaced 88 bytes apart in a table pointed to by a6.
- `copy_state_words_to_buffer`: Copies eight word values from game state variables into consecutive words starting at the buffer at 2FD0, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then returns.
- `update_player_state_machine`: Processes player input by reading joystick directions and button presses, updates a state machine with multiple branches handling different action states, spawns projectiles via direction-aware helper when firing conditions are met, reads message data from a pointer-based stream, and iterates over a table of four entries writing computed values into fields at stride 44 bytes.
- `check_button_and_fire_event`: Tests bit 7 of d0; if clear it zeroes a global word at offset 2634 and returns.
- `spawn_projectile_with_direction`: Plays a sound, marks the projectile active, decrements ammo, sets projectile position from player coordinates and chooses horizontal velocity and sprite based on facing.
- `update_projectile_position_and_collision`: Checks the active flag, computes a screen position from the object's x/y and velocity, calls the collision routine, and updates the stored position or clears the active flag.
- `update_player_movement_and_collision`: Reads joystick input, updates the player's velocity, position and animation, calls the collision routine, and handles death or level transitions.
- `read_next_message_byte_pair`: Checks a global flag; if nonzero it reads two bytes from a pointer stored in a global variable, stores them into consecutive global bytes, decrements a count byte, and returns the second byte.
- `clear_sound_state_if_active`: Tests the word at a fixed address; if zero returns immediately, otherwise clears that word and resets the sound state words and pointer at a fixed address-a fixed address before returning.
- `clear_state_and_load_level_data`: Clears a global word at offset 15568 to zero, then tests a global flag; if that flag is zero it calls an external routine with the value from another global plus three as argument, followed by another external call.
- `frag_bsr`: Short code fragment that calls another routine.
- `reset_level_and_reinitialize_objects`: Calls a routine to clear game state variables, then loads a level pointer table entry and advances the pointer past valid entries.
- `scan_and_match_event_entries`: Loops through four-byte entries in a table pointed to by a global variable, comparing each entry's type field masked with three against a target value and its second byte against a computed screen coordinate.
- `frag_tst_bne_move_bsr_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 232 to a fixed memory address, then calls another routine, then jumps to another point in the code, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `load_level_pointer_table_entry`: Saves d0-d1/a0, indexes the table at 54c00 by d0 times eight, stores derived pointers and d1 into globals 6600-6608, 44fa and 4662, restores registers, then calls two routines and returns.
- `count_down_scan_table_words`: Saves d0/a0, reads the word at 125a6, subtracts one, doubles it to index the table at 1466a, then repeatedly calls the routine at 469e while decrementing d0 until it reaches zero, restores registers and returns.
- `clear_active_flag_in_entry_chain`: Indexes into a table at an absolute address using d0 shifted left by three, reads a word at offset 6 to find a sub-table, then loops through four-byte entries clearing bit 7 of each entry's first byte.
- `advance_pointer_past_valid_entries`: Loads a pointer from a global and walks forward through four-byte table entries, stopping when it reaches an entry whose first byte is zero or whose second byte shifted left by three is greater than or equal to a global word.
- `iterate_and_update_object_entries`: Checks a global flag and returns early if set.
- `dispatch_object_byte_to_three_handlers`: Saves d0, reads the byte at a0, and calls one of three routines depending on whether it is 120, 124, or between 1 and 116, then restores d0 and returns.
- `dispatch_single_object_byte_handler`: Saves d0, reads the byte at a0, and calls one of three different routines depending on whether that byte equals 120, 124, or falls in the range one through 116.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_object_from_template`: Combines two input bytes and stores the result at offsets one and 48 of the structure in a6.
- `frag_move_bra`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 39 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 40 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then jumps to another point in the code.
- `spawn_object_from_free_slot`: Calls a scanner that checks up to four records for a zero state word.
- `init_projectile_entity_from_type_byte`: Calls a collision check, then uses the low bits of the byte at a0 to select a type table entry, storing animation, position, velocity and flags into a6 and marking a0.
- `frag_move_lea_moveq_bra`: Short code fragment that copies d0 to the stack, then loads the address of a fixed memory address into a6, then loads 5 into d0, then jumps to another point in the code.
- `scan_four_objects_for_zero_state`: Pushes d0, walks up to four 88-byte records from the absolute base 93576, and returns with carry clear if a record word is zero, carry set otherwise.
- `check_object_bounds_range`: Tests whether the word at offset six of the structure in a6 is non-negative and less than 200, and whether the word at offset two is non-negative and less than 233.
- `reset_object_slot_arrays`: Loads a base address into a6, then loops four times calling another routine on each 88-byte slot before advancing by 88.
- `frag_move_tst_beq_movea_cmpa_bclr_rts`: Short code fragment that copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then compares a0 with 0, then branches if the last result was zero, then clears bit 7 of the memory at a0, then copies the top of the stack to a0, then returns.
- `clear_channel_flag_unless_bit6_set`: If the word at offset zero of the structure in a6 is nonzero, zeroes it, loads the pointer stored at offset 42 into a0, and if that pointer is not null and bit six of its byte three is clear, clears bit seven of the first byte pointed to by a0.
- `process_object_collision_flags`: Iterates over up to three sub-entries of the object at a0, testing flag bits in each entry's byte 3 and calling collision checks against the player and object tables, clearing bit 7 on failure and returning carry set on collision.
- `check_player_against_screen_bounds`: Returns carry clear if the player position in d0/d1 plus d2/d3 extents lies within the screen bounds at the global coordinate words, otherwise returns carry set; skips check when the pause flag is set.
- `check_player_hits_active_enemy`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `check_two_flags_then_point_in_rect`: Saves d6-d7, tests two global word flags and, if both set, loads two global words into d6/d7 and calls the point-in-rectangle test, returning carry set on hit.
- `check_player_hits_active_enemy_2`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `test_point_inside_rectangle`: Subtracts d0 from d6 and checks whether the result is non-negative and no greater than d2, then subtracts d1 from d7 and checks whether the result is non-negative and no greater than d3.
- `test_expanded_rect_overlap`: Returns with carry clear if the word at offset 78 of a2 is nonzero.
- `test_offset_rect_overlap`: Tests whether d0 is less than the sum of the word at offset two and the word at offset 38 of a2, and greater than offset two alone.
- `iterate_five_object_slots`: Tests a global word flag at offset 53072 and returns immediately if nonzero.
- `process_object_state_machine`: Dispatches on the object type field at offset 0 of the structure in a6 (masked with decimal 60, compared against 32, 40, and 44) to select different behavior paths.
- `iterate_four_player_slots`: Loops four times over player slot structures spaced 88 bytes apart starting at a fixed address, calling the per-slot update only when the slot's first word is nonzero.
- `update_player_physics_and_input`: Updates a player slot's velocity, position, collision flags, and animation state from joystick bits and global tables, calling several helper routines and returning when done.
- `check_entity_type_and_flag_bits`: Saves d5, reads the word at offset 2 of a6, masks its low nibble, and if it equals 4 calls a routine then tests the low two bits of a global byte, returning carry set when they are zero and clear otherwise.
- `scan_four_slots_for_free_entry`: Saves d7 and a2, walks four 88-byte slots starting at a global table, and for each active slot with two zero words calls a test routine, setting word 76 to minus one when the test fails.
- `check_object_collision_and_set_flag`: Returns immediately unless a global word at offset 23F0 equals 1.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `start_timer_and_play_sound`: Tests the timer active flag; if zero, sets it to -1, stores 8192 and 25 as timer values, then calls the sound routine with d0=17 and d1=0.
- `stop_timer_and_clear_sound_bit`: If the timer active flag is set, clears it, passes the stored timer value to a conversion routine, calls the sound routine with d0=1, then sets bit 7 at (a0).
- `tick_timer_and_bcd_countdown`: If timer active, decrements the countdown word; when it reaches zero reloads 25, subtracts BCD bytes from the counter via sbcd, and clears the active flag if the timer value is zero.
- `init_five_sprite_slots`: Saves d7/a0/a6, writes 20 to a global, then fills five 88-byte sprite slots from a source table, calling a setup routine per slot, and clears several state words before returning.
- `update_player_and_check_collisions`: Tests two state words, moves five sprite slots by deltas, then runs bounding-box collision checks against obstacles and triggers death or respawn handling before returning.
- `init_shot_velocity_from_player_and_target`: Decrements a cooldown word and returns if nonzero; otherwise calls a sound routine, sets timer and sprite fields, computes velocity deltas from player and target positions, halves them until within four pixels, and stores the result.
- `move_shot_and_check_collision`: Decrements a timer, adds velocity to the shot position, writes the position to a sprite, checks tile collision and a flag bit, and on hit sets a hit marker and clears the active flag.
- `reset_five_sprite_objects_and_report`: Saves d7 and d0-d1, calls the sound routine, then loops five times setting the active word of each 88-byte sprite object to one, decrements the shared counter and returns carry set if it reached zero.
- `scan_tilemap_and_update_collision_state_2`: Saves registers, sets scroll globals, ORs tile attribute bytes from a1 via the table at a0, stores the combined flags, then walks the object linked list checking each entry's type and position fields against thresholds, calling another routine to test collision conditions and updating per-object state flags accordingly.
- `scan_tilemap_and_update_collision_state`: Saves registers, sets scroll globals, ORs tile attribute bytes from a1 via the table at a0, stores the combined flags, then walks the object list testing bounding boxes and updating collision fields.
- `test_rectangle_overlap_bounds`: Saves registers d0 through d7, then checks whether two rectangles overlap by comparing the sum of d4 and d6 against d0, the sum of d5 and d7 against d1, and the sums d0 plus d2 against d4 and d1 plus d3 against d5.
- `scan_objects_for_collision_flag`: Saves registers, builds a lookup table via a call, reads a byte from a1 as an index, tests the mapped byte's bit 1, then walks 44-byte object records checking type bits and calling a collision test, setting bit 1 of a flag word when a hit occurs.
- `scan_terrain_tiles_for_player_collision`: Saves registers, builds a collision bitmask from tile bytes at the level map, then walks the object list checking flagged entries against the player position and sets contact flags and stored coordinates.
- `compute_sprite_data_address`: Loads a base address from a fixed memory location, then adds to it a value read from one global variable shifted left by three positions and another global variable added directly.
- `blit_tilemap_column_strip`: Saves registers, computes a tilemap pointer from 16008 and 16000, stores it and a remainder count, then calls the column blit and fill routines ten times to draw a vertical strip.
- `copy_tilemap_block_and_advance_column`: Saves registers, copies 39 rows of 32 bytes from the source tilemap to the destination buffer, then calls the tile blitter for the current column and advances the column index and source pointer.
- `copy_block_and_cycle_buffer_index`: Saves registers, then copies thirty-eight blocks of eight longs each from one memory region to another, walking both pointers downward by thirty-two bytes per iteration.
- `blit_tile_column_from_tileset`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_eight_sprite_blocks_from_table`: For eight entries, reads a byte from (a0), scales it by sixteen, and copies four longwords from the table at a fixed address into (a1), 28(a1), 60(a1) and 92(a1), advancing a1 by one longword each time.
- `frag_move_andi_jsr_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then masks a fixed memory address with 7, then calls another routine (2 times in a row), then returns.
- `check_scroll_trigger_conditions`: Returns immediately if a global flag is nonzero; otherwise masks a global position value with 7, subtracts it from another global variable, and compares the result against thresholds of 155 and 134.
- `advance_scroll_and_refresh_screen`: Advances a global scroll counter by adding it to itself, wrapping when the signed sum overflows, then if the value changed calls a block-copy routine, an incrementing byte-counter update, a memory test fragment, an effect-position forward walk, and a tile-row blit to refresh the display.
- `retreat_scroll_and_refresh_screen`: Decreases a global scroll counter by subtracting it from itself with signed-overflow wrapping, then if the value changed calls a tilemap-block copy routine, an incrementing byte-counter update, a memory test fragment, an effect-position backward walk, and a second tile-row blit to refresh the display.
- `advance_byte_counter_mod`: Saves d0, loads the word at the counter address, adds the word at the increment address, masks the result to a byte, stores it back to the counter, restores d0 and returns.
- `clear_entity_records_until_negative`: Walks a6 through records of forty-four bytes each, clearing the first word and several later word and long fields at offsets eight, sixteen, twenty-six, twenty-eight, thirty, thirty-four, and thirty-six within each record.
- `frag_movem_movea_lea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `draw_active_objects_with_zero_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative; for each object whose flag at offset zero is nonzero and whose word at offset twenty (ten words in) is zero, it calls a sprite-drawing routine, then advances to the next structure.
- `draw_active_objects_with_set_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative; for each object whose flag at offset zero is nonzero and whose word at offset twenty (ten words in) is also nonzero, it clears that word to zero, calls a sprite-drawing routine, then advances to the next structure.
- `draw_object_sprite_by_type`: Saves registers, reads the object type from offset fourteen of the structure in a6, and selects one of several sprite base tables by comparing that type against thresholds of one hundred ninety-two, one hundred twenty-eight, and sixty-four.
- `frag_lea_tst_bmi_beq_add_bra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was negative, then branches if the last result was zero, then adds d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code, then returns.
- `advance_script_stream_pointer`: Steps the script pointer at offset 30 of a6 through command words, handling jump, delay and call opcodes, updating the current command word at offset 14 and returning carry set when a command was consumed.
- `process_animation_frame_sequence`: Reads a pointer at offset twenty-two of the structure in a6 and returns if it is null.
- `advance_script_stream_pointer_2`: Reads the script pointer at offset 22 of a6, skips zero and marker words, optionally calls a routine for marker entries, loads a count and two signed bytes, advances the pointer and returns with carry set or clear.
- `reset_script_slot_table`: Saves a6, clears the slot count word, stores the table base pointer, then walks fourteen-byte records clearing each first byte until a negative byte ends the loop, restoring a6 and returning.
- `enqueue_next_sprite_draw_request`: Checks whether a global counter has reached forty and returns if so; otherwise scans a table of fourteen-byte slots for an empty one (byte zero is zero), marks it as used by writing one, computes a scaled column index from the value in d0 via a helper call, adds a two-bit offset from another global byte, stores the result along with registers a0, a3, and a4 into the slot fields, and increments the counter.
- `advance_effect_positions_forward`: Walks the fourteen-byte effect slots, adding thirty-two to each active slot's position field and freeing slots whose position passes the limit, decrementing the effect count.
- `retreat_effect_positions_backward`: Walks the fourteen-byte effect slots, subtracting thirty-two from each active slot's position field and freeing slots whose position falls below the limit, decrementing the effect count.
- `reset_sound_channel_state_block`: Writes zero to three bytes and a longword, zero to two words, then sets two words to minus one and one word to six in the sound state block, and returns.
- `frag_move_rts_3`: Short code fragment that copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `increment_score_display_counter`: Pushes d0, loads the word at a fixed address, increments it, clamps it to at most 6, stores it back, sets the word at a fixed address to all ones, then restores d0 and returns.
- `clear_and_copy_text_labels`: Saves registers, checks a global flag and if set calls a blit routine with coordinates four and zero.
- `bcd_add_score_and_split_digits`: If the flag word is zero, saves registers, stores d0, adds three bytes of d0 into a buffer with decimal adjust, splits three bytes into nibble digits in memory, restores registers and sets the flag word to all ones.
- `frag_move_bsr_dbra_bra`: Short code fragment that copies a fixed memory address to d1, then copies an address to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bsr_dbra_bra_2`: Short code fragment that copies 20480 to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 65536 to d0, then calls another routine, then loops back while counting down d1, then returns.
- `toggle_flag_and_run_four_step_sequence`: Clears a word flag, sets it to all ones if a status bit is set, then conditionally runs a four-step call sequence with carry checks and finally stores all ones to a global word.
- `frag_movem_bsr_movea_lea_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `traverse_tree_and_extract_bytes`: Saves registers, reads a count from the first long at a0, then iterates that many times.
- `update_scroll_position_from_input`: Initializes scroll globals, checks a display flag and returns early if inactive.
- `draw_status_bar_if_active`: Returns immediately when the display flag is zero; otherwise saves registers, loads dimensions twelve by twenty-one and a graphic pointer, selects an alternate pointer when the second flag is set and calls the blitter routine.
- `init_level_and_wait_for_input`: Calls setup routines, sets four word variables to minus one, draws a screen region, then polls the input flag and a hardware bit until a key is pressed before calling the exit routine.
- `poll_input_until_key_or_timeout`: Saves d0, d1 and d7, loops up to 175 times calling the input routine and checking the input flag, clearing a word variable, and returns carry set on keypress or clear on timeout.
- `frag_cmpi_bne_bsr_move_bra_rts`: Short code fragment that compares a fixed memory address with 64, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code, then copies an address to a fixed memory address, then calls another routine, then returns.
- `adjust_scroll_table_and_blit_tiles`: Saves registers, calls three subroutines to reset display state, then loops over eight rows of thirty bytes each decrementing every byte in a table at a fixed address.
- `update_high_score_table_and_input_name`: Compares a score against a table of eight entries, shifts existing entries down if the new score is higher, draws the table, and enters a loop to collect a name via joystick input.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `run_level_script_dispatch_loop`: Checks a global flag and returns early if set, otherwise clears state words, initialises several globals, then repeatedly reads script indices and calls the selected routine until a stop flag is set.
- `initialize_record_from_template`: Reads a 16-bit index from offset 2 of the source structure in a0 and calls another routine to look up an 88-byte record pointer into a2, then writes 1 at offset 0, copies words from offsets 4 and 6 of the source into offsets 2 and 6 of the record, zeroes several fields (offsets 10 through 34), advances a0 past the first 8 bytes of the source, and returns.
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
- `transform_two_word_global_pair`: Reads two consecutive 16-bit words from a global variable pair, stores the first word unchanged back to its original location, and writes a transformed value of the second word back: the second word is rotated left by three bits, decremented by seven, then XORed with the first word.
- `blit_initial_tile_column_blocks`: Saves registers, sets up source tile data at one fixed address with destination bitplane and mask addresses, calls another routine to blit a single column pair, then loops 26 times advancing through successive tile columns by calling the same blitter routine each iteration before restoring registers and returning.
- `blit_tile_column_pair_to_bitplanes`: Reads two tile indices from the byte stream at a0, looks each up in the tile table at a5, and copies 40 bytes per tile into four interleaved bitplanes at a1 and the mask plane at a2, advancing pointers and repeating for sixteen rows.
- `blit_screen_with_wrap_check`: Reads a global scroll-offset variable, adds 192 and masks to 8 bits, then compares against the original offset; if wrapping is needed it calls the blitter routine twice (first for the wrapped portion, then for the remainder), otherwise it calls the blitter routine once for the full width.
- `blit_four_bitplane_block_with_mask`: Returns immediately if d0 is zero; otherwise programs the blitter control and modulo registers and issues four blits copying 8192-byte blocks from a0 to a1, waiting on the blitter busy bit between each.
- `blit_tile_row_offset`: Saves registers, computes a tile source offset from the word at the tile index variable, subtracts 8, scales it, sets a0/a1/a2 to tile, bitmap and mask bases, then calls the blitter routine.
- `blit_tile_row_offset_2`: Saves registers, reads a global tile-index variable, masks it to 8 bits after adding 208, shifts left by 3 to compute a byte offset, then adds that scaled offset (multiplied further by 4) to the bitplane destination and mask base pointers before calling another routine to blit two tiles from a fixed source address.
- `deinterleave_tile_planes`: Reads tile indices from an index table at chip RAM address 65400, looks up each tile's five-byte source data in a tile data table at chip RAM address 57D00, and deinterleaves the bytes into four separate planar bit-plane buffers starting at chip RAM address 68144 with a stride of 40 bytes per row.
- `run_full_screen_refresh_sequence`: Calls a setup routine, clears several global words, calls additional initialization routines, then loops sixteen times stepping a pointer backward by two bytes while calling two drawing subroutines each iteration.
- `draw_two_shifted_sprite_frames`: Saves a0-a2, loads two pointers from globals, offsets each by 324 bytes, calls two drawing routines with a2 advanced by two, then restores registers and returns.
- `run_backward_animation_sequence`: Calls setup routines, clears and sets several global words, then loops sixteen times stepping a0 forward by two bytes while calling two subroutines, ending with a final call.
- `blit_two_playfield_buffers`: Saves a0-a2, loads two pointers from globals, offsets them by 326 and 324, calls the wide blit then the narrow blit, restores registers and returns.
- `blit_four_wide_blocks`: Sets both blit modulo registers to 10, then four times waits for blitter idle and starts a 12303-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_narrow_blocks`: Sets both blit modulo registers to 38, then four times waits for blitter idle and starts a 12289-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_8k_planes_to_screen`: Saves a0/a2, sets blitter control and modulo registers, then four times waits for blitter idle and copies 8192 bytes from chip memory to the screen bitmap, advancing both pointers.
- `draw_tile_block_from_tilemap`: Saves all registers, computes destination bitmap and source tilemap addresses from the descriptor in a0, then for each tile row and column copies 32 bytes of tile graphics into four bitplanes.
- `update_sprite_animation_frames`: Advances the animation frame index (low 2 bits) at offset 1 of each of seven sprite descriptor structures, then copies eight bytes from a source tile data table at chip memory address a fixed address into four planar bitplane buffers and one color buffer for each of two rows per frame.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `or_zero_decrement_pointer`: ORs immediate zero into d0, decrements a0 by 20, tests bit 2 of the byte at negative offset from a2, adds 43 to a word addressed through a table entry at offset 32 in a0, tests bit 0 of the byte at negative offset from a7 stack pointer, toggles bit 0 of d7, ANDs immediate 34 into the byte at negative offset from a3, and subtracts 667 from d5.
- `mask_bytes_add_constant`: Masks the byte at offset minus one from a2 with 22, the byte at offset minus two from a2 with 33, and the byte at offset minus three from a2 with 33.
- `disable_dma_interrupts_and_clear_buffer`: Writes all bits to DMACON and INTENA to disable DMA and interrupts, then zeroes a large block of memory starting at the buffer address before returning.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_rts_4`: Short code fragment that copies an address to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_movem_addi_bsr_jsr_move_rte`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `enable_dma_and_interrupts_set_supervisor`: Writes the DMA and interrupt enable masks to the custom chip registers, sets the supervisor bit in the status register and clears all interrupt requests before returning.
- `enable_bitplane_dma_clear_blitter_control`: Enables bitplane DMA via DMACON, sets both blitter first and last word masks to all ones and clears the blitter control registers before returning.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `copy_16_colors_shifted_to_color_registers`: Saves d0-d1/a1, stores a0 to a global pointer, then copies 16 words from (a0) into COLOR00 registers, each value shifted left by one, and restores registers.
- `fade_palette_up_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes raises each color's red, green and blue components when above thresholds and writes doubled values to COLOR00.
- `fade_palette_down_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes lowers each color's red, green and blue components when nonzero and writes doubled values to COLOR00.
- `manipulate_registers_no_branch`: Decrements a0 by 20, tests bit 2 of the byte addressed by a2 with negative offset, adds 43 to the byte at the address stored in the word at offset 32 relative to a0, tests bit 0 of the byte addressed by a7 with negative offset, toggles bit 0 of d7, masks d5's low byte with decimal 52, and subtracts 1655 from d5.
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
- `handle_keyboard_interrupt`: Saves d0, reads the CIA keyboard serial register, and if bit 3 is set, rotates and inverts the byte before storing it in a keymap entry, then updates certain registers and returns from exception; otherwise it returns immediately.
- `process_input_state`: Clears a word in a global variable, reads a byte from a global variable, and evaluates bits within hardware input registers to calculate and store new values into a routine address and a global byte.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `select_and_register_sound_slot`: Saves all registers, indexes a table at 1c2f0 by d0, and either starts a pending sound via d1 or picks the least-used of four sound slots and records d0 there before calling the sound start routine.
- `update_sound_state_and_dispatch`: Saves all registers, calls a sound tick routine, then checks three global flags: if the first flag is zero it returns; if the second flag is nonzero it skips to cleanup; if the third flag is nonzero it loads a word from a global variable into d0, sets d1 to 1, and calls a sound-slot registration routine.
- `reset_sound_channels_and_counters`: Saves all registers, clears four channel bytes at offsets 22, 90, 158 and 226 from a base table, calls a sound reset routine, then zeroes several word counters and restores registers.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then jumps to another point in the code.
- `configure_audio_channel_from_descriptor`: Looks up an audio descriptor table entry using d0 and selects one of four channel configurations using d1 masked to two bits, then loads parameters from the descriptor including period, volume, and length values.
- `init_four_player_sprite_slots`: Saves d0, calls a setup routine, writes CIAA and custom chip registers, then fills four sprite slot structures with frame pointers, flags and zeroed fields before returning.
- `update_music_channel_states`: Calls a helper routine, checks a global flag, and decrements a countdown word that reloads with 6 on reaching zero.
- `process_music_channel_script`: Processes one frame of a music channel by first calling two helper subroutines, then dispatching script command bytes from the stream (setting tempo, writing global variables, patching table entries, or loading a new script pointer via a jump table).
- `dispatch_script_command_byte`: Reads a command byte from the stream in a3 and dispatches on its value: for codes below -120 it masks to 3 bits, adds an offset from a global word at a4, looks up a pointer through two indexed tables, and stores the resulting address at offset 14 of the structure in a4.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `decrement_timers_and_fetch_event_byte`: Tests bit 6 of the flags byte at offset 64 in a4, branching away if set.
- `check_sprite_flag_and_set_timer`: Loads a table base address via PC-relative lea, reads byte at offset 64 of the structure in a4, shifts it left by 3 and masks to 8 bits to index into the table, then tests the byte at that indexed position.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `start_sound_channel_playback`: When the counters at offsets 48 and 51 of a4 are active, decrements the reload counter at offset 50, then programs a custom chip audio channel via a6, sets the sample pointer, period, volume and DMA length from the sound descriptor at a0, and installs the playback interrupt routine.
- `reset_audio_and_dma_registers`: Writes constant values to several audio-related registers and clears several other memory-mapped registers and values in a table.
- `update_audio_channels_from_tables`: Calls another routine once, then loads the custom chip base address into a6.
- `update_sound_slot_playback`: Checks a sound slot's active flag, decrements its counter, calls a helper and a slot callback, then sets period and volume in the audio hardware or clears the slot.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `stop_audio_channel_playback`: Reads a word from the address in a3, ORs it with 32768, and writes the result to hardware register at offset 150 of the audio base in a6.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `advance_audio_channel_counter`: Tests the signed word at offset 6 of the structure in a3.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_global_frame_counters`: Reads a word from an absolute address, and if nonzero decrements a second word at the next-higher address.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 11264-11776 (code never loaded by a reference run)

- `install_trap_handler`: Writes the address of the current routine into a specific memory location and executes a trap to trigger a custom interrupt handler, then enters an infinite loop.
- `copy_self_to_ram`: Disables interrupts and DMA, sets the stack pointer to a high memory location, and copies a block of data from a local source to a destination in high memory before jumping to that destination.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 216576-217088 (code never loaded by a reference run)

- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `adjust_joystick_counter_with_loop`: Saves d2 into d3, calls another routine, then reads a signed word from a local table indexed by twice the value at offset -36 of the structure in a6.
- `poll_fire_button_or_clear_table`: Tests bit 4 of CIAA_PRA (joystick port A at a fixed address); if set, it loops 85 times calling another routine with d0 equal to 3 and d1 equal to -1, then sets d0 to 30.
- `set_joystick_direction_bits`: Calls another routine that returns a value in d1; if d1 is negative it skips ahead.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `toggle_joystick_port_bit`: Reads a word from offset -36 of the structure in a6 and uses it as a bit index to clear one bit in CIAB_PRB (port B data register at a fixed address).
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_rts_5`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 233472-233984 (code never loaded by a reference run)

- `copy_tile_rows_from_tileset`: Shifts a word right by 1 in place, updates a global variable through arithmetic involving shifts by 5 and 3 with masking, then calls two sub-routines in sequence: first one to select a tileset plane and copy eight rows of four bytes each into a destination buffer, then another to read a byte index from a buffer, multiply by 16, offset into a table, and copy four longwords per iteration.
- `blit_tile_column_from_tileset_2`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_sprite_data_from_table`: Reads a byte index from the buffer in a0, multiplies it by 16 to offset into a table at an absolute address, then copies four longwords per iteration into the structure pointed to by a1 at offsets 0, 28, 60, and 92.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 237056-239104 (code never loaded by a reference run)

- `empty_region_returns_immediately`: The routine consists of a single return instruction and does nothing else; it is located in a region of the disk image that is never loaded during normal gameplay.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 241664-242176 (code never loaded by a reference run)

- `frag_lea_rts_4`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_move_addi_lea_adda_rts_2`: Short code fragment that copies a0 to a fixed memory address, then adds 4 to a fixed memory address, then copies the memory at an offset from a0 to d2, then loads the address of a fixed memory address into a0, then adds d2 to a0, then returns.
- `frag_movea_rts_2`: Short code fragment that copies a fixed memory address to a0, then returns.
- `frag_lea_rts_5`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `compute_table_address_or_checksum`: Multiplies d2 by 88 (decimal) and adds the result to a base address in a2 to form an indexed pointer, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr PDX].adf bytes 244224-245760 (code never loaded by a reference run)

- `blit_three_memory_blocks_sequentially`: Performs three blitter transfers, each copying 12304 words.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `process_sprite_coordinate_arrays`: Contains three code paths: the first copies 16 words from a source pointed to by a0 into chip memory at a fixed address, doubling each word and storing the pointer in a global variable.
- `compare_counters_and_clear_flag`: Reads a global word counter into d0 and another global word into d1, decrements d1 by 1, then compares it against the first counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_nop_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (3 times in a row), then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address (2 times in a row), then copies 16271 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_nop_moveq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (3 times in a row), then loads 0 into d0, then returns.
