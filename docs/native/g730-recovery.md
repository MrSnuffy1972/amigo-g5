# Game 730 (FlyHarder v1.1): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00730). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3103926 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 55 raw-word lines |
| Functions named and described | pass, 611 of 611 named (0 author symbols), 611 of 611 described (161 by rule, 443 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4293 of 4293 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10857 of 10857 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 459563 |
| code | 36060 |
| data | 2608139 |
| padding | 164 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 201 | 19 |
| APlayHigh | 1 | 806 | 13 |
| APlayTitle | 1 | 805 | 65 |
| Logo | 1 | 425 | 39 |
| fly | 1 | 8089 | 408 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 140 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 303 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 36 |

## Cases handled

- FlyHarder_v1.1/FlyHarder_v1.1.hdf: hard-disk image (AmigaDOS OFS, 3392 blocks): its filesystem parses and all 26 files in it are byte-identical to the extracted tree FlyHarder_v1.1_hdf, which is recovered file by file; no block outside the filesystem holds data
- FlyHarder_v1.1/FlyHarder_v1.1_hdf/FlyHarder/data/AFlyLogo.con: (GP) Data Cruncher (xfd)-packed, unpacked with ancient (9071 -> 23872 bytes)
- FlyHarder_v1.1/FlyHarder_v1.1_hdf/FlyHarder/data/BFlyHarderLevels: high-entropy data file (7.66 bits/byte), classified as packed data
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 140 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate+displacement, 2 immediate, 1 operand

## Cracktros (kept, not protection)

- none

## Copy protection found

- `wait_for_keyboard_input` (fly): The routine builds a bitmask from a small range of bytes and then repeatedly waits for a hardware event, polling a custom chip register. Kind: track/manual check. Pass path: the loop continues or breaks to allow the game to proceed (the `break` or bypass of the `u4__l0_2A74` retry or the `if (10 < (byte)(u2 >> 8))` check).
- `poll_joystick_and_wait` (fly): The routine polls the joystick/mouse fire buttons via CIAA_PRA and a global variable, waits for a change, then sets a global flag and busy-waits on CIAA_TAHI until a condition on CIAA_TALO is met. Kind: manual/code-wheel/colour-card lookup. Pass path: bVar2 == *pbVar4, skipping the while loop and proceeding to the bitmasking or exit.
- `configure_input_mask_table` (fly): Iteratively modifies a global variable and populates a table with values based on bitwise checks and a loop counter. Kind: manual/code-wheel/colour-card lookup. Pass path: bsr.w an address.
- `process_joystick_input` (fly): The routine reads joystick/mouse fire button states from a hardware register and updates a global byte that tracks pressed buttons. Kind: track/sync check (manual/code-wheel lookup). Pass path: the branch leading to u4__l0_2EA6 (returning the input/valid pattern or successful match otherwise).
- `reset_game_state` (fly): The routine clears and initializes a block of state pointed to by A6, copies values from a table indexed by a field in that block, updates several global variables and a small table, and then zeroes a set of globals. Kind: track/data-dependent state reset (sabotage/reset path). Pass path: bra.b an address.
- `empty_loop_wait` (runtime segment an address): The routine contains no executable instructions; it is an empty loop that waits for a global variable to equal a specific character and then loops forever. Kind: sync/track check. Pass path: bra.w an address.

## Functions


### game.slave

- `return_negative_one`: The routine returns a constant value with all bits set, which is the signed integer negative one.
- `initialize_display_and_dma`: The routine clears a small block of a global variable, then calls a table of functions via an indirect pointer, writes values to a global variable and to hardware registers COLOR00, COP1LCH and DMACON to enable DMA, and branches based on the return value of another table entry, invoking further table functions and another routine before returning.
- `return_table_entry_value`: The routine calls another routine obtained from a global table and returns the result concatenated with the incoming D0 value.
- `call_indirect_table_entry`: The routine invokes a function pointer taken from a table and returns the combined result of two input registers.
- `frag_movem_lea_move_moveq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies 320 to d0, then loads 0 into d1, then loads the address of a location in the code into a0, then copies a location in the code to a2, then calls mask_byte_with_constant, then restores saved registers from the stack, then returns.
- `frag_movem_exg_bra`: Short code fragment that saves registers on the stack, then exchanges d0 and d1, then jumps to another point in the code.
- `zero_memory_table`: The routine clears a block of memory by writing zeros to consecutive long words.
- `clear_zero_table`: The routine clears a fixed-size table of 32-bit entries in chip memory by writing zeros to successive words, using the incoming value in D0 to compute the number of entries to clear.
- `return_byte_from_table`: The routine reads a byte from a table pointed to by a register, inverts it, shifts it right by one, and compares the result with a global variable and a constant.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a4 (advancing a4), then loops back while counting down d2, then jumps to another point in the code.
- `check_highscore_table`: The routine loads a global variable and a table pointer, calls a function through the table to obtain a status, and if the status is non-zero it calls another function through the table passing the global variable and then calls another routine.
- `decode_high_score_entry`: The routine reads a global variable and uses it as a base address to call a table entry, then calls another routine twice and returns a 64-bit value formed from two input registers.
- `xor_decrement_buffer`: The routine XORs each byte of a buffer pointed to by a register with a decreasing byte value starting at a constant, advancing the pointer each iteration for a fixed count, and returns a constant.
- `invoke_callback_and_return_concat`: The routine calls another routine via a pointer stored in a table and then returns the concatenation of two input values.
- `check_and_call_other_routine`: The routine invokes a function pointer stored in a global table to perform an operation, then conditionally invokes the same table entry again and calls another routine twice based on a flag variable that remains unchanged.
- `copy_string_with_lookup`: The routine copies a fixed number of bytes from a source pointer to a destination pointer, decrementing a counter.
- `mask_byte_with_constant`: The routine returns the low byte of the value it receives in D0 combined with a constant using a bitwise OR. It does not perform any memory accesses or library calls.
- `tiny_ori`: Small routine of 1 instruction that merges 103 into d0.
- `or_byte_with_constant`: The routine returns the low byte of the value it receives in D0 ORed with a constant.

### APlayHigh

- `initialize_memory_table`: The routine clears a memory table and initializes a global variable structure.
- `disable_audio_dma_and_poll_input`: The routine disables audio DMA and the audio channels, then copies a small set of words from a table into hardware audio registers and waits for a short delay.
- `clear_audio_volumes`: Clears audio volumes for all four channels and resets the DMA control register to enable specific audio DMA channels, then returns.
- `reset_audio_channel_pointers`: The routine resets the four Amiga audio channel pointers AUD0LCH to AUD3LCH and then updates a global audio state word by combining parts of a control word with a period value.
- `decode_sound_effect_header`: The routine reads a pointer from a table and decodes a sound effect header stored in a structure pointed to by a register.
- `decode_note_timing`: The routine decodes a note timing value from a packed structure pointed to by a register, using a global variable and a table indexed by a byte in the structure.
- `copy_word_from_table`: The routine copies a 16-bit word from an offset in a table pointed to by a register to an offset in a structure pointed to by another register.
- `find_next_table_entry`: The routine walks a 72-byte table indexed by a byte from a control block, finds the first entry whose value is greater than a masked field of the control block, then selects the preceding entry (or the last if the flag is clear) and writes that entry into the control block, clearing a flag byte and setting a direction byte depending on the comparison with another field.
- `update_timer_and_lookup_value`: The routine updates a countdown timer stored in a structure pointed to by a register, clamping it against a limit and clearing the limit when reached.
- `apply_pitch_offset_to_sample`: The routine computes a pitch offset from a byte in a structure, optionally indexes a global table or applies a signed scaling, multiplies by a nibble from the same structure, shifts the result, adds a base value from the structure to a destination word, and updates a signed accumulator byte in the structure.
- `decode_note_byte`: The routine reads a byte from a table entry and dispatches on its low nibble, updating fields in the entry and in a secondary structure, and returns a value derived from the byte.
- `mask_byte_from_pointer`: The routine stores a byte from a pointer into another byte of the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### APlayTitle

- `initialize_title_screen_data`: The routine clears a global flag and a set of RAM locations, then builds a zero-initialized table of pointers by iterating over a byte table and writing entries into a global structure.
- `reset_audio_channels_3`: The routine resets the four audio channel volume registers to zero and disables audio DMA by writing to the DMA control register.
- `reset_title_screen_state`: The routine increments a global counter and, when the counter wraps, it clears a flag, calls another routine four times, burns cycles with two delay loops, copies eight words from one memory area to another, and then manipulates a pair of global variables that control a small state machine and a timer value.
- `clear_title_screen_buffer`: The routine calls another routine and then clears a global variable buffer by writing zero bytes into it until a terminator is reached, advancing an index and wrapping it within a byte range.
- `set_audio_channel_length`: The routine updates the Amiga audio channel length registers AUD0LCH through AUD3LCH and manipulates a set of global variables that appear to hold a playback position and control flags.
- `reset_audio_channels_4`: The routine clears a global flag, calls another routine four times, then performs two delay loops and copies four pairs of values from a table in memory to the four Amiga audio channel length registers.
- `decode_note_header`: The routine decodes a packed note header stored through a pointer, using a table to look up timing and pitch values and to update fields in a structure pointed to by another pointer.
- `parse_audio_command_byte`: Parses a command or note header byte to update playback timing, note or instrument, and duration.
- `decode_input_byte`: The routine decodes a byte from a table using an index derived from a register value and updates several fields in a structure pointed to by a register, then returns a value derived from the decoded byte.
- `decode_input_byte_2`: The routine reads a byte from a table via an index register, masks the low nibble to select a case and then performs a small set of per-case transformations on bytes and words in the same table and in another table pointed to by a register.
- `handle_play_title_state`: The routine processes a state byte from a table entry, updates a global variable and several fields in the table, copies values to another structure, and then dispatches behavior based on the low nibble of the state byte.
- `reset_audio_channels_5`: The routine clears the four audio channel length and channel registers, writes a value to DMACON to enable audio DMA, and then manipulates a global variable and a small table of channel parameters.
- `update_animation_frame`: The routine updates a 16-bit animation field in a structure pointed to by a5 using values from a structure pointed to by a6 and a global variable.
- `copy_word_from_table_to_table`: The routine copies a 16-bit word from an offset in a table pointed to by a register to an offset in another table pointed to by a register.
- `select_palette_entry`: The routine selects a 16-bit value from a table indexed by a nibble extracted from a byte and a global variable, with a fallback to a fixed location when the global variable modulo three is zero, and stores the result into a word at an offset from a pointer.
- `find_matching_entry`: The routine walks a short table derived from a global variable and a byte from a register, comparing each entry to a short from a register.
- `copy_word_to_a5_offset`: The routine copies a 16-bit value from an address derived from a register through an offset to an address derived from another register through an offset.
- `find_table_entry`: The routine looks up an index in a table derived from a global variable and a byte from a pointer.
- `store_word_to_offset`: Stores a word from a register into a memory location at a given offset.
- `update_title_timer`: The routine updates a 16-bit timer value stored at an offset from a pointer.
- `set_title_timer_and_offset`: The routine updates a 16-bit timer field in a structure pointed to by an unmodified register, adding a nibble from another byte in the same structure, clamping the low 12 bits to a minimum value, and copies the low 12 bits to a 16-bit field in a second structure pointed to by another unmodified register.
- `select_next_animation_frame`: The routine selects a frame index from a table indexed by a byte in a structure and stores it into a field of that structure, with a flag byte updated to indicate direction.
- `clear_two_byte_field`: The routine stores a zero word into a field at a fixed offset from an address in A6.
- `process_animation_frame`: The routine updates a byte stored at offset three of a structure pointed to by a register, clears it, and then adjusts a short counter at offset sixteen using the byte at offset twenty-three.
- `update_progress_and_lookup_table`: The routine updates a progress counter in a structure using a byte step value and a direction flag, clamps it to a limit stored in the structure and clears the limit when reached.
- `update_timer_and_lookup_table`: Decrements a timer field, clamps it at a lower bound and resets it when exhausted, then derives an index from an input and a structure field.
- `other_routine`: This routine appears to modify a byte in a structure using nibble masking from another byte, then computes a scaled signed offset from a table or arithmetic and writes the result to a word in another structure, and updates a signed byte accumulator with a nibble-derived increment.
- `update_note_pitch`: The routine reads a byte from a note structure, extracts a note index and a type flag, selects a base pitch from a global table or computes it from the index, applies a sign and a velocity scaling factor, adds an offset, stores the resulting pitch value back into a structure, and updates a phase accumulator byte in the note structure.
- `apply_signed_delta_to_word_2`: The routine reads a signed byte from a register, optionally negates it based on a sign flag in a structure, scales it with a nibble from the same structure, adds the result to a base word from the structure and stores the sum into a word pointed to by another pointer.
- `apply_signed_delta_to_word_3`: The routine reads a byte from a table entry, combines it with a byte from a register to form a signed value, scales it with a nibble from the same entry, optionally negates it based on a sign flag byte, adds the result to a 16-bit base value from the entry and stores the sum into a 16-bit field pointed to by another pointer.
- `apply_signed_delta_to_short`: The routine reads a byte from a table using an index in D0 and a base pointer in A4, combines it with a nibble from a structure in A6, shifts the result to form a signed delta.
- `update_score_and_flags`: The routine writes a short value derived from two inputs to a global variable and updates a byte in another global structure by combining a nibble from a neighboring byte with the existing byte.
- `adjust_byte_from_nibble`: The routine reads a nibble from a byte in memory, adds or subtracts it from a signed byte stored at a fixed offset in the same structure, clamps the result to a 0 to 64 range, and writes the resulting byte to a word field in another structure.
- `update_nibble_counter_2`: The routine reads a nibble from a byte in a structure via an unreferenced pointer, adds or subtracts it from a signed counter byte in the same structure, clamps the counter to a range, and writes the counter value to a word in another structure via an unreferenced pointer.
- `decode_and_scale_value`: The routine reads bytes from a structure pointed to by an argument, merges nibbles from one byte into another, selects a base value from a global table or computes it arithmetically, scales it by a nibble from the structure, applies a sign and an offset, clamps the result to a range, stores the result to a location pointed to by another argument, and updates a byte in the structure with an accumulated value.
- `apply_signed_8bit_offset`: The routine reads a signed byte from a structure, optionally negates it based on a flag, combines it with a high byte from a register, scales it with a nibble from the structure, applies a sign flag, adds a base offset, clamps the result to 0-64, stores the result to a table entry, and updates a flag byte in the structure.
- `compute_sprite_offset`: The routine computes a signed 16-bit value from a byte in a structure and a byte from a register, scales it, adds a bias byte from the same structure, clamps the result to a zero-to-sixty-four range, and stores it as a 16-bit value through a pointer.
- `update_clamped_value`: Calculates a scaled value, applies a sign, adds an offset, and clamps the result between zero and a certain limit before storing it in a table.
- `clamp_and_store_value`: The routine clamps a signed difference between two short inputs to the range zero to sixty-four and stores the result as a word at an offset in a structure pointed to by a pointer.
- `copy_byte_and_accumulate_2`: The routine copies a byte from an offset in a structure to another offset in the same structure if the source byte is non-zero.
- `set_flag_in_table`: The routine stores the value 1 into a 16-bit field located eight bytes after the address held in a register.
- `adjust_nibble_counter_2`: The routine reads a nibble from a byte at an offset in a structure pointed to by a register, adds it to or subtracts it from a signed counter byte at another offset in the same structure, clamps the counter to a range between zero and a maximum value, and writes the counter value to a word at an offset in another structure pointed to by a second register.
- `decrement_and_clamp_byte_2`: The routine reads a byte from an offset in a structure pointed to by a register, subtracts the low nibble of another byte from the same structure, writes the result back, and clamps it to zero if it became negative.
- `clear_global_byte_flag`: The routine writes to a global variable.
- `clamp_byte_to_word_and_store`: The routine reads a byte from an offset in a structure pointed to by a register, clamps the value to a maximum of sixty-four, stores the clamped value as a byte at another offset in the same structure, and writes the same clamped value as a word to an offset in a structure pointed to by another register.
- `validate_nibble_sum`: The routine reads a byte from an address derived from an uninitialized register, adds its low and high nibbles, and stores the sum in a global variable.
- `check_string_terminator`: The routine checks whether the byte at an offset from an address is non-zero.
- `decode_input_byte_3`: The routine reads a byte from a table pointed to by a register, masks the low nibble and dispatches on its value.
- `decode_input_byte_nibble`: The routine decodes a nibble taken from a byte in a table pointed to by a register and uses it to select one of several small code paths that read or modify bytes and words in the same table and in a second table pointed to by another register.
- `update_global_from_ciaa_pra_2`: The routine reads a byte from an address derived from an uninitialized pointer, masks bit 0, shifts it left by one, and ORs the result with a global variable after clearing bit 1 of that variable.
- `mask_and_merge_byte_4`: The routine clears the low nibble of a byte at an offset from an address in A6 and then merges the low nibble of another byte at an offset from the same address into it.
- `clear_low_nibbles_of_byte`: The routine clears the low nibble of a byte at an offset from an address and then ORs in the low nibble of another byte from the same base, effectively copying the low nibble from one byte to another while preserving the high nibble of the destination.
- `a6_offset_mask_store`: The routine stores a masked byte from an A6-relative offset into another A6-relative location.
- `decode_title_byte`: The routine reads a nibble from a byte pointed to by a register, updates a byte at an offset in the same structure, and writes a byte from another offset to a global variable, then sets the global variable to a constant.
- `store_byte_from_pointer_to_global`: The routine writes a byte from a register into a byte at an offset from a pointer, then copies a byte from another offset of the same pointer into a global variable and finally writes a constant byte value into that global variable.
- `store_nibble_via_pointer`: The routine writes a byte derived from a register value shifted right by four positions into a location computed from an uninitialized pointer plus a constant offset.
- `mask_and_merge_nibble`: The routine masks the low nibble of a byte at an offset from a pointer in A6 and then merges the high nibble from another byte at an offset from the same pointer, storing the result back to the first byte.
- `decode_and_copy_title_data`: The routine reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two 300-iteration delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table through the same pointer.
- `wrap_nibble_and_set_table`: The routine wraps a nibble from a byte in a structure and stores the result into a table entry.
- `decrement_and_clamp_byte_3`: When a global flag is set, the routine decrements a byte in a table by the low nibble of another byte from the same table, clamps it to zero if it underflows, and writes the result to a word field in a different structure.
- `clear_flags_on_condition`: The routine checks a nibble from a byte pointed to by an argument register against a global variable.
- `check_and_update_table_entry`: The routine reads a nibble from a table, compares it with a global variable and, if equal and a flag is non-zero, copies two words from the table into a destination structure, inserts a delay loop, updates the global variable with a table field and another delay, then copies two more words from the table into the destination.
- `set_title_byte_from_register`: The routine checks a global variable for a zero value and, if the condition holds, reads a nibble from a register, adds one, and stores the result into a global variable.
- `set_nibble_and_toggle_byte`: The routine checks a global variable and, if zero, combines a nibble from a structure field into another byte field.
- `clear_sprite_entry_2`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### Logo

- `copy_self_to_ram_and_execute`: The routine copies a block of bytes from its own code into a fixed RAM area and then jumps to the copied code.
- `init_logo_buffers`: The routine conditionally copies a block of bytes from a source buffer to a destination buffer using a length derived from the first word of the input, then calls another routine several times with flags and pointers derived from that copy.
- `trigger_debug_trap`: The routine immediately triggers a debug trap and returns the value it received in register D0 unchanged.
- `empty_routine`: The routine contains no instructions and performs no operations.
- `initialize_jump_table_2`: Fills a memory area with a sequence of addresses and then populates a table with certain function pointers or offsets.
- `store_byte_and_dispatch`: The routine stores a byte from a register through a pointer and then, if a register value is less than another, it performs an indirect jump through a table to call another routine.
- `copy_logo_bytes`: The routine copies seven bytes from a source location determined by a byte offset in memory to a destination area, or stores a single byte from a register when the offset is zero.
- `copy_three_bytes`: The routine copies three bytes from a source location to a destination location using a pointer offset.
- `check_byte_and_dispatch`: The routine examines a byte located before a pointer and, if the high bits are set, it calls a handler selected from a table using the low two bits.
- `copy_bytes_from_table`: The routine copies bytes from a table pointed to by a register into a buffer pointed to by another register.
- `decode_and_copy_tile`: The routine decodes a tile descriptor from a byte stream pointed to by a register and copies a fixed-size tile block from a table into a destination buffer pointed to by another register.
- `copy_bytes_from_table_2`: The routine copies a small block of bytes from a table into a destination buffer pointed to by a register.
- `copy_run_length_block`: The routine copies a run-length encoded block from a source buffer into a destination buffer.
- `copy_logo_tile`: The routine copies a block of bytes from a table pointed to by a global variable into a buffer pointed to by a global variable.
- `copy_tile_bytes`: The routine copies a variable-length block of bytes from a source area into a destination area.
- `copy_pattern_from_table`: The routine copies a byte pattern from a table into memory.
- `decode_rle_block`: The routine decodes a run-length encoded block pointed to by a pointer, using a table indexed by the first byte, and writes the decoded bytes to a destination buffer.
- `decode_logo_tile`: The routine decodes a byte from a source pointer and uses it to copy a small block of bytes from a table into a destination buffer, handling a simple run-length or offset encoding.
- `copy_byte_backwards`: The routine copies bytes backwards from a source area defined by a byte in A0 to a destination area referenced by A2.
- `copy_bytes_with_offset`: The routine copies a small number of bytes backwards from a source area to a destination area using an offset derived from a byte at the source pointer minus one.
- `decode_and_shift_bytes`: The routine reads a control byte from the byte before a pointer and, if the control byte is non-zero, uses its low bits to shift a small block of bytes backwards in memory.
- `move_bytes_from_table`: It copies a small block of bytes from a global table into a buffer using a byte taken from the input and then calls a routine selected by a byte from the input.
- `shift_bytes_from_table`: The routine copies a byte from a register to a location pointed to by a pointer, or if a flag is set it reads a control byte, selects a source offset, copies a byte from a table and shifts a few bytes from that table into a destination buffer.
- `decode_logo_tile_2`: The routine decodes a byte from a source pointer and copies a small tile pattern into a destination buffer, using a table indexed by the source byte.
- `decode_and_indirect_call`: The routine decodes a byte from an input buffer to produce an output byte and copies a small variable-length field backwards, then performs an indirect call through a table using a byte from the input buffer.
- `copy_bytes_with_offset_2`: The routine copies a small number of bytes backwards from a source area determined by a byte at an offset from a pointer.
- `copy_logo_tile_2`: The routine copies a small tile from a source area into a destination buffer using a byte from the source header to decide the copy length and offset, then it calls another routine via a jump table indexed by a byte from the source header.
- `decode_logo_tile_3`: The routine reads a byte from memory just before a pointer and uses its bits to decide whether to copy a single byte from a register into a buffer or to copy a small block of bytes from a table indexed by the high bits of that byte.
- `decode_logo_tile_row`: The routine decodes a byte from a source buffer using a table lookup and copies a small number of bytes backwards into a destination buffer.
- `copy_bytes_with_offset_3`: The routine copies bytes between two memory areas using an offset derived from a byte at the source address minus one, writing to a destination area addressed by an argument.
- `copy_logo_tile_3`: The routine copies a small tile from a source area into a destination buffer using a byte from the source as a control value.
- `copy_byte_backward`: The routine copies a byte from a register into a buffer and optionally copies a short backwards copy of bytes from a table indexed by a byte from memory.
- `copy_plane_bytes`: The routine copies a small number of bytes from a source plane into a destination plane, using a byte from the source plane to decide the copy length and offset.
- `decode_rle_block_2`: The routine decodes a run-length encoded block pointed to by a0 into a buffer referenced by a2, using a length byte and a table of values from a global variable, and then dispatches through a jump table using a5 and a byte from a0 when the output pointer has passed the input pointer.
- `decode_logo_data`: The routine decodes a packed byte stream pointed to by a0 into an output buffer pointed to by a1, using a control byte per run.
- `call_table_dispatch`: The routine checks a flag in a register and a range condition on two registers, then indexes a table of routine pointers using a masked value from the flag register and calls the selected entry.
- `copy_planes_block`: The routine copies 8-byte blocks from a source pointer in A3 to a destination pointer in A4, repeating the copy for a count held in D3 and an outer count held in D1.
- `copy_struct_array`: The routine copies a sequence of 8-byte blocks from one memory area to another, using two counters that are decremented each iteration.
- `copy_8_byte_blocks`: The routine copies blocks of eight bytes from one memory area to another, moving backwards through the source and destination pointers until a loop counter expires.

### fly

- `initialize_game_state`: The routine clears a block of RAM, then calls another routine to set up a jump table and performs a series of indirect calls through a table.
- `copy_memory_block`: The routine copies a fixed-size block of bytes from a source pointer to a destination pointer, then writes a constant value to a location offset from the destination and calls another routine.
- `initialize_memory_buffers`: The routine writes a constant to a global variable, calls another routine, then clears a large block of memory to zero and stores pointers to that block and to several other memory areas in global variables.
- `empty_routine_2`: The routine contains no executable instructions and performs no operations.
- `cleanup_library_handles`: The routine calls another routine and then checks a flag in a structure returned by that call.
- `clear_and_find_linked_entry`: The routine clears a global variable and copies a pointer from a table into another global variable.
- `clear_linked_list_flags`: The routine walks a singly linked list whose head pointer is taken from an offset in a structure pointed to by a0.
- `copy_joypad_state_block`: The routine copies six words from a fixed table to a block in the structure pointed to by a0, then writes a byte from a global variable and another byte from a RAM location into the structure, and finally writes two words formed by combining a global variable with a constant bit into the structure.
- `check_and_disable_interrupts_dma`: The routine first checks a byte at an offset from a pointer and returns early if it is zero.
- `clear_and_set_custom_interrupts`: The routine returns early if a byte at an offset from an input pointer is zero; otherwise it writes a mask to a global variable, calls another routine, then overwrites the global variable with masked values read from two words at offsets from another pointer.
- `set_game_state_and_load_word`: The routine exits immediately when a flag byte is clear.
- `copy_input_to_table`: The routine copies six 32-bit values from an input structure into a fixed table and then writes two bytes derived from the input structure into a global variable and a RAM location, OR-ing each with a constant bit.
- `decode_5_bytes_with_xor_shift`: The routine reads five bytes from a pointer passed in a1 and builds a 32-bit value in d1 by combining a running accumulator with each byte shifted and masked.
- `convert_register_to_ascii_digits`: The routine extracts the low nibble of a value in a register, converts it to an ASCII digit and stores it through a pointer that is decremented each iteration.
- `initialize_copper_list`: The routine writes a set of values into a block of memory that is used as a copper list, then loads a pointer to a table, writes four words into that table and calls another routine.
- `initialize_game_state_2`: The routine writes constants to fields of a structure pointed to by a0, stores the result of a recursive call into a field of that structure, clears and sets bytes in several structures, and then calls a number of other routines.
- `wait_for_flag_and_mask`: The routine calls another routine three times, then clears a byte at an offset from a pointer passed in a register, spins until that byte becomes non-zero, and returns the low three bits of that byte.
- `wait_for_flag_and_mask_low_bits`: The routine clears a byte at an offset from a pointer in A0, then spins until that byte becomes non-zero, and finally returns the low three bits of that byte.
- `copy_39_bytes_from_a1`: The routine copies 39 bytes from the address in a1 to a global variable using a loop.
- `empty_routine_3`: The routine contains three 68000 instructions and performs no observable work; it ends immediately without accessing memory, registers, or calling other code.
- `store_word_at_pointer_and_shift_byte`: The routine selects a 16-bit value based on the low bit of the input byte, writes the low and high bytes of that value to the two bytes preceding the address in A1, and returns the input byte shifted right by one.
- `check_input_state_and_branch`: The routine calls another routine twice and then tests two bytes in a structure pointed to by a0, together with bits in a global variable and the CIAA_PRA register.
- `set_video_mode_and_load_end_text`: The routine clears bytes in a structure, modifies bytes pointed to by pointers, writes several fields in another structure, repeatedly calls other routines until a return value is zero, and then sets a global variable and clears bytes in another structure.
- `set_display_window_and_intro_text`: The routine configures the display window register DIWSTRT and manipulates bytes in structures referenced via pointers, using the intro text strings BIntro1.con through BIntro7.con.
- `toggle_byte_with_loops`: The routine calls another routine several times and toggles a byte at a fixed offset from a pointer returned by a caller.
- `self_recursive_loop_wait`: The routine calls itself twice and then spins until the high byte of a global variable equals a constant value.
- `call_other_routine_five_times`: The routine sets a short counter to 4 and then repeatedly calls another routine, decrementing the counter each iteration, until the counter reaches -1.
- `set_global_parameters`: Executes a routine and then overwrites a global variable with several different constant values and function pointers.
- `disable_interrupt_and_clear_flag`: The routine checks a global variable for a specific bit.
- `return_stack_value`: The routine returns the 32-bit value that was passed in a register or on the stack without modification.
- `initialize_system_state`: Executes an indirect function call and then calls another routine and sets a global variable to a constant value.
- `reset_interrupt_request`: The routine clears an interrupt request bit in the INTREQ register by writing a mask to it.
- `wait_for_pointer_condition`: The routine receives a pointer in a register and a value in a register.
- `decode_and_clear_table`: The routine decodes 32 16-bit values from a source table into a destination table using a nibble permutation and then clears the next 32 32-bit words.
- `swap_and_toggle_loop`: The routine swaps two 32-bit fields in a structure pointed to by a pointer, toggles a byte flag in the structure and sets a short offset based on the flag.
- `loop_three_calls_until_flag`: The routine repeatedly calls another routine three times in sequence.
- `repeated_calls_loop`: The routine repeatedly calls another routine three times per iteration until a short value returned in D1 is zero.
- `accumulate_array_elements`: The routine adds the contents of a global variable table to a second table in place, updating each element with the sum of the two corresponding entries.
- `subtractive_prefix_accumulator`: The routine subtracts each element of a 32-bit integer array from the element 32 bytes ahead in the same array, updating the later element in place.
- `set_palette_entries`: The routine calls another routine three times and stores each returned word into three different locations pointed to by the first argument.
- `decode_nibble_pair`: The routine takes a 32-bit value in D1 and extracts two nibbles from its high bytes, adds eight to each, masks them, and combines them with the low byte of the input to form a 16-bit result.
- `reset_hardware_state`: The routine clears a block of custom hardware registers, clears a block of global memory and a block of memory pointed to by a pointer, then writes a constant to a global variable and stores the address of another routine into a global variable.
- `copy_palette_and_timing_from_table`: The routine copies several words and longwords from a table indexed by the low byte of D0 scaled by 26, using A0 as a base pointer, into fixed offsets of the structure pointed to by A0.
- `patch_jump_table`: The routine builds a jump table from a table of offsets in memory and patches the table entries with relocated addresses.
- `fill_plane_with_or_of_rows`: The routine takes a pointer to a header in a1 and processes a 2-dimensional block of 16-bit words.
- `copy_data_and_set_pointer`: Copies a fixed number of words from a global table to a destination buffer and updates a global pointer with the new buffer address.
- `clear_zero_table_3`: Clears a specific table in memory.
- `return_input_value`: The routine calls another routine and then returns the value that was in register D0 on entry, leaving the call result unused.
- `clear_zero_table_2`: The routine clears a table of 32-bit entries by writing zero to each element.
- `skip_newline_loop`: The routine calls another routine, then repeatedly calls it again while the byte immediately before a pointer held in a register equals newline.
- `decode_font_indices`: The routine reads bytes from a pointer until a zero byte is found.
- `traverse_linked_list`: Traverses a structure in memory, updating pointers to point to a new location based on a count or offset found in the data.
- `handle_decompression_state`: The routine checks a flag in a structure and either branches to a decompression loop or calls callbacks stored in the structure, then copies bytes from a source buffer pointed to by the structure into a destination buffer and invokes another routine with the buffers and several parameters.
- `copy_plane_data_with_offsets`: The routine conditionally selects a source block and a destination buffer based on a flag in a structure, then copies a variable-length plane of bytes from the source into the destination and afterwards copies the bytes back in reverse order using a calculated offset, adjusting pointers with a base address and a length derived from the source header.
- `process_level_entry`: The routine reads an integer from an offset in a structure, calls another routine via a pointer derived from that integer, stores the result into another offset in the same structure, and if the result is non-zero it calls a second routine via a pointer derived from the same integer and returns the values in D0 and D1.
- `invoke_two_library_functions`: The routine reads an integer from an offset in a structure pointed to by a register, uses it as a base to call two library functions via negative offsets, and returns a 64-bit value formed from two input registers.
- `search_and_copy_string`: The routine walks a linked list of structures and, for each entry whose flag is set, it iterates a second linked list.
- `adjust_linked_list_node`: The routine walks a linked list via a pointer stored in a structure to find a node whose flag is clear or whose size field is small enough, then updates the node's linked-list pointers and size fields, clears a flag in the node, and writes a small header into the node using values from registers and a source string, followed by copying a byte string from a pointer into the node.
- `copy_string_from_linked_list`: The routine walks a linked list of structures via a global variable, checks a flag in each entry and then scans a linked list of sub-entries for a matching type and identifier.
- `insert_payload_into_chain`: The routine walks a linked list of structures via a pointer stored at an offset in a register, skipping entries until a condition on a flag and a size field is met, then finds the last element of a sub-list and links a new node into it.
- `rotate_table_bytes`: The routine rotates a block of bytes in a table by copying a slice from a source offset to a destination pointer, wrapping around a fixed-size buffer, and repeats until the whole block has been moved.
- `copy_list_elements`: Iterates through a list of pointers and copies short words from a source structure into a destination buffer until a certain condition or null pointer is met.
- `search_table_for_zero`: Iterates through a table, checking if certain memory values or flags are zero or if a string-based lookup returns a certain value.
- `compare_case_insensitive_string`: The routine compares a zero-terminated string pointed to by a register with a fixed-length string stored in memory at an offset from a pointer, performing case-insensitive matching for ASCII letters.
- `hash_string_to_index`: The routine measures the length of a zero-terminated byte string in A2, then iterates over its characters applying a shift-mix with a constant multiplier and a case-fold for ASCII letters, masking the accumulator, and finally returns a 32-bit value formed from the low 16 bits of the accumulator modulo a constant scaled and offset, combined with the incoming D1 register.
- `compute_tile_offset`: The routine divides a 16-bit input value by eleven, compares the resulting byte to a global variable and, if different, updates the global variable and calls another routine.
- `wait_for_keyboard_input`: The routine builds a bitmask from a small range of bytes and then repeatedly waits for a hardware event, polling a custom chip register.
- `apply_bit_rotation_to_table`: Performs a bitwise left-shift and masking operation on every element in a table, storing the result back to that table.
- `combine_two_words`: The routine returns a value computed from a register and two words from a pointer.
- `pack_angle_to_words`: The routine takes a 16-bit value from a register, divides it by a constant and stores the quotient as a 16-bit word through a pointer, then stores the remainder split into two 16-bit words through the same pointer.
- `poll_joystick_and_wait`: The routine polls the joystick/mouse fire buttons via CIAA_PRA and a global variable, waits for a change, then sets a global flag and busy-waits on CIAA_TAHI until a condition on CIAA_TALO is met.
- `set_flag_bits_and_wait`: The routine sets a byte pointed to by a pointer by ORing in a bit, then clearing a bit, then ORing in another bit, and then writes two values to a global variable, looping until the variable is odd.
- `clear_input_port_bits`: The routine clears two bits in a byte pointed to by a register, sets the least significant bit, writes a constant to a global variable, then writes another constant to the same global variable and spins until the least significant bit of that variable is set.
- `configure_input_mask_table`: Iteratively modifies a global variable and populates a table with values based on bitwise checks and a loop counter.
- `trap_onz_handler`: The routine contains a single trap instruction and returns the value it receives in D0.
- `empty_routine_4`: The routine contains no instructions and performs no operations.
- `trap_stub`: The routine is a 12-instruction stub that traps to the OS and returns a 64-bit value formed by concatenating the two input registers.
- `store_register_to_global`: Stores the contents of a register into a specific global variable.
- `trap_stub_2`: The routine contains a single trap instruction and returns the value it receives in D0 without modification.
- `do_nothing_routine`: The routine is empty and performs no operations.
- `clear_name_table_entries`: The routine clears name table entries for a set of items and then scans the table for a matching first character.
- `call_other_routine_return_input`: The routine calls another routine and then returns the value it received in D0.
- `process_joystick_input`: The routine reads joystick/mouse fire button states from a hardware register and updates a global byte that tracks pressed buttons.
- `store_register_to_global_2`: Stores a byte from a register into a global variable.
- `decode_font_indices_wrapper`: This routine calls a routine that decodes font indices.
- `check_input_device_state`: The routine reads a global variable and a byte from a table indexed by a structure field, testing bits that include the joystick/mouse fire buttons and disk status via CIAA_PRA, and returns early if any test fails.
- `self_decrement_loop`: The routine repeatedly calls another routine twice per iteration while decrementing an uninitialized short counter until it reaches -1.
- `wait_for_vposr_low_word`: The routine loads a 16-bit value from a register and repeatedly reads the low 9 bits of a global variable until they match the loaded value.
- `wait_for_vertical_position`: The routine reads a 16-bit value from a global variable, shifts it right by eight bits and masks it with a 9-bit mask, then loops until the resulting value is not less than the input word in D1.
- `set_global_flag`: The routine writes a constant byte value to a global variable and then returns.
- `initialize_jump_table`: The routine fills a table of function pointers with the address of another routine and then populates the same table using values from a global variable and from a byte buffer, effectively building a jump table.
- `store_byte_and_dispatch_2`: The routine stores a byte from a register into memory via a pointer and, if a condition on two pointers holds, it performs an indirect call through a table indexed by a byte from memory.
- `copy_block_fixed_size`: Copies a fixed 7-word block from a source address to a destination address based on a byte value.
- `copy_three_bytes_and_dispatch`: The routine copies three bytes from a source pointer to a destination pointer and then, if a condition on two input values holds, it dispatches through a table indexed by a byte from memory.
- `dispatch_conditional_copy`: Performs a single byte store or branches to a routine based on the lower bits of a byte value.
- `copy_block_small_variable`: Copies a variable number of words from a source address to a destination address using a bit-shifted length and a masked offset.
- `copy_block_dual_mode`: Copies either a fixed 4-word block or a variable number of words depending on a threshold check of a combined 16-bit value.
- `process_block_and_dispatch`: Checks a 16-bit value to determine whether to copy a block of words using a specific offset or a different calculation method before executing an indirect call.
- `copy_block_high_offset`: Copies a variable number of words from a source address to a destination address using a high-range offset calculation.
- `copy_block_mid_high_offset`: Copies a variable number of words from a source address to a destination address using a mid-high range offset calculation.
- `copy_block_mid_offset`: Copies a variable number of words from a source address to a destination address using a mid-range offset calculation.
- `copy_data_with_offset`: Copies a block of data from a source address calculated via an offset to a destination address, then performs an indirect call.
- `copy_block_variable_offset`: Copies a variable number of words from a source address to a destination address using a calculated offset.
- `copy_bytes_with_offset_4`: The routine copies a small number of bytes backwards from a source area determined by a byte at an offset from a pointer, using a length and offset encoded in that byte, and stores the result into a destination area pointed to by a register.
- `shift_bytes_by_offset`: The routine reads a control byte from one byte before a pointer and, if the control byte is non-zero, uses its low two bits as a repeat count and its high bits as an offset to copy a small block of bytes backwards from a source area into a destination area.
- `copy_data_with_offset_2`: Copies a variable number of words from a calculated source address to a destination and executes a subroutine via a table.
- `copy_data_with_offset_3`: Copies data from a source address determined by an offset to a destination and branches to a function pointer.
- `copy_data_with_offset_4`: Copies a block of words from a source address using a specific offset and then calls another routine.
- `copy_data_with_offset_5`: Copies data from a calculated source to a destination and performs an indirect jump to a subroutine.
- `copy_data_with_offset_6`: Copies a block of data from a source address with an offset to a destination and executes a function.
- `copy_data_with_offset_7`: Copies words from a source address determined by an offset to a destination and calls a routine from a table.
- `copy_data_with_offset_8`: Copies a block of data from a calculated source to a destination and performs an indirect call.
- `copy_data_with_offset_9`: Copies data from a source address using an offset to a destination and executes a subroutine.
- `copy_data_with_offset_10`: Copies a variable number of words from a source address to a destination and branches to a function pointer.
- `copy_data_and_dispatch`: Copies a variable number of words from a source address to a destination address based on a byte value and then performs an indirect call.
- `copy_byte_with_offset_logic`: Copies a single byte or a sequence of bytes from a source location to a destination based on a bitmask check.
- `copy_variable_length_block`: Copies a block of data from a source to a destination based on a length and offset encoded within a control byte.
- `copy_memory_with_offset`: Copies a block of data from a source address to a destination address using a value derived from a byte offset.
- `copy_memory_with_offset_2`: Copies a block of data from a source address to a destination address using a calculated offset.
- `copy_memory_block_with_offset`: Copies a block of data from a source address to a destination address using a calculated offset.
- `write_repeated_values`: The routine reads a count and a step from a byte and a global table, then writes a decreasing value repeatedly into a destination buffer, using byte or word stores depending on alignment.
- `decode_rle_compressed_block`: The routine decodes a run-length encoded block pointed to by a0 into a destination buffer pointed to by a1, using a secondary pointer in a2 as an upper bound.
- `dispatch_table_call`: The routine checks a condition on a register value and, if true, selects an entry from a table of routine pointers using a masked index derived from another register and then calls the selected routine.
- `copy_struct_array_2`: The routine copies a sequence of 8-byte structures from a source pointer to a destination pointer, using two counters in D1 and D3 to control the number of iterations.
- `copy_backward_8byte_blocks`: The routine copies a series of 8-byte blocks from one memory area to another, moving the source and destination pointers backwards.
- `initialize_object_pointers`: The routine clears two fields in a structure pointed to by a0, stores a pointer to an internal field inside the structure, writes a constant to a short field and to another short field in the structure, then fills a table of sixty pointers inside the structure with addresses spaced by a fixed stride starting from an internal field.
- `toggle_and_shift_data`: Toggles a bit in a local variable and, if a certain condition is met, shifts a series of bytes backward in memory while inserting a new byte.
- `fetch_next_byte_from_circular_buffer`: The routine waits until a flag byte in the object structure is not a space character, then reads a byte from a small circular buffer pointed to by the object, advances the buffer index modulo 32, increments the flag, and returns the byte in the low part of the result.
- `decode_tile_color_effect`: The routine walks a decode table stored in a global variable and compares each entry against bytes in a structure pointed to by a0.
- `update_display_bounds`: Toggles a bit, increments a counter, and conditionally increments a value in a structure, while also performing a series of function calls and updating a global variable.
- `update_display_palette`: The routine reads a 16-bit value from the object structure, derives an index, and if it changed, writes a repeated byte pattern into several byte offsets of a block of memory starting from a base pointer plus a constant.
- `update_display_palette_2`: The routine updates a cached palette index derived from a stored value in the object structure and, when it changes, writes bytes to a set of offsets in a per-frame buffer using a small lookup table, then clears trailing bytes in the same buffer.
- `fill_tile_palette_data`: The routine updates a range of bytes in a table pointed to by a field in the object, using a 32-bit value from two fields in the object.
- `populate_palette_data`: Iterates through a bit-manipulated value to copy a series of bytes from a source table into a destination buffer.
- `copy_palette_and_tiles`: The routine copies a block of bytes from a global variable into a buffer pointed to by a register, stepping through the buffer with a fixed stride, then fills a second buffer with bytes taken from the global variable using an index derived from a byte in another structure, writing several bytes per iteration at fixed offsets within each entry.
- `copy_palette_entries`: The routine copies a series of bytes from a source table pointed to by a global variable, using an index table, into a destination buffer passed in a register, writing seven bytes at fixed offsets within each destination entry.
- `copy_sprite_frame_bytes`: The routine copies a sequence of bytes from a source table into a destination buffer, writing one byte at a time to several fixed offsets within each destination block.
- `clear_palette_entries`: The routine clears a block of memory pointed to by a pointer by writing a byte value to each byte and to an offset within each entry, then writes a different byte value to a set of spaced locations.
- `check_and_branch_on_timer`: The routine checks a flag stored in an object structure; if set, it reads a timer value, calls another routine, and conditionally calls it again when the timer modulo a constant is non-zero.
- `check_and_maybe_call_twice`: The routine checks a flag stored in an object structure; if the flag is set it reads a timer value, calls another routine, and if the timer value modulo a constant is non-zero it calls the same routine a second time.
- `set_high_bit_in_buffer`: The routine processes a buffer pointed to by a pointer in memory, setting the high bit of each byte in the buffer.
- `set_flag_bits_in_buffer`: The routine walks a table of offsets and pointers using a loop counter derived from a word value.
- `execute_callback_chain`: The routine reads a global variable and if it is non-zero it repeatedly calls a function pointer stored in that variable, stopping when the call returns zero.
- `execute_callback_chain_2`: The routine reads an integer from a global variable and, if it is non-zero, treats it as a pointer to a structure.
- `process_entity_list`: Iterates a linked list of entities, skipping those with an active timer and advancing a per-entity animation counter.
- `store_joystick_flag`: The routine stores a value derived from a global variable into a two-byte field at an offset from a pointer passed in a0.
- `update_sprite_position_and_visibility`: The routine updates a per-object animation frame index and a visibility flag, then computes a screen position from a table entry and the object’s base coordinates, clamps the result to the object’s bounding box, and writes the final coordinates back to the object structure.
- `reset_collision_state`: The routine clears a flag byte and a short timer in a structure, then calls several other routines passing derived offsets from two short fields.
- `set_display_list_and_wait_vblank`: The routine updates several hardware registers to set up a display list and then waits for a vertical blank condition.
- `set_copperlist_pointer`: The routine builds a copper list entry from input values and writes it to copper registers, then updates a pointer table with the new list address.
- `set_memory_flags_and_table`: The routine sets a flag byte in memory and a flag byte at an address one byte before a pointer, then writes a small table of four short values derived from a counter into memory starting at an offset from the pointer.
- `set_flag_and_fill_table`: The routine sets a flag byte at an offset before a pointer and fills a short table at a fixed offset from that pointer with decreasing values derived from a counter, writing four entries.
- `fill_short_table_descending`: The routine writes a descending sequence of three 16-bit values into a table pointed to by an address in a register plus a fixed offset.
- `shift_tile_row_data`: The routine moves a block of 16-bit tile entries between three tables in memory using offsets derived from two input values and a base pointer.
- `fill_and_clear_table_entries`: The routine writes a sentinel value to a series of table entries by repeatedly calling another routine and advancing a pointer returned by that call, then writes a computed value or zero to another series of entries using the same call-and-advance pattern, and finally writes the sentinel again to a further series of entries using the same pattern.
- `store_word_and_long_to_pointer`: The routine stores a 16-bit value from a register into the location pointed to by a pointer, then stores a 32-bit value from an unused register into the next four bytes after that pointer.
- `set_object_pointers`: The routine checks a flag byte in the object structure and, depending on its value, writes two pointer fields and a type identifier to a fixed offset in the object, then copies a value from another offset and stores it twice with a constant added to one copy.
- `process_sprite_dma_queue`: The routine walks a linked list of entries, updates their counters and, when a counter expires, sets a bit in a byte-mapped buffer.
- `build_linked_list_node`: The routine computes a ratio from two signed 16-bit inputs and, if non-zero, calls another routine and uses its 64-bit result together with values read from a global variable to fill a small structure in memory.
- `dispatch_indirect_call`: Checks if two registers are zero before performing an indirect call to a routine using an offset from a global variable.
- `process_coordinates`: Processes coordinate values from registers and determines which routine to call based on comparison results.
- `update_coordinate_list`: Performs arithmetic on registers d1 through d4, checks two calculated 16-bit values against specific thresholds, calls decrement_counter_with_wrap, and if the counter is non-zero, manipulates a linked list at a location derived from a0 to insert a new node containing the updated register values and a word from a2.
- `poll_bitplane_dma_and_copy`: The routine waits for a bitplane DMA sync flag in a global variable, then programs two custom chip registers for bitplane DMA, and if a table pointer is non-zero it clears the pointer and iterates over entries, writing a length and an offset to custom chip registers and waiting for the sync flag each iteration, updating a position register and a modulo register derived from a short value from the table.
- `decrement_counter_with_wrap`: The routine receives a pointer in a0 and accesses a short field at a fixed offset from it.
- `wait_for_dma_and_reset_blitter`: The routine spins until a global variable’s bit is clear, then writes to that global variable and to custom chip registers.
- `decrement_counter_and_schedule_event`: The routine checks a flag byte and a time comparison in a structure.
- `decrement_counter_and_schedule_event_2`: The routine checks a flag byte in the object and a time comparison, then calls another routine and updates a timer field by adding an offset to a limit field.
- `decrement_flag_and_schedule_event`: The routine checks a flag byte and a timer value in a structure, calls another routine, updates a timer field, then builds a message block in an output area with several fields and a command word, and finally decrements the flag byte.
- `check_and_schedule_event`: The routine checks a flag byte and a timer value against a limit stored in a structure.
- `swap_linked_list_entry`: The routine checks a vertical position from VPOSR against a value in the object and a global variable.
- `process_event_with_bounds_check`: Checks if an event's active area or or certain bounds-related values overlap with a specified or calculated range.
- `check_collision_bounds`: The routine checks that two short values lie within ranges defined by other registers and by two short values read from a structure pointed to by a pointer.
- `increment_counter_and_link_node`: The routine increments a byte at a fixed offset from a pointer in A0 and then calls another routine.
- `increment_bcd_counter`: The routine increments a byte at a fixed offset from a pointer in a0 and adds BCD-adjusted digits from a1 to a BCD counter stored at a fixed offset from a0.
- `increment_counter_and_link_list`: The routine increments a byte field in a structure pointed to by a0 and a short field in the same structure.
- `insert_node_into_list`: Updates a pointer in a linked list, increments a global counter, and appends a new node to a list managed by a pointer in a global variable.
- `manage_object_timer`: The routine updates a per-object countdown and bounds checks two 16-bit positions against a stored rectangle.
- `validate_and_dispatch_collision`: The routine checks a set of range conditions on several input values and two fields from a structure pointed to by a pointer.
- `process_bcd_score_time`: The routine adds four BCD values from RAM to four bytes in a score buffer and performs BCD adjustment on each.
- `update_display_position`: The routine updates a set of hardware registers with values derived from input parameters and a table pointed to by a pointer in memory.
- `decrement_counter_and_dispatch`: The routine reads a counter from a structure, decrements it and, if it reaches zero, increments a byte in a global variable, updates a linked list of pointers and increments a global counter.
- `process_collision_response`: The routine updates state in a table pointed to by A0 and A3 and branches through a function table.
- `spawn_effect_and_update_list`: The routine tests a collision mask derived from two coordinates and a table, then it either spawns a short-lived effect object by linking it into a global list and initializing its fields from the coordinates and registers, or it processes a timed effect by decrementing a counter and removing the effect from a linked list when the counter expires or the effect leaves a bounding box.
- `check_collision_bounds_2`: The routine checks whether two ranges defined by registers and a global variable overlap within limits stored in a structure pointed to by a pointer.
- `increment_counter_and_link_node_2`: The routine increments a byte at a fixed offset from a pointer in A0 and then calls another routine.
- `increment_bcd_counter_2`: The routine increments a byte in a global variable and adds BCD-adjusted values from a structure to four consecutive BCD bytes in another global variable.
- `increment_and_link_list`: The routine increments a byte field in the structure pointed to by a0 and a short counter in the same structure.
- `insert_node_into_list_2`: Performs the same logic as the previous routine, updating a linked list structure and incrementing a global counter or list pointer.
- `check_flag_bytes_and_recurse`: The routine checks four consecutive flag bytes in a structure and, if any flag is set, calls another routine and updates a pointer from its result.
- `calculate_buffer_offset`: Calculates a memory offset based on the product of three values and stores a pointer to a new memory region into a global variable.
- `link_collision_entry`: The routine checks a bounding box against two 16-bit values and, on hit, writes two integers and a routine pointer into a structure, links a global list node into a global variable, and returns a flag byte.
- `insert_node_to_list`: Checks if a value is within a range and either inserts a node into a linked list or clears the high bit of a byte in a structure.
- `dispatch_linked_node`: Checks if a value is within a range and either calls an indirect function from a table or updates a linked list and clears a bit in a byte.
- `update_timer_and_bounds`: Decrements a value in a structure, checks certain bounds or flags, and potentially decrements a global pointer or resets it to zero.
- `decrement_timer_counter`: The routine decrements a counter in memory and resets it when it reaches zero.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_cmp_bcc_rts`: Short code fragment that copies the memory at an offset from a0 to d3, then compares d3 with the memory at an offset from a3, then branches if the carry flag is clear, then returns.
- `frag_lea_move_movem_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies 6 to d5, then copies the memory at a1 (advancing a1) to d3, then loads the address of a location in the code into a2, then saves registers on the stack, then calls dispatch_indirect_call, then restores saved registers from the stack, then loops back while counting down d5, then returns.
- `update_flag_and_dispatch`: Updates a memory flag with a specific bit pattern, copies data from a global location to a buffer, and then calls another routine based on boundary conditions.
- `initialize_dma_operation`: Initializes DMA parameters for tile-based graphics operations by setting up control registers, calculating memory addresses through arithmetic operations, and configuring bit block transfer settings before initiating the data movement loop.
- `toggle_flag_and_branch`: Toggles a bit in a memory location using a register value, then branches to another routine based on conditional checks involving array elements and register values.
- `configure_dma_parameters`: Configures DMA transfer parameters by computing memory offsets using multiplication and addition operations, setting up source and destination pointers for bit block transfers, and managing the transfer size and loop counter for graphics rendering.
- `handle_tile_operations`: Manages tile-based operations by checking bit flags, updating counters and indices, performing arithmetic calculations, and modifying memory values in a loop based on conditional branches.
- `frag_ori_adda_subq_bne_movem_rts`: Short code fragment that merges 61440 into the memory at a5, then adds d5 to a5, then subtracts 1 from d3, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_lea_bra_13`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_movem_bra`: Short code fragment that loads the address of a location in the code into a1, then copies several registers to or from memory, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 2016 to the memory at an offset from a0, then calls store_value_and_set_backlink, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 19450 into an indexed entry from a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_movem_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies several registers to or from memory, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies 2016 to the memory at an offset from a0, then copies the memory at an offset from a3 to d1, then copies the memory at an offset from a3 to an indexed entry from a0, then calls frag_movem_move_moveq_bra_2, then jumps to another point in the code.
- `frag_ori_bchg_lea_bra`: Short code fragment that merges an address into the memory at an offset from a0, then flips bit d7 of d6, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_position_and_check_bounds`: Updates position values based on boundary checks and decrements a counter, then calls another routine with updated data.
- `frag_andi_bra`: Short code fragment that masks d2 with an address, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_cmp_bcc_rts_5`: Short code fragment that copies the memory at an offset from a0 to d3, then compares d3 with the memory at an offset from a3, then branches if the carry flag is clear, then returns.
- `frag_move_btst_bne_movem_beq_rts`: Short code fragment that copies the memory at an offset from a3 to d3, then copies the memory at an offset from a0 to d4, then tests bit d3 of d4, then branches if the last result was not zero, then copies several registers to or from memory, then copies a2 to the memory at a1, then branches if the last result was zero, then copies a1 to the memory just below a2 (moving a2 down), then returns.
- `validate_and_adjust_coordinates`: Checks if adjusted coordinates are within bounds and updates global variables with modified values, then performs coordinate adjustments and boundary checks before calling another routine.
- `frag_lea_move_bsr_clr`: Short code fragment that loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a3, then calls set_global_and_call_2, then clears the memory at an offset from a3 (2 times in a row), then copies 20 to the memory at an offset from a3, then loads the address of the memory at an offset from a3 into a3.
- `update_position_and_bound_check`: Updates position coordinates based on velocity and target values, performs boundary checks against a structure, and stores updated coordinates back to the input structure.
- `load_and_copy_coordinates`: Loads a memory address from a program counter relative location and stores it into a data structure through a pointer, then performs a blitter copy operation using another routine.
- `update_position_and_copy`: Updates position coordinates based on comparison with target values and performs blitter copy operations.
- `clear_bit_and_bcd_adjust`: Clears a bit in a word value and conditionally performs four binary coded decimal adjustments on consecutive bytes in memory.
- `setup_timer_and_link_node`: Initializes timer values, performs arithmetic operations on coordinates, and calls a timer function before branching to a linked list setup routine.
- `link_structure_nodes`: Links two structure nodes by updating pointers in a data structure, and sets up a doubly-linked list connection between them.
- `update_position_and_counter_2`: Updates position coordinates in a data structure based on velocity values, decrements a counter, and manages collision detection with screen boundaries while cycling a counter through values 0 to 31.
- `update_position_and_counter`: Updates position coordinates and a counter in a data structure, with the counter cycling through values 0 to 31 before resetting to 0.
- `check_collision_and_copy`: Checks collision boundaries using coordinates from a data structure, calculates screen position offsets, and configures blitter parameters for graphic copying based on the results.
- `set_up_linked_list_node`: The routine calls another routine and, if a condition is false, writes a pointer to a global variable into an output structure, links the pointed-to node back to the structure, stores the node’s value, and fills several short fields in the structure with sums of input registers and constant values.
- `link_list_node_init`: The routine calls another routine and, if a zero flag is set, it builds a small linked-list node in memory pointed to by a register.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_5`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_cmp_bcc_rts_2`: Short code fragment that copies the memory at an offset from a0 to d3, then compares d3 with the memory at an offset from a3, then branches if the carry flag is clear, then returns.
- `update_flying_state`: Updates the flying state by decrementing a counter, modifying position coordinates based on a table lookup, and handling boundary checks.
- `update_and_check_loop`: Updates memory pointers through arithmetic calculations and decrements a counter until it reaches zero, then returns.
- `frag_tst_bne_subq_move_addq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then subtracts 1 from the memory at a3, then branches if the last result was not zero, then copies 8 to the memory at an offset from a0, then adds 2 to a1, then jumps to another point in the code.
- `update_animation_state`: Decrements a counter in a structure and updates animation state based on the counter value.
- `frag_ori_bset_lea_bra`: Short code fragment that merges 19450 into the status register, then merges 0 into d6, then sets bit d2 of the memory at a2 (advancing a2), then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_cmp_bcc_rts_3`: Short code fragment that copies the memory at an offset from a0 to d3, then compares d3 with the memory at an offset from a3, then branches if the carry flag is clear, then returns.
- `frag_move_lea_bra`: Short code fragment that copies 24 to the memory at a3, then copies 65536 to the memory at an offset from a3, then loads the address of a location in the code into a1, then loads the address of a location in the code into a2, then jumps to another point in the code.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_7`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_cmp_bcc_rts_4`: Short code fragment that copies the memory at an offset from a0 to d3, then compares d3 with the memory at an offset from a3, then branches if the carry flag is clear, then returns.
- `update_scroll_position_clamp_bounds_2`: Updates a scroll position by reading target coordinates from a global variable at offset 11786, adding 160 to each, and incrementally moving toward them with clamping against boundary values stored in the structure pointed to by a3.
- `update_scroll_position_clamp_bounds`: Updates a scroll position by reading target coordinates from a global variable at offset 11786, adding 160 to each, and incrementally moving toward them by 512 or subtracting 1024 per tick on a countdown timer.
- `frag_cmp_ble_move_bge_bra`: Short code fragment that compares d3 with 16384, then branches if the comparison was less or equal, then copies 16384 to d3, then compares d4 with 49152, then branches if the comparison was greater or equal, then copies 49152 to d4, then jumps to another point in the code.
- `update_scroll_and_check_visibility`: Clamps scroll offsets at 16384, computes world pixel coordinates from tile offsets stored in a structure via a3, and clamps them against boundary values of 352 and 976.
- `frag_move_addi_lea_movem_bra`: Short code fragment that copies d1 to d3, then copies d2 to d4, then adds 352 to d3, then adds 976 to d4, then loads the address of a location in the code into a1, then copies several registers to or from memory, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_9`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_10`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_counter`: Decrements a global byte variable at offset 5 of a3, and if not zero, increments another global byte variable at offset 2 of a3.
- `process_state_transition`: Processes a state transition by masking and adjusting a byte value, updating a counter, and conditionally calling multiple routines based on the result.
- `update_state_machine`: Processes a state transition by masking and adjusting a byte value, updating a counter, and conditionally calling multiple routines based on the processed value.
- `frag_lea_bra_11`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_lea_bra_12`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_position_and_check_bounds_2`: Updates position coordinates based on velocity, handles boundary checks, and manages a counter that controls when certain operations are performed.
- `load_and_copy_word`: Loads an immediate byte value into a register and then copies a word from one location to another, without any conditional logic or additional operations.
- `call_other_routine`: The routine performs a single call to another routine and then returns.
- `update_table_entry`: The routine adds a value derived from a global variable and an input word to a short field in a structure pointed to by a pointer, then XORs the result with a constant.
- `insert_linked_node`: The routine checks a bounding box against two 16-bit values and, if the test succeeds, writes three values into a structure, stores a pointer to a global variable in the structure, and links the structure into a singly linked list kept in that global variable by swapping pointers.
- `double_table_entry`: The routine reads a short value from an object structure, uses it as an index into a global table and another global table, then doubles the indexed entry and adds the carry from doubling a 32-bit value, storing the result back into both tables.
- `call_other_routine_twice`: The routine calls another routine twice in succession and then returns.
- `shift_fill_table`: The routine writes 16 successive words from a register to a memory area pointed to by a pointer, shifting the register right by one bit each iteration.
- `decrement_counter_and_update_state`: The routine decrements a counter in a table and, when the counter reaches zero, updates a global variable with a sum, clears a flag, writes BCD-adjusted byte increments to four bytes in a structure, and calls another routine twice.
- `update_display_position_3`: Decrements a counter at offset 6 of a structure, and if the counter reaches zero, updates display position values and calls a timer function.
- `update_display_position_2`: The routine updates a global variable and two RAM locations with a byte derived from a table entry, then computes a screen position from registers and a table pointer and writes the result to several RAM locations.
- `store_value_and_set_backlink`: The routine reads a pointer and an integer from a structure pointed to by A3, writes the integer through the pointer, and if the integer is non-zero writes the pointer back into the word preceding the integer.
- `decrement_counter_with_clamp`: The routine clears a byte in a structure pointed to by a0, calls another routine, then reads a 16-bit value from an offset in a structure pointed to by a0, subtracts a constant from it, and writes the result back, clamping the value to zero if it would become negative.
- `check_bounds_and_dispatch`: The routine checks a set of range conditions on several registers and two fields from a structure pointed to by a pointer, then uses values from a table pointed to by another pointer to index into a jump table and call another routine.
- `update_palette_entry`: The routine updates a palette entry in a table pointed to by a pointer in memory.
- `update_display_list_and_wait`: The routine updates a small control block pointed to by a register, advances a byte counter and a word index in a table referenced through a pointer, and writes several computed values to hardware registers.
- `set_blitter_copy_parameters`: The routine computes a blitter modulo and a vertical start position from its inputs and a table base, writes those values together with source pointers to the blitter control registers, waits for the blitter to become idle, and then updates a linked list of blitter control words by adjusting a word in the list and the associated destination offset, storing the updated list head back to the table.
- `fill_palette_table`: The routine fills a table pointed to by an argument with a repeating pattern derived from a global variable.
- `wait_for_flag_and_init`: The routine spins until a bit in a global variable is cleared, writes several values to custom chip registers, sets the same global variable, and then calls another routine, conditionally calls it again with a result, and returns a combined value from two further calls.
- `adjust_two_word_values`: The routine takes a signed 16-bit value from D0 and a pointer in A4 to two consecutive words.
- `set_palette_entry_and_schedule_update`: The routine writes a nibble derived from a global variable into a table entry and then combines it with the existing value.
- `store_word_pair_to_table`: The routine writes four 16-bit values through a pointer in A1.
- `process_animation_frames`: The routine iterates over a byte stream of frame counts and a parallel counter, updating a short counter, handling wrap-around, and repeatedly writing a computed address and a set of values to a shared structure while polling a busy flag.
- `update_animation_frames`: The routine walks a byte mask and a 16-bit index table, repeatedly writes a pointer, a base value and a control word to a hardware register block, waiting for a busy flag to clear between writes, and advances frame counters and offsets for two animation structures.
- `initialize_flyer_physics_state`: The routine writes a large set of constant and computed values into a structure pointed to by a0, initializing fields that appear to hold positions, velocities, flags and a small 16-byte pattern, and it copies a byte from a global variable into several fields.
- `setup_blitter_copy_parameters`: The routine computes source and destination positions from its inputs, writes a set of blitter control words and source/destination pointers into a structure pointed to by a0, programs the blitter registers BLTAPTH and BLTCON0 and then fills several blitter move descriptors with calculated offsets and lengths.
- `empty_routine_7`: The routine contains no instructions and returns immediately.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies an address to d0, then calls process_message_word, then restores saved registers from the stack, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_lea_bset_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then sets bit 2 of the memory at a0, then branches if the last result was not zero, then copies an address to d0, then calls process_message_word, then restores saved registers from the stack, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies an address to d0, then calls process_message_word, then restores saved registers from the stack, then returns.
- `empty_routine_8`: The routine contains no instructions and returns immediately.
- `clear_flag_and_call`: The routine masks a global variable to clear a bit and set another bit, then conditionally calls another routine if the cleared bit was previously clear.
- `do_nothing`: The routine contains no instructions and returns immediately.
- `frag_movem_lea_bclr_bset_bne_move_bsr_r`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then clears bit 7 of the memory at a0, then sets bit 6 of the memory at a0, then branches if the last result was not zero, then copies an address to d0, then calls process_message_word, then restores saved registers from the stack, then returns.
- `set_flag_and_call`: The routine checks a flag byte in a structure and, if the flag is clear and a global variable is below a threshold, it writes a constant to a global variable, updates the global variable to a fixed value, and calls another routine.
- `set_global_and_call`: The routine checks a flag byte in a structure and a value in a register.
- `frag_movem_move_moveq_bra`: Short code fragment that saves registers on the stack, then copies 10020 to d0, then copies 150 to d1, then loads 96 into d2, then jumps to another point in the code.
- `set_timer_and_call`: The routine checks a flag byte in a structure and a value in a register.
- `set_timer_and_call_2`: The routine checks a flag byte in the structure pointed to by a0 and a value in d0.
- `set_timer_and_call_3`: The routine checks a flag byte in a structure and a global variable, then writes a constant to a global variable, updates the global variable to a fixed value, and calls another routine.
- `set_global_and_call_2`: The routine checks a flag in a structure pointed to by a pointer and a value in a register.
- `frag_movem_move_moveq_bra_2`: Short code fragment that saves registers on the stack, then copies 7209 to d0, then loads 30 into d1, then loads 33 into d2, then jumps to another point in the code.
- `frag_movem_move_moveq_bra_3`: Short code fragment that saves registers on the stack, then copies 9264 to d0, then loads 4 into d1, then loads 32 into d2, then jumps to another point in the code.
- `check_flag_and_trigger_callback`: The routine checks a flag byte in a structure and, if the flag is clear and a counter is below a threshold, it writes a constant to a global variable, updates the counter, and calls another routine.
- `check_and_trigger_flag`: The routine checks a flag byte in the structure pointed to by a0 and a value in d0.
- `check_and_set_flag`: The routine checks a flag byte in the structure pointed to by a0 and a value in d0.
- `decrement_global_counter`: The routine checks a global variable and, if it is non-zero, decrements it and tests whether the result is zero.
- `set_global_flag_2`: The routine sets a global variable to one and returns.
- `set_global_flag_from_object_byte`: The routine writes a constant byte value to a global variable and then conditionally clears it to zero based on the least significant bit of a byte located at an offset from a pointer argument.
- `copy_short_table_with_early_exit`: The routine copies a short table from a source structure into a global table, writing a second short field from the same source for each entry.
- `copy_short_table`: The routine copies a short table from a source structure into a global table, storing each source value and a companion value from a second source offset.
- `check_and_call_other_routine_2`: The routine checks a signed global variable and two other global variables.
- `reset_state_flags`: The routine clears several global variables to zero, sets one global variable to a constant, stores a value from a global variable into an entry of a table indexed by a masked global variable, and clears three additional global variables to zero.
- `fill_global_with_decrementing_short`: The routine repeatedly writes a signed 16-bit value to a global variable, decrementing it each iteration from -1 up to -4095, with the loop terminating when the value reaches -1.
- `process_message_word`: The routine saves a global word, extracts bytes from an input word and uses a nibble from the input to index a per-channel structure in RAM. If the channel is enabled it stores parts of the input word into the channel’s fields, updates a few flags and copies a value from a table indexed by the low bits of the input.
- `self_referential_init`: The routine writes a global variable to a RAM location, makes a global variable point to itself, and stores the address of another routine in a RAM location.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `jump_to_clear_dma_channel`: Jump stub: passes control straight on to clear_dma_channel.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `jump_to_set_flagged_global_from_regist`: Jump stub: passes control straight on to set_flagged_global_from_register.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `check_and_reset_flag`: The routine tests a signed global variable and, if negative, checks two other global variables for zero.
- `empty_stub_routine_2`: The routine contains no instructions and returns immediately.
- `decrement_and_wait_for_flag`: The routine checks a counter in the structure pointed to by a6.
- `process_script_state`: The routine updates a byte field in a structure using a value from a table indexed by a short field, then loops while the byte is below a threshold, calling another routine when a flag is clear.
- `frag_cmpi_beq_move_cmp_bne_bra`: Short code fragment that compares the memory at an offset from a0 with 129, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 255 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subi_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `update_object_position`: Reads a byte value from a structure, masks it with 127, stores it at another offset, calculates a memory address using a table, loads a value from that address, adds a base pointer to it, and stores the result at a specific offset in the structure.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_tst_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls decode_packet_header, then jumps to another point in the code.
- `update_object_position_2`: Loads a position value from a table using a byte from the input structure, adds a base address to it, and stores the result in the object's position field.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_script_state`: Updates a script-related state variable and performs conditional operations based on byte comparisons, then branches to another routine.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `update_sprite_data`: Processes sprite configuration data from a table, updating position and state information for multiple sprite elements based on values read from memory offsets.
- `load_object_pointers`: The routine reads a set of word entries from a table pointed to by a structure and, for each valid entry, stores the entry and computes a pointer by adding a base address to an offset taken from a second table, then clears associated fields.
- `reset_state_flag`: The routine calls another routine and then clears a word at an offset from a register, sets a global variable to a constant, and returns the value originally on the stack.
- `frag_move_bra_4`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `update_object_flags`: Updates object state flags based on input data and compares values, setting a direction flag based on comparison results before returning.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_subi_ori`: Short code fragment that subtracts 1194 from the memory at a6, then merges 178 into d0, then merges 196 into d0, then merges 210 into d0.
- `process_sound_script`: The routine processes a byte-code script stored in RAM and drives the Amiga audio hardware via AUD0LCH. It decodes opcodes from a table, updates several global variables and counters, and handles script flow control such as jumps, delays and termination.
- `execute_sound_script_opcode`: Parses and executes a command or value from a script buffer, modifying sound-related state or pointer offsets.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with an address, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then copies d0 to the memory at a4, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subi_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 255 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subi_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `load_and_store_word`: Loads a byte from offset 41 of a structure in a6, masks it with 127, shifts the result left by two bits, adds it to a pointer from offset 0 of the same structure, reads a long word from offset 1536 of the resulting address, adds a value from offset 0 of the structure to that long word, and stores the result in offset 48 of a global variable pointed to by a5.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `update_score`: Calculates a score value using data from two structures, stores it in a global variable, and updates a counter if a condition is false.
- `calculate_and_update_short_v2`: Loads a byte from offset 41 of a structure in a6, masks it with 255, shifts the result left by one bit, uses it as an index into a table at offset 875A, reads a word from that table entry, adds a word from offset 26 of the first structure, stores the result in offset 160 of a second structure, and conditionally stores it in offset 6 of another structure pointed to by a4.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `modify_sound_registers`: Extracts bits from two different offsets of a6, writes the results to offsets 92 and 93 of a5, writes a byte from offset 2b of a6 to offset 80 of a5, sets offset 81 of a5 to 1, and then either branches to another routine or clears offset 90 of a5 and branches to another routine based on a test of offset c0 of a5.
- `frag_move_asl_add_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 1, then adds the memory at an offset from a5 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then sign-extends d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at a4, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `decrement_sound_timer`: Checks a byte at offset 334 of a structure in a5; if it is not zero, it decrements the byte at offset 152 of the same structure, or resets it to 255 if it was already 255, and then calls execute_sound_script_opcode.
- `update_structure_via_table_lookup`: Copies a longword and a word from a structure into another structure, then calculates a new longword value by masking a byte from a structure, using it as an index into a table to fetch a value, adding a base address, and storing the result back into the first structure before branching to another routine.
- `frag_move_bra_13`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_andi_add_lsr_sub_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 65535, then adds d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at a4, then shifts d0 right by 1, then subtracts d0 from the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at a4, then copies 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a4, then jumps to another point in the code.
- `set_bits_and_update_counter`: Performs a series of bit OR operations on a word in register d0 with various constants, and returns the result; it also updates values in a structure pointed to by a5 based on conditions involving a counter and a flag.
- `decrement_timer_and_accumulate`: The routine checks a flag byte in a structure and, if set, adds a byte value to a short accumulator and optionally mirrors the sum to another structure.
- `update_wrap_around_counter`: The routine updates a 16-bit counter stored in a structure pointed to by a register, handling wrap-around using a signed offset field and a byte flag.
- `process_delayed_byte_value`: The routine works on a byte structure pointed to by a register.
- `decode_packet_header`: The routine decodes a 32-bit value passed in D0 and uses a byte from a global variable to select one of four sub-structures in a table.
- `reset_game_state`: The routine clears and initializes a block of state pointed to by A6, copies values from a table indexed by a field in that block, updates several global variables and a small table, and then zeroes a set of globals.
- `initialize_and_compare_bytes`: Saves registers a5-a6 to the stack, sets up pointers to tables at specific offsets, initializes a word in a structure pointed to by a5, copies bytes from offset 24 of a structure in a6 to offsets 25-27 of that same structure, compares bytes at offsets 25 and 24 of the structure in a6, and sets a byte at offset 28 of that structure based on the comparison result.
- `frag_move_clr_movem_rts`: Short code fragment that copies 0 to the memory at an offset from a6, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `load_address_table`: Stores four addresses from a table into offsets 4, 8, 12, and 16 of a structure in a0, then restores a1 from the stack and returns.
- `reset_game_state_flags`: The routine sets a global variable to one, clears another global variable, and clears a two-byte field via an uninitialized pointer.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `load_table_entry`: Sets a 16-bit word at offset 64 of a structure in a6 to one, uses a value in d0 to fetch a 32-bit longword from a table into offset 68 of a structure in a5, clears offset 132 of a5, and sets offset 102 of a5 to all ones.
- `populate_structure_fields`: Sets a 16-bit word at offset 64 of a structure in a6 to one, copies d0 to offset 100 of a structure in a5, copies a1 to offset 68 of a5, clears offset 132 of a5, and sets offset 102 of a5 to all ones.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bset_move_lea_movea_rts`: Short code fragment that sets bit 5 of d0, then copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `set_flagged_global_from_register`: The routine reads a register value and stores it ORed with a constant to a global variable.
- `reset_audio_channels_6`: The routine clears several global variables, sets a global variable to a constant, stores a value from a global variable into an entry of a table indexed by a masked global variable, and clears four additional global variables.
- `store_self_reference_in_ram`: The routine writes a global variable into a RAM location, then stores the address of that global variable back into the global variable itself, and finally stores the address of another routine into a RAM location.
- `frag_move_lea_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a fixed memory address, then copies the top of the stack to a6, then returns.
- `frag_movem_move_andi_beq_bsr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then calls check_and_reset_flag.
- `frag_jsr_movem_move_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `clear_color00_register`: The routine clears the color register by writing a sequence of values to a global variable, effectively resetting COLOR00.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_3`: Loads a word value from a global variable at offset 12 of the structure in a6, stores it to another global variable at offset 8 of the same structure, and then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_copper_and_wait`: The routine clears a global variable, fills a short table with a sequence of values and copies from another table, then builds a series of copper list entries with fixed words and a pointer, clears a block of memory, and enters a loop that waits for a global variable to change and checks a memory location before calling another routine repeatedly, returning a value from D1 when a flag in the global variable is clear.
- `empty_loop_wait`: The routine contains no executable instructions; it is an empty loop that waits for a global variable to equal a specific character and then loops forever.
- `fill_score_table`: The routine reads a block of bytes from a table, adds a running offset to each byte and stores the results as words into another table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `build_opcode_dispatch_table`: Fills a 256-entry longword table in memory starting at a3 with the address of a default handler by looping 256 times.
- `frag_move_bra_15`: Short code fragment that copies d0 to the memory just below a2 (moving a2 down), then jumps to another point in the code.
- `frag_move_bra_16`: Short code fragment that copies the memory just below a6 (moving a6 down) to the memory just below a2 (moving a2 down) (3 times in a row), then jumps to another point in the code.
- `decode_literal_copy_tokens`: Reads opcode bytes backward from a0 and dispatches through a jump table in a4 based on the low 2 bits.
- `frag_move_bra_17`: Short code fragment that copies 3073 to d3, then jumps to another point in the code.
- `frag_move_bra_18`: Short code fragment that copies 37889 to d3, then jumps to another point in the code.
- `frag_move_bra_19`: Short code fragment that copies 29697 to d3, then jumps to another point in the code.
- `decode_wide_literal_copies`: Sets a base offset in d3 to either 21505 or 13313 depending on which entry point is reached, then reads a count byte backward from a0 and a second byte to form a 16-bit source address masked to 13 bits.
- `frag_move_bra_20`: Short code fragment that copies 63 to d3, then jumps to another point in the code.
- `frag_move_bra_21`: Short code fragment that copies 126 to d3, then jumps to another point in the code.
- `frag_move_bra_22`: Short code fragment that copies 189 to d3, then jumps to another point in the code.
- `frag_move_bra_23`: Short code fragment that copies 252 to d3, then jumps to another point in the code.
- `frag_move_bra_24`: Short code fragment that copies 315 to d3, then jumps to another point in the code.
- `frag_move_bra_25`: Short code fragment that copies 378 to d3, then jumps to another point in the code.
- `frag_move_bra_26`: Short code fragment that copies 441 to d3, then jumps to another point in the code.
- `frag_move_bra_27`: Short code fragment that copies 504 to d3, then jumps to another point in the code.
- `frag_move_bra_28`: Short code fragment that copies 567 to d3, then jumps to another point in the code.
- `frag_move_bra_29`: Short code fragment that copies 630 to d3, then jumps to another point in the code.
- `frag_move_bra_30`: Short code fragment that copies 693 to d3, then jumps to another point in the code.
- `frag_move_bra_31`: Short code fragment that copies 756 to d3, then jumps to another point in the code.
- `decode_short_literal_copies`: Sets a base offset of 819 in d3, then reads one byte backward from a0.
- `decode_compressed_byte_stream`: Reads tokens from the backward-compressed stream at a0: when the first byte is nonzero it extracts a 6-bit repeat count and a 2-bit selector, reads a 4-byte value via four backward bytes rotated into d4, writes that value eight bytes below a2, adds a table-derived offset to an additional byte read from the stream, subtracts it from d4, and loops for the repeat count.
- `frag_move`: Short code fragment that copies the memory at a3 (advancing a3) to the memory at a4 (advancing a4) (4 times in a row), then does the same 4 steps again.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d3, then loops back while counting down d1, then jumps to another point in the code.
- `frag_move_2`: Short code fragment that copies the memory just below a3 (moving a3 down) to the memory just below a4 (moving a4 down) (4 times in a row), then does the same 4 steps again.
- `frag_dbra_movem_rts`: Short code fragment that loops back while counting down d3, then loops back while counting down d1, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_30`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.
