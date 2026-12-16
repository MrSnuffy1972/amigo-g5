# Game 5514 (Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05514). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4810421 top-level bytes in 22 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 47 raw-word lines |
| Functions named and described | pass, 80 of 80 named (0 author symbols), 80 of 80 described (26 by rule, 45 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 830 of 832 (99.76%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1574 of 1640 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2005044 |
| code | 6802 |
| data | 2798545 |
| padding | 30 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].adf:bootblock | 1 | 268 | 22 |
| Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].ipf#adf:bootblock | 1 | 268 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 285 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 70 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 58 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 243 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 189 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 38 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 2 |

## Cases handled

- Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]/Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]/Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: AmigaDOS; T1.0-79.1: Unformatted*)
- Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]/Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 755 of the 901 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 832 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 17 first-run image unit(s) in 1 version group(s); 2164 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]/Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523]/Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].adf:bootblock

- `set_vector_and_trap_zero`: Loads the address of a fixed memory location into a7, loads a PC-relative address into a0 and stores it at absolute address 128, then executes trap zero followed by an infinite branch-to-self loop.
- `frag_lea_move_movea_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then copies 0 to the status register, then loads the address of a location in the code into a0, then copies 1536 to a1, then copies 255 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_jump_loaded_code`: Calls an initialization routine, then writes constants 32767, 0, 16384, 32, 33296, and 32512 to word offsets 154, 384, 36, 150 (twice), and 158 of the structure in a6, and writes byte values 255 and 3 to offsets 768 and 4609 of the structure in a5.
- `frag_bset_btst_beq_move_dbra_bsr_bra`: Short code fragment that sets bit 1 of the memory at an offset from a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `pulse_status_bits_and_wait_blitter`: Calls a routine, sets then clears bits 3 and 7 of the status byte at a5, delays, then polls bit 5 of the byte at a5+4097 until clear and returns.
- `frag_bsr_bset_nop_bclr_move_dbra_rts`: Short code fragment that calls another routine, then sets bit 3 of the memory at an offset from a5, then pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then returns.
- `compute_track_boundary_offsets`: Calls another routine twice to obtain coordinate pairs, storing them at offsets 2 and 4 and offsets 6 and 8 of the structure in a4, then saves a pointer at offset 18.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `compare_input_and_update_flags`: Calls another routine to get a 16-bit value, clears bit 2 of the byte at offset 256 in a5 and conditionally sets it if bit 0 of the value is set, then compares the upper bits of the new value against the word at a4; if they differ it sets or clears bit 1 based on sign, enters a loop that calls another routine and delays 6000 iterations until the difference reaches zero.
- `frag_bset_neg_subq_bsr_move_dbra_rts`: Short code fragment that sets bit 1 of the memory at an offset from a5, then negates d1, then subtracts 1 from d1, then calls another routine, then copies 6000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_move_divu_swap_rts`: Short code fragment that copies d0 to d7, then divides d7 by 6144 (unsigned), then copies d7 to d6, then swaps the halves of d7, then returns.
- `frag_bclr_addq_move_btst_beq_bset_bra`: Short code fragment that clears bit 1 of the memory at an offset from a5, then adds 1 to the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then tests bit 0 of d0, then branches if the last result was zero, then sets bit 2 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `toggle_bit0_delay_poll_bit5`: Sets bit 0 of the byte at offset 256 in a5, clears it, sets it again, then delays for 2000 iterations using d0 as a counter, and finally polls bit 5 of the byte at offset 4097 in a5 in a loop until that bit is clear before returning.
- `decode_rle_track_data`: Decodes RLE-compressed track data by reading pairs of 16-bit words, masking each with bitmask 21845 (or 3071 for a special case), combining them into a single value via doubling and addition, then writing the result to a destination buffer.
- `process_rle_compressed_track_data`: Decodes RLE-compressed track data by reading pairs of 16-bit words, masking each with a bitmask in d2, combining them into a single value, and writing decoded words to a buffer via a3.
- `increment_frame_counter_dispatch`: Increments a 16-bit counter at offset 14 of the structure pointed to by a4, branches to another routine when it reaches 16, and otherwise checks if the counter modulo 4 is zero; when it is, pushes the word at offset 0 of the structure onto the stack, calls three subroutines, restores the saved value into d0, and calls a fourth subroutine before jumping to a shared exit path.
- `clear_counter_and_call_subroutines`: Clears a 16-bit field at offset 14 of the structure pointed to by a4, increments a counter at offset 16, and if that counter reaches 5 branches elsewhere.
- `frag_move_bra`: Short code fragment that copies 32767 to the memory at an offset from a6, then copies 3840 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.

### Super Cars (1990)(Gremlin)[compilation 16 Bit Hit Machine][1523].ipf#adf:bootblock

- `set_vector_and_trap_zero_2`: Loads the address of a fixed memory location into a7, loads a PC-relative address into a0 and stores it at absolute address 128, then executes trap zero followed by an infinite branch-to-self loop.
- `copy_block_and_jump_destination`: Loads the address of a fixed memory location into a7, clears the status register, loads a PC-relative source address into a0 and a fixed destination address 1536 into a1, sets d7 to 255 as a counter, copies 256 longwords from source to destination using post-increment addressing with dbra, then jumps unconditionally to absolute address 1536.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_jump_loaded_2`: Calls an initialization subroutine, sets word fields at offsets 154, 384, 36, 150 (written twice), and 158 in the structure pointed to by a6 to constants 32767, 0, 16384, 32 then 33296, and 32512 respectively, and writes byte values 255 and 3 at offsets 768 and 4609 of the structure in a5.
- `frag_bset_btst_beq_move_dbra_bsr_bra_2`: Short code fragment that sets bit 1 of the memory at an offset from a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts_2`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `pulse_status_bits_and_wait_blitter_2`: Calls a routine, sets then clears bits 3 and 7 of the status byte at a5, delays, then polls bit 5 of the byte at a5+4097 until clear and returns.
- `pulse_bits_and_delay_loop`: Calls another routine, sets bit 3 of the byte at offset 256 in a5, executes a no-op, sets bit 7 of the same byte, executes another no-op, clears bit 3, then delays for 40000 iterations using d0 as a counter before returning.
- `compute_track_boundary_offsets_2`: Calls another routine twice to obtain coordinate pairs, storing them at offsets 2 and 4 and offsets 6 and 8 of the structure in a4, then saves a pointer at offset 18.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_direction_flags`: Calls another routine, stores the returned 16-bit value into the word at a4, and sets or clears bit 2 of the flags byte at offset 256 from a5 based on bit 0 of the value.
- `frag_bset_neg_subq_bsr_move_dbra_rts_2`: Short code fragment that sets bit 1 of the memory at an offset from a5, then negates d1, then subtracts 1 from d1, then calls another routine, then copies 6000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_move_divu_swap_rts_2`: Short code fragment that copies d0 to d7, then divides d7 by 6144 (unsigned), then copies d7 to d6, then swaps the halves of d7, then returns.
- `increment_counter_set_direction_bits`: Clears bit 1 of the byte at offset 256 in a5, increments the word at offset 0 in a4 by one, clears bit 2 of the same status byte, loads the counter into d0 and tests bit 0; if bit 0 is clear it branches forward, otherwise it sets bit 2 of the status byte.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `toggle_bit0_delay_poll_bit5_2`: Sets bit 0 of the byte at offset 256 in a5, clears it, sets it again, then delays for 2000 iterations using d0 as a counter, and finally polls bit 5 of the byte at offset 4097 in a5 in a loop until that bit is clear before returning.
- `decode_rle_track_data_2`: Decodes RLE-compressed track data by waiting for a vertical blank signal, configuring display registers, reading pairs of 16-bit words from a source buffer in a4, masking each with a bitmask (21845 or 3071), combining them into a single pixel value, writing the result to a destination buffer at offset 64 in a4, and accumulating a checksum.
- `decode_rle_track_data_3`: Decodes RLE-compressed track data by reading pairs of 16-bit words from the source pointer in a1, masking each with a bitmask in d2 (default 3071 or a special-case mask), combining them into a single value, and writing results to the output buffer in a3.
- `process_rle_track_segment`: Increments a word counter at offset 14 of the structure pointed to by a4, branching out when it reaches 16 or when the lower two bits are nonzero; otherwise it saves the first word of the structure on the stack, calls three subroutines, restores the saved value into d0, and calls a fourth subroutine before jumping to the common exit path.
- `process_single_rle_word_pair`: Clears a 16-bit field at offset 14 of the structure in a4, increments a counter at offset 16, and branches forward if that counter reaches 5.
- `frag_move_bra_2`: Short code fragment that copies 32767 to the memory at an offset from a6, then copies 3840 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a1, then copies the memory at a3 to the memory at an offset from a6, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `frag_cmp_ble_ori_move_add_rts`: Short code fragment that compares d0 with a location in the code, then branches if the comparison was less or equal, then merges 0 into d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a3 to d0, then adds the memory at an offset from a3 to d0 (2 times in a row), then copies d0 to the memory at an offset from a1, then returns.
- `process_bitmask_counter_state`: Tests the signed word at offset 6 of the structure in a3; if positive, decrements it and stores a value from offset 0 ORed with 32768 into the structure at a6+96.
- `mask_and_clear_interrupts`: Reads a 16-bit value at offset 16 in a3; if nonzero and not all-ones, masks the custom interrupt request and enable registers with decimal 1920, writes the result to both, sets the audio control register from bits shifted right by seven, and returns the original value OR'd with decimal 117.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `frag_move_beq`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_context_fields_and_return`: Zeroes a 16-bit field at offset 10 of the structure pointed to by a1, then stores a word from the table in a3 into a global variable via a6 at offset 150, zeroes two words at offsets 6 and 8 of that same table entry, writes a zero byte at offset 17, and returns with whatever is in d0.
- `parse_token_stream_into_context_2`: Reads bytes from a token stream pointed to by a pointer at offset 2 of the structure in a4, interpreting negative values as characters offset by fifty-six and storing them at offset 18, then processes a second byte-counted loop using a pointer at offset 10.
- `parse_token_stream_into_context`: Reads bytes from the stream pointed to by a3, storing values below negative sixteen as characters offset by fifty-six at offset eighteen of the context structure in a4 and looping while the byte is at least two hundred.
- `dispatch_byte_opcode_handler`: Reads a byte from the stream pointed to by a3 (post-increment) into d0 and compares against thresholds.
- `test_flag_and_return`: Tests the byte at offset 35 of the structure pointed to by a4; if zero, it branches away.
- `test_second_flag_and_return`: Tests the byte at offset 48 of the structure pointed to by a4; if zero, it branches away.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_flag_and_call_routines`: Loops waiting for bits 0 or 1 of a global variable to become set, then tests bit 2: if clear it stores two large constants (an address and an address) into the same global in that order, otherwise in reversed order.
- `frag_bsr_move_andi_beq_bne`: Short code fragment that calls another routine (2 times in a row), then copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was zero, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_global_state_value`: Reads a global variable and compares it against the values 1, 4, 5, and 6; if the value matches any of these four constants the routine continues into additional logic, otherwise it returns immediately with the current contents of data register D0 unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `delay_and_dispatch_by_state`: Checks a global variable for equality with one, then busy-waits by decrementing a counter from 32768 down to zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `accumulate_scaled_subroutine_results`: Initializes a global variable through several assignments, then repeatedly calls another routine five times in sequence, each time adding the returned value from register D1 into an accumulator and then adding 32768 to it.
- `dispatch_fragment_screen_update`: A dispatch routine that unconditionally calls another routine four times in sequence, passing control through without performing any local data manipulation.
- `frag_move_bsr_rts`: Short code fragment that copies 35 to d0, then copies 160 to d1, then copies 138 to d2, then calls another routine, then returns.
- `compute_fragment_screen_position`: Uses an index in d0 to look up three bytes from a table at offset 41297, computes a screen coordinate by multiplying through constants 40 and 80 with offsets, bounds-checks the result against 335, then calls another routine four times to accumulate values into a global variable before returning.
- `frag_movea_clr_rts`: Short code fragment that copies a fixed memory address to a0, then clears the memory at an offset from a0, then returns.
- `dispatch_blt_command_record`: Reads a word from a global variable, masks it with three, and branches away if the result is not two.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `populate_blt_command_record`: Loads a global destination pointer into address register a0 and writes twelve values from separate global variables into consecutive longword and word fields at offsets 0 through 30 of the pointed-to 32-byte record, then increments the global destination pointer by 32.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_two_tables_with_incremented_values`: Reads a 32-bit base value from a global variable and fills two separate tables by storing the upper and lower 16-bit halves of that value at successive 8-byte entries, incrementing the base by 6336 for the first table (5 entries) and by 8800 for the second table (4 entries).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_global_flags_and_return`: Saves all registers, calls a routine through a pointer at offset 4 of a fixed address, then tests several global word variables for negative values and compares another against constants -1 and 6; if none of the conditions trigger, it reads a byte from offset 8 of that same fixed address and compares it to -1 before restoring registers and returning.
- `handle_vbl_joystick_input`: On the vertical-blank interrupt it reads CIAA_PRA for fire-button state, accumulates JOY0DAT mouse-port movement into a global with averaging and clamping, advances a frame counter modulo 24, and copies sprite data between two tables using an offset derived from that counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_mode_and_dispatch`: Reads a word from a global variable into d0, clears that global, then compares another global at offset 77a1c against 3 and branches if unsigned below.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addi_cmpi_beq_bne`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 11, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was not zero, then compares a fixed memory address with 11, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_bne`: Short code fragment that compares a fixed memory address with 6, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_and_index_table_entry`: Compares a global variable against several constants (10, 0, 300) in sequence.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_add_bpl_rts`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then adds d0 to d0, then copies an indexed entry from a0 to d2, then branches if the last result was not negative, then copies 15 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `extract_bitfield_data`: Loops calling another routine until the returned value has bits 0 and 1 not both set (not equal to 3), then stores the lower two bits into a global.
- `frag_move_add_cmpi_bcs_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to a fixed memory address, then compares a fixed memory address with an address, then branches if the carry flag is set, then calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_joy1_fire_button`: Reads the joystick port 1 data register, clears a local flag, and tests bits 1 and 9 for directional movement; if neither is set it shifts the value left by one, XORs it with the original to detect diagonal transitions, and re-tests those same two bits.
- `update_four_global_values`: Updates four consecutive global 32-bit variables by adding a large constant to each, then combining the result with a multiply-by-three and carry step before adding another constant.
