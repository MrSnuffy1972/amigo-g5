# Game 5513 (Super Cars (1990)(Gremlin)[1527]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05513). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9610894 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 28 raw-word lines |
| Functions named and described | pass, 73 of 73 named (0 author symbols), 73 of 73 described (20 by rule, 34 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 581 of 581 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1338 of 1338 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4001549 |
| code | 4782 |
| data | 5604563 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf:bootblock | 1 | 268 | 22 |
| Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf:bootblock | 1 | 268 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 463 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 327 | 16 |

## Cases handled

- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: Unformatted*)
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 416 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 164 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf:bootblock

- `set_stack_and_trap`: Loads the address 1280 into a7 as the stack pointer, loads a PC-relative address into a0 and stores it at absolute address 128, then executes a supervisor trap.
- `frag_lea_move_movea_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then copies 0 to the status register, then loads the address of a location in the code into a0, then copies 1536 to a1, then copies 255 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_jump_to_code`: Calls an initialization routine, then writes several fixed values into hardware registers via offsets from a6 (32767 at offset 154, zero at offset 384, 16384 at offset 36, two successive writes of 32 and 33304 to offset 150, and 32512 at offset 158) and via offsets from a5 (255 at offset 768 and 3 at offset 4609).
- `frag_bset_btst_beq_move_dbra_bsr_bra`: Short code fragment that sets bit 1 of the memory at an offset from a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `pulse_status_bits_and_wait_blitter`: Calls a routine, sets then clears bits 3 and 7 of the status byte at a5, delays, then polls bit 5 of the byte at a5+4097 until clear and returns.
- `frag_bsr_bset_nop_bclr_move_dbra_rts`: Short code fragment that calls another routine, then sets bit 3 of the memory at an offset from a5, then pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then returns.
- `compute_symmetric_track_bounds`: Calls a routine to store a pointer at offset 18 of the structure in a4, then calls another routine twice to obtain two pairs of 16-bit values stored at offsets 2/4 and 6/8.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_steering_input_flags`: Calls another routine to read a 16-bit input value into d0, copies it to d1, and clears bit 2 of the status byte at offset 256 from a5.
- `frag_bset_neg_subq_bsr_move_dbra_rts`: Short code fragment that sets bit 1 of the memory at an offset from a5, then negates d1, then subtracts 1 from d1, then calls another routine, then copies 6000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_move_divu_swap_rts`: Short code fragment that copies d0 to d7, then divides d7 by 6144 (unsigned), then copies d7 to d6, then swaps the halves of d7, then returns.
- `frag_bclr_addq_move_btst_beq_bset_bra`: Short code fragment that clears bit 1 of the memory at an offset from a5, then adds 1 to the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then tests bit 0 of d0, then branches if the last result was zero, then sets bit 2 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `toggle_led_wait_2000_then_poll_bit5`: Sets bit 0 of the byte at offset 256 in a5, clears it, sets it again, delays 2000 iterations, then waits until bit 5 of the word at offset 4097 in a5 is clear and returns.
- `decode_checkpoint_bitstream`: Clears two 16-bit counters at offsets 14 and 16 of the structure in a4, then waits for a hardware flag at offset 3328 of the structure in a5 to toggle.
- `process_race_checkpoint_sequence`: Iterates over a list of checkpoint entries using a counter in d7, masking each pair of 16-bit values with a bitmask in d2 and combining them into two computed keys.
- `increment_frame_counter_dispatch`: Increments a 16-bit frame counter at offset 14 of the structure pointed to by a4, branching to a separate routine when it reaches 16.
- `clear_counter_and_call_subroutines`: Clears a 16-bit word at offset 14 of the structure pointed to by a4, increments a counter at offset 16 of the same structure, and if that counter equals 5 branches away.
- `frag_move_bra`: Short code fragment that copies 32767 to the memory at an offset from a6, then copies 3840 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.

### Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf:bootblock

- `set_stack_and_trap_duplicate`: Identical to R1: loads address 1280 into a7 as the stack pointer, stores a PC-relative address into absolute location 128, executes a supervisor trap, then branches into an infinite loop.
- `copy_block_and_jump`: Sets the stack pointer to 1536 in a7 and clears the status register.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_jump_to_code_2`: Calls an initialization routine, then writes several fixed values into hardware registers via offsets from a6 (32767 at offset 154, zero at offset 384, 16384 at offset 36, two successive writes of 32 and 33304 to offset 150, and 32512 at offset 158) and via offsets from a5 (255 at offset 768 and 3 at offset 4609).
- `frag_bset_btst_beq_move_dbra_bsr_bra_2`: Short code fragment that sets bit 1 of the memory at an offset from a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts_2`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `pulse_status_bits_and_wait_blitter_2`: Calls a routine, sets then clears bits 3 and 7 of the status byte at a5, delays, then polls bit 5 of the byte at a5+4097 until clear and returns.
- `pulse_status_bits_and_delay`: Calls another routine, then sets bit 3 of the byte at offset 256 from a5, executes a nop, sets bit 7 of the same byte, executes another nop, and clears bit 3.
- `compute_symmetric_track_bounds_2`: Calls a routine to store a pointer at offset 18 of the structure in a4, then calls another routine twice to obtain two pairs of 16-bit values stored at offsets 2/4 and 6/8.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_steering_input_flags_duplicate`: Identical to R2: calls another routine for a 16-bit input value, manages bits 1 and 2 of the status byte at offset 256 from a5 based on bit 0 and the sign of the upper-bits difference with the previous value stored at a4.
- `frag_bset_neg_subq_bsr_move_dbra_rts_2`: Short code fragment that sets bit 1 of the memory at an offset from a5, then negates d1, then subtracts 1 from d1, then calls another routine, then copies 6000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_move_divu_swap_rts_2`: Short code fragment that copies d0 to d7, then divides d7 by 6144 (unsigned), then copies d7 to d6, then swaps the halves of d7, then returns.
- `increment_counter_set_direction`: Clears bit 1 of the status byte at offset 256 from a5, increments the word counter at a4 by one, then clears bit 2 of the same status byte.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `toggle_led_wait_2000_then_poll_bit5_2`: Sets bit 0 of the byte at offset 256 in a5, clears it, sets it again, delays 2000 iterations, then waits until bit 5 of the word at offset 4097 in a5 is clear and returns.
- `decode_checkpoint_bitstream_2`: Clears two 16-bit counters at offsets 14 and 16 of the structure in a4, then waits for a vertical-blank signal via bit 4 of the custom register at offset 3328 in a5.
- `decode_checkpoint_bitstream_3`: Decodes checkpoint bitstream data by masking pairs of 16-bit words with a bitmask, combining them into two values, and comparing each against stored targets in the structure pointed to by a4.
- `process_race_checkpoint_sequence_2`: Increments a 16-bit counter at offset 14 of the structure in a4, branching to a separate routine when it reaches 16.
- `advance_checkpoint_counter_conditionally`: Clears a 16-bit word at offset 14 of the structure in a4, increments the 16-bit counter at offset 16 by one, and branches to another routine if that counter reaches 5.
- `frag_move_bra_2`: Short code fragment that copies 32767 to the memory at an offset from a6, then copies 3840 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a1, then copies the memory at a3 to the memory at an offset from a6, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `frag_cmp_ble_move_add_rts`: Short code fragment that compares d0 with a location in the code, then branches if the comparison was less or equal, then copies a location in the code to d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a3 to d0, then adds the memory at an offset from a3 to d0 (2 times in a row), then copies d0 to the memory at an offset from a1, then returns.
- `decrement_countdown_and_load_word`: Decrements a 16-bit counter at offset 6 of the structure in a3; when it reaches zero, loads a word from offset 2 into a global variable at offset 150 with bit 15 set, then sets the counter to 32767 and loads another word from offset 4 into globals at offsets 154 and 156.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_counters_and_clear_flag`: Reads a 16-bit value from a global variable at PC-relative offset 310, decrements a second global at offset 312, then decrements a third global at offset 308; if the last result is non-negative it branches back to re-read the first value, otherwise it clears a byte at a global near PC-relative offset -1016 and branches away.
- `initialize_race_track_state`: Calls another routine to mask interrupt status bits, sets bit 1 of the CIAA PRA register, stores timing values at offsets 156 and 154 in the structure pointed to by a6, then uses a byte from D0 as an index into a table of word-sized offsets to compute four base addresses for track segments spaced 68 bytes apart.
- `clears_track_segment_state`: Clears a 16-bit word at offset 10 of the track segment structure pointed to by a1, then copies a 16-bit value from the table in a3 into a global variable at offset 150 of the data in a6 and zeroes a word at offset 6 of that table entry.
- `process_segment_event_stream`: Processes a segment event stream by decrementing a frame counter at offset 9, parsing command bytes (254 sets a parameter byte, 255 terminates the segment, 253 stores a signed value, values below negative 16 reload the frame counter, others write to a global table), and when the frame counter expires looks up a sprite pointer from a command byte via a lookup table.
- `process_object_command_byte`: Reads a command byte from the stream in a3 and dispatches on its value: low values select a sprite pointer via two lookup tables into offset 14 of the structure in a4; values below negative 64 store a masked nibble at offset 56; specific codes in the range negative 64 to negative 58 set or clear flags at offsets 31, 42, and 43 and copy operand bytes into fields at offsets 32 through 34, 44 through 47, and 66.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `advance_segment_timer_and_reload`: Checks that two flag bytes at offsets 48 and 51 in the structure pointed to by a4 are nonzero, then decrements a counter at offset 50; when it reaches zero, it decrements the byte at offset 51, reloads the counter from offset 49, adds two 16-bit values at offsets 52 and 54, and if the sum is negative relative to a word at offset 12 of a pointer stored at offset 26, it clears the byte at offset 51.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_initialization_subroutines`: Calls ten subroutines sequentially via bsr and jsr instructions, then copies a longword from global address a fixed address into global address a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_interrupt_and_copy_block`: Saves registers, checks bits 6 and 4 of the interrupt request register, acknowledging each by writing to the interrupt request clear register.
- `dispatch_function_table_by_global_values`: Saves all registers, loads a function table pointer from a global variable, and calls offset 4 of that table.
- `assemble_packed_word_and_advance_counter`: Pops three words from the stack, applies bit shifts and masks to combine them along with the existing value in d0 into a single 32-bit result stored in a global variable.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 999 to a fixed memory address, then returns.
- `merge_four_memory_blocks`: Stores the value 112 into a global variable and calls another routine twice.
- `frag_move_bsr_movea_rts`: Short code fragment that copies 113 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `combine_and_copy_display_buffers`: Loads a base pointer from a global variable and sets up five pointers offset by 8000, 16000, 24000, 32000, and 40000 bytes.
- `merge_six_memory_segments`: Stores the value 161 into a global variable and calls another routine twice.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies 162 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_bsr_movea_rts_3`: Short code fragment that copies 163 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `match_byte_against_global_and_dispatch`: Loads three table pointers into a0, a1, and a2, reads a longword from each of a2 and a1, and a byte from a0.
- `decompress_bitstream_data`: Searches a table for a specific magic marker and then performs a bit-shifting decompression loop on the subsequent data.
- `frag_subq_clr_add_bne_move_addx_dbra_rt`: Short code fragment that subtracts 1 from d1, then clears d2, then adds d0 to d0, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d0, then copies 255 to the condition codes, then adds d0 and the extend flag to d0, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
