# Game 5987 (e-motion (1990)(u. s. gold)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05987). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907424 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 75 raw-word lines |
| Functions named and described | pass, 99 of 99 named (11 author symbols), 99 of 99 described (51 by rule, 18 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1352 of 1352 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 314356 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1792 of 1792 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 30602 |
| code | 5974 |
| data | 342869 |
| padding | 2155 |
| unused | 525824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| E-Motion (1990)(U. S. Gold).adf:e_motion | 1 | 204 | 12 |
| E-Motion (1990)(U. S. Gold).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1574 | 85 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| E-Motion (1990)(U. S. Gold).adf:mainbit (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 1154 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- e-motion (1990)(u. s. gold)/E-Motion (1990)(U. S. Gold).adf:mainbit: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 314356 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### E-Motion (1990)(U. S. Gold).adf:e_motion

- `start`: Allocates memory for a coplist buffer (40044 bytes) and a load buffer (a fixed address bytes), clears the color palette and sprite data registers in a loop of 16 iterations, then programs the custom chips for a display mode by writing to BPLCON0, BPLCON1, DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP, BPL1MOD, BPL2MOD, DMACON, and INTENA.
- `copy_trap_vector_table`: Raises the interrupt priority to level 3, then copies two longwords from a source table into the trap vector base at absolute address a fixed address using a loop of two iterations.
- `trans1`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d7, then branches if the carry flag is clear, then jumps to another point in the code.
- `loadfile`: The routine calls a function through a pointer stored at an offset from a6, tests the returned integer, and if non-zero calls two further functions through pointers at other offsets from a6, passing the first result to the second and its result to the third.
- `dopiccy`: Short code fragment that calls fadedown, then calls loadfile.
- `dopiccy1`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then calls decompress, then jumps to another point in the code.
- `waitabit`: Short code fragment that copies 149 to d7, then calls wvbl, then loops back while counting down d7, then returns.
- `decompress`: The routine walks a chunked resource area, decodes a palette chunk into a copper list buffer, then repeatedly decodes run-length blocks from a data chunk into a destination buffer, using the bytes as literal copies and negative repeat counts.
- `fadedown`: Executes a routine that calls two other routines a fixed number of times.
- `dofade`: The routine reads 32 palette entries from chip memory and writes them to the Amiga color registers.
- `wvbl`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `makecoplist`: The routine fills a short array with a repeating pattern of control words and pointer values derived from an initial register value, then writes a terminator pair and stores the base address and final pointer value in two global locations.

### E-Motion (1990)(U. S. Gold).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `query_disk_track_position`: Calls a setup routine, sets register d1 to 79, then calls another routine twice in sequence, storing each result into global variables at offsets 288 and 290.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_movea_addq_cmpi_beq_cmp`: Short code fragment that loads 0 into d0, then copies 16676 to d1, then copies an address to a0, then adds 1 to d0, then compares d0 with 5000, then branches if the last result was zero, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `tiny_clr_subi_rts`: Small routine of 3 instructions that clears d0, then subtracts 1 from d0, then returns.
- `configure_disk_dma`: Sets up disk DMA parameters in hardware registers including enabling DMA channels, configuring addresses and sync values, then waits for interrupt flags before finalizing settings.
- `frag_tst_beq_bclr_bsr_subi_bne_rts`: Short code fragment that tests d1, then branches if the last result was zero, then clears bit 1 of a fixed memory address, then calls another routine, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `frag_bset_bsr_btst_bne_rts`: Short code fragment that sets bit 1 of a fixed memory address, then calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bclr_bset_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_move_nop_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d0, then pauses for one no-operation step, then loops back while counting down d0, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `writes_cia_port_and_delays`: Writes the value 125 then 116 to the CIA-B parallel register B, then busy-waits by decrementing a counter from 24576 down to zero in a loop before returning.
- `adjusts_index_with_direction_counter`: Reads a global initialization flag; if nonzero, decrements or increments a direction counter and adjusts a global index accordingly, wrapping the index to zero when it goes below zero or past 103.
- `frag_lea_bsr_sf_move_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then clears a fixed memory address, then copies 33336 to a fixed memory address, then returns.
- `frag_clr_move_bne_rts`: Short code fragment that clears a fixed memory address, then copies 65535 to a fixed memory address, then copies a fixed memory address to d0, then branches if the last result was not zero, then returns.
- `frag_tst_beq_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_moveq_lea_move_add_dbra_rts`: Short code fragment that loads 2 into d7, then loads the address of a location in the code into a1, then copies the memory at a0 (advancing a0) to d0, then loads 0 into d1, then loads 7 into d6, then copies d1 to the memory at a1 (advancing a1), then adds d0 to d1, then loops back while counting down d6, then loops back while counting down d7, then returns.
- `process_pattern_data`: Copies word values from input buffer to memory locations while processing data through multiple subroutine calls, handling two separate data blocks with different loop structures and operations.
- `process_data_loop`: Processes a sequence of word values from a memory location, performing comparisons and arithmetic operations on pairs of values until a counter reaches zero or specific conditions are met.
- `frag_lea_tst_beq_bmi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then tests the memory at a0, then branches if the last result was negative, then branches if the last result was not zero, then returns.
- `frag_move_sub_subq_bpl_bsr_moveq`: Short code fragment that copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then subtracts 2 from d0, then branches if the last result was not negative, then calls another routine, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then calls another routine, then loads 8 into d0, then subtracts a fixed memory address from d0.
- `frag_move`: Short code fragment that copies d0 to a fixed memory address, then copies a location in the code to a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then returns.
- `clear_memory_block`: Clears a block of memory (6 bytes, from the count loaded into d0) starting at the address in a0 one byte at a time, using a dbra loop counter, and returns.
- `update_audio_counter`: Checks a global byte value and performs conditional operations including buffer processing and counter adjustments based on comparison results.
- `adjust_bytes_backward`: Adjusts byte values in a buffer by adding a carry value and applying conditional modifications based on comparison results, iterating a fixed number of times.
- `initialize_game_state`: Initializes game state variables and performs several subroutine calls to set up memory structures, then sets a flag and waits for a specific condition before returning.
- `process_game_data`: Processes game data through multiple subroutine calls, updates memory locations with specific values, and waits for a condition involving byte flags before returning.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (btst.l, ori.b) and then falls through into the code that follows, with no return of its own.
- `process_level_transition_data`: Checks a global flag and conditionally calls another routine, copies five bytes from a table at offset 1178 into a global variable, then adjusts that variable based on specific values.
- `frag_move_bsr_lea_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then calls another routine, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d7, then returns.
- `resolve_sprite_parameter_value`: Compares a global variable against 50 to select a branch: if equal to 50 it extracts the high byte of d0 into uVar1 and uses the global as uVar2; if greater than 50 it returns d0 unchanged; otherwise it writes three words (21616, 4, and 15) through an unaffiliated pointer in a5, sets uVar1 to zero and uVar2 to 76, then returns the combined result.
- `update_game_over_display`: Calculates a loop count based on a global variable, then executes a subroutine call that many times while adjusting memory locations through pointer arithmetic.
- `send_two_command_bytes`: Loads a base address from a global variable at offset 1132 into a3, then reads two bytes sequentially from a table starting at offset 1168.
- `frag_movea_move_bpl_moveq_lea_bra`: Short code fragment that copies a fixed memory address to a3, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then branches if the last result was not negative, then loads 0 into d0, then loads 0 into d1, then loads the address of the memory at an offset from a3 into a2, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (movea.l, lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `return_zero_constant`: Clears register d0 to zero and returns immediately without performing any other operation or making any calls.
- `frag_move_bsr_clr_swap_divu_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies d0 to d1, then clears d0, then swaps the halves of d0, then divides d0 by the top of the stack (unsigned), then copies d1 to d0, then divides d0 by the top of the stack (unsigned), then swaps the halves of d0, then returns.
- `update_accumulator_values`: Updates accumulator values by performing arithmetic operations including multiplication, addition, and bit manipulation on data from a fixed memory location.
- `initialize_audio_channels_once`: If a global initialization flag is zero, calls another routine and then sets two channel parameters: offset 4a4 to 8 and offset 4ba to 65536 if the call succeeded, unconditionally sets offset 4c0 to 8 and offset 4d6 to 65536, and finally stores -1 in the global flag to prevent re-initialization.
- `increments_and_wraps_structure_field`: Increments the 16-bit word at offset 22 of the structure pointed to by a6, then masks that same word with 3 so it wraps within the range zero to three.
- `sets_flag_from_range_checks`: Compares a global variable against several thresholds (51, 55, 49, 70, 121) combined with a second global byte value, and stores 128 into a global byte if all conditions are met, otherwise stores zero.
- `decrement_timer_and_update_flag`: Subtracts a value derived from the upper nibble of d0 plus 8 from a 16-bit global variable at offset 0, calls another routine, then increments a byte counter at offset 421 and sets a byte at offset 41e to 255 when that counter reaches 4.
- `steer_toward_nearest_table_entry_2`: Searches a table at address 2984 for the nearest entry by comparing squared distances, then interpolates position fields in the structure pointed to by a6 toward that entry and adjusts velocity components stored at offsets 14 and 18 of the structure.
- `steer_toward_nearest_table_entry`: Searches a table at address 2984 for the nearest entry by comparing squared distances, then interpolates position fields in the structure pointed to by A6 toward it using fixed-point arithmetic and calls two subroutines to update accumulator values.
- `initialize_structure_fields`: Initializes various fields of a data structure with specific values, including clearing certain memory areas and setting predefined word values.
- `frag_move_lsr_addi_add`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 right by 2, then adds 32 to d0, then adds d0 to a fixed memory address.
- `builds_sprite_entries_in_loop`: Calls another routine, sets a global byte to 255, reads two words from offsets 10 and 12 of the structure in a6, then loops up to eight times building output records: each record stores a fixed value of 24, data returned from the called routine, shifted and unshifted word values, and additional fields.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_addq_move_cmp_blt_bsr`: Short code fragment that adds 1 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the comparison was less, then calls another routine.
- `initialize_sprite_data`: Initializes sprite-related data by setting fixed values at specific memory offsets, then calls subroutines to update accumulator values and performs conditional updates based on comparison results.
- `decrements_counters_and_clears_structure`: Compares the word at offset 10 of the structure in a6 against the word at offset 26; if they differ it decrements the word at offset 24 and branches away.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `execute_function_table_entries`: Executes functions from a table based on conditions, handling different scenarios and calling other routines depending on the state of various flags and memory locations.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `load_and_update_coordinates`: Loads coordinate values from lookup tables and updates corresponding fields in a structure with the loaded values.
- `load_and_update_coordinates_2`: Loads coordinate values from lookup tables and updates corresponding fields in a structure with the loaded values, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `perform_bitwise_calculation`: Performs iterative bitwise calculations involving shifts, additions, and subtractions to compute results based on input values and a fixed loop counter.
- `frag_lea_move_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then copies 320 to d2, then calls another routine, then loads the address of a fixed memory address into a0, then copies 196 to d2.
- `fill_pattern_table`: Fills a pattern table with computed values based on input parameters and performs arithmetic operations on indices.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_subq_bcc_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d7, then branches if the carry flag is clear, then jumps to another point in the code.
