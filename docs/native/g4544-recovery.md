# Game 4544 (nostalgium (19xx)(triad)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04544). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913696 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 401 of 401 named (0 author symbols), 401 of 401 described (129 by rule, 252 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 246 of 246 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7593 of 7593 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 13216 |
| data | 301177 |
| padding | 1055 |
| unused | 598016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Nostalgium (19xx)(Triad).adf:nostalgium.exe | 1 | 216 | 5 |
| Nostalgium (19xx)(Triad).adf:bootblock | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3065 | 154 |
| Nostalgium (19xx)(Triad).adf:nostalgium.exe#unpacked | 3 | 4288 | 241 |

## Cases handled

- runtime segment an address (play-lgpwide): 59 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- nostalgium (19xx)(triad)/Nostalgium (19xx)(Triad).adf:nostalgium.exe: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.1 (xfd), 280276 -> 476640 bytes), 164 of 172 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Nostalgium (19xx)(Triad).adf:nostalgium.exe

- `initialize_game_memory`: Allocates memory for game structures, initializes system resources including library handles, and sets up data processing operations on allocated memory regions before returning control to the caller.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `process_data_loop`: Processes data in a loop using shift operations and conditional branches, writing bytes to memory locations based on calculated offsets.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Nostalgium (19xx)(Triad).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_copper_lists_and_tables`: Sets COP1LCH and COP2LCH to two chip memory addresses, triggers a copper jump via COPJMP1, reads joystick port data from JOY0DAT and clears JOY1DAT, then populates multiple pointer tables in chip memory by writing 32-bit address pairs with fixed stride increments across several loops.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `fill_four_tables_with_entries`: Loops 8 times, writing four 16-bit values (a counter starting at 288 incremented by 4 each iteration, a constant 11, the counter plus 2, and the low word of a chip memory address) into four separate tables in parallel using post-increment pointers.
- `save_and_restore_chip_registers`: Reads DMACON, INTENA, and INTREQ from their read-back registers, ORs each with 32768 to set bit 15, stores the results into global save variables, then writes new values to those three custom chip registers.
- `frag_movea_ori`: Short code fragment that copies an indexed entry from a0 to a7 (2 times in a row), then copies d0 to a7, then merges 112 into d0 (3 times in a row).
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `restore_chip_registers_from_saved`: Copies saved register values back to the hardware by writing 32767 then the stored value to INTREQ, DMACON, and INTENA, and writes a saved long to COP1LCH. It also copies data from two global tables back into low memory regions at offsets 8 and 100 using loops of 9 and 5 iterations.
- `compute_address_and_write_sentinel`: Reads a 16-bit value from a global variable, multiplies it by 18345, adds 100 to form a computed address, then writes two sentinel long values (one with bit pattern a fixed address and one with a fixed address) to that address.
- `run_main_game_frame_loop`: Calls initialization routines, clears multiple global variables, sets COP1LCH, then enters a loop that waits on VPOSR until the vertical position matches a target value, writes to DMACON, calls a state-management routine, and conditionally invokes numerous subroutines based on sign flags in several global words before exiting the loop and restoring COP1LCH.
- `poll_vposr_and_restore_registers`: Loops 32767 times reading the vertical position register and writing its value to the background color register, then calls a subroutine.
- `zero_fill_memory_block`: Loops from a starting chip memory address, writing four zero longs (16 bytes) per iteration, advancing until the pointer reaches an end address 73728 bytes further along.
- `subtract_from_nibbles_of_words`: Loops 6 times over consecutive words pointed to by a1, extracting three nibble fields (bits 8-11, bits 4-7, and bits 0-3) from each word.
- `frag_clr_bsr_tst_bne_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `scan_table_and_check_conditions`: Loads a table address into a0 and loops 15 times testing each entry for zero via a long-word read followed by a word read; if any is nonzero it branches to the exit.
- `check_table_and_load_state`: Scans 15 entries of a table at chip memory, testing each long for zero; if all are zero it writes three color-like constants and returns.
- `frag_lea_move_add_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a1 to a1, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `blit_eight_rows_with_wait_checks`: Computes blitter source and destination pointers from a global index shifted right by 4, selects between two base tables based on the sign of another global word, then loops 8 times performing up to three blitter fills per iteration.
- `configure_blitter_for_fill`: Computes blitter modulo and size parameters from constants 16, 64, 256, and 48 by shifting and subtracting, calls another routine to wait for the blitter, then writes BLTCON0 as a fixed address, BLTCON1/BLTSIZE as all-ones, and sets BLTA/B/C/D modulo registers to computed values for a rectangular fill operation.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `dispatch_frame_update_phases`: Tests a global word and conditionally calls pairs of subroutines based on whether the value is non-negative or negative, then unconditionally calls two more routines before returning.
- `compute_blitter_address_offsets`: Reads a global word value, shifts it right by 4 then left by 1, adds another global long, then stores the result plus incremental offsets (4, 52, 100, and 148) as pairs of high and low words into successive 8-byte slots of a table at chip memory address corresponding to offset 0 in a5.
- `clamp_scroll_position_to_bounds`: Adds a global word value to another global position variable, then clamps the result: if below 400 it is raised to 400, and if above 6681 both a flag variable and the position are reset to 6681.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `set_direction_flags_from_bits`: Clears five global bytes, then tests bits 3, 2, 0, 1, and 4 of d0 to set corresponding flag bytes and adjust two word counters at offsets from the base.
- `clamp_index_and_load_word`: Clamps a global word variable between 0 and 166 (inclusive), then uses it as an offset into a table at a fixed address to load a 16-bit value into another global variable.
- `frag_tst_beq_movem_lea_moveq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 7 into d2, then calls another routine, then restores saved registers from the stack, then returns, then calls another routine, then returns.
- `read_joystick_and_port_bits`: Reads the CIAA PRA register and a 16-bit word from the pointer in a0, combining selected bits from both sources into a result byte in d0 using shifts, masks, and XOR operations to produce a merged input state.
- `clear_memory_and_copy_word_pairs`: Clears a block of memory from chip address a fixed address up to a fixed address by writing zero words, then sets up nested loops (4 outer by 19 inner) copying word pairs from a source table at a fixed address to the cleared destination, advancing both pointers by 2 each iteration and adding 258 to the source pointer per outer loop.
- `queue_three_blit_transfers`: Computes blitter modulo and size values from constants, calls a wait routine, then writes three identical sets of blitter registers (BLTCON0, BLTAMOD, BLTDPTH, BLTA/DPth, BLTSIZE) with incrementing source and destination pointers to perform three consecutive chip-to-chip memory transfers.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `adjust_scroll_offset_by_flag`: Tests two separate flag bytes; if the first flag is nonzero and a global word exceeds 106, it subtracts 3 from that word.
- `compute_blitter_control_from_globals`: Calls a subroutine, then loads two table addresses into a1 and a0 adjusted by a global word offset.
- `decrement_timer_and_update_index`: Decrements a global word counter; when it reaches zero or below, adjusts an index variable up or down based on a direction flag and boundary checks against 0 and 9.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 192 to d0, then loops back while counting down d7, then returns.
- `configure_blitter_modulo_registers`: Computes blitter modulo values from a base constant, calls a helper routine with the result, writes a 32-bit value to offset 68 of the custom chip register block, then stores two computed 16-bit values into the four blitter modulo registers (BLTAMOD, BLTBMOD, BLTCMOD, BLTDMOD) at offsets 96 through 102.
- `blit_list_of_pointers_loop`: Computes blitter parameters, calls a wait routine, then loops over a pointer table loaded from a global address.
- `blit_nine_entries_from_pointer_table`: Loads a pointer table address into a5 and loops 9 times reading each long-word pointer.
- `blit_single_entry_from_pointer_table`: Loads a pointer table address into a5, reads one long-word pointer, and if it is nonzero adds a global offset to form the source address.
- `start_single_blit_transfer`: Adjusts two width values by shifting d0 right by 3 and subtracting, computes a blitter size word from d1, calls a wait routine, then writes BLTCON0, modulo registers derived from the adjusted widths, source and destination pointers from a0 and a1, and the computed size to trigger one blit.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d5 to the memory at an offset from a6, then copies d6 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies a2 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6 (2 times in a row), then copies d1 to the memory at an offset from a6, then returns.
- `swap_buffer_addresses_by_sign`: Negates a global word and tests its sign.
- `blit_shifted_region_with_tables`: Loads a table address into a1 and calls another routine, then loads a second table into a0 and adjusts it by doubling a global word offset.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `compute_offset_and_blit_region`: Reads a global word, shifts it right by 4 and doubles it to compute a row offset.
- `build_blitter_control_and_transfer`: Reads a global word, rotates it right by 4, masks the upper nibble into bits 12-15 to form one control value in d5, then ORs that with 2544 for a second control value in d6.
- `blit_with_custom_control_words`: Adjusts width values from d2 and d3 by subtracting d0 shifted right 3, calls a wait routine, then writes BLTCON0 and BLTCON1 from d6 and d5, sets mask mode to zero-fill, computes and stores modulo registers, source/destination pointers from a0/a1, and the blit size word.
- `configure_blitter_four_channel_transfer`: Adjusts two dimension values by subtracting a shifted register value, combines them into a size word, calls another routine to set blitter control, then writes BLTCON0 with mask a fixed address, BLTACON0 with all-ones, four modulo registers from the adjusted dimensions, and sets A, B, C, D path pointers from registers a2, a0, and a1.
- `frag_move_bsr_rts`: Short code fragment that copies 32 to d0, then copies 16 to d1, then copies 6 to d3, then calls another routine, then returns.
- `configure_blitter_two_channel_transfer`: Adjusts one dimension by subtracting a shifted register value, combines it into a size word, calls another routine to set blitter control, then writes BLTCON0 with mask a fixed address, BLTACON0 as zero, two modulo registers from the adjusted dimension, and sets the D path pointer from a1.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine (2 times in a row), then returns.
- `build_sprite_pointer_list`: Calls two subroutines, then computes a row stride from a global variable by shifting it right four bits, doubling and adding four, storing the result back.
- `blit_multiple_fragments_from_pointer`: Sets up blitter control registers with mask a fixed address and fixed dimensions, then loops over a count from a global variable, reading pointers from a table; for each non-null pointer it sets the A path to that pointer plus a global offset and the D path to the raw pointer, triggering a blit per entry until the counter reaches zero or a null pointer is found.
- `set_blt_modulo_registers`: Computes blitter modulo values from a constant and writes them to the four blitter modulo registers (BLTAMOD, BLTBMOD, BLTCMOD, BLTDMOD) at offsets 96, 98, 100, and 102 of the custom chip base, then stores a mask value at offset 68.
- `frag_lea_clr_move_bsr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then copies a fixed memory address to d7, then calls another routine (2 times in a row), then adds 4 to a0, then loops back while counting down d7, then returns.
- `initialize_fragment_coordinates_from`: Checks that two words at a0 are zero and that several global flags meet conditions; if so, it reads a word from a table indexed by a wrapping counter, subtracts 17 (or 27 when another global exceeds 5), stores the result into both words at a0 and offsets 2 and 6 using values derived from two other globals, and increments the counter.
- `clamp_and_adjust_value_at_pointer`: Reads a 16-bit value from the address in a0; if it is nonzero and at most 328, it adds 11 when the value is at least 132 or subtracts 11 otherwise, then clears the value to zero if it became negative; values outside the range are also cleared to zero.
- `frag_clr_lea_move_beq_bsr_addq_dbra_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a3, then copies a fixed memory address to d7, then copies the memory at a3 to d0, then branches if the last result was zero, then calls another routine, then adds 4 to a3, then loops back while counting down d7, then loads the address of a fixed memory address into a6, then returns.
- `update_paired_display_counters`: Stores a word from d0 into a global variable, adds another global word to it, loads a second value from offset 2 of the structure in a3, and calls a display-update subroutine; if the first computed sum is nonzero, it adds 15 to both the local counter and the global variable and calls the display update again.
- `update_score_digit_display`: Computes a pointer into a display table at chip RAM offset an address from d4 and d5, reads a character code, and maps it to an updated digit via two separate substitution tables selected by a global threshold.
- `configure_blitter_offset_paths`: Computes a blitter destination pointer by scaling a value from a2 through shifts and a multiply, then adjusts it using two global word variables (one shifted right by four and doubled, another masked to its low four bits added to a third global) plus an offset of four.
- `trigger_blit_with_offset_paths`: Writes a0 to BLTDPTH, a1 to BLTBPTH, and d1 to BLTSIZE, then polls bit 6 of DMACONR until the blitter is idle; repeats this sequence two more times with a1 incremented by 24576 each time, performing three blit triggers at increasing destination offsets.
- `tick_audio_channel_timers`: Decrements four 16-bit countdown timers in sequence; when each timer reaches a negative value, it calls a DMA-start routine with channel values 1, 2, 4, and 8 respectively, then checks the corresponding active flag byte and conditionally calls one of three sub-routines.
- `start_audio_channel_zero_dma`: Calls another routine with channel number 1, waits for 200 iterations via a decrement loop, then sets audio channel 0 registers: load length to an address, length counter to 645, period to 418, volume to 16, enables DMA for audio 0 in DMACON with bit 15 set, and stores 8 into a global variable.
- `start_audio_channel_one_dma`: Calls another routine with channel number 2, waits for 200 iterations via a decrement loop, then sets audio channel 1 registers: load length to an address, length counter to 11000, period to 379, volume to 20, enables DMA for audio 1 in DMACON with bit 15 set, and stores 40 into a global variable.
- `start_audio_channel_two_dma`: Calls another routine with channel number 4, waits for 200 iterations via a decrement loop, then sets audio channel 2 registers: load length to an address, length counter to 2706, period to 406, volume to 28, enables DMA for audio 2 in DMACON with bit 15 set, and stores 12 into a global variable.
- `configure_audio_channel_three`: Calls a short code fragment with the value 8 two hundred times, then writes AUD3LCH to a fixed address, sets AUD3LEN to 11000, AUD3PER to 758, and AUD3VOL to 32.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 15 to a fixed memory address, then returns.
- `advance_music_sequence_position`: Adds a word-sized offset from a global variable to a base address in a1, wrapping the offset to zero when it reaches 256.
- `reset_gameplay_state_variables`: Calls a setup routine, then clears several global byte and word variables to zero and initializes others to constants 400, 82, and 160.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (2 times in a row), then returns.
- `build_display_list_entry_array`: Calls another routine to configure blitter modulos, then computes a horizontal offset by inverting and masking a global word.
- `initialize_object_table_entries`: Loops over a table starting at a global address with an outer loop of 1 iteration and inner loop of 14 entries, each 26 bytes apart.
- `check_projectile_object_collisions`: Iterates over rows of a table pointed to by a0 (counted by a global variable) and for each active row checks all entries in a second table at a fixed address.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `read_mouse_delta_movement`: Reads the X and Y movement bytes from JOY0DAT (mouse port), computes the signed difference from previously stored values in global variables, stores the new readings back, and accumulates each delta into separate word-sized global variables.
- `initialize_blitter_copper_setup`: Loops seventeen times, calling a blitter-copy setup routine twice per iteration with source pointers advancing by two bytes and destination pointers advancing by seventy-two bytes, the second call within each pair using a source offset of six hundred eighty bytes.
- `start_blitter_copy_operation`: Calls a blitter-wait routine, then sets BLT1CON to 159 (enable A and D logic with minterms), BLTCON0 mask to all ones, BLTAMOD to 38, BLTDMOD to 2, loads source and destination pointers from a0 and a1 into BLTAPTH and BLTDPTH, computes a combined size/modulo value, and writes it to BLTSIZE.
- `combine_bitplane_row_words`: Loops over 16 rows of 19 words each across two parallel tables.
- `initialize_audio_and_display_tables`: Stores a mode value of 84 into a global word, then clears five and three consecutive words in two separate tables using dbra loops.
- `manage_countdown_timer_state`: Tests a global word: if zero it checks another global and may call two subroutines then decrement the word; if positive it decrements the word and branches to different handlers when it reaches 99 or falls below zero, writing to COP1LCH and other globals along the way.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a3, then calls another routine, then copies 99 to d7, then calls another routine, then returns.
- `update_bcd_digit_display_pair`: Calls two subroutines, then reads a global word, adds 2 to it, extracts the upper nibble via an arithmetic right shift of 4 bits masked with 15, converts it to an ASCII digit by adding 48, and stores the byte.
- `initialize_display_and_digit_buffers`: Calls a setup routine, loads two table addresses into a3 for sprite initialization with d7 set to 59, extracts upper and lower nibbles from a global word and stores them as ASCII characters at consecutive bytes, clears a longword, fills seven bytes with the character zero, then reinitializes a second table and calls additional subroutines.
- `decrement_bcd_counter_with_display`: Calls a subroutine with d7 set to 2, then reads a global byte; if it is zero the routine skips ahead.
- `update_bcd_score_display_digits`: Adds 250 to a BCD value at a global address, performs two rounds of five BCD-adjusted additions between separate buffers, then converts individual nibbles from four byte-sized globals into ASCII digit characters (adding 48) and stores them into consecutive bytes starting at a fixed display buffer.
- `frag_bsr_lea_move_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then calls another routine, then copies 79 to d7, then calls another routine, then returns.
- `frag_bsr_move_dbra_lea_rts`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then calls another routine, then loads the address of a fixed memory address into a1, then copies 3276 to the memory at a1, then copies 2184 to the memory at an offset from a1, then copies 1638 to the memory at an offset from a1, then returns.
- `frag_bsr_move_dbra_rts`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then returns.
- `frag_lea_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to d7, then copies 0 to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `init_sprite_pointers_and_masks`: Calls a subroutine, then stores split word pointers from a source table into three consecutive eight-byte entries in a global structure at offsets two and six.
- `decompress_char_data_to_bitmaps`: Reads bytes from a source pointer in a3 until a zero terminator is found.
- `frag_tst_beq_bsr_addi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_bge_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater or equal, then calls another routine, then returns.
- `update_frame_counter_clamped`: Tests a sign flag global; if non-negative, increments or decrements a direction counter toward zero and sets another global to 82.
- `build_sprite_pointer_table`: Reads a count from a global variable, uses it to index into two parallel tables for a base address and a stride value.
- `frag_lea_move_swap_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 7 to d7, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at an offset from a1, then swaps the halves of d0, then copies d0 to the memory at an offset from a1, then adds 8 to a1, then loops back while counting down d7, then returns.
- `fill_bitplane_color_patterns`: Loops 35 times, each iteration computing a color value from two global variables and per-entry word offsets in two parallel tables, then writing that value and seven derived variants (toggled bit 7, offset by a fixed address) into successive rows of a bitplane pointed to by an entry in the pointer table.
- `update_sprite_positions_with_wrap`: First wraps a global timer value modulo 6900, then loops 30 times over an array of 26-byte sprite structures.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 179 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `accumulate_offsets_into_two_tables`: Reads 14 records of 26 bytes each from a source table indexed by a global stride value, accumulating four fields (at offsets 0, 4, 6, and 8) as running sums across iterations while storing the initial values plus accumulated deltas into five word-sized slots per record in a destination buffer.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `check_scroll_distance_threshold`: Reads two 16-bit values from global variables, clears a flag variable, and tests a third global variable for non-negative sign; if negative it sets the flag to one.
- `expand_tile_template_entries`: Loops fourteen times, reading four position words from a source record (indexed through a base table and an offset) and writing them into consecutive twenty-six-byte entries in a destination buffer at offsets zero, two, four, eight and ten.
- `compare_globals_threshold_call`: Reads two 16-bit global variables, swaps them so the larger value is in d0 and the smaller in d1, then subtracts to compute their difference.
- `build_sprite_entry_table`: Loops fourteen times, reading eight 16-bit fields (position deltas and a base value) from a source table indexed by a global offset, then writes them into consecutive 26-byte entries in a destination buffer at fixed word offsets.
- `frag_addi_cmpi_blt_clr_rts`: Short code fragment that adds 22 to a fixed memory address, then compares a fixed memory address with 242, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_bsr_clr_rts`: Short code fragment that copies an address to a fixed memory address, then calls another routine (3 times in a row), then copies an address to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `poll_fire_button_and_set_flag`: Calls a dispatch routine, then compares a global longword against the decimal value 6064; if greater it branches to set two globals to zero and return.
- `dispatch_frame_by_global_index`: Compares a global longword index against five range pairs (from 1534 to 5867) and, when the value falls within one of those ranges, calls another routine with the lower bound as an argument; if the value equals the upper bound of any range, it clears two consecutive global words instead.
- `copy_sprite_frame_block`: Computes an offset by subtracting a value in d1 from a global variable and multiplying the result by 240, then copies six consecutive 40-byte blocks (each holding ten 32-bit words) from a source table at that offset to a destination buffer at the same offset.
- `decode_and_merge_char_bitmaps`: Reads a control byte from a command stream indexed by a global offset, handling special codes (zero to exit, 253 to set the offset via multiplication by 4320, space to skip).
- `copy_block_to_chip_memory`: Copies four longwords at a time from a fixed chip-RAM source address to a destination buffer starting at a fixed address, looping until the destination pointer exceeds an end boundary computed by adding 66624 to the start.
- `frag_movem_jsr_addi_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then restores saved registers from the stack, then copies 16 to a fixed memory address, then copies 33792 to a fixed memory address, then returns from the exception.
- `decode_multi_char_bitmaps_to_buffer`: Reads control bytes from a global command stream; for each non-negative byte it subtracts 32, doubles for a font index, then writes 16 rows of 5 bytes into two interleaved destination planes (OR for the foreground, AND-inverse-shifted for the background) advancing by 40 bytes per row.
- `update_threshold_and_copy_block`: Compares a global longword against a stored threshold at a fixed address; if the global exceeds the threshold, it calls another routine, stores the new value into the threshold location, then copies 39 bytes from one global buffer to another using a byte loop with a counter of 39.
- `convert_bytes_to_ascii_digits`: Reads four consecutive global bytes starting at one address, extracts each nibble (high first via a four-bit right shift, then low via a mask), adds 48 to convert to ASCII digit characters, and stores the eight resulting bytes sequentially into chip RAM starting at a fixed output address.
- `swap_adjacent_row_pairs`: Compares two longword values at adjacent addresses; if the first is greater, it swaps them and then exchanges 39 bytes between two parallel byte-buffer regions (each 80 bytes apart) across five iterations, decrementing both pointer pairs by 4 and 80 bytes respectively after each pass.
- `blit_data_on_vpos_wait`: Waits until the vertical retrace position register in chip hardware equals a counter value starting at 56, then copies eight longwords from a chip-RAM source buffer to a fixed destination address.
- `render_char_column_bitmaps`: Calls another routine first, then reads control bytes from a global command stream; for each non-zero byte it subtracts 32, doubles for a font index, and OR-s the source bitmap byte into a destination buffer across 16 rows spaced 40 bytes apart with the source advancing 118 bytes per row.
- `frag_lea_moveq_move_bpl_andi_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was not negative, then copies 0 to d0, then masks d0 with 15, then calls another routine, then returns.
- `render_six_nibbles_via_subroutine`: Loads a base address into a1, then reads three consecutive global bytes and for each one extracts the low nibble and high nibble separately (via mask and right-shift by 4), passing each four-bit value in d0 to another routine six times total.
- `copy_single_font_row_strip`: Takes a character index in d0, adds 16 (or 23 if the result exceeds 25), doubles it for a font-table offset, then copies one byte from each of 16 rows (spaced 118 bytes apart in the source) into consecutive destination bytes spaced 40 bytes apart, producing a single-column vertical strip.
- `frag_lea_movea_adda_clr_cmpa_blt_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a2, then adds 1560 to a2, then clears the memory at a1 (advancing a1) (2 times in a row), then compares a1 with a2, then branches if the comparison was less, then returns.
- `frag_movea_suba_adda_move_rts`: Short code fragment that copies a fixed memory address to a1, then subtracts 80 from a1, then adds 4 to a1, then copies an address to the memory at a1, then adds 26 to a1, then copies an address to the memory at a1, then returns.
- `store_word_from_indexed_table`: Computes an address by taking a global pointer, subtracting 76, then adding 4.
- `switch_copper_list_and_interrupts`: Calls several subroutines, conditionally runs two more when a global word is zero, writes a new address to COP1LCH to point the coprocessor at a different copper list, calls another routine, then enables interrupts by writing 49152 to INTENA followed by disabling them with 16384.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies 49152 to a fixed memory address, then copies 16383 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies 32784 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `run_countdown_loop_with_fire_check`: Clears a global word, loads two addresses into a1 and a2, calls two subroutines, writes the value an address into the COP1LCH coprocessor register, clears another global word, calls a subroutine, then sets a counter to 170.
- `store_split_coordinates_with_offsets`: Reads a 32-bit value from a global array indexed by an offset word, then stores its high and low 16-bit halves into two consecutive words.
- `rebase_structure_and_patch_opcodes`: Reads a delta value from offset 242 of the structure in a1, subtracts it from the long values at offsets 76 and 248, adds the address in a2 to each result, and stores them back.
- `select_source_pointer_by_threshold`: Compares a global word against thresholds of 64, 32, and 134 to select one of three source buffer addresses into a0: below 32 uses the address at offset 6258 from a base, between 32 and 64 uses offset 6290, and above 134 uses a fixed ROM-like address.
- `interpolate_nibbles_toward_targets`: Decrements a global countdown variable and reloads it from another global when it reaches zero.
- `zero_fill_memory_block_2`: Clears 65536 bytes of memory starting at a fixed global address by writing zero longs in a loop that iterates four longs per pass until the pointer reaches an address a fixed address bytes past the start.
- `run_two_phase_coprocessor_sequence`: Writes two addresses to the coprocessor start register (COP1LCH), clears a global word counter and a global longword accumulator, then runs a loop of up to 150 iterations that calls two subroutines each pass; if the accumulator is at most 280 it calls another routine, otherwise it skips it.
- `frag_bsr_addi_cmpi_blt_rts`: Short code fragment that calls another routine, then adds 24 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then returns.
- `frag_bsr_subi_rts`: Short code fragment that calls another routine, then subtracts 24 from a fixed memory address, then returns.
- `load_sprite_pointers_and_decode_entries`: Clears a global word, copies four longword addresses from a source table into a destination structure in two passes of four entries each (choosing the second source based on a sign flag), then reads up to four pointer entries from a command table and calls a decoding subroutine for each non-negative entry after advancing an output pointer by 4.
- `decode_xor_bytecode_stream`: Decodes a bytecode stream pointed to by a0 over 21 iterations, reading word-sized opcodes and dispatching on their type.
- `xor_words_across_strided_buffer`: Reads eight consecutive 16-bit words from the source buffer in a0, XORs each with the corresponding word at a destination pointed to by a1, and advances the destination pointer by a stride value in d2 between each word.
- `compute_jump_offset_and_dispatch`: Masks d1 to 14 bits, reads a word from a0 into d3, copies d1 into d5 and shifts it right by 4 for a high-nibble value, then masks d1 to its low nibble, doubles it twice (multiplying by 4), negates the result, and performs an indirect jump through a table at address a4 indexed by that negative offset.
- `xor_decode_and_dispatch_tokens`: XOR-decodes 16 word-sized values at pointer-strided offsets through an address register using a key in d3 and stride in d2, looping d5 times.
- `frag_dbra_bra_addq_movem_rts`: Short code fragment that loops back while counting down d5, then jumps to another point in the code, then adds 2 to a2, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_movea_move_eor_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d1, then exclusive-ors d0 into d0, then jumps to another point in the code.
- `frag_move_addq_adda_dbra_rts`: Short code fragment that copies the memory at a0 to d0, then adds 2 to d0, then adds d0 to a0, then loops back while counting down d1, then copies a0 to d0, then returns.
- `frag_lea_moveq_move_addi_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 160 to d0, then loops back while counting down d7, then returns.
- `decrement_counter_and_subtract_byte`: Loads a global address into a0, decrements a global word counter, and branches forward if the result is greater than zero.

### Nostalgium (19xx)(Triad).adf:nostalgium.exe#unpacked

- `initialize_display_and_dma`: Sets up display and DMA configuration by writing specific values to custom hardware registers, configures multiple data structures with memory addresses through loops, and enables DMA channels.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `fill_multiple_arrays`: Fills four arrays with sequential word values using a loop that processes 8 iterations, writing specific patterns to each array element.
- `setup_dma_and_interrupts`: Configures DMA and interrupt registers by setting specific bits, copies data from memory locations to global variables, and sets up interrupt vectors with function pointers.
- `frag_move_rte_4`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_5`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_6`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `restore_dma_and_interrupts`: Restores DMA and interrupt register values from saved global variables, copies data between arrays, and sets up copper list addresses for hardware registers.
- `calculate_and_store_value`: Calculates a value using multiplication and addition, stores it in memory, updates a global variable, and modifies another global variable with an incremented value.
- `configure_display_and_dma`: Initializes display parameters, configures DMA settings based on raster position, and manages conditional execution paths based on global variable states.
- `restore_dma_and_interrupts_2`: Restores DMA and interrupt register values from saved global variables, copies data between arrays, and sets up copper list addresses for hardware.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `clear_memory_blocks_2`: Clears memory blocks by writing zero values to sequential memory locations until reaching a specified end address, using a loop that processes 16 iterations.
- `process_and_combine_bits`: Processes word values from an array by masking and comparing bits, adjusts values based on comparison results, and combines the adjusted bits into a single word value.
- `frag_clr_bsr_tst_bne_rts_2`: Short code fragment that clears a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `initialize_and_copy_data_2_2`: Initializes memory locations with specific values, copies data between arrays using a loop that processes 6 iterations, and updates global variables.
- `initialize_and_copy_data_2`: Initializes memory locations with specific values, copies data between arrays using a loop that processes 6 iterations, and updates global variables with incrementing values.
- `frag_lea_move_add_movea_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a1 to a1, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `setup_blitter_parameters_2_2`: Sets up blitter parameters by calculating values based on input registers, writes calculated values to custom hardware registers, and waits for blitter operations.
- `setup_blitter_parameters_2`: Sets up blitter parameters by calculating values based on input registers, writes calculated values to custom hardware registers, and waits for the blitter to complete its operation.
- `wait_for_blitter_3`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `process_input_conditions`: Tests a global word variable for zero and negative values, then calls different routines based on these conditions, updating variables and performing arithmetic operations.
- `calculate_and_store_coordinates_2`: Calculates coordinate values using bit shifting and addition, stores results in memory locations, and updates multiple global variables with calculated word values.
- `update_speed_limit`: Updates a speed value by adding another value, clamps it to a minimum of 400, and sets a flag when it exceeds 6681.
- `frag_bsr_rts_5`: Short code fragment that calls another routine, then returns.
- `process_input_bits`: Clears several byte values in global memory, then conditionally sets bits based on input flags and modifies word values accordingly.
- `load_table_value`: Clamps a word value between 0 and 166, then uses it as an offset to read a word from a table in memory.
- `read_joystick_bits_2_2`: Reads a hardware register, tests a bit selected by input, sets bit 4 of the result if that bit is clear, then reads a word and extracts specific bits.
- `read_joystick_bits_2`: Reads a hardware register, tests a bit selected by input, sets bit 4 of the result if that bit is clear, then reads a word and extracts and XOR-swaps bits from its bytes.
- `clear_memory_and_loop`: Clears memory starting at a global address through a pointer, then performs a nested loop of iterations to call another routine with preloaded addresses.
- `setup_blitter_operations`: Configures multiple blitter registers with specific values, performs three blitter operations using the same setup, and waits for each operation to complete.
- `wait_for_blitter_4`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `update_counter_and_offset_2_2`: Tests a global variable and compares a word value to 106, then decrements the word value if both conditions are met.
- `update_counter_and_offset_2`: Decrements a counter, updates another value based on its sign, multiplies the updated value by 72, and calculates an address offset using the result.
- `update_counter_and_offset`: Decrements a counter, updates another value based on its sign, multiplies the updated value by 72, and calculates an address offset using that result.
- `frag_bsr_rts_6`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_moveq_move_addi_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 192 to d0, then loops back while counting down d7, then returns.
- `configure_blitter_modifiers`: Sets up blitter modifier values for multiple channels with specific calculations based on input parameters and waits for the blitter to finish.
- `execute_blitter_loop`: Processes a list of addresses through a loop, performs blitter operations for each address, and waits for each operation to complete before continuing.
- `process_table_entries`: Iterates through a table of pointers, processes non-null entries by calling another routine, and repeats this process nine times.
- `check_and_call`: Loads a pointer from a global table, checks if it's not zero, and calls another routine with predefined parameters if the pointer is valid.
- `setup_blitter_parameters_3`: Configures blitter parameters including memory offsets and sizes based on input values, then sets up multiple blitter registers with calculated values.
- `write_blitter_registers`: Writes several register values to specific memory locations in the custom hardware area, performing a blitter wait operation before writing.
- `negate_and_store`: Negates a signed word value and stores different constant values to multiple memory locations based on whether the negated value is non-negative.
- `setup_blitter_parameters_4_2`: Loads addresses from global variables into address registers, reads a word value from memory, doubles it, adds it to an address register, and calls routines that configure blitter parameters for graphics operations.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `compute_blitter_address`: Calculates a memory address used for blitter operations by fetching values from global variables, performing arithmetic shifts and multiplications, and adding offsets.
- `setup_blitter_parameters_4`: Calculates and configures blitter parameters from input coordinates, sets up various blitter control registers including source and destination pointers, and waits for blitter completion.
- `setup_blitter_params`: Calculates blitter parameters from input coordinates and sets up various blitter control registers including source and destination pointers, modulo values, and size specifications.
- `configure_blitter_with_pointers`: Configures blitter registers with specific memory addresses for source and destination pointers, sets modulo values, and specifies blitter operation parameters.
- `frag_move_bsr_rts_2`: Short code fragment that copies 32 to d0, then copies 16 to d1, then copies 6 to d3, then calls another routine, then returns.
- `initialize_blitter_operation_2`: Sets up initial blitter configuration values including control register settings and pointer addresses before initiating a blitter operation.
- `frag_clr_bsr_rts_2`: Short code fragment that clears a fixed memory address, then calls another routine (2 times in a row), then returns.
- `process_vertex_data`: Processes vertex data by calculating memory addresses based on input coordinates, copying data to a global structure, and calling another routine to handle the processed data.
- `process_blitter_data_loop`: Processes data through a loop using blitter operations, updating memory pointers and performing blitter setup for each iteration until a counter reaches zero.
- `configure_blitter_modulo_values`: Sets up modulo values for blitter operations based on pre-calculated coordinates and configures control registers for specific blitter patterns.
- `frag_lea_clr_move_bsr_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then copies a fixed memory address to d7, then calls another routine (2 times in a row), then adds 4 to a0, then loops back while counting down d7, then returns.
- `update_collision_data`: Updates collision-related data structures by modifying values in a table, incrementing counters, and applying arithmetic operations to modify object properties.
- `adjust_object_values`: Adjusts the value at a memory location based on comparison results with fixed thresholds, either incrementing or decrementing the value or clearing it entirely.
- `update_tile_data_loop`: Clears a byte at a fixed memory location, loads data from a table into registers, processes entries in a loop while updating memory locations.
- `update_tile_value`: Reads a value from a global table, adds it to a register value, stores the result in another global variable, then conditionally updates the same global variable with an incremented value and calls another routine twice.
- `update_tile_character_2`: Updates a character in a tile map based on comparison with specific values, then calls another routine and modifies global variables.
- `calculate_blitter_address`: Calculates a blitter destination address by performing arithmetic operations on memory pointers, then calls two routines to set up blitter parameters and wait for DMA completion.
- `wait_for_dma_completion_2`: Waits for DMA operations to complete by polling the blitter busy bit in the DMA control register and updates memory pointers with offset values before returning.
- `decrement_audio_timers_2`: Decrements audio channel timers and calls routines to configure audio parameters when timers reach zero, also clears a global variable when the last timer expires.
- `setup_audio_parameters`: Configures audio registers with specific frequency, volume, and length values, enables DMA for audio channels, and sets a global variable to a fixed value.
- `setup_audio_channel_1`: Configures the first audio channel's registers with specific values and enables DMA for that channel.
- `setup_audio_channel_2`: Configures the second audio channel's registers with specific values and enables DMA for that channel.
- `setup_audio_channel_3`: Configures the third audio channel's registers with specific values and enables DMA for that channel.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 15 to a fixed memory address, then returns.
- `fetch_and_update_data`: Fetches data from a table using an index, updates the index and another counter, and returns the fetched byte value.
- `initialize_audio_system`: Clears audio-related memory locations, sets up various audio system registers with specific values, and initializes structure data for audio processing.
- `frag_bsr_rts_7`: Short code fragment that calls another routine (2 times in a row), then returns.
- `configure_blitter_channels`: Configures blitter modifier values for multiple channels by performing calculations based on input parameters, waits for the blitter to finish, and stores calculated results in a global structure.
- `initialize_structure_data`: Initializes a structure with predefined values in multiple fields, then increments a counter and repeats this process for a fixed number of times.
- `process_collision_detection_2`: Processes collision detection between objects by comparing coordinates, updating state variables when collisions occur, and modifying score and timer values.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `update_joystick_input_2`: Reads current joystick input values, calculates the difference from previous values, and accumulates these differences into movement counters.
- `setup_blitter_operations_2`: Sets up multiple blitter operations by configuring source and destination pointers, calling a routine to perform each operation, and then writing specific values to memory locations.
- `configure_blitter_operation_2`: Configures blitter registers with specific parameters including dimensions, memory addresses, and control settings before initiating a blitter operation.
- `perform_bitwise_or_operations_2`: Performs bitwise OR operations on data from multiple memory locations and stores the results in corresponding output locations across multiple iterations.
- `initialize_audio_registers_2`: Sets up audio channel registers with specific word values and configures DMA for the third audio channel.
- `decrement_and_check_counter`: Decrements a global variable and performs conditional operations based on its value, including setting flags and updating other global variables when the counter reaches specific thresholds.
- `frag_bsr_lea_move_rts_3`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a3, then calls another routine, then copies 99 to d7, then calls another routine, then returns.
- `format_level_number`: Converts a level number into ASCII digits and stores them in a buffer, using bit manipulation and character conversion.
- `format_level_number_2`: Converts a level number into ASCII digits and stores them in a buffer, using bit manipulation and character conversion.
- `decrement_bcd_counter`: Decrements a BCD value stored at a memory location and updates it with the adjusted result, looping until the value reaches zero.
- `format_and_store_score_data_2`: Increments a score value, performs BCD adjustments, formats numerical values into ASCII characters for display, and stores these characters in memory locations.
- `frag_bsr_lea_move_rts_4`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then calls another routine, then copies 79 to d7, then calls another routine, then returns.
- `clear_and_wait`: Clears memory blocks, waits for a raster line, and sets up color values in multiple memory locations using a loop that iterates 2000 times.
- `frag_bsr_move_dbra_rts_2`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then returns.
- `frag_lea_move_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to d7, then copies 0 to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `initialize_display_registers`: Initializes display register values by copying data from memory locations, setting up color values, and performing character rendering operations with multiple memory address calculations.
- `process_character_data`: Reads characters from a buffer and processes them through a lookup table, storing results in multiple locations with bit shifts and offset calculations.
- `frag_tst_beq_bsr_addi_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_bge_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater or equal, then calls another routine, then returns.
- `update_vertex_counters`: Updates vertex counters based on conditional checks, calls routines to generate pattern values when certain conditions are met, and adjusts a global variable value based on comparison results.
- `initialize_vertex_pointers`: Calculates and sets up vertex pointers for geometric data based on index values and multipliers, storing intermediate results in a global array.
- `copy_word_pairs`: Copies word pairs from one memory location to another, performing swap operations and storing results with specific offsets in a destination buffer.
- `generate_pattern_values`: Generates a series of pattern values by combining and manipulating data from multiple sources using arithmetic operations and bit manipulation.
- `update_position_parameters`: Updates position-related parameters in a structure, performing arithmetic operations and conditional adjustments based on comparison results.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 179 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_and_accumulate_data`: Copies data from one location to another while accumulating values, then performs additional calculations and stores the results with specific offsets.
- `frag_bsr_rts_8`: Short code fragment that calls another routine (2 times in a row), then returns.
- `calculate_difference`: Reads two 16-bit values from memory locations, clears a third location, tests a fourth value for positivity, and performs conditional operations based on comparisons between the first two values.
- `setup_transform_parameters`: Sets up transform parameters for geometric operations, applying conditional negation and offset adjustments based on a global flag before storing results.
- `compare_and_process`: Loads two 16-bit values from memory, compares them, exchanges and subtracts them when necessary, then branches based on the difference compared to a constant value.
- `configure_vertex_data`: Configures vertex data with specific parameter values, applying conditional adjustments and storing results in memory locations with calculated offsets.
- `frag_addi_cmpi_blt_clr_rts_2`: Short code fragment that adds 22 to a fixed memory address, then compares a fixed memory address with 242, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `wait_for_raster_line_3`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_4`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_bsr_clr_rts_2`: Short code fragment that copies 22832 to a fixed memory address, then calls another routine (3 times in a row), then copies 22888 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `check_input_and_sync`: Checks if a specific input condition is met by examining hardware registers, and synchronizes video operations based on that condition.
- `process_value_ranges`: Compares a value against multiple thresholds using conditional jumps, performs different operations based on which range it falls into, and clears two memory locations when the value matches specific conditions.
- `copy_sprite_data`: Copies sprite data from one memory location to multiple destinations, using a calculated offset based on input values.
- `update_text_rendering`: Processes character data from a buffer and updates rendering structures, handling special control codes and character positioning while writing pixel data to display buffers.
- `copy_display_data`: Copies large blocks of memory from one location to another in chunks of four 32-bit words, continuing until reaching a specified end address.
- `frag_movem_jsr_addi_move_rte_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then restores saved registers from the stack, then copies 16 to a fixed memory address, then copies 33792 to a fixed memory address, then returns from the exception.
- `render_character_glyphs`: Iterates through character data and renders glyph patterns by combining bit operations with memory addresses, updating display buffers in a grid pattern.
- `update_and_copy_data_2`: Compares a long value with another location's content, updates the target location if the comparison fails, then copies 39 bytes from one address to another using a loop.
- `format_hex_digits_2`: Converts numeric values from memory into ASCII hexadecimal digit representations and stores them in a buffer, processing multiple bytes sequentially.
- `sort_data_blocks`: Compares and swaps data blocks between two memory regions, performing multiple iterations to sort values while also copying byte data between corresponding locations.
- `sync_video_registers`: Synchronizes video register states by reading from a source location, waiting for vertical blanking periods, and writing to hardware registers at specific addresses.
- `render_string_glyphs`: Processes character strings and renders their corresponding glyph patterns into display buffers using bit manipulation operations and memory addressing.
- `frag_lea_moveq_move_bpl_andi_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was not negative, then copies 0 to d0, then masks d0 with 15, then calls another routine, then returns.
- `process_byte_nibbles`: Reads byte values from memory, extracts low and high nibbles, performs bitwise operations on them, and calls another routine with the processed values in sequence.
- `update_character_display`: Updates character rendering by calculating memory offsets, reading pixel data from a lookup table, and writing it to display buffer locations with specific stride values.
- `frag_lea_movea_adda_clr_cmpa_blt_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a2, then adds 1560 to a2, then clears the memory at a1 (advancing a1) (2 times in a row), then compares a1 with a2, then branches if the comparison was less, then returns.
- `frag_movea_suba_adda_move_rts_2`: Short code fragment that copies a fixed memory address to a1, then subtracts 80 from a1, then adds 4 to a1, then copies an address to the memory at a1, then adds 26 to a1, then copies an address to the memory at a1, then returns.
- `write_pixel_data`: Writes pixel data to a display buffer at calculated offsets, clamping input values to a maximum limit before performing the memory write operation.
- `initialize_display_registers_2`: Initializes display register values by copying data from memory locations, setting up color values, and performing character rendering operations.
- `frag_bsr_move_clr_rts_2`: Short code fragment that calls another routine, then copies 49152 to a fixed memory address, then copies 16383 to a fixed memory address, then copies 10188 to a fixed memory address, then calls another routine, then copies 32784 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `update_display_parameters`: Updates display-related parameters including counter values and memory addresses, with loops that increment counters and check conditions.
- `calculate_display_offsets`: Calculates and stores multiple offset values from a memory location, performing arithmetic operations on a base value and storing results in sequential memory locations.
- `update_position_data_2`: Updates position-related data in a structure by calculating differences and storing results at specific offsets, then sets several word values to predefined constants before calling another routine.
- `select_coordinate_pointer`: Compares a value against constants to select different memory addresses for pointer loading, then performs coordinate interpolation calculations using a loop.
- `interpolate_coordinates`: Decrements a counter and when it reaches zero or below, performs coordinate interpolation calculations on multiple data pairs by comparing and adjusting values based on bit masks, then stores the results back to memory.
- `initialize_memory_block`: Initializes a memory block by writing zero values to a series of memory locations in chunks, continuing until reaching a specific address boundary.
- `initialize_and_loop`: Sets up hardware registers with specific values, clears two memory locations, and executes nested loops that call other routines while incrementing counters until reaching threshold values.
- `frag_bsr_addi_cmpi_blt_rts_2`: Short code fragment that calls another routine, then adds 24 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then returns.
- `frag_bsr_subi_rts_2`: Short code fragment that calls another routine, then subtracts 24 from a fixed memory address, then returns.
- `process_encrypted_data`: Processes encrypted data by performing bitwise XOR operations on values from two tables, using a counter and offset calculations to determine the operation sequence.
- `xor_decrypt_data`: Processes encrypted data by performing bitwise XOR operations on values from two tables, using a counter and offset calculations to determine which operations to execute.
- `xor_encrypt_data_2`: Performs XOR encryption operations on data from two sources, applying the operation repeatedly while incrementing pointers and decrementing a counter, with potential indirect jumps based on processed values.
- `perform_xor_operations`: Contains a loop that decrements a counter, performs bitwise operations on data, and jumps to different addresses based on the calculated offset from a lookup table.
- `xor_and_advance_2`: Performs bitwise XOR operation between a global word value and data at memory addresses, then advances the address pointer by a fixed offset for a specific number of iterations.
- `frag_dbra_bra_addq_movem_rts_2`: Short code fragment that loops back while counting down d5, then jumps to another point in the code, then adds 2 to a2, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_movea_move_eor_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d1, then exclusive-ors d0 into d0, then jumps to another point in the code.
- `frag_move_addq_adda_dbra_rts_2`: Short code fragment that copies the memory at a0 to d0, then adds 2 to d0, then adds d0 to a0, then loops back while counting down d1, then copies a0 to d0, then returns.
- `frag_lea_moveq_move_addi_dbra_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 160 to d0, then loops back while counting down d7, then returns.
- `update_counter_and_bcd`: Decrements a global counter and resets it to 50 when it reaches zero.
- `initialize_and_process_data`: Initializes memory locations with specific values, calls other routines to process data, and uses a loop to repeat operations while incrementing pointers through multiple memory regions.
- `frag_movea_move_addq_adda_dbra_rts`: Short code fragment that copies a4 to a0, then copies a1 to a2, then copies 15 to d7, then copies the memory at a0 to d0, then copies d0 to the memory at a1, then adds 4 to a1, then adds 118 to a0, then loops back while counting down d7, then copies a2 to a1, then returns.
- `shift_and_copy_data`: Copies and shifts data from one memory location to another, processing 16 elements with right arithmetic shift operations.
- `initialize_and_loop_2`: Initializes multiple global variables to zero, waits for raster line synchronization, then enters a loop that modifies memory locations in a structured pattern while counting raster lines.
- `validate_and_copy_string`: Validates a string by checking for a specific character, then copies the entire string to another location if validation passes.
- `frag_lea_clr_cmpa_ble_rts`: Short code fragment that loads the address of a fixed memory address into a1, then clears the memory at a1 (advancing a1), then compares a1 with an address, then branches if the comparison was less or equal, then returns.
- `copy_and_process_data_blocks`: Copies data blocks in a nested loop structure, processes character data through lookup tables, and updates multiple memory locations with shifted values.
- `frag_lea_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies 23 to d7, then copies 46 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `handle_keyboard_input`: Clears keyboard input tracking variables, reads from hardware registers to detect key presses, processes the input through conditional checks, and updates memory locations based on the input values.
- `process_character_data_2`: Processes character data by looking up values in tables, applies bit shifts to results, and stores processed values in two separate memory locations.
- `increment_and_store_character`: Increments a counter and stores a character from one memory location to another when the counter is below a threshold value.
- `initialize_and_setup_objects`: Initializes object data structures, sets up memory pointers, configures hardware registers, and prepares system state for operation.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_channels`: Updates audio channel registers based on state machine processing and handles periodic audio parameter adjustments for multiple channels.
- `update_audio_channels_2`: Loads audio channel data from tables and writes it to hardware registers, updates counters and state variables based on global conditions.
- `update_sprite_data_2`: Loads sprite animation frame data based on a state index, updates position coordinates, and writes the data to DMA and structure fields.
- `update_position_and_state`: Updates position coordinates and processes state transitions based on input values, then writes updated data to DMA and structure fields.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_sprite_data`: Reads a value from a table using a counter and stores it in the structure, then updates DMA and other structure fields based on conditions.
- `wait_for_raster_line_5`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_audio_and_counters`: Calls another routine, sets a bit in a global word, and updates several structure offsets by copying values from tables.
- `process_state_machine_2`: Reads a byte from offset 2 of a structure, masks its upper nibble, and uses the result as an index to jump to different handling routines.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `load_and_divide`: Loads a byte from a fixed memory location into the data register, divides it by three using signed division, swaps the word result, and then compares the quotient with zero or two before branching to different locations.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_and_store_value`: Compares values in a data structure with a reference value, stores the first matching value when comparison fails, and returns immediately.
- `frag_move_rts_6`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_and_limit`: Checks a global variable for zero, sets it to 255 if not zero, subtracts a masked value from a word at offset 16 of the structure in a6, limits the result to a range using bit operations and conditional jumps, then stores the final value.
- `add_and_limit`: Checks a global variable for zero, sets it to 255 if not zero, adds a masked value to a word at offset 16 of the structure in a6, limits the result to a range using bit operations and conditional jumps, then stores the final value.
- `update_animation_state`: Reads a byte from a structure at offset 18, multiplies it by 74, adds that to a table address, and iterates through word pairs in the table until finding a match with a value from the structure.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `adjust_position_and_update`: Loads a word from a structure at offset 24, checks if it's zero, and returns immediately if so.
- `calculate_index_and_store`: Subtracts a value from a word, performs a loop to find a value in a table based on a calculated index, and stores the result into a structure.
- `merge_and_calculate`: Merges nibbles from two bytes into a single byte by masking and ORing them, performs bit shifting and multiplication operations on the result, and updates position values based on the calculations.
- `calculate_and_update_position`: Calculates position values based on input parameters, applies bit operations and multiplication, then updates a structure with calculated results.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_and_bound`: Merges nibbles from two bytes into a single byte by masking and ORing them, performs bit shifting and multiplication operations on the result, calculates a bounded difference value, and updates position values based on the calculations.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `calculate_and_update_difference`: Calculates a difference value from memory locations, performs bit shifts and multiplication, then adds the result to another value before returning.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `update_velocity_and_position`: Reads a byte from a structure, shifts it right by 3 bits, and stores the result in another location.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `accumulate_and_clamp`: Reads a byte from a structure, shifts it right by 4 bits, and adds that result to a value at another offset.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `compute_and_store_byte`: Reads a byte from a structure, shifts it right by 4 bits, multiplies the result by 10, and adds the remainder of the original byte divided by 16 to that product.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `process_state_entry`: Reads a byte from offset 2 of a structure, masks its lower nibble, compares it against several constants, and branches to different handling routines based on the result.
- `process_state_machine`: Reads a byte from offset 3 of a structure, extracts its upper nibble, and uses it as an index to jump to different handling routines.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `decrement_and_store`: Tests a global variable for zero, branches if not zero, loads a byte from offset 3 of structure in a6, masks it with 15, and decrements a counter at offset 34 of the structure in a6.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `update_dma_parameters`: It checks if a value in a structure is divisible by a byte from the same structure, then updates a destination pointer and two word values from the structure, calls another routine twice with different bit settings in a global variable, and finally updates the destination pointer again.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `setup_copper_list`: Configures the copper list address and performs several subroutine calls while updating a global word variable with specific values, then decrements a counter and loops back while the value remains positive.
- `start_copper_list_3`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `copy_and_transform_data`: Copies data from two source locations to two destination locations, transforming the data through a series of shifts and additions before storing it.
- `start_copper_list_4`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 4000 to d0, then loops back while counting down d0, then returns.
- `loop_and_decrement`: Calls several routines in sequence, loads addresses into registers, performs word operations, calls more routines, decrements a counter, and loops back to itself while the counter is positive.
- `decrement_and_loop`: Decrements a global word variable and loops back while the value remains positive, calling another routine during each iteration.
- `decrement_and_wait`: Decrements a global word variable and waits for the raster line until the value reaches zero, then returns.
- `compute_and_accumulate_differences`: Computes differences between corresponding bits of two words, adjusts those differences based on comparison results, and accumulates the adjusted values into a single word.
- `update_copper_list_values`: Updates several values in a data structure by subtracting one value from another, adding a third value, and storing the result back to memory.
