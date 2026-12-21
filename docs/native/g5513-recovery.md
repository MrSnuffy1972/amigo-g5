# Game 5513 (Super Cars (1990)(Gremlin)[1527]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05513). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9637854 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 186 of 186 named (0 author symbols), 186 of 186 described (37 by rule, 105 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4768 of 4768 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6285 of 6285 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4004543 |
| code | 27766 |
| data | 5605539 |
| padding | 6 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf:bootblock | 1 | 268 | 22 |
| Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf:bootblock | 1 | 268 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 503 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5246 | 128 |

## Cases handled

- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: Unformatted*)
- Super Cars (1990)(Gremlin)[1527]/Super Cars (1990)(Gremlin)[1527](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 462 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4306 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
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
- `initialize_state_and_call_rng`: Stores a pointer to an interrupt-handling routine into a global variable, sets two 16-bit fields to 64 and 0, increments a counter at offset 5924, calls the random number generator update routine, then writes several values including a byte set to 255 and zeroes into structures pointed to by registers a0, a1, and a3.
- `update_rng_state`: Updates a global random number generator state by incrementing a counter at offset 8, summing it with values from offsets 0 and 4 of the state structure, storing the result back, then performing four rotate-extend operations on consecutive words of the state before restoring a0 and returning.
- `initialize_race_track_state`: Calls another routine to mask interrupt status bits, sets bit 1 of the CIAA PRA register, stores timing values at offsets 156 and 154 in the structure pointed to by a6, then uses a byte from D0 as an index into a table of word-sized offsets to compute four base addresses for track segments spaced 68 bytes apart.
- `clears_track_segment_state`: Clears a 16-bit word at offset 10 of the track segment structure pointed to by a1, then copies a 16-bit value from the table in a3 into a global variable at offset 150 of the data in a6 and zeroes a word at offset 6 of that table entry.
- `process_segment_event_stream`: Processes a segment event stream by decrementing a frame counter at offset 9, parsing command bytes (254 sets a parameter byte, 255 terminates the segment, 253 stores a signed value, values below negative 16 reload the frame counter, others write to a global table), and when the frame counter expires looks up a sprite pointer from a command byte via a lookup table.
- `process_object_command_byte`: Reads a command byte from the stream in a3 and dispatches on its value: low values select a sprite pointer via two lookup tables into offset 14 of the structure in a4; values below negative 64 store a masked nibble at offset 56; specific codes in the range negative 64 to negative 58 set or clear flags at offsets 31, 42, and 43 and copy operand bytes into fields at offsets 32 through 34, 44 through 47, and 66.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `advance_segment_timer_and_reload`: Checks that two flag bytes at offsets 48 and 51 in the structure pointed to by a4 are nonzero, then decrements a counter at offset 50; when it reaches zero, it decrements the byte at offset 51, reloads the counter from offset 49, adds two 16-bit values at offsets 52 and 54, and if the sum is negative relative to a word at offset 12 of a pointer stored at offset 26, it clears the byte at offset 51.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_racing_session_state`: Calls seven initialization subroutines and a system function, then copies two position values from global variables into working slots.
- `initialize_game_state_and_dispatch`: Clears two global state words, sets the COP1 jump register to a data address and installs an interrupt handler pointer, then calls a system function.
- `initialize_memory_and_tables`: Checks several global variables for specific values and conditionally computes an index in d0.
- `frag_move_bsr_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 5 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_bsr_move_btst_beq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address, then copies 5 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then tests bit 4 of d5, then branches if the last result was zero, then calls another routine, then returns.
- `populate_and_transform_table`: Fills a table with incrementing values and then performs a bitwise transformation on the data using a scaling factor.
- `frag_move_bsr_addi_cmpi_bne_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then compares a fixed memory address with 16, then branches if the last result was not zero, then returns.
- `frag_move_bsr_subi_cmpi_bne_rts`: Short code fragment that copies 15 to a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from a fixed memory address, then compares a fixed memory address with 65535, then branches if the last result was not zero, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `process_data_table_entries`: Selects a data table pointer based on a global state variable (values 1, 4, 5, or 6), then iterates through word entries until a negative value is found.
- `conditionally_call_data_routine`: Reads a global word variable and exits if negative, otherwise shifts it right by one and branches based on whether the result equals 15, 14, or is less than 2.
- `calculate_and_dispatch_values`: Checks a global flag bit and divides a counter by 100 to determine a range, branching into three paths based on whether the quotient is below 8, between 8 and 19, or above 19.
- `copy_memory_segments`: Reads four bytes at offsets 0, 32, 64, and 96 from a base table in a0 adjusted by d1, masks each to 8 bits, then advances the pointer by 128 plus an offset derived from d0 shifted left by 6.
- `copy_memory_block_data`: Sets up five register parameters with constants (4, 26, 26, 180, 36) and loads a global pointer into a0.
- `copy_memory_blocks`: Performs a nested loop to copy word-sized data between two memory regions using calculated offsets derived from negated indices multiplied by 40, with an inner loop copying five words per iteration across four rows spaced 8000 bytes apart, repeated over an outer row count.
- `apply_iterative_scaling`: Iterates through a table to transform bitwise data through a series of mathematical operations and bit shifts.
- `copy_structured_data_blocks`: Copies blocks of byte data from a source area to a destination using fixed offsets at 40-byte intervals in a loop of 5 iterations with pointers advancing by 8000 each time; when a global flag equals 5, it copies only 7 bytes per iteration instead of 8.
- `dispatch_state_dependent_subroutines`: Checks a global state variable; if equal to 1 it runs a delay loop of 8000 iterations then conditionally calls numerous subroutines based on the same state value and comparisons against other globals including thresholds of 176 and 120.
- `invert_memory_data`: Iterates through a table and performs a bitwise NOT on byte, word, and long values at each step.
- `map_data_to_graphics`: Reads byte values from a table at a fixed address, subtracts 64 to produce an index, computes a source offset by dividing by 16 and multiplying by 640 plus a remainder term, then copies pairs of bytes at 40-byte intervals across 5 rows into a destination buffer, looping over 4 entries.
- `copy_indexed_structures`: Iterates 18 times through three parallel tables to read index values, computes a source offset by shifting right 3 bits and dividing by 96 then multiplying by 40, and copies bytes at 40-byte intervals across 5 rows with pointers advancing by 8000 each iteration.
- `initialize_large_data_tables`: Clears a memory region of 8399 longwords to zero, then performs a nested loop over 41 outer and 39 inner iterations, reading byte indices from a table and copying bytes at 40-byte intervals across 2 rows into a destination buffer with complex pointer arithmetic between iterations.
- `calculate_address_offsets`: Initializes several global variables with base addresses plus fixed offsets of 1920, 4160, and 8406, sets word constants including 532 and 4042, then calls another routine five times adding its returned values to the initialized globals.
- `initialize_address_tables_2`: Sets several global variables to base addresses with offsets of 2240 and 5546, stores word constants including 3092 and 4042, then calls another routine five times adding its returned values to the previously initialized globals.
- `copy_structured_records`: Computes a source offset from a global value divided by 100 and multiplied by 20 (clamped to 20), then copies records of mixed byte, word, and longword fields in a loop of 19 iterations with pointers advancing by 40 bytes each time, repeated over 2 passes.
- `populate_offset_tables`: Sets several global variables to base addresses and constants including 2544 and 12820, then calls another routine five times in sequence, adding the returned value of 8000 to a running total and accumulating the other return value into a second global.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 152 to d2, then copies a fixed memory address to d7, then jumps to another point in the code.
- `draw_viewport_scene_fragments`: Calls the game-state update routine, then reads fragment metadata from a lookup table indexed by a global word to compute viewport boundaries and calls a drawing subroutine three times with different coordinate combinations.
- `frag_move_bsr_rts`: Short code fragment that copies 35 to d0, then copies 160 to d1, then copies 138 to d2, then calls another routine, then returns.
- `compute_viewport_geometry`: Reads a global coordinate value and exits if negative, otherwise clamps it to a maximum of 7 and applies bitwise operations to derive an index.
- `compute_fragment_viewport_geometry`: Reads fragment metadata bytes (width, height, tile indices) from a lookup table indexed by d0 times 4, computes viewport boundaries in globals at offsets 3156 through 315C by subtracting scaled width and half-height from the input coordinates d1 and d2 plus an offset of 16.
- `frag_movea_clr_rts`: Short code fragment that copies a fixed memory address to a0, then clears the memory at an offset from a0, then returns.
- `update_blt_parameters`: Checks a global variable against a range and, if valid, copies a sequence of eight values from a table into a global variable and increments the table pointer.
- `initialize_dynamic_tables`: Calculates and stores several values into global variables derived from two indexed globals, then repeatedly calls another routine while accumulating the returned values into two global variables.
- `initialize_conditional_tables`: Checks if a global variable is non-zero before calculating and storing values into several global variables and then repeatedly calls another routine while accumulating the returned values into two global variables.
- `frag_move_bsr_rts_2`: Short code fragment that copies 2544 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then copies 4081 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `iterate_object_structures_by_vpos`: Loops through a table of 48-byte structures starting at a global address, checking a mode flag and the VHPOSR vertical position register to gate processing.
- `compute_track_viewport_offsets`: Computes row and column offsets from coordinate values stored in global variables, clamping them against bounds of 271 and 175, then derives a base memory offset into a tile or map data area.
- `initialize_and_shuffle_table`: Initializes a short integer array with sequential values and performs a shuffle operation on the elements.
- `merge_bitmask_into_destination`: Performs nested loops to compute a combined bitmask by OR-ing five 32-bit values spaced 512 bytes apart from a source table, inverting it, and ANDing with destination entries before OR-ing source data into the destination buffer at calculated offsets.
- `process_eight_entry_offset_table`: Iterates over eight four-byte entries in a table, reading each as a signed value.
- `calculate_dynamic_offset_tables`: Computes base addresses and offsets from relative memory distances by adjusting boundary values against thresholds of 271 and 175, then populates multiple global pointer tables with results spaced at intervals of 6336 bytes.
- `populate_function_table`: Writes a series of function addresses and constant values into a table located at a global pointer and then increments that pointer.
- `calculate_nonlinear_values`: Computes two separate values using quadratic-like arithmetic based on global variables and stores them in different global locations.
- `update_periodic_display_state`: Increments a global frame counter masked to 16 values and branches based on the lower two bits or specific counter values.
- `initialize_memory_patterns`: Fills a memory area with a specific byte value, performs arithmetic on a value from a global variable to determine a count, and then fills a subsequent memory range with different byte values.
- `process_globals_with_subroutines`: Calls an initialization subroutine, then reads a global word at one address, adds 48 to it, stores the low byte into d2 with d1 set to 7, and calls two subroutines.
- `frag_move_bsr_rts_4`: Short code fragment that copies a fixed memory address to d0, then copies 16 to d4, then calls another routine, then returns.
- `frag_move_bsr_rts_5`: Short code fragment that copies a fixed memory address to d0, then copies 20 to d4, then calls another routine, then returns.
- `frag_move_bsr_rts_6`: Short code fragment that copies a fixed memory address to d0, then copies 24 to d4, then calls another routine, then returns.
- `frag_move_bsr_rts_7`: Short code fragment that copies a fixed memory address to d0, then copies 28 to d4, then calls another routine, then returns.
- `fill_buffer_and_copy_blocks`: Writes three bytes of value 35 into a buffer at a fixed address, then computes a count from an input register multiplied by 23 and fills additional bytes with value 7.
- `initialize_display_parameters`: Reads two global values, adds 30 to each, and passes them with fixed parameters to a setup routine twice.
- `frag_cmp_bcc_addi_rts`: Short code fragment that compares d2 with 53, then branches if the carry flag is clear, then adds 43 to d2, then returns, then adds 70 to d2, then returns.
- `copy_data_blocks_fixed_offsets`: Computes a source address from a global pointer plus offset 1024 and an index in d2, and a destination address from another global pointer plus offset 352 and the value in d1.
- `initialize_address_tables`: Fills two separate tables with 32-bit values derived from incrementing a base value by specific step sizes.
- `format_numeric_string_list`: Clears a buffer and iterates through a list of up to five string pointers, calling a formatting routine for each non-null entry or filling with spaces if null.
- `fill_buffer_and_transfer_blocks`: Writes three bytes of value 35 into a buffer at a fixed address, computes a fill count from register d5 multiplied by 23 shifted right by 8 then divided by 8, and fills with value 7.
- `transfer_large_byte_set`: Computes a destination address by multiplying d1 by 40, adding it to a global base pointer and the value in d0, and computes a source address from another global base using d3 masked with 31 and 224 shifted left by 3.
- `apply_bitwise_not_or_loop`: Computes a destination address from a global pointer using d1 multiplied by 312 plus 192 and the value in d0, and a source address from another global base using d3 masked with 31 and 224 shifted left by 3.
- `iterate_twelve_entries_compare_and_copy`: Loops twelve times over an index, reading a long value from a global table indexed by four times the counter.
- `check_conditional_tables`: Iterates four times through a table checking for the value 256 at each entry, calling a handler routine when found.
- `loop_call_with_incrementing_counter`: Loads two table base addresses into a4 and a5, doubles the word in d7 to index into both tables, reading a word from each into d4 and d5.
- `clear_buffer_and_process_table_entries`: Clears 1680 bytes at a global pointer address by writing zeros in a loop.
- `copy_mapped_input_characters`: Reads bytes from a global buffer indexed by d1 multiplied by 80, passes each byte through a subroutine that maps it to a different value, and writes non-negative-one results into the output buffer in a2.
- `map_input_character`: Translates an input byte into a different character set or value based on several conditional checks and arithmetic offsets.
- `check_bitmask_and_call_copy_routine`: Tests bit 8 of a global word; if set, it loops nine times computing an offset from the counter shifted left by 3 plus 16, and calls a copy subroutine with d0 set to 83 each time.
- `handle_keyboard_interrupt`: Reads the CIAA interrupt control register and tests bit 3.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `handle_interrupt_and_update_table`: An interrupt handler that saves registers, checks bits 6 and 4 of the INTREQR register and clears them via INTREQ. If bit 4 was set it calls a subroutine, then adds a global counter to another global; when their sum is divisible by 16 it resets the counter and copies 15 words from a source table at a computed offset into a destination area spaced two bytes apart, then restores registers and returns from exception.
- `dispatch_function_table_entries`: Saves all registers, calls a function at offset 4 of a global dispatch table, then checks a global counter: if it equals 999 it sets another global to negative one and calls the function at offset 14; otherwise it copies the counter value into that other global and calls the function at offset 0.
- `process_input_and_update_position`: Handles vertical blank and raster interrupts, processes joystick input with acceleration based on button presses, reads mouse movement for smoothing, applies bounds checking to horizontal and vertical position variables, and updates a display list or sprite coordinate structure with the final position values.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 999 to a fixed memory address, then returns.
- `initialize_game_state_tables`: Branches on a global state variable: for one value it copies word data from source tables into structured entries, populates multiple records with zeroed fields, reads configuration values by index, and calls helper routines; for other values it swaps or resets position-related globals and reinitializes counters and flags.
- `compute_transformed_value_pairs`: Loops over pairs of words read from two source tables, calling a transform routine four times per pair with sign variations (negating d1 and/or d2) across different destination table pointers.
- `compute_two_transformed_values`: Multiplies the negated value in d1 by a word at pointer a0 indexed by d3, and the value in d2 by a word at pointer a1 indexed by d3, sums the two 32-bit products, shifts right by 8, and stores the result as a word at pointer a2 indexed by d0.
- `frag_move_bsr_movea_rts`: Short code fragment that copies 96 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `merge_four_bitmapped_planes`: Sets a global resource identifier to 112, calls a decompression routine on a buffer offset by 1024 bytes, then loops 256 times bitwise-ORing four longwords from planes spaced 1024 bytes apart within a global buffer and storing the result into the first plane.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies 113 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `or_combine_and_copy_longs`: Loops 2000 times, ORing five longwords from offsets 8000, 16000, 24000, 32000, and 40192 of a global buffer into a single longword stored at the base of that buffer.
- `merge_five_bitmapped_planes`: Sets a global resource identifier to 161, calls a decompression routine on a buffer offset by 552 bytes, then loops 137 times bitwise-ORing five longwords from planes spaced 552 bytes apart within a global buffer and storing the result into the first plane.
- `frag_move_bsr_movea_rts_3`: Short code fragment that copies 162 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_bsr_movea_rts_4`: Short code fragment that copies 163 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `decompress_and_initialize_resources`: Sets a global resource identifier to a value derived from a global plus 208, calls decompression, then two additional subroutines.
- `copy_string_table_after_signature`: Sets a global resource identifier to 120, calls decompression, then scans the output for the four-byte signature S-T-T-X. After finding it, copies 472 null-terminated strings from after the signature into a destination table, storing a pointer for each string.
- `copy_block_after_signature`: Sets a global resource identifier to 121, calls decompression, then scans the output for the four-byte signature S-T-T-X. After finding it, copies 7359 bytes from after the signature into a separate destination buffer.
- `decompress_four_resource_chunks`: Sequentially sets a global resource identifier to 240, 241, 242, and 245, calling a decompression routine each time with the corresponding destination pointer from a different global address.
- `frag_move_bsr_movea_rts_5`: Short code fragment that copies 243 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_bsr_movea_rts_6`: Short code fragment that copies 244 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `initialize_pointer_and_copy_entry`: Copies a global index to another global, calls a decompression routine and another subroutine, then reads a word from a fixed table indexed by the doubled global value and stores it at a fixed address.
- `merge_large_bitmapped_planes`: Sets a global resource identifier to 17, calls a decompression routine on a buffer offset by 8400 bytes, then loops 2099 times bitwise-ORing five longwords from planes spaced 8400 bytes apart within a global buffer and storing the result into the first plane.
- `frag_move_bsr_movea_rts_7`: Short code fragment that copies 16 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_bsr_rts_8`: Short code fragment that copies a fixed memory address to the stack, then copies a fixed memory address to a fixed memory address, then copies 32 to a fixed memory address, then calls another routine, then copies the top of the stack to a fixed memory address, then returns.
- `frag_move_bsr_rts_9`: Short code fragment that copies a fixed memory address to the stack, then copies a fixed memory address to a fixed memory address, then copies 33 to a fixed memory address, then calls another routine, then copies the top of the stack to a fixed memory address, then returns.
- `check_color_and_increment_register`: Reads a byte from a table and compares it against negative one; if equal, disables interrupts by writing 32767 to the INTENA register, increments a value loaded from another table, and writes it to the COLOR00 hardware register.
- `decompress_bitstream_data`: Searches a table for a specific magic marker and then performs a bit-shifting decompression loop on the subsequent data.
- `frag_subq_clr_add_bne_move_addx_dbra_rt`: Short code fragment that subtracts 1 from d1, then clears d2, then adds d0 to d0, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d0, then copies 255 to the condition codes, then adds d0 and the extend flag to d0, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_movea_move_lsl_adda_dbra_rts`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then shifts d0 left by 6, then adds d0 to a0, then copies an address to a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `process_input_flags_dispatch`: Reads and clears a 16-bit input-flags word, then dispatches based on a game-state variable: if state is greater than 3 and bit 0 of the flags is set, it stores 999 into a timer variable; if state equals 2 and bit 1 is set, it toggles a flag byte and conditionally clears it.
- `clamp_table_word_differences`: Loops over 19 pairs of words in two adjacent tables indexed by d7.
- `format_and_manage_display_state`: Converts a global value to decimal digits by repeated division by 10, formats them into a buffer of ASCII characters, then sorts entries in a table of five records by comparing byte sequences and shifting records.
- `update_state_with_range_check`: Checks a global variable and exits if negative, then calls another routine in a loop until a counter reaches 48.
- `process_bitfield_table_entries`: Reads a signed word from a table indexed by a global variable and exits if negative after storing 15 to a global.
- `calculate_scaled_position_value`: Reads two global indices to fetch a base address and an offset, combining them with multiplication by 25000 and division by 50.
- `update_physics_state_parameters`: Updates multiple global variables using fixed-point arithmetic, bitwise masking, and conditional scaling based on a state value.
- `process_state_machine_values`: Branches on a state variable: if -1, fills a table with sequential values starting at 194 until reaching 200; if 1, writes constants 192 and 193 to the table and sets state to 2; if 2, resets state to 0.
- `scale_integer_values`: Loops 11 times, reading a 32-bit value from a source table and calling another routine to obtain a secondary result.
- `map_input_range`: returns a transformed value based on three different numeric ranges provided in a register.
- `frag_cmp_bcc_add_addi_rts_subi`: Short code fragment that compares d0 with 192, then branches if the carry flag is clear, then adds d0 to d0, then adds 1 to d0, then adds 88 to d0, then returns, then subtracts 192 from d0, then adds 8 to d0, then returns.
- `iterate_and_process_strings`: Loads a count from a global variable and loops that many times, reading words from a table and calling two subroutines for each iteration.
- `parse_formatted_string_entries`: Clears four longwords at fixed offsets (0, 2240, 4480, 6720) within each of 479 records in a global structure, then iterates through a null-terminated string from a global pointer.
- `expand_formatted_string`: Iterates through a null-terminated source string pointed to by an entry in a table indexed via d0, copying characters to the destination buffer in a1.
- `format_numeric_string`: clears a memory area, processes a list of values to increment bytes, and converts a resulting value into a six-character ASCII string.
- `frag_movea_subi_lsl_move_beq_bra_rts`: Short code fragment that copies a fixed memory address to a0, then subtracts 1 from d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then copies d0 to the memory at a1 (advancing a1), then jumps to another point in the code, then returns.
- `iterate_table_elements`: Iterates through a table of structures, comparing specific word values against constants and incrementing a global counter if certain conditions are met.
- `adjust_accumulator_by_threshold`: Tests a global word and branches based on its value.
- `extract_bitfield_data`: Loops until a specific bit pattern is found in a value, then extracts and stores masked bitfields into global variables.
- `advance_game_state_timers`: Accumulates a global longword timer and checks it against a threshold of an address, calling another routine on overflow.
- `update_entity_physics`: Updates the position and velocity of an entity by applying scaled values from a lookup table and performing distance-based collision checks.
- `check_collision_and_trigger_event`: Iterates through a table of coordinates to check if the distance between a moving object and a target point is within a specific threshold.
- `update_entity_coordinates_and_collision`: Iterates through a table of eight entities, advancing their state counters and updating their positions using velocity deltas.
- `read_joystick_input`: Reads the JOY1DAT register at a fixed address and CIAA_PRA at a fixed address to sample joystick direction bits and fire button state.
- `update_coordinates`: Calculates a scaled value from a table entry and adds the result to two consecutive memory locations.
- `calculate_indexed_byte`: Computes a memory offset from two 16-bit fields at offsets 2 and 6 of the structure in a6 using masking and multiplication, then reads a byte from a global table at that computed address.
- `update_obfuscated_values`: Updates four consecutive 32-bit global variables starting at offset a fixed address by adding large constant values and propagating carry bits between them using addx.
