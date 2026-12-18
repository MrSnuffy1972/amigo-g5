# Game 3957 (Hotshot v1.0 2083): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03957). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1325400 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 579 of 579 named (0 author symbols), 579 of 579 described (287 by rule, 288 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3312 of 3312 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 429824 bytes, 212 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9305 of 9305 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 139073 |
| code | 40664 |
| data | 1145597 |
| padding | 66 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 125 | 8 |
| hots | 2 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5889 | 292 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 38 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 244 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 36 |
| main (raw code file, load address unknown) | 1 | 2928 | 212 |

## Cases handled

- Hotshot_v1.0_2083/Hotshot_v1.0_2083.hdf: hard-disk image (AmigaDOS OFS, 1408 blocks): its filesystem parses and all 13 files in it are byte-identical to the extracted tree Hotshot_v1.0_2083_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 3077 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 35 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 88 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Hotshot_v1.0_2083/Hotshot_v1.0_2083_hdf/Hotshot/data/main: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 16 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 6 call target, 6 immediate, 3 address, 1 jump target
- 1 never-loaded region(s), 429824 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `load_and_jump_chip_program`: Saves the current code pointer into a global variable, sets the exception vector table offset to 2 and reloads it into the vector base register, then clears sixteen words starting at the custom coprocessor first instruction fetch address.
- `initialize_and_jump_to_main`: Loads a data pointer into a0 and the constant 1024 into a1, then calls an initialization routine through a function-pointer table.
- `frag_movem_lea_movea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to a1, then copies the memory at a1 (advancing a1) to d0, then copies a1 to the memory at a0, then restores saved registers from the stack, then returns.
- `dispatch_command_by_code`: Saves registers, then compares the value in d0 against eight constants (917, 933, 891, 889, 887, 885, 883, and 903) to select a string pointer in a0; if the code matches 903 it stores a global value into memory via a2 and calls a routine through a function pointer table, otherwise it returns without action.
- `frag_movem_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `invert_byte_and_wait_vpos`: Complements d0, rotates right by one bit, then compares the result against a global byte and the constant 95; if neither matches, it polls the VHPOSR register up to three times waiting for its value to change before returning.
- `frag_movem_movea_jsr_rts_pea_bra_move_a`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### hots

- `enter_superstate`: Enters supervisor mode using a system call, then performs a bitwise XOR operation on a sequence of words in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_system`: Sets the stack pointer to the top of chip RAM, then calls eight subroutines for system initialization (including COPPER/DMA setup, interrupt disabling, table building, and sprite rendering).
- `disable_dma_and_interrupts`: Checks the status register for supervisor privilege and branches if not set, then writes to INTENA to disable interrupts, clears DMACON to stop all DMA channels, re-enables only audio DMA in DMACON, stores a value into a global variable, and jumps to another address.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 9 to d3, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d3, then returns.
- `level_transition_handler`: Flashes the background color, clears game state globals, then checks level progress at offset 45c against value 9 to trigger either a champion display or end-of-level sequence with entity setup and player data loading.
- `compare_value_against_ranges`: Reads a global word at offset 45c and returns immediately with one if it equals 9 or if another global is nonzero; otherwise it computes an index from the global, locates a table entry of three 16-bit range boundaries, and compares the global against each boundary to return one (greater) or zero (less).
- `compare_values_against_ranges`: Reads a global word at offset 1116 and returns immediately if it equals 9 or if another global at 1842 is nonzero; otherwise it computes an index from the value, looks up three range boundaries in a table at 60076, compares the value against each boundary using signed comparisons, and branches to set a flag byte and load a string pointer or jump to another routine depending on which range the value falls into.
- `initialize_two_entity_slots`: Calls a helper routine with a pointer to the entity structure at offset 1428, sets two globals at offsets 1262 and 1264 to 40 and 169 respectively, calls another routine, then copies the entity data.
- `load_entity_data_by_mode`: Calls a helper routine, then compares a global word at offset 1032 against 2.
- `initialize_coppper_and_dma`: Writes two long constants into coppper instruction memory at offsets eb36 and eb3e, then fills six 8-byte coppper list entries starting at eb44 with the address eaec; finally it sets COP1LCH to eaf0, enables DMA via DMACON, and triggers a coppper jump by reading COPJMP1.
- `frag_jsr_lea_move_clr_dbra_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 9999 to d3, then clears the memory at a0 (advancing a0), then loops back while counting down d3, then returns.
- `frag_moveq_lea_clr_dbra_rts`: Short code fragment that loads 31 into d3, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d3, then returns.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 31 into d3, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d3, then returns.
- `decompress_rle_to_chip_memory`: Reads RLE-compressed tokens from the source buffer in a0 and expands them into chip memory starting at 6fd00 across 200 blocks of 40 bytes each; positive count bytes are copied literally, while negative counts (below 129) trigger a repeated-byte fill using the next byte as the fill value.
- `frag_moveq_bra`: Short code fragment that loads 7 into d4, then jumps to another point in the code.
- `copy_word_pattern_to_bitmap`: Uses d0 masked to 6 bits to index a pointer table at global offset 44e, and d3 shifted left by 5 to select a base from a table at ef18; it then copies 16 words per row across 4 rows with a destination stride of 40 bytes between rows and 8000 bytes between column blocks.
- `frag_movem_jsr_addq_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then copies 48 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `update_palette_cycle_and_frame`: Calls several sub-routines for input, scrolling, entity updates, sprite copying, audio, and interrupt handling each frame.
- `handle_keyboard_interrupt`: Checks that the CIAA interrupt is enabled and pending, acknowledges it via INTREQ, verifies the ICR flags, reads the keyboard matrix from CIAA_SDR after calling a routine through an absolute pointer, then sets or clears the corresponding bit in a global byte array at offset 416 based on the scan code and key state before returning through RTE.
- `build_bit_reversal_and_bcd_tables`: First fills a pointer table at ef18 with 200 addresses spaced 40 bytes apart starting from chip memory 6fd00; then generates a 256-byte bit-reversal lookup table at f238 by rotating each index right through carry eight times; finally builds a 100-entry BCD increment sequence at f338 using abcd.
- `frag_move_rts`: Short code fragment that copies 62952 to a fixed memory address, then copies 1 to a fixed memory address (2 times in a row), then returns.
- `update_scroll_and_build_strip`: Decrements a frame counter, and on expiry copies a screen region via a blitter helper, then selects one of eight scroll positions from a pointer table.
- `blt_copy_40_byte_rows`: Configures the Amiga blitter to copy rows of 40 bytes from source address a0 to destination a0 plus 40, with first and last words masked to all-ones and modulo set to 20; starts the transfer via DMACON, polls DMACONR bit 14 until the blit finishes, then disables DMA.
- `blt_copy_with_selectable_function`: Sets up a blitter transfer from a fixed source at f3a4 to destination a0 with full word masks; selects one of four BLTCON0 function values from a table at f39c based on the low bits of d0 and d1, starts the blit for 74 words, polls DMACONR until done, then disables DMA and shifts both d0 and d1 right by one.
- `frag_lea_jsr`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1.
- `insert_sorted_entry_into_table`: Searches a descending table of ten 6-byte entries starting at a fixed address to find the insertion position for a new entry from a1, shifting subsequent entries down in both the word table and a parallel byte table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 65535 to a fixed memory address, then returns.
- `copy_sprite_rows_to_chip_memory`: Checks a global byte at offset 1074; if zero it returns.
- `advance_nested_counters`: Increments a global counter at offset 438 masked by 7; on wrap, increments a second counter at offset 436 masked by 7 and calls a blit routine using a table index; on that second wrap, calls another routine and stores the result masked by 15 into a third global variable at offset 434.
- `blit_repeated_screen_blocks`: Uses d0 as an index shifted left by 2 to look up a source address from a table at 63744, sets the destination to chip memory at a fixed address plus a global offset from 1082, calls a blitter transfer routine, then loops advancing both pointers by 8000 until the destination reaches a fixed address.
- `perform_blitter_memory_transfers`: Tests bit 0 of a2 to select between two paths, each performing up to three sequential blit operations.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then returns.
- `rotate_value_until_bits_match`: Loops up to three times, each iteration shifting d2 left by one bit and calling another routine at a fixed address.
- `frag_move_btst_sne_and_eor_rol_bcc_bset`: Short code fragment that copies a fixed memory address to d0, then tests bit 31 of d0, then sets d1 if the last result was not zero, then masks d1 with 38, then exclusive-ors d1 into d0, then rotates d0 left by 1, then branches if the carry flag is clear, then sets bit 0 of d2, then copies d0 to a fixed memory address, then returns.
- `frag_movem_move_asl_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 7 to d3, then shifts d2 left by 1, then calls another routine, then loops back while counting down d3, then copies d2 to d0, then restores saved registers from the stack, then returns.
- `rotate_global_with_feedback_xor`: Reads a 32-bit global variable, tests its sign bit to produce a mask value of either 0 or 38, XORs that mask into the low word of the global, then rotates the entire result left by one bit.
- `initialize_display_and_dispatch_handler`: Sets the DDFSTRT and DDFSTOP copper registers for horizontal timing, clears a global index word, calls another routine at a fixed address, then sets byte 1 at offset 1 of a table indexed by that global.
- `frag_suba_ori`: Short code fragment that subtracts 37634 from a3, then merges 92 into d0, then merges 192 into d0, then merges 92 into d0, then merges 120 into d0, then merges 92 into d0, then merges 60 into d0, then merges 92 into d0, then merges 122 into d0, then merges 82 into d0.
- `patch_init_and_load_scene`: Patches self-modifying code targets with routine addresses and operand values, stores constants into global variables at offsets 44a, 87a, 86c, and 864, then calls several initialization helpers with d0 set to 37b, 0, 1, and 99.
- `patch_init_and_check_flag`: Patches self-modifying code targets with addresses and operand values, stores constants into globals at offsets 44a, 87a, and BFA0/BFA8, then calls initialization helpers with d0 set to 379 and 1.
- `initialize_game_state_and_patch`: Patches several self-modifying code targets with routine addresses and constants, initializes multiple global state variables including setting flags and counters, then calls a sequence of subroutines for input setup, entity initialization, and display configuration; conditionally calls additional routines based on a global flag and bit test.
- `patch_init_and_branch_on_mode`: Patches self-modifying code targets with addresses and operand values, stores constants into globals at offsets 44a, 87a, 484, 86c, 864, and 886, then calls two initialization helpers.
- `initialize_game_state`: Calls an initialization routine twice, sets three global word variables to one, then calls a routine with the value forty-one as its argument.
- `initialize_alternate_level_state`: Patches self-modifying code targets with routine addresses and constants, sets several global variables to initial values including flags and counters, then calls subroutines for entity setup, input initialization, and display configuration; conditionally branches based on a comparison of a global word against itself.
- `patch_init_and_check_flag_variant`: Patches self-modifying code targets with addresses and operand values, stores constants into globals at offsets 44a, 87a, 484, BFA0, and BFA8, then calls initialization helpers with d0 set to 375 and 1.
- `initialize_display_and_load_graphics`: Sets DDFSTRT to 56 and DDFSTOP to 208 for display geometry, sets a global flag to 255 and stores 5458 at offset 1082, then conditionally calls a setup routine if a byte at 1218 is nonzero, sets another flag to 255, and calls three routines in sequence to decompress graphics data from a source buffer into chip memory.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_moveq_move_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then loads 5 into d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `copy_chip_memory_to_chipset_buffer`: Loads a source pointer from a global variable and copies data into chip RAM at a fixed address in a nested loop of 8 rows by 4 blocks.
- `setup_two_player_entity_slots`: Calls initialization routines, clears several global state bytes, sets up two player entity structures by copying seven bytes from a template table into each slot, configures display parameters for each player including scroll offsets and color registers, and calls rendering and input setup subroutines for both players.
- `frag_jsr_move_cmp_beq_eori_tst_bne_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then exclusive-ors 1 into a fixed memory address, then branches if the last result was zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `init_round_and_poll_input`: Clears several global state bytes, sets one to 49 and another to 1, then conditionally writes 6 to a third global based on a flag at offset 1218.
- `read_keyboard_and_process_keycode`: Reads a byte from a global at offset 1221 and tests bit 7.
- `frag_move_cmp_beq_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 8, then branches if the last result was zero, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_and_lea_jsr_addq_bra`: Short code fragment that copies a fixed memory address to d4, then masks d4 with 255, then loads the address of a fixed memory address into a2, then copies d0 to an indexed entry from a2, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `write_period_characters_and_call_writer`: Stores eight ASCII period characters (byte value 46) into a fixed buffer address using a dbra loop, then sets d4 to 2059 and d5 to a fixed address before calling another routine at a fixed address with a2 pointing to a source string.
- `frag_move_lea_jmp`: Short code fragment that copies 2061 to d4, then copies an address to d5, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 6000 to d3, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 32767 to d3, then jumps to another point in the code.
- `frag_move_or_and_dbra_rts`: Short code fragment that copies a fixed memory address to d3, then merges 12288 into d3, then masks d3 with 32767, then loops back while counting down d3, then returns.
- `frag_btst_bne_moveq_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_btst_bne_moveq_rts_move`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then returns, then copies 255 to d0, then returns.
- `frag_move_lea_clr_jmp`: Short code fragment that copies an address to d5, then copies 273 to d4, then loads the address of a fixed memory address into a2, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lea_clr_jmp_2`: Short code fragment that copies an address to d5, then copies 7953 to d4, then loads the address of a fixed memory address into a2, then clears the memory at an offset from a2, then jumps to another point in the code.
- `validate_and_match_text_buffer`: Scans an 8-byte buffer in a2, replacing periods with spaces and counting them; if exactly eight spaces are found it copies a replacement string from a table indexed by a global word.
- `frag_move_rts_3`: Short code fragment that copies 1 to d0, then copies d0 to a fixed memory address (3 times in a row), then copies 0 to d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `update_three_entity_state_machines`: Initializes d7 to zero and loads a pointer to a state structure at offset 1850 into a6.
- `configure_blitter_for_fill_transfer`: Clears BLTCON0, sets BLTAH to 38, clears BLALOW, sets both BLA and BLB modulo to 65535, loads source pointer a1 into BLTPTH and destination pointer a2 into BLTDPTH, sets BLTSIZE to 2544 for a large transfer, enables DMA via DMACON set to 33856, writes 577 to BLTCON1, then branches to another routine.
- `blit_single_line_to_destination`: Configures the Amiga blitter for a single-line transfer by setting BLTCON0 to 2544, BLTDMOD to 38, and source and destination pointers from a1 and a2.
- `blit_fragment_block`: Configures the Amiga blitter for a single-line transfer with source in a1, destination and B pointers from a2, and function code from d0, then sets BLTSIZE to 577 lines and DMACON to start the blit.
- `frag_move_bra_3`: Short code fragment that copies d5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_jsr_beq_bra`: Short code fragment that copies d5 to a fixed memory address, then calls another routine, then copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_move_ext_lsr_lsl_lea_movea_rts`: Short code fragment that copies d4 to d1, then sign-extends d1, then shifts d4 right by 8, then sign-extends d4, then shifts d1 left by 5, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a1, then loads the address of an indexed entry from a1 into a1, then returns.
- `draw_fragment_block`: Masks d0 to 8 bits, subtracts 32, shifts left by 3 to index into a table at an absolute address, then reads two word-sized values from global variables.
- `fill_pixel_rows_with_pattern_byte`: Tests the low bits of d0 and d1 to compute a mode value in d3, then loops 8 times writing one byte per iteration into memory at a2 with a stride of 40 bytes.
- `frag_move_lea_jmp_2`: Short code fragment that copies an address to d5, then copies 2060 to d4, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_move_lsr_jsr`: Short code fragment that copies an address to a fixed memory address, then copies d0 to the stack, then shifts d0 right by 8, then calls another routine, then copies the top of the stack to d0.
- `frag_and_move_lsr_jsr`: Short code fragment that masks d0 with 255, then copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0.
- `frag_and_cmp_blt_addq_add_jmp`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 7 to d0, then adds 48 to d0, then jumps to another point in the code.
- `frag_lea_move_clr_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0, then copies 9 to the memory at an offset from a0, then copies 10 to the memory at an offset from a0, then clears the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `tick_bcd_timer_and_update_display`: Decrements a BCD timer stored across bytes at offsets 2, 3, and 4 of a global structure every eight frames using an increment-and-mask counter, propagating borrows between the BCD digits via sbcd.
- `copy_word_grid_via_lookup_tables`: Masks the low nibble of d0 to index a pointer table at an absolute address, and uses the byte at offset 10 of a0 (low byte for one table, high byte shifted right by 8 for another) to resolve two base pointers through separate lookup tables.
- `accumulate_joypad_bits_from_cia`: Loops six times advancing d0 by 2 (from 0 to 12) without using the value, then reads the CIAA_PRA register into d0, masks it with the bitmask 192 to extract two fire-button bits, inverts those bits with EORI, and ORs the result into d1 which was initialized to zero.
- `frag_jsr_tst_beq_rts`: Short code fragment that calls another routine, then tests d1, then branches if the last result was zero, then returns.
- `frag_jsr_tst_bne_rts`: Short code fragment that calls another routine, then tests d1, then branches if the last result was not zero, then returns.
- `poll_keyboard_and_map_scancode`: Calls a helper routine twice, then reads the keyboard data register via another call; if the result is negative it stores the value into a global word at offset 870.
- `scan_table_for_set_bit`: Loops from index 29 down to 0, reading a byte from a table and using its low 3 bits as a bit number and bits 3-7 (shifted right by 3) as a row index into a second table at an absolute address.
- `move_bytes_via_pointer_registers`: Performs a sequence of seven data movements: loads a long from an indexed address using a5 and d3, moves a byte through a6 and a3 with pre-decrement addressing, stores a long from offset 3736 of a0 onto the stack pointed to by a3, reads a byte from a1 into d4, copies a byte within a3 into d0, stores a long from a4 onto the stack at a0, and loads a byte from an indexed address using a4 and d1 into d3.
- `frag_tst_beq_clr_rts_move_lsl_lea_movea`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears d0, then returns, then copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to a2, then jumps to the address in a2.
- `frag_move_jsr_btst_bne_bset_rts`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then sets bit 4 of d0, then returns.
- `frag_move_jsr_btst_bne_bset_rts_2`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then sets bit 4 of d0, then returns.
- `translate_input_bits_to_flags`: Takes a 16-bit value in d1, extracts bits 1 and 9 directly and bits 0 and 8 after a conditional XOR transform (masking with 514 then shifting right by 1), and conditionally sets bits 3, 2, 1, and 0 of d0 based on whether each extracted bit is set.
- `frag_move_lea_bra`: Short code fragment that copies a2 to a fixed memory address, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_move_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a2, then copies a fixed memory address to d3, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1), then subtracts 1 from d3, then branches if the last result was not zero, then returns.
- `copy_two_byte_blocks_from_table`: Reads a global index, multiplies it by 8 to offset into a pointer table at an absolute address, then copies 123 bytes from the first resolved source pointer to a destination buffer and another 123 bytes from the second source pointer (at offset 4 in the table entry) to a second destination buffer.
- `copy_six_records_from_indexed_table`: Reads a global byte, masks it with 15, multiplies by 12 to compute an offset into a source table at an absolute address, then calls a copy subroutine six times in sequence for six destination buffers spaced apart in memory, each receiving data from the same computed source offset.
- `copy_five_records_from_indexed_table`: Reads a different global byte, masks it with 7, multiplies by 12 to compute an offset into the same source table at an absolute address, then calls a copy subroutine five times in sequence for five destination buffers spaced apart in memory, each receiving data from the computed source offset.
- `frag_move_rts_4`: Short code fragment that copies the memory at a2 to the memory at a1 (advancing a1), then copies the memory at an offset from a2 to the memory at a1 (advancing a1), then copies the memory at an offset from a2 to the memory at a1, then returns.
- `frag_move_rts_5`: Short code fragment that copies d0 to a fixed memory address (6 times in a row), then returns.
- `frag_move_rts_6`: Short code fragment that copies d0 to a fixed memory address (6 times in a row), then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `reset_state_and_copy_entity_data`: Loads the address of the entity structure at offset 1634 into a2, pushes it and d0 onto the stack, calls a helper routine to store the pointer, then calls two more routines.
- `init_entity_frame_data`: Stores a pointer from one global into another, sets a global to a fixed constant, computes an aligned offset from two globals and stores a pointer into a table at that offset, then writes the value 24 to two globals, sets a flag byte, calls another routine with argument 4 in d0, and sets a final flag.
- `copy_sprite_rows_from_source_buffers`: Checks two global counters; when the first is nonzero it decrements the second counter and, on reaching zero, calls a helper routine.
- `compose_bitmask_overlay_grid`: Calls a helper routine, then computes a shift amount from a global word (add 8, mask to 4 bits for the shift count, shift right by 3 and mask to even for a row offset).
- `copy_longword_grid_from_source`: Computes an offset from a global word (add 8, shift right 3, mask to even) into a large source area at an absolute address, then copies 24 longwords per row across 4 rows with a stride of 40 bytes between rows in the source and 960 bytes between rows in the destination.
- `process_sprite_transfer_queue`: Processes pending sprite transfers by popping entries from a stack-like source buffer pointer list and copying four rows of pixel data (each row spaced 32768 bytes apart) into chip memory at an offset given by a global word, advancing the destination pointer after each entry.
- `clear_counter_on_odd_values`: Tests a global byte for zero and exits if it is zero, then compares a second global word against 3, 5, and 7; if it matches any of those three values it clears the second global to zero, otherwise it returns without modifying anything.
- `execute_sprite_command_list`: Calls several helper routines for setup, then reads three longwords from a command stream pointer stored in a global variable and advances that pointer.
- `copy_bitmap_block_rows`: Reads a word from a global variable, subtracts 24, shifts left by 2 to index into a pointer table at an absolute address, and loads the resulting pointer.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a2, then copies 424 to d3, then clears the memory at a2 (advancing a2), then loops back while counting down d3, then returns.
- `write_byte_to_sprite_cells`: Computes an offset from registers d2 and d3 to index into a table at an absolute address.
- `decompress_tile_data_to_buffer`: Calls a helper routine, then loops over four entries comparing a byte from a global array against a value in d0.
- `fill_sprite_pattern_buffer`: Writes the byte value 64 (64) six times, then a zero byte, then six more bytes of 64, repeating this pattern five times with a stride of 17 bytes between each repetition, filling a region starting at an absolute address.
- `frag_lea_moveq_move_subq_bpl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a2, then loads 4 into d1, then loads 2 into d0, then copies 65 to an indexed entry from a2, then subtracts 1 from d0, then branches if the last result was not negative, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d1, then returns.
- `fill_block_and_copy_word_data`: Writes the byte value 66 (decimal) repeatedly in a nested loop structure: an innermost loop of 3 iterations writing bytes with a 2-byte gap skip, a middle loop of 4 iterations skipping 1 extra byte, and an outer loop of 3 iterations skipping 3 extra bytes, all targeting a fixed address.
- `copy_word_data_to_destination`: Copies words from a fixed source table at an absolute address into the buffer pointed to by a1.
- `toggle_screen_and_wait_vbi`: Toggles bit 0 of a global flag to select between two screen buffer addresses, stores the alternate address into a global pointer, and calls several subroutines.
- `dispatch_frame_with_parity_toggle`: Loads the address of a buffer at offset 1428 into a2, toggles bit 0 of a global flag at offset 1217, and selects an alternate buffer at offset 1634 when the old value was set.
- `dispatch_frame_with_parity_toggle_2`: Calls an initial subroutine, toggles bit 0 of a global flag at offset 1217, and conditionally calls two additional subroutines when the old value was set.
- `frag_bchg_beq_move_lea_bra`: Short code fragment that flips bit 0 of a fixed memory address, then branches if the last result was zero, then copies 1634 to a fixed memory address, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `dispatch_frame_unconditional_pipeline`: Stores a constant 1428 into a global word at offset 2166, loads the address of a buffer at offset 1634 into a2, pushes it on the stack, and calls eleven subroutines in sequence.
- `dispatch_frame_with_parity_and_flag`: Loads a buffer address at offset 1428 into a2, toggles bit 0 of a global flag at offset 1217, and selects an alternate buffer at offset 1634 when the old value was set.
- `frag_bchg_beq_move_lea_bra_2`: Short code fragment that flips bit 0 of a fixed memory address, then branches if the last result was zero, then copies 1634 to a fixed memory address, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `dispatch_frame_unconditional_extended`: Stores a constant 1428 into a global word at offset 2166, loads the address of a buffer at offset 1634 into a2, pushes it on the stack, and calls twelve subroutines in sequence.
- `blit_bitmapped_graphics_layer`: Checks a global flag and returns if nonzero.
- `configure_sprite_pair_from_flags`: Tests bit 0 of a global flag word: if clear, stores a default longword value split into two global words; if set, stores an address-based longword and calls a helper routine with that address.
- `build_sprite_attribute_bytes`: Reads two words from a table at an absolute address indexed by d0, adds constants to them, and stores the results as bytes into a structure pointed to by a0.
- `frag_move_or_bne_tst_movea_jmp_rts`: Short code fragment that copies a fixed memory address to d0, then merges a fixed memory address into d0, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a2, then jumps to the address in a2, then returns.
- `dispatch_next_state_handler`: Calls a helper routine, masks the result with 31 and stores it at offset 1272, then uses the low nibble to index a lookup table for an offset value.
- `update_scroll_phase_and_step`: Increments a global word counter masked to values 0 through 3, cycling every four ticks.
- `update_scroll_and_cycle_phase`: Compares a scroll position word at offset 1262 against a target at offset 1276; if they match, sets a flag word at offset 1268 to one and jumps to another handler.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `advance_frame_counter_check_flag`: Increments a global word counter at offset 1270, masks it with 7, and stores the result back; if the masked value is zero it loads a routine address into a global pointer at offset 1248 then jumps to a shared handler.
- `update_scroll_and_level_state`: Reads a global flag word and tests bit 4; if clear, it resets several state variables, computes an offset into a data structure using a lookup table indexed by a nibble of the flag word, increments a counter at that location, stores the pointer, loads two words from a second table indexed by another global value, calls a subroutine with argument 5, copies a global to another offset, and cycles a modulo-4 counter.
- `advance_scroll_position_with_bounds_check`: Checks a global byte flag and a signed word value for early exit, then selects a step of either 2 or -2 based on another global word.
- `compute_scroll_offset_from_table`: Takes an index from d0, masks it, and uses it to look up a pair of word values from a table indexed through a global pointer.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `copy_longword_triples_to_grid`: Copies three consecutive longwords from the source pointed to by a0 into each entry of the destination grid pointed to by a1.
- `reset_tile_state_and_rebuild_grid`: Clears several global state variables, sets a counter to three, then calls a routine that copies four rows of tile data from a source map table at an 8000-byte stride and checks occupancy by testing each row for non-zero tiles against boundary conditions.
- `frag_jsr_and_or_move_clr_rts`: Short code fragment that calls another routine, then masks d0 with 1, then merges 65528 into d0, then copies d0 to a fixed memory address, then clears a fixed memory address (4 times in a row), then returns.
- `process_main_game_loop_frame`: Checks multiple global flags to determine the current game state, reads coordinate data from a table, scans four entity slots for active status using a loop, computes scroll positions based on direction and velocity values, updates display parameters including copper list addresses, and dispatches to sub-handlers based on bit patterns in a control word.
- `queue_bitmap_row_copy_parameters`: Loads a pointer to a global parameter block at an absolute address and checks whether the word in d4 matches two specific offsets within that block, branching to return zero if so.
- `copy_word_rows_to_bitmap_plane`: Masks d5 with 248 to index into a pointer table at an absolute address, then copies words from a source buffer (pointed to by a global variable, offset by 320 if bit 3 of the masked value is clear) into the destination.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then loads the address of the memory at an offset from a5 into a5.
- `copy_map_tiles_to_framebuffer`: Checks a remaining-count field at offset 8 of the structure in a5 and returns if zero, otherwise loops that many times copying one word from a source map table into the destination framebuffer for each of four rows spaced 8000 bytes apart, calling a blitter setup routine before each row.
- `blt_copy_and_check_map_tile`: Configures the Amiga blitter with source and destination pointers, first-word masks of all-ones, modulo values of 38 for both A and D channels, control registers setting a copy function, and a height from d0, then starts DMA and polls DMACONR until the blitter finishes.
- `process_turn_and_render_tiles`: Checks a global flag; if set it clears the flag, otherwise it reads two signed velocity values and counts how many exceed 2 in absolute value to determine whether movement occurred.
- `frag_add_and_lea_move_rts`: Short code fragment that adds 16 to d0, then masks d0 with 31, then adds d0 to d0, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to d0, then returns.
- `frag_lea_tst_beq_move_jsr_addq_rts`: Short code fragment that loads the address of a fixed memory address into a4, then tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a fixed memory address, then calls another routine, then copies 5 to a fixed memory address, then adds 4 to a7, then returns.
- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `process_active_entity_state`: Reads a global identifier and branches based on whether it matches a value at offset 54 of a global structure; if not, it loads an entity pointer from another global, checks a field at offset 66 for nonzero, stores that field to a global variable, calls a routine with the entity in a4, and writes 5 to offset 82 of the entity.
- `update_fragment_position_and_drift`: Computes the absolute differences between two 16-bit fields at offsets 68 and 66 of the structure in a4 and corresponding global variables; if both are within 6, stores signed deltas into globals, resets offset 72 to zero, sets offsets 80 and 82 to 20 and 5, calls a blit configuration routine with function code 6, then jumps to a screen update handler.
- `accumulate_difference_table_values`: Computes the absolute difference between two global values and corresponding fields at offsets 68 and 66 of the structure in a4, determining direction flags for each.
- `frag_lsr_rts`: Short code fragment that shifts d3 right by 2, then shifts d2 right by 2, then returns (2 times in a row).
- `update_periodic_accumulator_counter`: Checks a global flag and increments a counter masked to 6 bits, resetting it when it reaches 20.
- `frag_bsr_move_addq`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address, then adds 1 to a fixed memory address.
- `copy_tiles_and_check_occupancy`: Copies four rows of tile data (four words per row at 40-word stride, with an 8000-byte offset between iterations) from a source map table into a destination buffer, masking each word with precomputed bit patterns derived from two coordinate values.
- `validate_and_clear_coordinate_pair`: Reads a word from the address in a0 and checks if d0 is between 136 and 151 inclusive and d1 plus 8 is between 17 and 254 inclusive.
- `clear_bit_in_global_flag_word`: Checks if a global variable equals 3 or 7 to determine a bit index of 2 or 6 respectively, or 0 otherwise.
- `generate_interpolated_coordinate_sequence`: Calculates start and end coordinates based on global values and a mode flag, then iteratively generates intermediate coordinate pairs.
- `frag_jsr_move_st_addq_rts`: Short code fragment that calls another routine, then copies 6 to d0, then calls another routine, then sets a fixed memory address to all ones, then adds 8 to a7, then returns.
- `compute_offset_and_check_state`: Calls another routine, shifts d3 left by 3 and adds 10 to produce an offset stored into a global word.
- `frag_move_st_clr_jsr_addq_rts`: Short code fragment that copies 4 to a fixed memory address, then copies 1 to a fixed memory address, then sets a fixed memory address to all ones, then clears a fixed memory address, then copies 12 to d6, then calls another routine, then adds 8 to a7, then returns.
- `frag_jsr_move_eori_bra`: Short code fragment that calls another routine, then copies d3 to the stack, then exclusive-ors 8 into d2, then calls another routine, then jumps to another point in the code.
- `frag_jsr_move_not_tst_beq_bra`: Short code fragment that calls another routine, then copies d3 to the stack, then inverts a fixed memory address, then copies 17 to d0, then tests a fixed memory address, then branches if the last result was zero, then copies 15 to d0, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d2, then jumps to another point in the code.
- `negate_scroll_and_update_position`: Saves d0 and d2 on the stack, calls two routines, then negates and doubles a global scroll variable at offset 580.
- `set_scroll_from_input`: Saves d0, calls two subroutines, computes scroll offsets from d2 and d3 by shifting left 3 bits and storing to global variables at offsets 574 and 576, then calls a third routine and sets a flag byte.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies 15 to d1, then copies 12 to a fixed memory address, then jumps to another point in the code.
- `update_scroll_and_draw_hud`: Stores two incoming values into self-modifying code operands, then if a global mode variable does not equal ten, calls several subroutines including one that copies tiles and checks occupancy, sets a flag byte, invokes an indirect routine via a self-modified pointer, clears the flag, and resets a scroll value to -1.
- `frag_move_bra_4`: Short code fragment that copies 65532 to d2, then jumps to another point in the code.
- `negate_vertical_scroll_update_row`: Saves d2 on the stack, calls two routines, then negates and doubles a global scroll variable at offset 582.
- `scale_index_set_direction_and_copy`: Calls another routine, shifts d3 left by 3 and stores the result to a global word at offset 4A4.
- `frag_move_addq_lsl_lea_bra`: Short code fragment that copies 3 to a fixed memory address, then copies the top of the stack to d0, then adds 1 to d0, then shifts d0 left by 3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_jsr_lsl_addq_bra`: Short code fragment that calls another routine, then shifts d2 left by 3, then adds 3 to d2, then jumps to another point in the code.
- `scale_coordinates_store_and_render`: Calls another routine, shifts d2 left by 3 and subtracts 5 to store a horizontal coordinate at offset 574, then shifts d3 left by 3 and subtracts 2 to store a vertical coordinate at offset 576.
- `compute_scroll_wrap_offset`: Calls a routine that returns a value in d2, scales it left by 3, adds 8 to a global position word, subtracts the scaled value, and compares the result against 9.
- `compute_scroll_offset_update_entity`: Calls a routine that returns a value in d2, scales it by 8, subtracts it from a global position plus 8, and if the result exceeds 7 wraps it by subtracting 5 and negating into a scroll offset at offset 1410 while adding 2 to the scroll variable at offset 1408; otherwise branches away.
- `store_scaled_entity_data_pointers`: Uses the lower byte of d0 shifted left by 3 as an index into a global base address to locate a data structure.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads 1 into d0, then jumps to another point in the code.
- `frag_lea_move_movea_addq_jmp`: Short code fragment that loads the address of a fixed memory address into a2, then copies 129 to d0, then copies a fixed memory address to a5, then copies d0 to the memory at a5, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d0, then adds 1 to d0, then jumps to the address in a2.
- `allocate_slot_and_initialize_state`: Scans a table starting at a fixed address for an empty slot marked by a zero byte at offset 17 within a stride of 8 bytes.
- `frag_lea_cmp_beq_exg_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then compares d1 with 1, then branches if the last result was zero, then exchanges a0 and a1, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `allocate_alternate_slot_and_increment`: Similar to the previous allocation routine, this scans a table starting at a fixed address for an empty slot using a stride of 8 bytes.
- `copy_block_data_and_initialize_grid`: When a global counter is non-negative, it copies a large block of words from a source table to a destination buffer using interleaved offsets.
- `add_bcd_values_and_dispatch`: Reads three words from offsets 0, 2, and 4 of the structure in a5, clears them, and performs BCD addition with a fourth word at offset 6.
- `frag_move_bsr`: Short code fragment that copies a fixed memory address to d4, then copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to d0.
- `frag_move_lsr_and_add_jsr`: Short code fragment that copies d0 to d7, then shifts d0 right by 4, then masks d0 with 15, then adds 48 to d0, then calls another routine, then copies d7 to d0, then masks d0 with 15, then adds 48 to d0.
- `frag_tst_bmi_bne_move_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then branches if the last result was not zero, then copies an address to d5, then jumps to another point in the code, then returns, then copies an address to d5, then jumps to another point in the code, then copies an address to d5, then jumps to another point in the code.
- `convert_value_to_digit_bytes`: Multiplies a value in d6 by a global variable, divides the product by 10000 to extract a hundreds-of-thousands digit and a remainder, then divides the remainder by 100 to get two more digits.
- `store_digits_and_update_counter`: Selects one of three destination structures based on a global mode variable and bit tests, then writes the digit bytes from d2, d1, and d0 into that structure.
- `fill_horizontal_mask_bytes`: Loads a base address into a2, calls a routine with a global word as argument, then reads two signed globals at offsets 582 and 580, takes their absolute values, sums them, shifts right by 1, and masks to 3 bits.
- `frag_and_lsl_movea_jmp`: Short code fragment that masks d0 with 7, then shifts d0 left by 2, then copies an indexed entry from a2 to a2, then jumps to the address in a2.
- `frag_moveq_bra_3`: Short code fragment that loads 32 into d0, then loads 24 into d5, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 32 into d0, then loads 24 into d5, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 41 into d2, then copies an address to d5, then jumps to another point in the code.
- `advance_frame_counter_modulo_four`: Sets d2 to 37 and loads a blit constant into d5, then increments a byte at offset 514 masked to 0–3.
- `update_display_scroll_and_render`: Updates a global frame counter masked to 0-3, then builds a display list of pointer entries for blit operations using source pointers from a table indexed by a scroll offset.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 3 to a fixed memory address, then returns.
- `set_display_field_value`: Chooses between two base addresses for a source structure and a destination pointer based on a global variable compared to 2.
- `frag_subq_bne_st_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `copy_display_block_on_vsync`: When a global mode equals 7, waits for VPOSR bit 0 to clear and then for the vertical beam position to reach at least 164.
- `blend_masked_word_pairs`: Loops over 4 rows, each processing d0+1 words.
- `blend_masked_word_pairs_fixed`: Similar to the variable-width blend routine but processes a fixed 7 words per row across 4 rows.
- `frag_tst_bne_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_bne_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero.
- `check_round_transition_conditions`: Tests a global flag word at offset 1404; if nonzero, calls a helper routine and clears that flag, then stores -1 to two other globals.
- `copy_tile_block_from_template`: Checks a global flag word and returns if zero, otherwise reads a coordinate word from another global, splits it into low and high bytes to index into a pointer table and compute a destination address.
- `check_transition_and_audio_flags`: Tests a global byte flag and branches if nonzero, then tests another global byte and returns if zero; otherwise calls two subroutines, checks a third global word for zero, sets two global bytes to all-ones if nonzero, and jumps to another address.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones (3 times in a row), then returns.
- `check_round_transition_conditions_2`: Tests several global flags and counters in sequence, returning early if any guard condition fails; when all guards pass it sets a global flag word at offset 1404 to -1, stores -1 to two other globals, and calls a helper routine.
- `frag_cmpi_beq_bne`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then branches if the last result was not zero.
- `initialize_audio_volume_fade`: Calls another routine with argument 18, stores the value 397 into a global variable at 2190, clears the word at 2192 and AUD0VOL. If bit 0 of the flag at 2188 is clear it sets the counter at 2186 to 20 and clears the active flag at 2184.
- `update_audio_volume_fade`: Manages an audio volume fade-out by decrementing a counter at 2192 and writing it to AUD0VOL each call.
- `frag_tst_bne_move_cmp_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then copies d1 to a fixed memory address, then subtracts 2 from a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_tst_bne_move_cmp_beq_subq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then copies d1 to a fixed memory address, then subtracts 6 from a fixed memory address, then jumps to another point in the code.
- `adjust_audio_period_by_index`: Reads a global index variable and if it is nonzero and less than another global limit, computes (5 minus the index) multiplied by 49, subtracts that from 397, and stores the result into a global variable at 2190 which controls audio period.
- `frag_move_cmp_bcc_mulu_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the carry flag is clear, then copies a fixed memory address to d0, then multiplies d0 by 6 (unsigned), then jumps to another point in the code.
- `frag_move_sub_bpl_neg_mulu_bra`: Short code fragment that copies a fixed memory address to d0, then subtracts 120 from d0, then branches if the last result was not negative, then negates d0, then multiplies d0 by 5 (unsigned), then jumps to another point in the code.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then copies d0 to a fixed memory address, then returns, then copies 2 to a fixed memory address, then copies d0 to a fixed memory address, then returns, then copies 4 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 8 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `play_audio_channel_samples`: Processes four audio channels sequentially, reading sample indices from global variables and configuring hardware registers for period, length, control, and volume.
- `update_missile_display_state`: Checks several global flags at offsets 4A8, 4AA, 53E, 540, and 542 before updating a display counter at offset 540; when conditions are met it decrements counters at offsets 540 and 53E, advances a pointer at offset 544 by 40 bytes, and tail-calls another routine to copy word data from a fixed source table into the buffer at that pointer.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_subq_cmpi_bge_addq_movea_suba_move`: Short code fragment that subtracts 1 from a fixed memory address, then compares a fixed memory address with 32, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then copies a fixed memory address to a1, then subtracts 40 from a1, then copies a1 to a fixed memory address, then jumps to another point in the code.
- `initialize_bitplane_data`: Clears a global word at offset 542, checks a flag at offset 4A8 and exits if zero, then copies a 10-byte record from a source table at absolute address 38AD2 into a destination buffer pointed to by a pointer stored at either offset 60C or 6DA depending on whether the value at offset 502 equals 1.
- `update_color_cycle_state`: Clears a six-byte structure, then if a global flag is nonzero increments a frame counter modulo 6 and reads a word from a lookup table indexed by the result.
- `periodically_copy_grid_blocks`: Increments a global counter and masks it with 7; if nonzero it returns immediately.
- `select_and_copy_grid_block`: Selects a source table based on two global flags, optionally calls another routine with value 7 and restores registers, then reads a word from the chosen table indexed by d0 doubled, shifts it left by 2 to form an offset into a pointer array in a3, loads the resulting pointer into a1, calls a block-copy subroutine, and advances a2 by 18 bytes.
- `copy_word_grid_block`: Copies words from a source array pointed to by a1 into a destination grid pointed to by a2 using nested loops of 4 rows and 7 columns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `render_bitplane_from_pattern`: Increments two modulo-4 counters at offsets 490 and 494 in a global structure, selects a source pattern row by multiplying the second counter by 160 into a table at absolute address 39112.
- `periodically_update_scroll_offset`: Checks that a flag at offset 4AA is zero, then increments a counter at offset 48C masked to 4 bits and exits if nonzero.
- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address, then returns.
- `frag_cmpi_beq_addq_jmp`: Short code fragment that compares a fixed memory address with 160, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `copy_word_triples_to_buffer`: Loops 12 times reading three consecutive words from a global source array at address a fixed address, writing them sequentially into a global destination buffer at address a fixed address, then calls another routine each iteration before decrementing the loop counter.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 65535 to d1, then jumps to another point in the code.
- `iterate_and_update_word_array`: Loops 12 times over a word array starting at a fixed address, reading pairs of words into d3 and d2, calling another routine with those values and zero in d4, then incrementing the second word by 1, storing it back, reading the next word into d4, calling the same routine again, and advancing through the array via dbra.
- `manage_bitplane_display_state`: A large multi-path routine that first handles a bit-clearing loop using registers d2-d4 to set or clear individual bits across 4 planes with stride 8000.
- `frag_move_btst_bne_subq_bpl_cmpi_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then compares a fixed memory address with 7, then branches if the last result was not zero, then copies 16 to d0, then jumps to another point in the code.
- `read_joystick_direction_bits`: Calls another routine twice to read joystick data, combining bits from the first result by masking with 4 and 16 and conditionally doubling based on bit 0.
- `update_aim_direction_and_fire`: Reads two joystick inputs via a shared input routine, computes a horizontal direction offset (base 16, adjusted by comparing masked coordinate values at offsets 1294/1396 and 1296/1398) stored at offset 1322, and a fire button value (low nibble of the second joystick read ORed with 16) stored at offset 1324, then returns the horizontal direction.
- `frag_subq_bpl_move_and_clr_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies a fixed memory address to d0, then masks d0 with 15, then clears a fixed memory address, then returns.
- `decrement_timer_scan_table_find_entry`: Decrements a global timer at offset 526; if still non-negative it returns.
- `check_state_and_set_flag`: Loads a base address into a0, compares a global word at offset 502 with 1 and branches if not equal.
- `frag_cmpi_bcs_move_bra`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is set, then copies 14 to d0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 2 to d0, then jumps to another point in the code.
- `frag_tst_beq_btst_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests bit 1 of d0, then branches if the last result was zero, then copies 0 to d0, then jumps to another point in the code.
- `frag_cmpi_bcs_move_bra_2`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is set, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 14 to d0, then jumps to another point in the code.
- `frag_clr_cmpi_beq_jsr_and_subq_or_bra`: Short code fragment that clears d2, then compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then masks d0 with 14, then subtracts 2 from d0, then merges 8 into d0, then jumps to another point in the code.
- `frag_tst_bmi_jsr_and_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then masks d0 with 6, then masks d0 with 2, then jumps to another point in the code.
- `frag_addq_move_jmp`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies d2 to d0, then jumps to another point in the code.
- `frag_move_beq_cmp_bcs_addq_bra`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with 82882, then branches if the carry flag is set, then compares d0 with 83106, then branches if the carry flag is set, then adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_clr_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address (4 times in a row), then calls another routine, then returns.
- `toggle_disk_drive_led`: Sets bit 7 of d4, arithmetic-shifts d1 right by 8 and exits if zero.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `process_byte_from_queue`: Checks that a flag at offset 8AE is zero, then reads a byte from a buffer pointed to by a pointer at offset 8A6, advances the pointer by 1, and decrements a count word at offset 8AA. When the count reaches zero it pushes the byte onto the stack, checks a word at offset 8AC, and either branches or calls another routine depending on whether that word is zero.
- `frag_bsr_move_movem_rts`: Short code fragment that calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `sum_words_and_check_result`: Calls another routine, then loads 127 into d1 and uses it as a loop counter to sum 128 longwords from memory starting at offset 28 of a structure in a0.
- `frag_move_lea_rts`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then copies a0 to a fixed memory address, then returns.
- `frag_bsr_cmp_bne_move_bra`: Short code fragment that calls another routine, then compares d1 with a fixed memory address, then branches if the last result was not zero, then compares d2 with a fixed memory address, then branches if the last result was not zero, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `update_disk_drive_state`: Stores three input words into global variables, then toggles bits in the CIAB Port B data register to control disk drive motor and select lines.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `configure_disk_and_scan_table`: Writes values to DSKSYNC, ADKCON, DSKPTH, INTREQ, DMACON, and DSKLEN to configure the floppy disk controller, then polls INTREQR bit 1 in a loop waiting for an interrupt.
- `scan_disk_sector_table`: Walks through ten entries in a table starting at address a fixed address, calling a helper routine for each entry to advance the pointer.
- `frag_addq_bsr_rts`: Short code fragment that adds 2 to a0, then calls another routine (5 times in a row), then returns.
- `frag_move_bra_9`: Short code fragment that copies 4 to d0, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 16 to d0, then jumps to another point in the code.
- `interleave_bitplane_data`: Copies 128 longwords from two interleaved source regions into a destination buffer.
- `frag_ext_divu_move_clr_swap_cmp_bcs_sub`: Short code fragment that sign-extends d0, then divides d0 by 22 (unsigned), then copies d0 to d1, then clears d2, then swaps the halves of d0, then compares d0 with 11, then branches if the carry flag is set, then copies 1 to d2, then subtracts 11 from d0, then returns.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `play_audio_sample_sequence`: Checks a global state variable and either stops audio by clearing DMA and interrupt registers or starts playback.
- `build_sprite_pointer_table`: Loops five times to fill a pointer table at global address 2282 with addresses spaced 5760 bytes apart starting from a fixed address.
- `cycle_sprite_frame_index`: Increments a global counter wrapping it at 6, uses the counter doubled as an index into a table starting at offset 8BA to select a structure.
- `frag_move_jsr_bra`: Short code fragment that copies 0 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_lea_bsr_addq_cmp_beq_rts`: Short code fragment that copies the memory at a0 to d0, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d0, then calls another routine, then copies the memory at a0 to d0, then adds 1 to d0, then compares d0 with 8, then branches if the last result was zero, then copies d0 to the memory at a0, then returns.
- `frag_clr_rts_4`: Short code fragment that clears the memory at an offset from a0, then returns.
- `copy_sprite_tile_data`: Computes a source address by multiplying a byte value by 288 and indexing into a pointer table at 2282, optionally adding an offset based on a global comparison.
- `expand_indexed_byte_pairs`: Loops 20415 times reading pairs of bytes from a source table at a fixed address and using each byte as an index into a lookup table at 62008.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jmp`: Short code fragment that copies 240 to a fixed memory address, then jumps to another point in the code.
- `frag_move_neg_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then negates d0, then calls another routine, then copies a fixed memory address to d1, then copies d0 to a fixed memory address, then copies d1 to d0, then negates d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to d1, then copies d0 to a fixed memory address, then copies d1 to d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_neg_jsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then negates d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_neg_jsr_rts_3`: Short code fragment that copies a fixed memory address to d0, then negates d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_addq_add_lea_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 8 to d0, then adds d0 to d0, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_game_initialization_sequence`: Sets the stack pointer to decimal an address, loads a6 with a local data area, writes 1023 and 32767 to DMA control registers, then masks all interrupts on both CIA chips by writing 31 to their interrupt control registers.
- `frag_lea_bsr_move_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies d0 to the memory at a0 (advancing a0), then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then sets bit 3 of the memory at a0, then sets bit 7 of the memory at a0, then clears bit 3 of the memory at a0, then returns.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `consume_bytes_from_buffer`: If the flag at offset 16 of the structure in a6 is zero, reads bytes from the buffer pointed to by offset 8 into d0, advancing the pointer and decrementing the count at offset 12.
- `frag_bsr_move_movem_rts_2`: Short code fragment that calls another routine, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `frag_bsr_cmp_bne_move_bra_2`: Short code fragment that calls another routine, then compares d1 with the memory at an offset from a6, then branches if the last result was not zero, then compares d2 with the memory at an offset from a6, then branches if the last result was not zero, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `step_motor_and_seek_track`: Stores three parameters from d0, d1, and d2 into offsets 4, 0, and 2 of the structure in a6, then toggles bits in CIAB_PRB to control a disk drive motor.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `read_disk_track_data_and_verify`: Configures disk hardware by writing DSKSYNC to 17545, setting ADKCON twice, loading a data buffer address into DSKPTH, clearing INTREQ, enabling DMA via DMACON, and setting DSKLEN.
- `sum_table_entries_and_check`: Stores d0 at offset 20 of the structure in a6, calls another routine, then loops 128 times summing longwords from a table pointed to by offset 28 of a0 into d0.
- `frag_move_lea_rts_2`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a6 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then copies a0 to the memory at an offset from a6, then returns.
- `scan_disk_records_for_marker`: Loads the address of a data area at decimal 74568 into a0, copies it to a1, and loops up to 10 times calling another routine that advances a0.
- `frag_addq_bsr_rts_3`: Short code fragment that adds 2 to a0, then calls another routine (5 times in a row), then returns.
- `frag_move_bra_16`: Short code fragment that copies 4 to d0, then jumps to another point in the code.
- `frag_move_bra_17`: Short code fragment that copies 16 to d0, then jumps to another point in the code.
- `interleave_bits_across_blocks`: Runs the bit-interleave step for 128 output longs, pairing each source long with the long 128 positions later in the buffer.
- `frag_ext_divu_move_clr_swap_cmp_bcs_sub_3`: Short code fragment that sign-extends d0, then divides d0 by 22 (unsigned), then copies d0 to d1, then clears d2, then swaps the halves of d0, then compares d0 with 11, then branches if the carry flag is set, then copies 1 to d2, then subtracts 11 from d0, then returns.
- `frag_subq_bne_rts_3`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `initialize_display_and_coppper`: Clears 32 color registers starting at COLOR00 using a loop, then writes display configuration values to BPLCON0, BPLCON1, BPLCON2, DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, BPL1MOD, and BPL2MOD. It loads the address of a coppper list into COP1LCH, triggers COPJMP1 to activate it, reads VPOSR from DMACON area, and writes 33664 to DMACON to enable DMA.
- `decompress_and_load_bitplane_data`: Calls another routine with a constant, then loops over a small table calling another routine to compare values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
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

### main (raw code file, load address unknown)

- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 9 to d3, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d3, then returns.
- `frag_move_dbra_bra`: Short code fragment that copies 9984 to the status register, then copies 3840 to a fixed memory address, then copies 8191 to d0, then loops back while counting down d0, then copies 4095 to a fixed memory address, then copies 8191 to d0, then loops back while counting down d0, then jumps to another point in the code.
- `initialize_coppper_and_blitter_setup`: Writes two pairs of 16-bit values to global variables at offsets 60214-60226, then loops five times writing a constant word value into a table starting at 60228 with stride 8.
- `frag_moveq_lea_clr_dbra_rts_2`: Short code fragment that loads 31 into d3, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d3, then returns.
- `frag_moveq_lea_move_dbra_rts_2`: Short code fragment that loads 31 into d3, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d3, then returns.
- `decode_run_length_compressed_data`: Reads bytes from a source buffer in a0 and expands them into a destination area starting at a fixed address, handling both literal runs (positive byte counts) and repeated-fill runs (negative byte counts negated for length).
- `frag_move_subq_bpl_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d6, then subtracts 1 from d0, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_neg_move_subq_bpl_bra`: Short code fragment that negates d0, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at a1 (advancing a1), then subtracts 1 from d6, then subtracts 1 from d0, then branches if the last result was not negative, then jumps to another point in the code.
- `update_hardware_color_registers`: Decrements a countdown byte at 1044 and reloads it from a table when it reaches zero.
- `frag_cmpi_beq_move_jmp`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_move_tst_bne_jsr_rts`: Short code fragment that copies the memory at a0 (advancing a0) to a fixed memory address (3 times in a row), then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_rts_9`: Short code fragment that copies 35792 to a fixed memory address, then copies 49160 to a fixed memory address, then copies 136 to a fixed memory address, then returns.
- `build_pointer_and_lookup_tables`: First fills a 200-entry pointer table at 61208 with addresses starting at a fixed address in steps of 40.
- `frag_move_rts_10`: Short code fragment that copies 62952 to a fixed memory address, then copies 1 to a fixed memory address (2 times in a row), then returns.
- `map_character_codes_to_font_data`: Reads bytes from a source buffer in a0, clamps each to the range 32-63 (subtracting 32 and zeroing if out of range), multiplies by 8 for an index into a font table at 60736, and copies the resulting byte to the destination in a1.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then copies 1088 to a fixed memory address, then returns.
- `blit_sprite_with_transparency`: Configures the Amiga blitter for a single-bitplane copy: sets first/last word masks to all-ones, source pointer from a0, destination to a table at 62372, and selects a control word from a table at 62364 based on low bits of d0 and d1.
- `blit_rows_from_pointer_table`: Shifts d0 left by 2 to use as an index into a pointer table at F900, loads the resulting address into a0, then sets a1 to chip RAM at 6FD00 and adds a global offset from address 43A into a2.
- `blit_word_rows_with_blitter`: Tests bit 0 of a2 to choose between two blitter configurations.
- `perform_two_sequential_blits`: Executes two back-to-back blitter operations: the first copies from a0 to 63200 with control word 2544 and size 1538, waiting for completion.
- `frag_move_rts_11`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then returns.
- `frag_eor_rol_bcc_bset_move_rts`: Short code fragment that exclusive-ors d1 into d0, then rotates d0 left by 1, then branches if the carry flag is clear, then sets bit 0 of d2, then copies d0 to a fixed memory address, then returns.
- `frag_clr_moveq_move_rts_2`: Short code fragment that clears a fixed memory address (3 times in a row), then loads 5 into d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `frag_btst_bne_moveq_rts_2`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 255 to d0, then returns.
- `compare_byte_pairs_loop`: Saves d2, a2, and a1 on the stack, then loops 8 times reading a byte from the address in a1 and comparing it to a byte from the address in a2, incrementing both pointers each iteration.
- `compare_and_match_byte_pattern`: Pops saved registers from the stack, then loops over 8 entries comparing each byte pointed to by a5 against a reference table at 119F0 after masking with 63.
- `frag_jsr_and_move_lsl_lea_rts`: Short code fragment that calls another routine, then masks d0 with 7, then copies d0 to d2, then shifts d0 left by 3, then loads the address of a fixed memory address into a1, then loads the address of an indexed entry from a1 into a1, then returns.
- `frag_move_rts_12`: Short code fragment that copies 1 to d0, then copies d0 to a fixed memory address (3 times in a row), then copies 0 to d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `update_sprite_block_timers`: Decrements a 16-bit timer at offset 0 of each of three sprite block structures spaced 98 bytes apart, resetting to 3 on expiry.
- `blit_sprite_and_check_wrap`: Blits a sprite block from a structure in a6 using a blitter copy with modulo-38 destination stride, then checks whether the source pointer has reached a boundary address; if so it decrements a 16-bit counter at offset 2 of the structure and either calls another routine to reload a random value (masked to 7 bits) into offset 0 or branches to continue processing.
- `blit_copper_list_entry`: Reads a word from offset 2 of the structure in a6, doubles it, and uses it as an index into a table at a fixed address to load a pointer into a1.
- `blit_single_block_fixed_size`: Clears BLTCON1, sets BLTAMOD to 38, clears BLTDMOD, writes all-ones word masks, loads destination from a2 and source from a1, sets BLTCON0 to 2544, enables DMA via DMACON with value 33856, starts a blit of size 577, then branches to a shared wait-and-disable routine.
- `blit_block_with_modulo_stride`: Configures the blitter to copy from source a1 to destination a2 with a destination modulo of 38 (38), first/last word masks of all-ones, and control word 2544.
- `blit_block_with_custom_control`: Clears BLTCON1, sets both BLTDMOD and BLTBMOD to 38, writes all-ones word masks, loads destination into both BLTDPTH and BLTBPTH from a2, source into BLTAPTH from a1, passes the control word already in d0 to BLTCON0, enables DMA via DMACON with value 33856, starts a blit of size 577, then branches to a shared wait-and-disable routine.
- `fill_rows_with_pattern_or_inverted_data`: Tests bits 0 of d0 and d1 to select one of four modes: fill destination rows at a2 with zero, copy bytes from a3 directly, copy complemented bytes from a3, or fill with 255.
- `frag_clr_move_lea_dbra_rts`: Short code fragment that clears d4, then copies d4 to the memory at a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d5, then returns.
- `frag_move_lea_dbra_rts`: Short code fragment that copies the memory at a3 (advancing a3) to the memory at a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d5, then returns.
- `frag_move_not_lea_dbra_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d3, then inverts d3, then copies d3 to the memory at a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d5, then returns.
- `copy_tile_pattern_to_bitmap_area`: Looks up a source pointer from a table at a fixed address indexed by the low nibble of d0, and a destination pointer from a table at 61208 indexed by a 16-bit value at offset 10 of a0.
- `read_joystick_fire_buttons`: Loops six times incrementing a counter by two until it reaches twelve, accumulating OR results from a table at address 416 into d1.
- `scan_entity_bitmask_for_set_bit`: Iterates downward from index 29 through a table at address A490, using each byte entry to compute a row index (bits 3-7) and a bit position (bits 0-2).
- `remap_joystick_direction_bits`: Takes a 16-bit input value in d1, extracts and shifts bits 9 and 1 to form a secondary value in d2 via XOR. It then conditionally sets bits 3, 2, 1, and 0 in d0 based on whether bit 1 or 9 of d1 and bit 0 or 8 of d2 are set, producing a remapped direction code.
- `frag_move_lea_bra_2`: Short code fragment that copies a2 to a fixed memory address, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_move_subq_bne_rts`: Short code fragment that copies a fixed memory address to d3, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1), then subtracts 1 from d3, then branches if the last result was not zero, then returns.
- `copy_two_sprite_data_blocks`: Reads an index from a global variable at address 45C, shifts it left by three to compute an offset into a pointer table at address 124DC. It loads the first pointer and copies 123 bytes to the buffer at address 594, then loads the second pointer from the same table entry and copies 123 bytes to the buffer at address 662.
- `copy_six_sprite_records_from_table`: Reads a global byte at address 4C8, masks it with fifteen, multiplies by twelve to compute an offset into a source table at address 141A4.
- `frag_move_rts_13`: Short code fragment that copies the memory at a2 to the memory at a1 (advancing a1), then copies the memory at an offset from a2 to the memory at a1 (advancing a1), then copies the memory at an offset from a2 to the memory at a1, then returns.
- `frag_move_rts_14`: Short code fragment that copies d0 to a fixed memory address (6 times in a row), then returns.
- `frag_move_rts_15`: Short code fragment that copies d0 to a fixed memory address (6 times in a row), then returns.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `copy_word_sprite_rows_to_screen`: Tests two global counters; if the first is zero it returns immediately.
- `frag_clr_rts_5`: Short code fragment that clears a fixed memory address, then returns.
- `blit_word_sprite_rows_to_screen`: Pops a pointer from a linked list at global address 548 into a1, then reads a source pointer from global address 550.
- `frag_tst_bne_move_jsr_st_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 4 to d0, then calls another routine, then sets a fixed memory address to all ones, then returns.
- `frag_move_bsr_movea_addi_bra`: Short code fragment that copies 65535 to a fixed memory address, then calls another routine, then copies 84766 to a0, then copies a fixed memory address to a1, then copies a1 to a fixed memory address, then adds 92 to a fixed memory address, then copies 84274 to a fixed memory address, then jumps to another point in the code.
- `blend_sprite_pixels_with_mask`: Computes a bit-shift amount from a global variable at address 4EE plus eight, stores the resulting row offset into global address 554.
- `copy_raw_sprite_data_to_buffer`: Computes an offset from a global variable at address 4EE plus eight, shifted right by three and masked to even, then indexes into a source area at address 79DC0.
- `blit_word_sprite_rows_to_screen_2`: Checks a global word counter at offset 568 and returns if zero, then checks another flag at offset 534 and branches away if nonzero.
- `copy_longword_sprite_rows_to_screen`: Pops a pointer from a linked list at a global address into a1, reads a source pointer from another global and advances it by 4.
- `blit_four_sprite_rows_to_screen`: Tests a global counter at offset 566; if zero it branches away, otherwise it pops a destination pointer from a linked list at global address 548 and reads a source pointer from global address 54c, decrementing the latter by four.
- `blit_longword_sprite_rows_to_screen`: Pops a pointer from a linked list at global address 548 into a1, then reads a source pointer from global address 550 and advances it by four.
- `clear_counter_on_odd_level`: Tests a global byte at address 4CA; if nonzero, it reads a global word at address 45C and compares it against three, five, and seven.
- `copy_block_from_table_entry`: Reads a word from a global variable, subtracts 24, shifts left by 2, and uses the result as an index into a pointer table at a fixed address to obtain a source pointer.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then copies 424 to d3, then clears the memory at a2 (advancing a2), then loops back while counting down d3, then returns.
- `write_byte_to_bitmapped_grid`: Computes an offset from two register values using a stride of 17 and a halved index, then adds it to a base address.
- `fill_bytes_with_character_a`: Writes the byte value 65 (ASCII 'A') to two consecutive bytes at offsets 2 and 1 of a structure at a fixed address, repeating this for 4 rows spaced 17 bytes apart.
- `fill_pattern_and_copy_word_block`: Loads address 15223 into a2 and fills a nested pattern: writes byte 66 twice, skips 1 byte, repeats this 3 times skipping 2 bytes between groups, then 3 groups skipping 3 bytes, producing a small tiled block.
- `copy_words_from_fixed_source`: Copies 6 words per row from a fixed source address to the buffer pointed to by a1, for 15 rows with a stride of 16 words (32 bytes) in the destination and 1 word in the source.
- `frag_move_btst_bne_swap_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 0 of d0, then branches if the last result was not zero, then copies 60140 to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `set_sprite_descriptor_pointer`: Stores the address of a sprite data table into two consecutive global pointer words, then calls an initialization routine with that address and index zero.
- `initialize_descriptor_from_table`: Stores a fixed address into two global variables as a pointer pair, then reads two words from a table indexed by d0 to build a descriptor at that address.
- `compute_offset_from_index_table`: Takes a word in d0, decrements it, and if bit 7 is set masks to 7 bits then computes 16 minus that value as an index.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address (2 times in a row), then copies d1 to d0, then returns.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `copy_longwords_to_strided_dest`: Copies three longwords from the source in a0 to consecutive positions in the destination pointed to by a1, then advances the destination by 40 bytes and repeats for 6 rows.
- `reset_tile_state_and_branch`: Clears several global word variables (including setting one to three), copies a value from a global offset into two other globals, decrements a third by one and stores it in two more globals, clears another global word, then branches unconditionally to a shared routine at the end of the file.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_and_update_state`: Tests several global flags at offsets 504, 522, 57c, 530, and 884, branching to different handlers for each nonzero condition.
- `frag_move_clr_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `compute_tile_offset_and_check`: Stores a word from d2 scaled by 4 into a global at offset 48368, then indexes into a table at offset 90596 using the entity index shifted left by 4.
- `dispatch_via_jump_table`: Tests bit 6 of d0 and branches if set, then tests bit 7 and returns if clear; otherwise masks d0 with 63, uses the result as an index into a jump table by shifting left 2 bits and reading from a base address near the top of the address space, then jumps to the resolved address.
- `dispatch_tile_type_bitmask`: Tests bits 0 and 1 of d0 to select one of three branches; in the default branch, reads a global counter at offset 1178, adds 8, shifts right by 3, masks with 65534 to produce a tile index in d4, then locates an entry in a table at a fixed address using that index and checks the byte at offset 17 for value 64.
- `update_entry_and_call_handler`: Checks if d4 matches two values at offsets 6 and 16 of a structure in a5; if not, compares d5 against a global variable.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `copy_words_from_global_source`: Saves d4 on the stack, computes a destination pointer from a table indexed by d5 masked with 248 shifted left by 2, offset by d4.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then loads the address of the memory at an offset from a5 into a5.
- `process_descriptor_entries_in_loop`: If the word at offset 8 of the structure in a5 is nonzero, computes source and destination pointers from fields in that structure using multiplies by 40 and table lookups.
- `start_blt_dma_transfer`: Configures the custom chip blitter by setting first/last mod to 38, first/last mask to 65535, source and destination pointers from a1 and a2, control registers to 2544 and 2, and size from d0, then enables DMA with value 33856.
- `update_tile_state_and_refresh`: Computes a tile index from a global counter, checks a byte at offset 17 of the corresponding entry in a table for value 65, and if matched calls a helper routine then decrements a countdown global.
- `process_bitmask_and_update_globals`: Reads a global variable, adds 8, shifts right by 3, masks with 65534, and stores the result in d4.
- `frag_move_subq_cmp_bne_bra`: Short code fragment that copies 1 to a fixed memory address, then copies 7 to a fixed memory address, then subtracts 1 from a fixed memory address, then compares d0 with 1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies 7 to a fixed memory address, then jumps to another point in the code.
- `frag_btst_bne_move_subq_cmp_beq_bra`: Short code fragment that tests bit 3 of d4, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then copies 5 to a fixed memory address, then subtracts 1 from a fixed memory address, then compares d0 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_subq_cmp_beq_bra`: Short code fragment that copies 1 to a fixed memory address, then copies 7 to a fixed memory address, then subtracts 1 from a fixed memory address, then compares d0 with 2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movea_addq_jmp`: Short code fragment that copies the top of the stack to a2, then adds 4 to a2, then jumps to another point in the code.
- `update_object_timers_and_tiles`: Pops a return address into a2, calls a global routine, then iterates a table of 16-bit entries checking for sentinel value 65535; for each nonzero entry it increments the value masked to bits 0-1 and 6-7, and when the low two bits become zero it clears the entry word, reads two subsequent words as coordinates, masks one with 31, tests bit 7 of the other, and calls a tile-copy routine.
- `frag_jsr_movea_addq_bra`: Short code fragment that calls another routine, then copies the top of the stack to a2, then adds 8 to a2, then jumps to another point in the code.
- `frag_add_and_lea_move_rts_2`: Short code fragment that adds 16 to d0, then masks d0 with 31, then adds d0 to d0, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to d0, then returns.
- `tiny_lsr_lsr_rts`: Small routine of 3 instructions that shifts d3 right by 2, then shifts d2 right by 2, then returns.
- `tiny_lsr_lsr_rts_2`: Small routine of 3 instructions that shifts d3 right by 1, then shifts d2 right by 1, then returns.
- `copy_tiles_and_check_occupancy_2`: Copies four pairs of 16-bit tile words from two source locations in a chunked map table (indexed by global coordinates) into a sprite or object buffer at offset 1278, masking each word with a lookup value from a palette or attribute table at a fixed address.
- `validate_and_zero_word`: Reads a 16-bit word from the address in a0 into d2, then checks whether d0 is between 136 and 151 inclusive and d1 plus 8 is between 17 and 254 inclusive.
- `clear_bit_in_global_flag`: Checks whether a global variable equals 3 or 7.
- `draw_bresenham_line_to_buffer`: Reads two endpoint coordinates from globals at offsets 1396 and 1408, applies a scaling adjustment when a mode global equals 3 or 7, then computes absolute deltas and direction signs for both axes.
- `loop_store_words_compare_pointers`: Negates d4, then enters a loop that stores d2 and d3 as consecutive 16-bit words through a0 with post-increment.
- `frag_add_sub_bra`: Short code fragment that adds a5 to d3, then subtracts d6 from d4, then jumps to another point in the code.
- `frag_move_rts_16`: Short code fragment that copies 65535 to the memory at a0, then returns.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `toggle_and_update_grid_state`: Toggles a global flag; if it becomes zero, reads a value from a table at offset 166dc using an index masked to multiples of 14, stores results into globals at offsets 582 and 580, doubles them and adds to counters at offsets 576 and 574, then jumps to another routine.
- `read_joystick_and_set_direction`: Reads a joystick port value via an input routine, checks it is at least 200 (valid), then reads two more values to determine direction.
- `index_sprite_table_entry`: Masks d0 to the low byte, shifts it left by 3 to form an index into a base pointer loaded from a global variable at offset 44a, and stores the resulting address into a global variable at offset 167a4.
- `frag_move_tst_bpl_clr_rts`: Short code fragment that copies 65535 to the memory at an offset from a1, then tests the memory at an offset from a0, then branches if the last result was not negative, then clears the memory at an offset from a0, then returns.
- `select_source_pointer_by_flag`: Loads two global addresses into a1 and a0, then tests d1 for equality with 1.
- `scan_table_for_empty_slot`: Tests a global counter at 1679c and exits if non-negative.
- `copy_tile_data_to_display`: Tests a global countdown at 1679c and exits if negative.
- `accumulate_bcd_counter_and_display`: Reads three 16-bit BCD words from a structure at offset 1366, clears them to zero, and if any were nonzero adds each into a running 96-bit BCD accumulator at offsets 6, 8, and 10 of the same structure using abcd instructions with carry.
- `print_coordinate_digit_pair`: Saves d0 to d7, extracts the high nibble by shifting right 4 and masking to 4 bits, adds 48 to form an ASCII character, and calls a subroutine through a global vector at ccb8.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jmp_2`: Short code fragment that copies an address to d5, then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies an address to d5, then jumps to another point in the code.
- `frag_beq_add_rts`: Short code fragment that branches if the last result was zero, then adds d7 to the memory at a2, then returns.
- `build_sprite_display_list_entries`: Clears several global state variables, computes a chip-memory address for sprite graphics by indexing into a table at 61208 and adding an offset derived from a scroll or position global, then writes that address as a 32-bit longword to the output buffer pointed to by a global pointer.
- `build_display_list_and_copy_sprites`: Copies a long from a0 to the output buffer pointed by a2, advances past 12 bytes in a0, copies another long, adds 24 to a word read from a0 and stores it, writes the constant -3 as a word, subtracts d1 from d4 and stores the result, then clears a word.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `update_frame_and_render_sprites`: Updates a frame counter at offset 781 of a global variable, toggling between values 3 and 1 on each call; when the counter reaches zero it loads a structure pointer from offset 1252, copies 179 longwords (1432 bytes) from offset 1460 to offset 20 of that structure, then branches based on a game-state flag at offset 1314.
- `advance_frame_counter_and_render`: Increments a global frame counter by 2, wrapping at 24; if it wraps, increments a sub-frame index at offset 18 of the structure in a2 (masked to 0-3) and branches to another routine.
- `compute_sprite_and_effect_pointers`: Computes source and destination pointers from fields at offsets 12, 16, 18 and 20 of the structure in a2: derives a row offset by shifting offset-16 right by 3 and masking to even values, multiplies offset-12 by 6 for one pointer and offset-18 by 96 for another, then increments offset-18 modulo 4.
- `advance_sprite_frame_and_check_global`: Increments a 16-bit frame counter at offset 18 of the structure in a2 by 2, wrapping to zero when it reaches 24, and uses the value multiplied by 6 as an index into a sprite row table pointed to by a3.
- `compute_sprite_row_and_draw`: Computes a row offset from a word at offset 16 of the structure in a2 by shifting right 3 and masking to even, adds it to a3, extracts the low nibble into d1, subtracts the word at offset 18 from 23 into d0, sets a4 to base plus 240, calls an external routine through a jump table entry, then branches to another routine.
- `check_timer_and_reset_state`: Decrements a countdown word at offset 524 and returns if nonzero, otherwise checks a flag at offset 496 and compares a value at offset 492 against constants 80 and 160 to select one of two data blocks.
- `frag_move_subq_beq_movea_neg_rts`: Short code fragment that copies 7 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a2, then negates the memory at an offset from a2, then returns.
- `clear_state_and_copy_sentinel`: Clears four global words at offsets 14b12, 526, 52a, and 528, then calls two subroutines via jsr.
- `frag_btst_beq_cmp_bne_jsr_st_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then compares d0 with 3, then branches if the last result was not zero, then calls another routine (3 times in a row), then sets a fixed memory address to all ones, then returns.
- `frag_movea_clr_move_rts`: Short code fragment that copies a fixed memory address to a2, then clears the memory at an offset from a2, then clears a fixed memory address, then copies 3 to a fixed memory address, then returns.
- `reset_flag_and_compute_timer`: Clears the global word at offset 522, sets a byte at offset 4c3 to all ones via st.b, then loads a global from offset 45c and compares it to 7.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_clr_move_rts_4`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 3 to a fixed memory address, then returns.
- `select_pointer_pair_by_mode`: Loads a global from offset 502 into d0 and selects one of two pointer pairs: a3 pointing to offset 594 with a2 at 61e, or a3 at 662 with a2 at 6ec.
- `copy_sprite_data_to_vram`: If a global variable equals seven, waits for the vertical blank by polling bit zero of the vertical start register and then checks that the high byte of the beam position in the read vertical position register is at least one hundred sixty-four.
- `blend_pixel_words_with_mask`: Loops over 4 rows, each processing d0+1 pixels.
- `blend_fixed_seven_pixel_rows`: Similar to the variable-width blend routine but always processes exactly 7 pixels per row across 4 rows.
- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `blit_tile_grid_to_screen`: Tests a global at offset 570 and returns if zero.
- `reset_audio_state_flag`: Checks a global flag; if it equals one, branches away, otherwise stores eighteen into a word variable, clears an adjacent word and the audio volume register at offset zero of the chip memory region, then tests bit zero of another status byte.
- `check_state_and_trigger_audio`: Tests a global word at address 1160 and branches if nonzero; otherwise reads a state word at 1116, rejects values 0 or 1 via bit test and compare, requires the value to equal 5, checks that two other globals are zero and nonzero respectively, then calls an audio routine with argument 19, stores 0 into one of those globals, and returns.
- `fade_audio_volume_down`: Checks a global flag; if zero, sets it to negative one and tests bit zero of an adjacent byte, returning early if set, otherwise stores 41 into a countdown variable.
- `frag_btst_beq_tst_bne_bchg_move_clr_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then flips bit 0 of a fixed memory address, then copies 20 to a fixed memory address, then clears d0, then returns.
- `frag_tst_beq_move_btst_neg_add_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 2 to d1, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then negates d1, then adds d1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then subtracts 1 from a fixed memory address, then returns.
- `frag_clr_btst_bne_move_rts`: Short code fragment that clears d1, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then copies 40 to d1, then copies d1 to a fixed memory address (2 times in a row), then returns.
- `update_audio0_period`: Tests a global word variable and branches away if nonzero; otherwise loads a byte from one global into d1, compares it with another global at offset 26 bytes later, stores it there if different, decrements the word at offset 8, and writes that word to the AUD0PER hardware register.
- `frag_move_rts_17`: Short code fragment that copies 2 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_18`: Short code fragment that copies 4 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_19`: Short code fragment that copies 8 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `stop_dma_audio_if_requested_2`: Loads a pointer from a global address, reads the word it points to, and branches if zero or positive; otherwise tests bit 7 of the interrupt request register and exits if clear.
- `start_audio_channel_dma_2`: Starts DMA playback on one of four Amiga audio channels by computing an entry offset as ten times the channel index into a sample table, writing the period/length/control values to the corresponding AUD0–AUD3 registers, enabling the channel via DMACON, and clearing the audio interrupt request.
- `stop_dma_audio_if_requested`: Loads a pointer from a global address, reads the word it points to, and branches if zero or positive; otherwise tests bit 8 of INTREQR and returns if clear, then writes 2 to DMACON to disable audio DMA, clears the interrupt request bit, and zeroes the global word.
- `start_audio_channel_dma`: Starts DMA playback on one of three Amiga audio channels by computing an entry offset as ten times a channel index into a sample table at a fixed address, loading the audio period, length, and volume registers, enabling the corresponding DMA channel via DMACON, and clearing any pending interrupt request for that channel.
- `check_dma_audio_status_flag`: Loads a pointer from a global address, reads the word it points to, and branches if zero or positive.
- `start_audio2_dma_playback`: Clears the AUD2 interrupt request bit, computes an offset as ten times the channel index in d0 into a sample table at a fixed address, and loads AUD2LCH, AUD2LEN, AUD2PER from that entry while setting AUD2VOL to 64 and enabling AUD2 DMA via DMACON.
- `check_flag_and_clear_interrupt`: Loads a pointer from address 2202, reads the word it points to, branches if zero or positive, tests bit 10 of INTREQ at a fixed address and exits if clear, otherwise writes 8 to DMACON at a fixed address, writes 1024 to INTREQ at a fixed address, clears the pointed-to word, and branches to a shared exit.
- `play_audio3_sample_channel`: Clears bit 10 of DMACON, computes a ten-byte index into an audio sample table at offset 65794, and loads AUD3LCH, AUD3LEN, AUD3PER and AUD3VOL from it.
- `frag_move_clr_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 125 to a fixed memory address, then copies 298 to a fixed memory address, then clears the memory at a0, then returns.
- `update_missile_counter_and_scroll`: Checks several global flags and counters; if conditions are met, decrements two word counters at offsets 540 and 53E, advances a pointer at offset 544 by 40 bytes to the next entry in a table, then jumps to a system routine via an absolute indirect jump through address 44350.
- `frag_clr_rts_6`: Short code fragment that clears a fixed memory address, then returns.
- `decrement_counter_and_scroll_pointer`: Decrements a global word at 1342, compares another global at 1344 against 20 and branches if greater or equal, otherwise increments that counter, loads a pointer from 1348, subtracts 40 from it, stores the result back, and jumps to an external routine.
- `copy_sprite_data_block`: Clears a global word, tests another global and exits if zero; otherwise copies a value between globals, checks a third global, selects one of two source pointers based on a comparison with 1, then uses nested loops (4 rows by 16 columns) to copy 10-byte blocks from a fixed source table into a destination buffer pointed to through a pointer in the selected structure.
- `cycle_and_write_color_registers`: Clears a six-byte buffer, then if a global is nonzero increments a frame counter modulo 6 and a sub-counter modulo 3; when both wrap, selects a word from a small palette table indexed by the sub-counter, stores it into the buffer at an offset determined by the main counter, and writes the buffer contents to the COLOR00 hardware register.
- `tick_counters_and_copy_grid`: Increments a global word counter at offset 43624 masked by 7 and exits if the result is nonzero.
- `select_and_copy_sprite_tile`: Doubles d0 as an index, selects one of two word tables based on a global flag, optionally calls a random-number routine and sets a flag, then looks up a pointer from a table indexed by the selected word and calls a copy routine to transfer a 4-by-7 word grid into the bitmap area at offset 18 in a2.
- `copy_word_grid_to_bitmap`: Copies words from a source array pointed to by a1 into a destination grid pointed to by a2 using nested loops of 4 rows and 7 columns; each row in the destination advances by 40 bytes (20 words) and each column by one word, with an additional offset between rows.
- `frag_clr_rts_7`: Short code fragment that clears a fixed memory address, then returns.
- `render_bitmapped_tile_to_screen`: Increments two modulo-4 counters at a global structure to select a source tile from a table indexed by the second counter multiplied by 160; reads a 16-bit word, shifts it right by a bit offset derived from the first counter plus 8, then writes the result into a 4-by-16 grid of longwords in chip memory via a pointer stored in a global variable.
- `periodically_trigger_scroll_routine`: Tests a global word and exits if nonzero; otherwise increments a counter modulo 16, and when it wraps checks another global: if negative it decrements a third global and jumps through a pointer in memory, or if positive it compares against 80 and either resets the counter to zero or increments it.
- `frag_clr_rts_8`: Short code fragment that clears a fixed memory address, then returns.
- `frag_cmpi_beq_addq_jmp_2`: Short code fragment that compares a fixed memory address with 160, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `set_bitplane_pixels_from_mask`: Uses d3 as an index into a table of bitplane pointers, computes a byte offset from d2 shifted right by 3 plus 8, then loops 4 times (one per bitplane) clearing a specific bit in each plane's byte and conditionally setting it based on the corresponding bit of d4 shifted right one position at a time; advances by 32768 bytes between planes.
- `copy_sprite_block_to_vram`: Decrements a global countdown counter; if it reaches zero, copies four 96-byte sprite blocks from a source table into four planar bitplane destinations spaced 32768 bytes apart in chip memory, then clears another global flag.
- `draw_sprite_with_scroll_offset`: Checks two global flags; if the first is nonzero it branches elsewhere.
- `frag_subq_bne_clr_move_jsr_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then copies 16 to d0, then calls another routine, then returns.
- `advance_sprite_frame`: Reads a frame index from a global counter, looks up sprite data via two tables, and copies a 4-by-16 grid of longwords into a display buffer.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `clear_display_and_audio_state`: Sets AUD3VOL to zero, then clears a 4-by-16 grid of longwords (64 entries) in a buffer pointed to by a global pointer using nested loops with 40-byte row stride; finally clears one global word and sets three other globals to -1.
- `frag_move_rts_20`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_subq_bpl_move_and_clr_rts_2`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies a fixed memory address to d0, then masks d0 with 15, then clears a fixed memory address, then returns.
- `decrement_timer_and_scan_entries`: Decrements a global word counter at offset 1318; if still non-negative it returns.
- `read_input_and_select_direction_value`: Loads a pointer from 1428, checks that a global at 1282 equals 1, reloads a0 from 1634, calls an external routine whose result is tested for bit 0; if clear and another global at 1192 is zero, compares the word at offset 116 of a0 against 15 and tests bit 1 of the result to decide between storing 0 or branching, ultimately selecting either 0 or 14 as an index into a table.
- `frag_cmpi_bcs_move_bra_3`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is set, then copies 14 to d0, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 2 to d0, then jumps to another point in the code.
- `frag_tst_beq_btst_move_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests bit 1 of d0, then branches if the last result was zero, then copies 0 to d0, then jumps to another point in the code.
- `frag_cmpi_bcs_move_bra_4`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is set, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies 14 to d0, then jumps to another point in the code.
- `query_input_and_set_direction_bits`: Clears d2, checks if a global at 1282 equals 1 and branches if so, then checks if another global at 1166 equals 1 and branches again; otherwise calls an external routine, masks d0 to bits 3 through 2 by ANDing with 14, subtracts 2, ORs with 8, and branches to a shared exit point.
- `frag_tst_bmi_jsr_and_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then masks d0 with 6, then masks d0 with 2, then jumps to another point in the code.
- `frag_addq_move_jmp_2`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies d2 to d0, then jumps to another point in the code.
- `blink_color_register_periodically`: Pushes d0, reads a global longword, and branches if zero; otherwise compares it against two threshold values (82882 and 83106) in sequence, incrementing the value and writing it to the COLOR00 hardware register when within range, then jumps into a shared epilogue routine.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_addq_bsr_rts_2`: Short code fragment that adds 2 to a0, then calls another routine (5 times in a row), then returns.
- `frag_move_bra_14`: Short code fragment that copies 4 to d0, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies 16 to d0, then jumps to another point in the code.
- `unpack_bit_interleaved_data`: Loops 128 times reading pairs of longwords from the source in a0 and destination in a1, masking each with a fixed address to extract alternating bits, shifting one left by 1, OR-ing them together, and storing the result as a longword to the output buffer while advancing both pointers.
- `frag_ext_divu_move_clr_swap_cmp_bcs_sub_2`: Short code fragment that sign-extends d0, then divides d0 by 22 (unsigned), then copies d0 to d1, then clears d2, then swaps the halves of d0, then compares d0 with 11, then branches if the carry flag is set, then copies 1 to d2, then subtracts 11 from d0, then returns.
- `frag_subq_bne_rts_2`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_tst_beq_bpl_move_clr_neg_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then branches if the last result was not negative, then copies 1 to a fixed memory address, then copies 128 to a fixed memory address, then clears a fixed memory address (2 times in a row), then negates a fixed memory address, then jumps to another point in the code.
- `play_next_audio_channel0_sample`: Checks if the audio interrupt request bit 7 is set, then uses a global index to look up a sample type in a table; if the type is not 5, it loads AUD0LCH, AUD0LEN, and AUD0PER from an entry in a second table, sets AUD0VOL to 64, enables DMA for audio, triggers the audio interrupt, and increments the global index.
- `frag_move_clr_rts_3`: Short code fragment that copies 1000 to a fixed memory address, then clears a fixed memory address, then copies 64 to a fixed memory address, then returns.
- `frag_subq_tst_beq_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies 2 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns.
- `build_chip_memory_address_table`: Loops 5 times writing pointers into a table at 2282, starting from address a fixed address and incrementing by 5760 each iteration; if the current pointer matches a global variable it skips an extra 5760 increment before storing, building a list of chip memory block addresses.
- `frag_clr_rts_9`: Short code fragment that clears the memory at an offset from a0, then returns.
- `copy_bitplane_data_to_screen`: Reads a plane base address from a table at 2282 indexed by d1.w, optionally adds an offset of 40320 when a global value exceeds 3, computes a source byte offset by multiplying the low byte of d0 by 288, then copies bytes in a nested loop of 4 rows and 23 columns from the source to a destination at a fixed address indexed by a word at offset 36 of a0, skipping 38 bytes between rows and 7040 bytes between planes.
- `expand_color_index_pairs`: Loops 20415 times reading pairs of bytes from the source buffer at a fixed address, using each byte as an index into a color lookup table at 62008, and writes the two resulting color values as consecutive bytes to the destination buffer at a fixed address, advancing both pointers by 2 each iteration.
