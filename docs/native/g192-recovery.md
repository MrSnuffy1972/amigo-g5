# Game 192 (Manic Miner (Europe)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00192). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (5034351 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 80 of 80 named (0 author symbols), 80 of 80 described (35 by rule, 42 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2158 of 2158 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2881 of 2881 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2200537 |
| code | 15446 |
| data | 2818368 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Manic Miner (Europe).adf:bootblock | 1 | 14 | 1 |
| Manic Miner (Europe).ipf#adf:bootblock | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2844 | 77 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |

## Cases handled

- Manic Miner (Europe)/Manic Miner (Europe).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Manic Miner (Europe)/Manic Miner (Europe).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Manic Miner (Europe)/Manic Miner (Europe).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 2149 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Manic Miner (Europe)/Manic Miner (Europe).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Manic Miner (Europe)/Manic Miner (Europe).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Manic Miner (Europe).adf:bootblock

- `issue_boot_io_request_single`: Sets a command code, a length and an address in an I/O request block, then issues it through an Amiga OS library call at offset -456.

### Manic Miner (Europe).ipf#adf:bootblock

- `setup_library_call`: Stores several values into a structure pointed to by a1, including a constant and a pointer, then calls a routine via a jump through a pointer at an offset from a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state`: Clears multiple global variables, sets blitter control registers for display configuration, initializes a memory table at chip RAM with zeros, then enters a main loop that waits for vertical blank using the video position register, decrements a level counter, loads room data from indexed tables into blitter source pointers, and calls sub-routines for screen rendering and audio setup.
- `disable_interrupts_dma`: Calls exec.Permit, then writes 32800 to the INTENA register and 33296 followed by 15 to the DMACON register, disabling all interrupts and DMA channels before returning.
- `copy_block_to_destriped_buffer`: Copies bytes from a source table at a fixed address into a destination buffer at a fixed address using a triple-nested loop (15 outer, 31 middle, 4 inner iterations).
- `copy_sprite_data_blocks`: Checks that a global variable equals 11, then for each of two destination buffers guarded by separate flag tests, copies nine bytes from a source table at fixed addresses into two work areas.
- `blit_with_f9f0_control`: Waits until bit 6 of the DMA control register is clear, then sets blitter source A pointer to a fixed address and destination to a fixed address, both modulo modes to 6, minterm mask to all-ones, BLTCON1 to 0, BLTCON0 to 63984, and transfer size to 1169 to initiate a hardware blit.
- `blit_with_f900_control`: Waits until bit 6 of the DMA control register is clear, then sets blitter source A pointer to a fixed address and destination to a fixed address, both modulo modes to 6, minterm mask to all-ones, BLTCON1 to 0, BLTCON0 to 63744, and transfer size to 1169 to initiate a hardware blit with a different BLTCON0 value than the similar routine.
- `handle_level_transition_scroll`: Checks that a global variable equals 7 and another flag is zero, then toggles a direction word.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `advance_vertical_scroll_position`: Tests a global word variable and returns if zero.
- `update_elevator_position_bounds`: Checks that a flag byte is nonzero and a direction byte equals either 63 or 64.
- `gather_bytes_from_indexed_table`: Reads a byte offset from a pointer table indexed by a global counter, adds it to a base address in another global variable to form a source pointer, then loops 31 times copying bytes at offsets 192, 384, 576, 768, 960, 1152, 1344, and 1536 from the source into consecutive positions starting at offset 40 of a destination buffer at a fixed address.
- `copy_spaced_bytes_from_pointers`: Copies bytes at offsets 0, 126, 252, 378, 504, 630, 756, and 882 from the buffer pointed to by a0 into the buffer pointed to by a1, repeating for 4 iterations while advancing both pointers by 25200 each time.
- `frag_lea_move_dbra_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 16384 to d0, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine (2 times in a row), then returns.
- `frag_lea_move_clr_dbra_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 16384 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine, then returns.
- `frag_subi_tst_bne_bsr_cmpi_move_jmp`: Short code fragment that subtracts 1 from a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with 255, then branches if the last result was not zero, then copies 15 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmpi_bne_addi_dbra_rts`: Short code fragment that copies 592 to d0, then compares a fixed memory address with 16, then branches if the last result was not zero, then adds 4369 to a fixed memory address, then loops back while counting down d0, then copies 0 to a fixed memory address, then returns.
- `frag_addi_andi_tst_bne`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 7, then tests a fixed memory address, then branches if the last result was not zero.
- `set_audio_panning_from_table`: Initializes three word globals to the value 61184, then reads a global index word masked to 3 and increments it by 2.
- `fill_longs_with_ones_in_table`: Loops 5 times starting at global address a fixed address, writing the value a fixed address as a long at offsets 0, 40, 80, 120, and 160 within each block, then again at offsets 8000, 8040, 8080, 8120, and 8160, advancing the pointer by 4 bytes per iteration.
- `check_object_screen_bounds`: Loops seven times over 4-byte entries at two global arrays, using a type index from each entry to look up four boundary bytes in a table.
- `frag_move_lea_addi_cmpi_blt_clr_suba_db`: Short code fragment that copies 3 to d0, then loads the address of a fixed memory address into a0, then adds 1 to the memory at a0, then compares the memory at a0 with 10, then branches if the comparison was less, then clears the memory at a0, then subtracts 1 from a0, then loops back while counting down d0, then returns.
- `frag_move_lea_addi_cmpi_blt_clr_suba_db_2`: Short code fragment that copies 4 to d0, then loads the address of a fixed memory address into a0, then adds 1 to the memory at a0, then compares the memory at a0 with 10, then branches if the comparison was less, then clears the memory at a0, then subtracts 1 from a0, then loops back while counting down d0, then returns.
- `increment_nibbles_to_match_target`: Loops 14 times over 30 pairs of 16-bit values, comparing each pair nibble by nibble (bits 0-3, 4-7, 8-11) from a source table at a fixed address against a destination table at a fixed address; increments the destination value by 1, 16, or 256 for each mismatched nibble group; then executes a delay loop of 32768 iterations before repeating.
- `copy_bytes_from_byte_index_table`: Loops 12 times reading a byte index from a table at a fixed address, adding it to a base address in a global variable to form a source pointer, then copying bytes at offsets 192, 384, 576, 768, 960, 1152, and 1344 from the source into consecutive positions starting at offset 44 of a destination buffer at a fixed address.
- `copy_bytes_from_masked_index_table`: Loops 5 times reading a byte from a table at a fixed address, masking it with 15 and OR-ing with 48 to produce an offset added to a base address in a global variable; then copies bytes at offsets 192, 384, 576, 768, 960, 1152, and 1344 from the computed source into consecutive positions starting at offset 40 of a destination buffer at a fixed address.
- `update_room_viewport`: Compares a global 32-bit coordinate pair against two stored reference values; if unchanged or if the secondary comparison fails, it returns immediately.
- `copy_frame_data_on_counter_wrap`: Decrements a global counter word masked to 7, and only when it reaches zero does it increment a global level index, load a byte offset from the new level entry, add that offset to a base pointer, and copy eight bytes at stride 192 from the source into a destination buffer starting at a fixed address with the same stride.
- `copy_level_tiles_to_screen`: For each row indexed by d7 (counted down to zero), copies 32 bytes of tile data from a source table selected via a signed-byte lookup through a global pointer, writing them into a destination buffer at offset d7 times 356 plus an address.
- `copy_screen_data_to_buffers`: Loops over 9 screen buffers of 352 bytes each, copying data from source locations indexed by a table at a fixed address into each buffer.
- `initialize_audio3_and_check_level`: Disables DMA by writing 8 to DMACON, sets AUD3LCH to a fixed sample address, AUD3LEN to 4096, AUD3PER to 256, and AUD3VOL to 64, then re-enables DMA with value 32776.
- `copy_sprite_bytes_to_buffer`: Reads a global word, uses bits 0-2 as an index into a source table at a fixed address and bits 3-5 (inverted) to select one of eight destination blocks in a display buffer.
- `scatter_bytes_at_offset_one`: Copies 40 bytes from four separate source tables into a destination buffer pointed to by a1 at offsets 1, 45, 89, and so on in steps of 44 within each group of eight.
- `scatter_bytes_at_offset_zero`: Copies 40 bytes from four source tables into the buffer pointed to by a1 at offsets 0, 44, 88, and so on in steps of 44 within each group of eight.
- `refresh_display_buffer_columns`: Checks a parity flag in a global variable to select between two column ranges (starting at 0 or 8) of a display buffer, then loops over 8 rows and 16 columns per row.
- `rotate_display_buffer_pattern`: Applies a fixed sequence of 16-bit rotate-right and rotate-left operations across three memory regions (offsets from a base pointer, separated by increments of 50368 and 25200 bytes) to scramble or transform display data.
- `decrement_packed_nibble_counters`: Disables DMA by writing 15 to the DMACON register, then iterates over a table of 16-bit words starting at a global address.
- `clear_active_sound_flags_and_stop`: Loads a global pointer, adds 28 to it, then checks six byte fields at offsets 97, 98, 33, 34, 65, and 66 for the value 5; each matching field is cleared to zero and another routine is called to stop that sound effect.
- `update_entity_animations_audio`: Updates animation frame counters for two entities by incrementing their values if they fall within the range of 12 to 20, resetting them to zero at 19.
- `copy_tile_block_from_source`: Computes source and destination addresses from two global variables (dividing by 8, multiplying by 32 and 352 respectively), then loops over a 3-by-3 grid of tile indices read from the source buffer.
- `poll_joystick_fire_button`: Reads the joystick fire button from JOY1DAT (bit 1) and the second fire button from CIAA_PRA (bit 7), updating a direction state variable at offset a fixed address by masking with 3 and adding or subtracting 2 to adjust a position counter at offset a fixed address, then checks adjacent entries in a table pointed to by a global pointer for value 2 before setting a flag and clearing the direction state.
- `blit_room_tiles_to_screen`: Loops eight times over a room data table at a global address, computing each tile's source position from word and byte fields in the entry.
- `process_active_object_effects`: Loops seven times over a table of four-byte entries, toggling a parity bit in a global variable to select the active set.
- `frag_move_lea_asl_movea_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a1, then copies 672 to d0, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `run_keyboard_cursor_editor`: Initializes display registers and builds a ten-byte lookup table at chip RAM by storing successive values masked to seven bits, then enters a loop that reads the keyboard serial register and adjusts two global coordinate bytes (one by four, another by eight) within bounds when specific key codes are received.
- `reset_audio_state_and_volumes`: Stores constant addresses into a fifteen-entry pointer table, then loops sixty times zeroing each pointed-to longword.
- `frag_movem_bsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `advance_frame_tick_and_poll_channels`: Increments a global frame counter and compares it to a target value; when they differ, it checks the active flag at offset 3 of four audio channel structures and calls a processing routine with the corresponding CIA register base address for each active channel, otherwise it clears the counter and branches to a larger handler that updates DMA control and audio chip registers.
- `process_audio_channel_command`: Processes an audio channel structure in a6: if the word counter at offset 24 is nonzero, extracts the high nibble of the byte at offset 25 and calls one of two subroutines based on whether it is zero or not.
- `frag_add_cmpi_bmi_move_rts_clr`: Short code fragment that adds d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 64, then branches if the last result was negative, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns, then clears d0, then copies the memory at an offset from a6 to d0.
- `update_audio_channel_state`: Decrements a word counter at offset 18 of the structure in a6 by a masked value from d0, clamping it to zero if negative and storing the result at offset 8 of the structure in a5.
- `advance_audio_sample_pointer`: Adds 16 to a global variable holding an audio sample byte offset.
- `update_channel_from_sequence_entry`: Loads the next sequence entry for a channel by copying a pointer and length from a source table and adding a stored offset.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.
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
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_18`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_19`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_20`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_21`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_22`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_23`: Entry point part-way through straight-line code: runs three instructions (ori.b, nop, nop) and then falls through into the code that follows, with no return of its own.
- `frag_move_lea_add_dbra_cmpi_beq_rts`: Short code fragment that copies 2047 to d0, then loads the address of a fixed memory address into a1, then copies 0 to d2, then adds the memory at a1 (advancing a1) to d2, then loops back while counting down d0, then compares d2 with an address, then branches if the last result was zero, then returns.
- `open_intuition_then_loop`: When a status byte equals the character code for nine with its top bit clear, it calls the exec library routine that opens the intuition library, then calls one more library function in an endless loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sum_table_values_alt`: Loops 127 times to add values from a table at a specific memory location into register d2, then compares d2 to a constant before returning.
