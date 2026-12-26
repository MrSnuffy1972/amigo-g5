# Game 1302 (rick dangerous ii (1990)(micro style)[cr angels - genesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01302). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (950656 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 301 of 301 named (0 author symbols), 301 of 301 described (40 by rule, 54 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6433 of 6433 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 5632 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9385 of 9390 instructions identical in start and length, 3 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 28337 |
| code | 62806 |
| data | 854689 |
| padding | 216 |
| unused | 4608 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf:bootblock | 1 | 34 | 2 |
| logged disk load from Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf boot-block load | 1 | 163 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8193 | 234 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 365 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 599 | 36 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 11264-11776 (code never loaded by a reference run) | 1 | 18 | 2 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 209408-209920 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 216576-217088 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 238080-239104 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 240640-241152 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 241664-242176 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 244736-245760 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 249856-250880 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 903 of the 903 PCs the canonical run logged (658 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5740 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr241325): 239 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr241325): 268 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 11264-11776 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 209408-209920 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 216576-217088 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 238080-239104 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 240640-241152 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 241664-242176 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 244736-245760 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: bytes 249856-250880 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: 9 logged loads cover 11264 bytes of the image
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: 74 track-loaded blocks found in recovered runtime segments and classified through them
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 26-27 (bytes 13312-14336) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.56)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 29-29 (bytes 14848-15360) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 31-31 (bytes 15872-16384) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.76)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 35-35 (bytes 17920-18432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.99)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 415-415 (bytes 212480-212992) outside the filesystem hold data, not code (opcode density 0.016, entropy 3.64)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 419-419 (bytes 214528-215040) outside the filesystem hold data, not code (opcode density 0.047, entropy 2.86)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 428-428 (bytes 219136-219648) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.47)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 460-461 (bytes 235520-236544) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.29)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 493-494 (bytes 252416-253440) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.41)
- rick dangerous ii (1990)(micro style)[cr angels - genesis]/Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf: blocks 497-883 (bytes 254464-452608) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- 7 never-loaded region(s), 5120 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 641536 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf:bootblock

- `alloc_chip_mem_and_start_boot`: Saves a1, allocates 2560 bytes of chip memory via exec.AllocMem, stores the pointer in a3, calls the boot setup routine, fills in the IO block fields and jumps to the loaded boot code.
- `configure_io_block_and_call_loader`: Sets the IO block length, data and offset fields, calls exec.DoIO, saves all registers, calls the loader at a fixed address, restores registers and stores a3 back into the IO block.

### logged disk load from Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf boot-block load

- `decompress_boot_data_to_chip_ram`: Copies a block of bytes into chip memory, then decodes a packed bitstream using COLOR16 and several bit-reading subroutines, writing the decompressed bytes backwards into the destination buffer.
- `pop_long_ror_into_d7_and_a5`: Pops a longword from the stack pointed to by a0 into d0, copies its low byte to d7, stores d7 to the word at a5, rotates d0 right through extend by one bit, then returns.
- `bitstream_decode_loop_with_escape`: Shifts d0 right repeatedly, calling the bit-fetch routine when it empties, accumulating bits into d2 for d1 iterations; also handles escape bytes by copying runs to the buffer at a0 and jumping to it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_trap_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies 9984 to the top of the stack, then returns from the exception.
- `copy_block_and_jump_chip`: Disables DMA and interrupts, sets the stack pointer to chip RAM at address sixffc, re-enables DMA with interrupts off, then copies 2066 bytes from a local source table to chip RAM at address 70000 using a loop of byte moves controlled by d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_game_loop_frame`: Calls a long sequence of subroutines to update player state, projectiles, collisions, scrolling, sound channels, timers, and score display each frame; checks global flags and state variables at fixed addresses to branch between different game modes, resetting counters or jumping back to the start of the routine to repeat.
- `patch_pointer_table_entry`: Reads a longword from a fixed address, subtracts a constant and one to compute an offset, pushes that value and another computed constant onto the stack, then writes a specific longword into memory at an offset derived from the first value.
- `call_other_routine`: Calls another routine and returns the resulting registers.
- `update_tile_index_mapping`: Saves registers, loads two words from a table into d1 and d2, sets d3 to a constant, loads a pointer into a1, and calls another routine via a branch with link.
- `advance_blitter_cell_copy`: Divides a position in d1 by eleven to find a cell index and remainder, then loops copying runs of cells via blitter helper calls, advancing through the grid until the count in d2 is exhausted or bounds are exceeded.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_rendering_loop`: Loops over objects indexed by a counter at offset minus eight from a6, multiplying the index by 1088 to address each object's data block.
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
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine, then returns.
- `update_table_and_blit_tiles`: Compares a word in one global variable with another; if they match it calls a subroutine and returns, otherwise it stores the first value into the second, clamps a counter to at most 4, indexes a pointer table from a global array using that value, and calls two subroutines with source pointers loaded from the table.
- `frag_bra_lea_move_adda_eori_rts`: Short code fragment that jumps to another point in the code, then loads the address of a fixed memory address into a0, then copies an address to d0, then adds d0 to a0, then exclusive-ors an address into d0, then jumps to another point in the code, then copies 20085 to the memory at a0, then returns.
- `reset_game_state_variables`: Clears many longword game state variables to zero, sets a few flags to one and one to 256, then zeroes four 88-byte records via a6 and dbra before returning.
- `copy_state_words_to_buffer`: Copies eight word values from game state variables into consecutive words starting at the buffer at 12FD0.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then returns.
- `process_player_state_machine`: Reads player position globals, decrements an action timer, then branches on multiple state flags to handle camera scrolling, vehicle movement with velocity clamping at 2048, tile collision via a scroll table, and spawns entities in a loop of four.
- `set_action_flag_and_play_sound`: Tests bit 7 of d0; if clear it zeroes a global word at one address and returns, otherwise it sets another global word to 1.
- `spawn_projectile_with_direction`: Plays a sound, marks the projectile active, decrements ammo, sets projectile position from player coordinates and chooses horizontal velocity and sprite based on facing.
- `update_projectile_position_and_collision`: Checks the active flag, computes a screen position from the object's x/y and velocity, calls the collision routine, and updates the stored position or clears the active flag.
- `update_player_movement_and_collision`: Reads the player velocity and position globals, applies gravity and input bits, clamps coordinates, calls the collision check, and updates the player state or triggers death when a wall is hit.
- `decrement_countdown_return_byte`: Checks a global word; if zero it returns a byte from another global address.
- `frag_tst_bne_rts_move`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies 0 to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `clear_state_and_load_level_data`: Clears a global word at offset 15568 to zero, then tests a global flag; if that flag is zero it calls an external routine with the value from another global plus 3 as argument, followed by another external call.
- `frag_bsr`: Short code fragment that calls another routine.
- `initialize_level_state_variables`: Loads a base address into a6, calls two initialization routines, then stores words from d2 through d7 into six separate global variables at fixed addresses.
- `scan_table_match_row_flags`: Walks a four-byte-per-entry table pointed to by a global pointer, comparing each entry's low two bits against a global type value and its second byte against a computed row number derived from copper and random registers.
- `frag_tst_bne_move_bsr_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 232 to a fixed memory address, then calls another routine, then jumps to another point in the code, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `load_level_pointer_table_entry`: Saves d0-d1/a0, indexes the table at 54c00 by d0 times eight, stores derived pointers and d1 into globals 6600-6608, 44fa and 4662, restores registers, then calls two routines and returns.
- `count_down_scan_table_words`: Saves d0/a0, reads the word at 125a6, subtracts one, doubles it to index the table at 1466a, then repeatedly calls the routine at 469e while decrementing d0 until it reaches zero, restores registers and returns.
- `clear_active_flag_in_entry_chain`: Indexes into a table at an absolute address using d0 shifted left by three, reads a word at offset six to find a sub-table pointer, then loops through four-byte entries clearing bit seven of each entry's first byte.
- `advance_pointer_past_valid_entries`: Loads a pointer from a global and walks forward through four-byte table entries, stopping when it reaches an entry whose first byte is zero or whose second byte shifted left by three is greater than or equal to a global word.
- `iterate_object_table_entries`: Returns immediately if a global flag is nonzero, otherwise walks a table of four-byte entries from a global pointer until it reaches a limit computed as a global value plus 200.
- `dispatch_object_byte_to_three_handlers`: Saves a register value, reads a byte from memory, and based on its value, calls one of three different routines.
- `initialize_object_from_dispatch_byte`: Calls a validation routine and branches on its result; if successful, stores the dispatch byte pointer at offset 42 of the object in a6, then decodes bits 2-5 of byte 3 of that dispatch byte to select one of several initialization paths.
- `initialize_object_from_type_byte`: Calls a collision check and branches to the end if carry is clear; otherwise extracts the low two bits of the byte at a0 as a type stored at offset 0 of the structure in a6, selects an entry from a table using bits 2-3 of that byte, and stores it at offsets 14 and 62.
- `frag_move_lea_moveq_bra`: Short code fragment that copies d0 to the stack, then loads the address of a fixed memory address into a6, then loads 5 into d0, then jumps to another point in the code.
- `scan_four_objects_for_zero_state`: Pushes d0, walks up to four 88-byte records from the absolute base 93576, and returns with carry clear if a record word is zero, carry set otherwise.
- `check_object_bounds_range`: Tests whether the word at offset six of the structure in a6 is non-negative and less than 200, and whether the word at offset two is non-negative and less than 233.
- `reset_two_object_slot_arrays`: Loads a base address into a6 and loops four times calling another routine on each consecutive 88-byte slot, advancing a6 by 88 each iteration.
- `frag_move_tst_beq_movea_cmpa_bclr_rts`: Short code fragment that copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then compares a0 with 0, then branches if the last result was zero, then clears bit 7 of the memory at a0, then copies the top of the stack to a0, then returns.
- `clear_channel_flag_unless_bit6_set`: If the word at a6 is nonzero, zeroes it, loads the pointer at offset 42 into a0, and clears bit 7 of its byte only when bit 6 of byte 3 is clear.
- `process_object_collision_flags`: Iterates through object sub-entries, testing flag bits in each entry's byte 3 and calling collision checks against player and object tables, clearing bit 7 on failure and returning carry set on collision.
- `check_player_against_screen_bounds`: Returns carry clear if the player position in d0/d1 plus d2/d3 extents lies within the screen bounds at the global coordinate words, otherwise returns carry set; skips check when the pause flag is set.
- `check_player_hits_active_enemy`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `check_two_flags_then_point_in_rect`: Saves d6-d7, tests two global word flags and, if both set, loads two global words into d6/d7 and calls the point-in-rectangle test, returning carry set on hit.
- `check_player_hits_active_enemy_2`: If the enemy-active flag is set, loads two global words into d6/d7 and calls the overlap test, returning carry set when the player overlaps the enemy, otherwise carry clear.
- `test_point_inside_rectangle`: Subtracts d0 from d6 and checks whether the result is non-negative and no greater than d2, then subtracts d1 from d7 and checks whether the result is non-negative and no greater than d3.
- `test_expanded_rect_overlap`: Returns with carry clear if the word at offset 78 of a2 is nonzero.
- `test_offset_rect_overlap`: Tests whether d0 is less than the sum of the word at offset two and the word at offset 38 of a2, and greater than offset two alone.
- `iterate_five_object_slots`: Tests a global word flag and returns immediately if nonzero.
- `process_object_state_machine`: Dispatches on the object type field at offset 0 of the structure in a6 (masked with decimal 60, compared against 32, 40, and 44) to select different behavior paths.
- `iterate_four_player_slots`: Loops four times over player slot structures spaced 44 bytes apart starting at a fixed address, calling the per-slot update only when the slot's first word is nonzero.
- `update_player_physics_and_input`: Updates a player slot's velocity, position, collision flags, and animation state from joystick bits and global tables, calling several helper routines and returning when done.
- `check_entity_type_and_flag_bits`: Saves d5, reads the word at offset 2 of a6, masks its low nibble, and if it equals 4 calls a routine then tests the low two bits of a global byte, returning carry set when they are zero and clear otherwise.
- `scan_four_slots_for_free_entry`: Saves d7 and a2, walks four 88-byte slots starting at a global table, and for each active slot with two zero words calls a test routine, setting word 76 to minus one when the test fails.
- `check_object_collision_and_set_flag`: Returns immediately unless a global word at offset 23F0 equals 1.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `start_timer_and_play_sound`: Tests a word at a specific memory location; if zero, sets it to -1, stores 8192 and 25 in two other locations, then calls a sound routine with d0=17 and d1=0.
- `stop_timer_and_clear_sound_bit`: If the timer active flag is set, clears it, passes the stored timer value to a conversion routine, calls the sound routine with d0=1, then sets bit 7 at (a0).
- `tick_timer_and_bcd_countdown`: If timer active, decrements the countdown word; when it reaches zero reloads 25, subtracts BCD bytes from the counter via sbcd, and clears the active flag if the timer value is zero.
- `init_five_sprite_slots`: Saves d7/a0/a6, writes 20 to a global, then fills five 88-byte sprite slots from a source table, calling a setup routine per slot, and clears several state words before returning.
- `update_player_and_check_collisions`: Moves the five player sprite slots by delta values, tests the player box against three obstacle rectangles, and on collision resets the player state and reinitialises sprite slots and a status object.
- `init_shot_velocity_from_player_and_target`: Decrements a cooldown word and returns if nonzero; otherwise calls a sound routine, sets timer and sprite fields, computes velocity deltas from player and target positions, halves them until within four pixels, and stores the result.
- `move_shot_and_check_collision`: Decrements a timer, adds velocity to shot position, writes the new position to sprite registers, checks tile collision and flag bit, and sets hit marker on collision.
- `reset_five_sprite_objects_and_report`: Saves d7 and d0-d1, calls the sound routine, then loops five times setting the active word of each 88-byte sprite object to one, decrements the shared counter and returns carry set if it reached zero.
- `scan_tilemap_and_update_collision_state_2`: Saves registers d0-d7/a0-a1, sets scroll globals at offsets 59D8, 59DA, 5726 and clears a collision flag at offset 2624.
- `scan_tilemap_and_update_collision_state`: Saves registers, sets scroll globals, ORs tile attribute bytes from a1 via the table at a0, stores the combined flags, then walks the object list testing bounding boxes and updating collision fields.
- `test_rectangle_overlap_bounds`: Saves registers d0 through d7, then checks whether two rectangles overlap by comparing the sum of d4 and d6 against d0, the sum of d5 and d7 against d1, and the sums d0 plus d2 against d4 and d1 plus d3 against d5.
- `scan_objects_for_collision_flag`: Saves registers, reads a tile byte through a lookup table into the status word, then walks the object list at the object base and tests each active object's rectangle against the player position, setting bit 1 of the status word on a hit.
- `scan_terrain_tiles_for_player_collision`: Saves registers, builds a collision bitmask from tile bytes at the level map, then walks the object list checking flagged entries against the player position and sets contact flags and stored coordinates.
- `compute_sprite_data_address`: Loads a base address from a fixed memory location, then adds to it a value read from one global variable shifted left by three positions and another global variable added directly.
- `blit_tilemap_column_strip`: Saves registers, computes a tilemap pointer from 16008 and 16000, stores it and a remainder count, then calls the column blit and fill routines ten times to draw a vertical strip.
- `copy_tilemap_block_and_advance_column`: Saves registers, copies 39 rows of 32 bytes from the source tilemap to the destination buffer, then calls the tile blitter for the current column and advances the column index and source pointer.
- `copy_block_and_cycle_buffer_index`: Saves registers, then copies thirty-eight blocks of eight longs each from one memory region to another, walking both pointers downward by thirty-two bytes per iteration.
- `blit_tile_column_from_tileset`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_eight_sprite_blocks_from_table`: For eight entries, reads a byte from (a0), scales it by sixteen, and copies four longwords from the table at a fixed address into (a1), 28(a1), 60(a1) and 92(a1), advancing a1 by one longword each time.
- `frag_move_andi_jsr_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then masks a fixed memory address with 7, then calls another routine (2 times in a row), then returns.
- `check_scroll_trigger_conditions`: Returns immediately if a global flag is nonzero; otherwise masks a global position value with 7, subtracts it from another global variable, and compares the result against thresholds of 155 and 134.
- `advance_scroll_and_refresh_screen`: Advances a global scroll counter by adding a delta to it, clamping to an upper bound stored in another global when the sum exceeds it.
- `retreat_scroll_and_refresh_screen`: Advances a global scroll counter by adding a delta to it, clamping to a lower bound stored in another global when the sum falls below it.
- `accumulate_scroll_phase_byte`: Saves d0, adds the scroll delta to the phase word at a fixed address, masks it to a byte, stores it back and restores d0 before returning.
- `clear_entity_records_until_negative`: Walks a6 through records of 44 bytes, clearing the first word and several later word and long fields, stopping when the first word is negative, then returns.
- `frag_movem_movea_lea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `draw_active_objects_with_zero_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative; for each object whose flag at offset zero is nonzero and whose word at offset twenty (ten words in) is zero, it calls a sprite-drawing routine, then advances to the next structure.
- `draw_active_objects_with_set_flag`: Iterates over an array of 44-byte object structures pointed to by a6, stopping when the word at offset zero is negative; for each object whose flag at offset zero is nonzero and whose word at offset twenty (ten words in) is also nonzero, it clears that word to zero, calls a sprite-drawing routine, then advances to the next structure.
- `draw_object_sprite_by_type`: Saves registers, selects a sprite base table from the object type at offset 14, computes the sprite address, then draws the object at its x and y coordinates via one of two draw routines depending on the flag at offset 18.
- `frag_lea_tst_bmi_beq_add_bra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was negative, then branches if the last result was zero, then adds d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code, then returns.
- `advance_script_stream_pointer`: Reads the current script pointer at offset 30 of a6, decodes opcodes including jumps and delays, updates the pointer and delay counter, and returns carry set when a delay or jump occurred.
- `process_animation_frame_sequence`: Reads a pointer at offset 22 of the structure in a6 and returns if it is null.
- `advance_script_stream_pointer_2`: Reads the script pointer at offset 22 of a6, skips zero and marker words, optionally calls a routine for marker entries, loads a count and two signed bytes, advances the pointer and returns with carry set or clear.
- `clear_sprite_slot_table`: Saves a6, zeroes the slot count at a fixed longword, stores the table base pointer, then walks fourteen-byte records clearing each until a negative byte is found, and restores a6.
- `enqueue_blit_descriptor_slot`: Checks whether a global slot counter has reached 40 and returns immediately if so.
- `advance_effect_positions_forward`: Walks the fourteen-byte effect slots, adding thirty-two to each active slot's position field and freeing slots whose position passes the limit, decrementing the effect count.
- `retreat_effect_positions_backward`: Walks the fourteen-byte effect slots, subtracting thirty-two from each active slot's position field and freeing slots whose position falls below the limit, decrementing the effect count.
- `reset_sound_channel_state_block`: Writes zero to three byte flags and a longword, zero to a word, then sets three words near the sound state to minus one, six and minus one before returning.
- `frag_move_rts_2`: Short code fragment that copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `increment_score_display_counter`: Pushes d0, loads the word at a fixed address, increments it, clamps it to at most 6, stores it back, sets the word at a fixed address to all ones, then restores d0 and returns.
- `clear_and_copy_text_labels`: Saves registers, checks a global flag and if nonzero calls a blit routine with coordinates 4 and 0.
- `bcd_add_score_and_split_digits`: If the score lock is clear, adds the three bytes of d0 to the score with abcd, splits three score bytes into high and low nibbles stored as digit bytes, saves d0 and sets the update flag.
- `run_three_delay_loops_by_counter`: Loads three separate word counters from fixed memory, and for each counter repeatedly calls the delay routine with different immediate values until the counter expires, then returns.
- `toggle_flag_and_run_four_step_sequence`: Clears a word flag, sets it to all ones if a status bit is set, then conditionally runs a four-step call sequence with carry checks and finally stores all ones to a global word.
- `frag_movem_bsr_movea_lea_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `traverse_tree_and_extract_bytes`: Reads a count from the first long at a0 and loops that many times.
- `update_scroll_position_from_input`: Initializes scroll globals, checks a display flag and returns early if inactive.
- `draw_status_bar_if_active`: Returns immediately when the display flag is zero; otherwise saves registers, loads dimensions twelve by twenty-one and a graphic pointer, selects an alternate pointer when the second flag is set and calls the blitter routine.
- `init_sound_and_set_mode_two`: Returns early if the word at a specific memory location is nonzero; otherwise loads d0 with 9 and d1 with 0, calls the sound setup routine, then calls the mode routine with d0 set to 2 and returns.
- `set_mode_one_if_idle`: Tests the word at a global variable and returns immediately when it is nonzero; otherwise loads d0 with 1, calls a mode routine and returns.
- `init_level_and_wait_for_input`: Calls setup routines, sets four word variables to minus one, draws a screen region, then polls the input flag and a hardware bit until a key is pressed before calling the exit routine.
- `poll_input_until_key_or_timeout`: Saves d0, d1 and d7, loops up to 175 times calling the input routine and checking the input flag, clearing a word variable, and returns carry set on keypress or clear on timeout.
- `frag_cmpi_bne_bsr_move_bra_rts`: Short code fragment that compares a fixed memory address with 64, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code, then copies an address to a fixed memory address, then calls another routine, then returns.
- `adjust_scroll_table_and_blit_tiles`: Saves registers, calls three subroutines to reset display state, then loops over eight rows of thirty bytes each decrementing every byte in a table at a fixed address.
- `update_high_score_table_and_input_name`: Compares a score against a table of eight entries, shifts existing entries down if the new score is higher, draws the table, and enters a loop to collect a name via joystick input.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_record_from_template`: Reads a 16-bit index from offset 2 of the source structure in a0 and calls another routine to look up an 88-byte record pointer into a2.
- `frag_move_bsr_lea_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then calls another routine, then copies 0 to the memory at a2, then loads the address of the memory at an offset from a0 into a0, then returns.
- `init_sprite_from_struct_clear_field`: Reads word at offset 2 of a0 into d2, calls the shared setup routine, clears the long at offset 22 of a2, copies words at offsets 4 and 6 of a0 to offsets 10 and 12 of a2, advances a0 by 8 and returns.
- `init_sprite_with_base_offset_pointer`: Reads word at offset 2 of a0 into d2, calls the shared setup routine, adds the word at offset 4 of a0 to the base address 55400 and stores it at offset 30 of a2, clears word at offset 34 of a2, advances a0 by 6 and returns.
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
- `blit_initial_tile_column_blocks`: Saves registers, sets up source tile data at one fixed address with destination bitplane and mask addresses, calls another routine to blit a single column pair.
- `blit_tile_column_pair_to_bitplanes`: Reads two tile indices from the byte stream at a0, looks each up in the tile table at a5, and copies 40 bytes per tile into four interleaved bitplanes at a1 and the mask plane at a2, advancing pointers and repeating for sixteen rows.
- `blit_screen_with_wrap_check`: Reads a global scroll-offset variable, adds 192 and masks to 8 bits, then compares against the original offset.
- `blit_four_bitplane_block_with_mask`: Returns immediately if d0 is zero; otherwise programs the blitter control and modulo registers and issues four blits copying 8192-byte blocks from a0 to a1, waiting on the blitter busy bit between each.
- `blit_tile_row_offset`: Saves registers, computes a tile source offset from the word at the tile index variable, subtracts 8, scales it, sets a0/a1/a2 to tile, bitmap and mask bases, then calls the blitter routine.
- `blit_tile_row_offset_2`: Saves registers, computes a tile source offset from the tile index variable, adds 208, scales it, sets a0/a1/a2 to tile, bitmap and mask bases, then calls the blitter routine.
- `render_level_tilemap_to_bitplanes`: Clears a global word, then copies 24 rows of tile indices from the map into four bitplanes and a fifth buffer, handling a partial column count from a global value.
- `run_forward_animation_sequence`: Calls setup routines, clears and sets several global words, then loops sixteen times stepping a0 backward by two bytes while calling two subroutines, ending with a final call.
- `draw_two_shifted_sprite_frames`: Saves a0-a2, loads two pointers from globals, offsets each by 324 bytes, calls one routine, advances the second pointer by 2, calls another routine, restores registers and returns.
- `run_backward_animation_sequence`: Calls setup routines, clears and sets several global words, then loops sixteen times stepping a0 forward by two bytes while calling two subroutines, ending with a final call.
- `blit_wide_then_narrow_blocks`: Saves registers a0 through a2, loads two global pointers, adds offsets 324 and 328 respectively to each, then calls a wide-block blit routine followed by a narrow-block blit routine on the adjusted destination pointer before restoring registers and returning.
- `blit_four_wide_blocks`: Sets both blitter modulo registers to 10, then four times waits for blitter idle and starts a 12303-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_narrow_blocks`: Sets both blit modulo registers to 38, then four times waits for blitter idle and starts a 12289-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_8k_planes_to_screen`: Saves a0/a2, sets blitter control and modulo registers, then four times waits for blitter idle and copies 8192 bytes from chip memory to the screen bitmap, advancing both pointers.
- `draw_tile_block_from_tilemap`: Saves all registers, computes destination bitmap and source tilemap addresses from the descriptor in a0, then for each tile row and column copies 32 bytes of tile graphics into four bitplanes.
- `blit_sprite_tiles_to_bitplanes`: For eight sprite entries, advances the animation frame, reads a 40-byte tile from chip memory and copies it into four interleaved bitplanes plus a mask plane at the pointers stored in each entry.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `empty_no_operation_sequence`: Contains eight instructions that perform miscellaneous register and memory operations (zeroing flags in d0, decrementing pointers, testing bits, toggling a bit, masking, and subtracting) with no branches, calls, or returns; execution falls through into adjacent code.
- `update_memory_and_counters`: Performs bitwise AND operations on three bytes at offsets relative to a2, adds 9215 to a 16-bit value at an offset relative to a6, and reads a global variable.
- `disable_dma_interrupts_and_clear_buffer`: Writes all bits to DMACON and INTENA to disable DMA and interrupts, then zeroes 24544 longwords starting at address an address and returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_movem_addi_bsr_jsr_move_rte`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `enable_dma_interrupts_and_clear_requests`: Writes the DMA and interrupt enable masks to the custom chip registers, sets the status register to supervisor mode with interrupts masked, then clears all interrupt request bits.
- `frag_move_rts_6`: Short code fragment that copies 33856 to a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (2 times in a row), then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `copy_palette_shifted_to_color_registers`: Saves d0-d1/a1, stores a0 to the palette source pointer, then copies sixteen words from (a0)+ shifted left by one into COLOR00 onwards, and restores registers.
- `fade_palette_up_by_bit_planes`: Copies the palette to a buffer, then over eight passes raises each color's red, green and blue components above thresholds and writes doubled values to COLOR00.
- `fade_palette_down_by_bit_planes`: Copies the palette to a buffer, then over eight passes lowers each color's red, green and blue components toward zero and writes doubled values to COLOR00.
- `manipulate_registers_without_branching`: Decrements a0 by 32, tests bit d2 of the word at the address in a2, and adds 67 to a byte addressed through a0.
- `reset_counter_when_at_limit`: Saves d0-d1, loads two counters from memory, and clears the first counter to zero if the second minus one is not greater than it and the first equals the loaded value.
- `call_reset_when_counter_at_end`: Saves d0, loads the second counter minus one, compares it with the first counter, calls the reset routine when not greater, then restores d0 and returns.
- `toggle_six_playfield_bytes`: Flips bit 7 of six longword-addressed bytes in memory, toggling each byte's high bit, then returns to the caller.
- `run_command_list_until_negative`: Saves d0-d1/a0-a1, walks a word list at a0 reading opcode words, and for each non-negative word reads a parameter and pointer then calls the dispatcher; restores registers and returns.
- `blit_tile_column_to_bitplanes`: Saves registers, computes a destination in the tile buffer from d0 and d1, then for each byte in the a0 list until a terminator, copies a 32-byte tile from the tile table into four interleaved bitplane rows, advancing the destination and returning when done.
- `blit_tile_column_to_bitplanes_2`: Reads tile indices from the byte stream at a0 until a 255 terminator, looks up 32-byte tile data and writes each tile's bytes into four interleaved bitplanes at offsets 8192, 16384 and 24576 from the destination computed from d0 and d1.
- `clear_both_playfield_buffers`: Saves a0, loads the two playfield buffer pointers from fixed memory, calls the clear routine on each, then restores a0 and returns.
- `clear_playfield_buffer_32_rows`: Saves registers, then writes 32 rows of 32 zero bytes starting at a0 using a dbra loop over d7, restoring registers and returning.
- `blit_tile_column_to_two_bitplanes`: Copies a 24-row by 16-word tile from the tile data at offset d0 times 1536 into two destination buffers, writing each word to both the first and second bitplane areas 8192 bytes apart.
- `draw_masked_tile_to_four_bitplanes`: Clips the tile at d0,d1 against the screen, then ORs or masked-ORs tile words from a0 into four bitplanes at a1 spaced 8192 bytes apart, advancing 40 bytes per row.
- `draw_masked_tile_with_terrain_mask`: Like the masked tile blitter but also ANDs each tile word with a mask fetched from the terrain buffer at a5, advancing that buffer 40 bytes per row and wrapping after 256 rows.
- `frag_and_move_rts`: Short code fragment that masks d2 with d0, then copies an address to a fixed memory address, then copies 127 to a fixed memory address, then copies 137 to a fixed memory address, then returns.
- `handle_keyboard_interrupt`: Saves d0, reads the CIA keyboard serial register, and if bit 3 is set, rotates and inverts the byte before storing it in a keymap entry, then updates certain registers and returns from exception; otherwise it returns immediately.
- `process_input_state`: Clears a word in a global variable, reads a byte from a global variable, and evaluates bits within hardware input registers to calculate and store new values into a routine address and a global byte.
- `check_global_flag_before_return`: Tests a 16-bit global variable at offset 4bd34 and branches forward if it is nonzero, otherwise falls through to return.
- `select_and_register_sound_slot`: Saves all registers, indexes a table at 1c2f0 by d0, and either starts a pending sound via d1 or picks the least-used of four sound slots and records d0 there before calling the sound start routine.
- `update_sound_state_and_dispatch`: Saves registers, calls the sound tick routine, then depending on the pending-sound and active-sound flags either starts a queued sound with d0 and d1 or calls the sound cleanup routine.
- `reset_sound_channels_and_counters`: Saves all registers, clears four channel bytes in the sound table, calls the sound reset routine, zeroes several word counters and restores registers.
- `initialize_audio_channel_slot`: Stores a pointer to a global table, sets a reload counter at offset 42 of a structure to 64 and clears a word at offset 44, then indexes two lookup tables by d0 and d1 (masked to 0-3) to obtain a source descriptor and a destination channel slot.
- `init_four_player_sprite_slots`: Saves d0, calls a setup routine, writes CIAA and custom chip registers, then fills four sprite slot structures with frame pointers, flags and zeroed fields before returning.
- `update_music_channels_and_dispatch`: Calls another routine, checks a global flag and reloads a countdown counter with 6 when it reaches zero, then ORs active flags at offsets 22, 90, 158 and 226 of a channel structure to determine if any channel is playing.
- `process_music_channel_stream`: Checks an active flag at offset 22, then processes a command stream from a pointer at offset 2: handles special opcodes for setting a tempo byte, stopping playback, writing a global word, and patching a table entry, or resolves a pattern index to a note-data pointer.
- `dispatch_command_byte`: Reads a command byte from the stream in a3 and branches on its value: values below 136 are masked to three bits and used as an index into two lookup tables to compute a pointer stored at offset 14 of the structure in a4; values 192 through 198 each set or clear specific flag bytes and copy subsequent data bytes from the stream into fields at offsets 31 through 46, 56, or 66 of that structure.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `advance_sprite_frame_counter`: Tests bit 6 of a byte at offset 64 of the structure in a4 and branches away if set, otherwise decrements a counter at offset 62 and then a counter at offset 63.
- `check_sprite_flag_and_set`: Computes an index by shifting a byte at offset 64 of the structure in a4 left by three bits and masking to eight bits, adds it to a table base address, tests whether the resulting byte is negative or whether bit 6 of that same offset-64 field is set, and if neither condition holds, writes the value one into the byte at offset 63 of the structure.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `start_sound_channel_playback`: When the counters at offsets 48 and 51 of a4 are active, decrements the reload counter at offset 50, then programs a custom chip audio channel via a6, sets the sample pointer, period, volume and DMA length from the sound descriptor at a0, and installs the playback interrupt routine.
- `reset_audio_and_dma_registers`: Writes constant values to several audio-related registers and clears several other memory-mapped registers and values in a table.
- `frag_bsr_lea`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then loads the address of a location in the code into a3, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a location in the code into a3.
- `update_sound_slot_playback`: Checks a sound slot's active flag, decrements its counter, calls a helper routine, executes a slot callback, and sets period and volume in the audio hardware or clears the slot.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `stop_audio_channel_and_link`: Reads a word from the address in a3, ORs it with 32768, and writes the result to audio register offset 150 in a6; decrements a counter at offset 6 of a3 and branches if nonzero; otherwise complements that counter, loads a table pointer from offset 4 of a2 into a0 via an indexed add, stores it through a1, and copies a word from offset 10 of a2 to offset 4 of a1.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `update_audio_channel_timer`: Decrements a 16-bit timer at offset 6 of the channel structure in a3; if still nonzero, writes the period word with bit 15 set to the audio DMA register at offset 150 of a6.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `frag_move_andi_and_lsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 1920, then masks d0 with a fixed memory address, then copies d0 to a fixed memory address (2 times in a row), then shifts d0 right by 7, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `decrement_music_counters_and_stop`: Reads a word from a global address, branches if zero; decrements a byte counter at the next address and branches if nonzero; otherwise restores that word into the byte counter, then decrements another global counter and if it remains non-negative branches away; if it goes negative, clears a byte at a fixed address and branches to a shared exit.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears d0, then returns.
- `frag_movem_lea_jsr_clr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a3, then loads the address of a fixed memory address into a6, then calls another routine (3 times in a row), then restores saved registers from the stack, then clears d0, then returns.
- `set_timer_and_handler`: Saves the current exception vector, stores two 16-bit values from a6 into a table via a3 with bit 15 set on both, sets two 16-bit fields in a6 to sentinel and timer values, loads a new handler address into a global variable, and returns the value at offset 138 of a6.
- `run_audio_callbacks_wait_port`: Calls eight routines through function pointers in the table at a3, loading a data pointer into a5 before two of those calls; then calls three more routines through the same table, tests bit 6 of CIAA_PRA and loops until that bit is clear, and finally calls two additional routines through the table before returning.
- `frag_move_rts_3`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then copies a location in the code to a fixed memory address, then copies a location in the code to the memory at an offset from a6 (2 times in a row), then copies the memory at an offset from a6 to d0, then returns.
- `frag_movem_move_rte`: Short code fragment that saves registers on the stack, then restores saved registers from the stack, then copies 112 to the memory at an offset from a6, then returns from the exception.
- `scan_table_for_type_three`: Loops up to sixteen times over a table at a fixed address with a stride of 41 bytes per entry, checking whether the first byte of each entry equals three; if found, stores the current loop index as a word into offset 8012 of the structure in a3 and returns, otherwise returns without storing after all iterations.
- `fill_display_buffer_entries`: Reads a word from offset 8012 of the structure in a3 and returns if it equals -1; otherwise loops sixteen times over a buffer starting at offset 10 of a table, writing either 74 or 255 into each 6-byte-spaced word slot depending on whether the loop index matches the value from that offset.
- `delay_loop_preserve_d0`: Saves d0 on the stack, loads -1 into d0 as a loop counter, spins in a dbra loop decrementing d0 until it wraps back to -1 (approximately 65536 iterations), then restores d0 from the stack and returns.
- `convert_binary_to_bcd_digits_2`: Saves d1 and d2 on the stack, then loops d0 times incrementing a BCD accumulator in d1, applying a +6 correction whenever a nibble reaches 9 or above; after the loop it extracts four nibbles from the result using repeated lsr and roxr pairs over three iterations to produce packed BCD digits.
- `frag_andi_addi_bra`: Short code fragment that masks d1 with 240, then adds 16 to d1, then jumps to another point in the code.
- `convert_binary_to_bcd_digits`: Increments the low word of d1 in a loop controlled by d0, then extracts four nibbles from d1 using repeated lsr and roxr pairs over three iterations.
- `frag_ror_move_swap_bra`: Short code fragment that rotates d1 right by 8, then copies 32 to d1, then swaps the halves of d1, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_suba_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 8192 from a0, then loads the address of a location in the code into a1, then copies 5599 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_words_with_delay_to_chip`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three consecutive words from a source table into chip memory at offsets 3055c, 30560 and 30564 spaced 4 bytes apart.
- `copy_words_backwards_to_chip`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three words backwards from a source table into chip memory at offsets 3055c, 30560 and 30564 using pre-decrement addressing.
- `replicate_words_to_spaced_offsets`: Reads 11 words sequentially from a source table near the program counter and, for each word, writes it to 16 consecutive offsets spaced 12 bytes apart in chip memory starting at offset 3055c.
- `copy_word_table_to_matrix`: Loads a source pointer from a table at a fixed address plus offset 22, then uses nested loops to copy sixteen words per row across ten rows: an inner delay loop of 49152 iterations runs before each word is read in reverse order from the source and written forward into a destination matrix whose rows are spaced ten bytes apart.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 6144 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `render_char_tiles_to_bitmap`: Reads 16 rows of 40 character codes from the buffer in a5, maps each code by searching a 40-entry lookup table for a match, then copies 8 bytes of glyph data per character into a bitmap at address 52000 with source stride 80 and destination stride 40.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_chip_from_chip_memory`: Loads constants into registers (d0=0, d1=395, d2=483, d3=32768) and loads chip memory addresses a fixed address into a0 and a fixed address into a1, then calls another routine at offset 34.
- `advance_blitter_cell_copy_2`: Saves registers, divides a position value by eleven to obtain a cell index and offset, then loops copying runs of cells via blitter helper calls, advancing the source pointer and decrementing the remaining count until it reaches zero; optionally performs additional blitter operations when a flag byte equals one, and returns the updated position scaled back through multiplication by eleven.
- `initialize_input_state_2`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals_2`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `retry_disk_sector_read_loop`: Loads 10 into d2 as a retry counter, loads the address at offset 6 of a5 into a0, sets d0 to 64, and calls two routines in sequence.
- `process_object_slot_update_loop`: Loops up to eleven times over object slots spaced 1088 bytes apart in a table, calling helper routines to read disk data, compare coordinates against bounds stored at negative offsets from a6, test bit flags, and update transform fields; returns zero after completing all iterations or minus one on early exit.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte_2`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi_2`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern_2`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state_2`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms_2`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_2`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word_2`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_2`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `poll_joystick_and_set_flag`: Loads the Custom base address into a1, calls a short fragment that writes to fixed memory addresses, then tests bit 1 of the Joystick Last Data register at offset 31 from a1.
- `frag_move_tst_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra_2`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte_2`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table_2`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_4`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Rick Dangerous II (1990)(Micro Style)[cr Angels - Genesis].adf bytes 11264-11776 (code never loaded by a reference run)

- `install_trap0_vector_and_halt`: Loads a nearby address into a0, stores it at absolute address 128 as the trap 0 vector, issues trap 0, then branches and returns from exception.
- `disable_interrupts_dma_copy_to_fast_ram`: Enters supervisor mode, disables all interrupts and DMA, sets the stack pointer, copies 2015 bytes from a nearby table to address an address, then jumps there.
