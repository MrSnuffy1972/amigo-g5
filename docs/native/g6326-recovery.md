# Game 6326 (Lords of Chaos (1991)(Blade)(M3)[m baddump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06326). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (916736 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 112 of 112 named (0 author symbols), 112 of 112 described (33 by rule, 66 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 420 of 420 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2216 of 2216 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6411 |
| code | 8792 |
| data | 870405 |
| padding | 408 |
| unused | 30720 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lords of Chaos (1991)(Blade)(M3)[m baddump].adf:bootblock | 1 | 157 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 98 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1821 | 83 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 60 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 2 |

## Cases handled

- Lords of Chaos (1991)(Blade)(M3)[m baddump]/Lords of Chaos (1991)(Blade)(M3)[m baddump].adf: custom-format (non-DOS) disk, 1698 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 354 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lords of Chaos (1991)(Blade)(M3)[m baddump]/Lords of Chaos (1991)(Blade)(M3)[m baddump].adf: blocks 414-424 (bytes 211968-217600) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.88)
- Lords of Chaos (1991)(Blade)(M3)[m baddump]/Lords of Chaos (1991)(Blade)(M3)[m baddump].adf: blocks 1112-1112 (bytes 569344-569856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.20)
- Lords of Chaos (1991)(Blade)(M3)[m baddump]/Lords of Chaos (1991)(Blade)(M3)[m baddump].adf: blocks 1167-1759 (bytes 597504-901120) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.82)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 336 bytes, added as run-time units
- 2 packed track region(s), 559616 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lords of Chaos (1991)(Blade)(M3)[m baddump].adf:bootblock

- `initialize_system`: Allocates memory, initializes system structures, sets up interrupt vectors, and configures hardware registers for DMA and interrupts before calling several initialization routines.
- `store_vectors_and_copy_table`: Stores three pointer values into a fixed low-memory slot, calling a routine after each, then copies a table of words to a fixed buffer.
- `frag_lea_movea_move_dbra_jmp_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a5 to a2, then copies 2431 to d0, then copies the memory at a2 (advancing a2) to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code, then copies 3840 to a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `write_fat_marker_by_flag`: Writes one of two four-character text markers, FAT0 or FAT1, into a memory location, choosing FAT1 when a flag bit of a global value is set.
- `frag_movem_movea_lea_move_moveq`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a2, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address (2 times in a row), then copies a7 to a1, then loads 0 into d0, then loads 0 into d1.
- `frag_movea_move_movem_swap_rts`: Short code fragment that copies a1 to a7, then copies a0 to a fixed memory address, then copies a2 to a fixed memory address, then restores saved registers from the stack, then swaps the halves of d0, then copies 17232 to d0, then swaps the halves of d0, then copies d0 to the memory at an offset from a5, then returns.
- `detect_refresh_rate_hz`: Resets the CIA-A and CIA-B port and timer registers, then reads a counter from two timer bytes and returns 50 or 60 depending on whether it is below a threshold.
- `wait_until_status_byte_clear`: Loops reading a status byte at a fixed offset from a base register until its top bit is clear, then returns minus one.
- `populate_data_structure`: Clears 171 bytes starting at a5, writes two four-character constants to offset 12, calls another routine twice to fill offsets 16 and 20, then enters a loop that writes a four-character constant and two values into a table for up to seven iterations.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (movea.l, movea.l) and then falls through into the code that follows, with no return of its own.
- `validate_pointer_chain`: Tests a pointer chain for null termination and specific bit conditions, advancing through the chain until either condition is met or the end is reached.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_negx_rts`: Short code fragment that negates d1 with the extend flag, then returns.
- `initialize_structure_array`: Initializes an array of structures by copying a value to multiple locations with incrementing offsets, setting specific word values at each location.
- `process_joystick_input`: Processes joystick input data from hardware registers, uses bit masking and lookup table indexing to store byte values, and clears a specific bit based on fire button status.
- `frag_moveq_lea_tst_beq_bclr_bra`: Short code fragment that loads 0 into d1, then loads 255 into d0, then loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then clears bit 2 of d0, then jumps to another point in the code.
- `frag_tst_beq_bclr_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then clears bit 3 of d0, then tests the memory at an offset from a0, then branches if the last result was zero, then clears bit 0 of d0, then jumps to another point in the code.
- `frag_tst_beq_bclr_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then clears bit 1 of d0, then tests the memory at an offset from a0, then branches if the last result was zero, then clears bit 4 of d0, then copies d0 to a fixed memory address, then returns.
- `handle_cia_interrupt_request`: Reads the CIA-A interrupt control register at offset 3328 of a structure, stores it globally, acknowledges interrupt request bit 3 by writing 8 to INTREQ, then conditionally clears bit 6 and calls another routine if bit 3 was set, updates flags in the structure, and returns via RTE.
- `update_input_state`: Reads an input state byte, modifies it through bitwise operations, stores the result in a global variable, and conditionally updates a global array based on the sign of the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_scale_words`: Copies 16 words from one memory location to another, scaling each value by two before storing it in the destination array.
- `advance_animation_frame`: Manages animation frame progression by decrementing a countdown timer, resetting it when zero, incrementing a frame index with wraparound, and loading word values from a table.
- `handle_vblank_interrupt`: Clears bit 2 of the interrupt-request register to acknowledge a vertical blank, saves all registers, and tests a global byte flag.
- `read_mouse_and_accumulate_delta`: Reads the JOY0DAT register to compute horizontal and vertical mouse deltas from the previous reading, accumulating them into two global word variables with sign-aware wrapping.
- `reset_state_flags`: Checks pairs of global bytes and their associated flags, clearing the data bytes and updating the flags when the corresponding flag is zero.
- `update_by_flags`: Saves all registers, reads two global word variables to decide which routines to call.
- `advance_and_accumulate`: Advances a global pointer by two bytes with wraparound behavior, then adds low bytes from two words to consecutive memory locations pointed to by the updated pointer.
- `update_state_machine`: Manages multiple state machines through nested loops, decrementing counters and updating values in arrays based on conditional checks and bit operations.
- `frag_movem_move_mulu_add_movea_adda_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d2, then multiplies d2 by d0 (unsigned), then adds d1 to d2, then copies a fixed memory address to a3, then adds d2 to a3, then restores saved registers from the stack, then returns.
- `scan_unit_targets`: Scans unit structures for valid targets based on status flags and position thresholds, storing pointers to qualifying units in a global array.
- `process_unit_actions`: Processes unit actions by checking status flags and comparing values against thresholds, updating counters and pointers based on conditional logic.
- `initialize_and_compare_3`: Initializes two long registers to zero, loads a pointer from a global table, compares the value at that pointer with zero, and branches if equal.
- `initialize_and_compare_2`: Initializes two long registers to zero, loads a pointer from a global table, compares the value at that pointer with zero, and branches if equal.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at an offset from a6 with 65534, then branches if the last result was zero, then jumps to another point in the code.
- `conditional_data_processing`: Compares a word value with 250, branches if greater or equal, saves registers d5/a3, reads a word from a6, calls another routine, compares a byte from a4 with d4, and updates d4 based on the comparison result.
- `frag_tst_beq_cmpi_bge_movea_blt_bra`: Short code fragment that tests d7, then branches if the last result was zero, then compares d7 with 250, then branches if the comparison was greater or equal, then copies an address to a0, then compares d7 with 175, then branches if the comparison was less, then copies a fixed memory address to a0, then jumps to another point in the code.
- `update_game_state`: Updates global game state variables based on input conditions and performs conditional operations including memory copying and flag setting.
- `frag_adda_move_subi_cmp_ble_jmp`: Short code fragment that adds 3728 to a1, then copies the top of the stack to d2, then copies a fixed memory address to a fixed memory address, then copies a fixed memory address to d2, then subtracts 7 from d2, then compares d2 with a fixed memory address, then branches if the comparison was less or equal, then adds d2 to a3, then jumps to another point in the code.
- `update_unit_counter`: Increments a global counter and updates a unit pointer based on conditional comparisons, then processes unit actions and returns.
- `validate_and_set_flag`: Tests global word variables for specific conditions and sets a global flag based on comparison results.
- `check_and_set_global_flag`: Clears a global word variable, then compares another global word against the value -2; if equal it copies four words from two source globals into destination globals and calls a subroutine.
- `compare_and_update`: Compares word values between two memory regions, calls another routine when differences are found, and decrements a global counter before returning.
- `frag_move_jsr_subi_movem_rts`: Short code fragment that copies 2 to a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_movea_adda_move_jmp`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then adds 128 to a1, then copies 184 to d1, then jumps to another point in the code.
- `clear_table_entries`: Saves registers on the stack, loads a base pointer from a global variable, adds offset 10368 to it, then clears 134 longwords at offsets 40, 44, 80, 84, 120, 124, and 0 in a loop.
- `copy_row_data_4_words`: Copies four 16-bit words from a source pointer to a destination pointer at offsets 0, 40, 80, and 120 bytes, then advances the destination pointer by 160 bytes.
- `clear_collision_fields`: Clears specific memory fields in a data structure through a loop, then updates global variables and performs conditional checks based on their values.
- `frag_cmpi_blt_bgt_subi_lsr_bra`: Short code fragment that compares d0 with 132, then branches if the comparison was less, then compares d0 with 139, then branches if the comparison was greater, then subtracts 130 from d0, then shifts d0 right by 1, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_subi_bra`: Short code fragment that compares d0 with 141, then branches if the comparison was less, then compares d0 with 144, then branches if the comparison was greater, then subtracts 140 from d0, then jumps to another point in the code.
- `validate_and_update_state`: Checks if a value is within a specific range and updates global variables accordingly, then calls two subroutines with different parameters.
- `process_game_state`: Compares a value with 250 and branches if less, then reads from multiple memory locations to control execution flow and call other routines based on conditional checks.
- `frag_cmpi_blt_btst_beq_clr_movea_adda_j`: Short code fragment that compares the memory at a4 with 250, then branches if the comparison was less, then tests bit 1 of the memory at an offset from a4, then branches if the last result was zero, then clears d2, then copies a fixed memory address to a1, then adds 3984 to a1, then calls another routine, then jumps to another point in the code.
- `conditionally_clear_table_entries`: Loads a global base pointer, adds offset 3984, and calls an alignment subroutine.
- `process_mode_state_transitions`: Reads a global state word and branches based on whether it is zero or matches another global variable, updating values and calling routines when the state changes.
- `check_table_entries`: Iterates through a table of structured data, comparing specific fields with values from global variables, and increments a counter until it reaches six iterations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_jsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_cmpi_bge_movea_blt_bra`: Short code fragment that compares d2 with 150, then branches if the comparison was greater or equal, then copies a fixed memory address to a0, then compares d2 with 119, then branches if the comparison was less, then copies 67970 to a0, then jumps to another point in the code.
- `frag_cmpi_bge_movea_blt_bra_2`: Short code fragment that compares d2 with 250, then branches if the comparison was greater or equal, then copies an address to a0, then compares d2 with 175, then branches if the comparison was less, then copies a fixed memory address to a0, then jumps to another point in the code.
- `load_table_entry_pointer`: Loads a base address from a global pointer into a0, then computes an offset based on the index in d2 and adds it to a0.
- `frag_movem_clr_move_cmpi_bge_movea_blt`: Short code fragment that saves registers on the stack, then clears d2, then copies the memory at a4 to d2, then compares d2 with 250, then branches if the comparison was greater or equal, then copies an address to a0, then compares d2 with 175, then branches if the comparison was less, then copies a fixed memory address to a0, then jumps to another point in the code.
- `compute_offset_and_copy_rows`: Sets a source pointer to a fixed address, then if d2 is at least 281 it loads an alternate base from a global variable and computes a byte offset by shifting d2 left by 4 bits.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies 65535 to d6, then jumps to another point in the code.
- `initialize_and_compare`: Initializes several global variables to zero, then performs a series of comparisons between memory values and registers.
- `frag_move_jsr_cmpi_beq_jmp`: Short code fragment that copies d7 to d5, then calls another routine, then compares the memory at an offset from a5 with 65534, then branches if the last result was zero, then copies the memory at a1 to a fixed memory address, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_jmp`: Short code fragment that copies the memory at a1 to a fixed memory address, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_bne_move_jmp`: Short code fragment that compares the memory at an offset from a1 with 65534, then branches if the last result was zero, then compares the memory at an offset from a1 with 65535, then branches if the last result was not zero, then copies the memory at a1 to a fixed memory address, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_adda_dbra_movem_rts`: Short code fragment that copies the memory at a1 to a fixed memory address, then copies d7 to a fixed memory address, then adds 16 to a1, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `copy_and_merge_rows`: Copies 16 words from a fixed source table to destination locations at offsets 0, 40, 80, and 120 bytes, advancing the destination pointer by 160 bytes after each set.
- `or_merge_rows_with_flag`: ORs four 16-bit words from a source pointer into a destination pointer at offsets 0, 40, 80, and 120 bytes.
- `or_merge_single_row_if_flag_clear`: ORs four 16-bit words from a source pointer into a destination pointer at offsets 0, 40, 80, and 120 bytes if a global flag is zero.
- `or_merge_rows_backward`: ORs four 16-bit words from a source pointer into a destination pointer at offsets 0, 40, 80, and 120 bytes.
- `update_viewport_on_coordinate_change`: Compares two global coordinates against stored values and updates them if they differ.
- `update_scroll_counters`: Reads two coordinate values from global variables and adjusts two scroll counters with wrapping behavior.
- `process_input_and_copy_coordinates`: Tests bit 0 of a global byte; if clear it returns immediately.
- `frag_btst_bne_st_rts`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `blit_bitplanes_and_check_cursor_region`: Sets a global word to -1, calls a subroutine, then blits three fixed-source blocks into the bitplane area at offsets 14120, 14152, and 14184.
- `apply_bitmask_and_merge_32_rows`: Processes 32 rows of data by reading 8 words from source, combining them into a 32-bit value, inverting the result, and applying it as a bitmask to destination memory.
- `frag_movem_bsr_move_cmp_bne_lea_bra`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d2, then compares d2 with a fixed memory address, then branches if the last result was not zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `process_pixel_data`: Processes 64 words of pixel data from a0 and applies bitwise operations to write results to memory locations pointed to by a1.
- `apply_bitmask_and_merge_8_rows`: Processes 8 rows of data by reading 8 words from source, combining them into a 32-bit value, inverting the result, and applying it as a bitmask to destination memory.
- `copy_32_rows_with_offset`: Copies 16-bit words from source to destination at multiple offsets within each row, advancing both pointers by 160 bytes after each operation.
- `clear_32_rows_of_long_words`: Clears four 32-bit words in a destination pointer at offsets 0, 40, 80, and 120 bytes.
- `copy_table_rows`: Saves registers on the stack, loads a base pointer from a global variable, adds offset 1280 to it, then copies data from a table using a subroutine 21 times.
- `copy_8_rows_from_table`: Copies four 16-bit words from a table to a destination pointer at offsets 0, 40, 80, and 120 bytes.
- `update_tile_data`: Processes tile data by reading source values, applying bit shifts based on a global variable, and updating destination memory with combined bitwise operations.
- `copy_structured_data`: Copies 16-bit values from a source table to multiple offsets within a structure, iterating 16 times with a decrementing counter.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 12 into d5, then jumps to another point in the code.
- `frag_movem_moveq_movea_lea_bra`: Short code fragment that saves registers on the stack, then loads 11 into d5, then copies a6 to a0, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `update_collision_data_2`: Saves registers on the stack, reads a byte from memory into d5, subtracts 2 from it, and if the result is negative it returns.
- `update_collision_data`: Reads byte values from two memory locations, computes a difference, and updates a global variable with the maximum of the original value and the computed difference.
- `load_collision_data`: Saves all registers to stack, loads different addresses into a0 based on a global variable's value, and branches to a common location after conditional comparisons.
- `frag_movem_movea_cmpi_bne_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies a fixed memory address to a0, then compares a fixed memory address with 2, then branches if the last result was not zero, then copies a fixed memory address to a0, then jumps to another point in the code.
- `load_collision_table`: Saves all registers to stack, loads different addresses into a0 based on a global variable's value, and branches to a common location after conditional comparisons.
- `update_collision_data_3`: Loads data from memory locations, performs address calculations using byte values, and updates collision-related variables.
- `blit_shifted_bitmask_to_bitmap`: Computes a pixel offset from d0 and d1 to locate a bitmap plane via a global base pointer, then loops 16 times reading four words from a source table at a fixed address, shifting them right by a bit-extract amount from d1, and performing masked OR writes into two interleaved word-bitmap planes.
- `frag_movem_movea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then copies 1999 to d1, then clears the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_move_jsr_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then copies the top of the stack to d0, then returns.
- `process_bitplane_data`: Calculates an address based on input parameters and stores word values from a source pointer into a destination buffer at specific offsets.
- `store_bitplane_data`: Calculates an address based on input parameters and stores word values from a source pointer into a destination buffer at specific offsets.
- `reverse_bits_into_bitplane`: Loops 15 outer by 3 inner iterations, reading a word from the source in a0, bit-reversing it over 7 rotate-right steps into two accumulators, then writing the results into the low and high bytes of a destination word-bitmap pair at offsets 0 and 2 in a1, advancing the destination by 40 bytes per inner iteration.
- `align_pointer_to_row_boundary`: Computes the offset of pointer a1 from a fixed base address, divides it by 160 using unsigned division, multiplies the quotient back by 160, and adds the result to a1 to round it down to the nearest 160-byte boundary.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_beq_subi_bne_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address, then subtracts 1 from a fixed memory address, then returns.
- `clear_and_fill_bitplane_regions`: Checks two global flags and several word values for early exit, then calls an external routine twice with different offsets from a global base pointer; if a global count is nonzero it ORs 61440 into four words per row across that many 160-byte rows, then clears the upper byte of those same words in the remaining rows up to a total of 183.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_audio_dma_channels`: Checks if audio DMA is already enabled, and if not, configures and enables DMA channels for audio playback using specific hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move_lsl_add_lsr_rts`: Short code fragment that calls another routine, then clears d0, then copies a fixed memory address to d0, then shifts d0 left by 1, then adds a fixed memory address to d0, then shifts d0 right by 1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_lsl_movea_adda_rts`: Short code fragment that masks d5 with 65535, then shifts d5 left by 4, then copies an address to a5, then adds d5 to a5, then returns.
- `frag_mulu_movea_adda_rts`: Short code fragment that multiplies d6 by 12 (unsigned), then copies an address to a6, then adds d6 to a6, then returns.
- `frag_move_subi_clr_mulu_movea_adda_rts`: Short code fragment that copies d1 to the stack, then subtracts 150 from d5, then clears d1, then copies d5 to d1, then multiplies d1 by 14 (unsigned), then copies an address to a4, then adds d1 to a4, then copies the top of the stack to d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `find_matching_entry_and_call_bitmask`: Searches a table of 10-byte entries at a global address for one whose first two bytes match d0 and d1, then computes an offset into a second table using bytes at offsets 2 and 3 of the matched entry, reads a byte from that computed location, decrements it, scales it by 512 to form a pointer, and calls another routine with that pointer in a0.
- `frag_adda_dbra_movem_rts`: Short code fragment that adds 10 to a2, then loops back while counting down d7, then restores saved registers from the stack, then returns.
