# Game 2943 (bomb fusion (1989)(virgin mastertronic)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02943). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918384 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 143 of 143 named (0 author symbols), 143 of 143 described (43 by rule, 97 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2625 of 2625 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3467 of 3467 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3556 |
| code | 28890 |
| data | 868530 |
| unused | 17408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bomb Fusion (1989)(Virgin Mastertronic).adf:bootblock | 1 | 177 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2605 | 98 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 672 | 32 |

## Cases handled

- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 516 of the 516 PCs the canonical run logged (87813 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 6 64 KB pages each with >= 29491 distinct PCs executed, 87714 of its 87813 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f1000 ignored: it logged 87813 PCs the canonical run never executed (not a prefix of it)
- prefix run f2000 ignored: it logged 87813 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 2159 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 465 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (54 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: 28 track-loaded blocks found in recovered runtime segments and classified through them
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1276-1285 (bytes 653312-658432) outside the filesystem hold data, not code (opcode density 0.009, entropy 1.68)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1288-1507 (bytes 659456-772096) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.52)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1530-1530 (bytes 783360-783872) outside the filesystem hold data, not code (opcode density 0.012, entropy 5.23)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1532-1534 (bytes 784384-785920) outside the filesystem hold data, not code (opcode density 0.012, entropy 4.44)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1537-1537 (bytes 786944-787456) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.91)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1541-1563 (bytes 788992-800768) outside the filesystem hold data, not code (opcode density 0.008, entropy 4.13)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1576-1759 (bytes 806912-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.71)
- 1 packed track region(s), 642048 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bomb Fusion (1989)(Virgin Mastertronic).adf:bootblock

- `boot_init_and_copy_code`: Calls three Exec library functions, sets the supervisor state, programs Denise chip registers at fixed addresses, fills six global longwords with a constant value, then copies 5120 bytes of code from a local source to chip RAM at address a fixed address and jumps to it.
- `frag_lea_movea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies 128 to a1, then copies 5119 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `write_display_and_copy_bitmaps`: Writes the constant 830 to a hardware register, reads another register into d0, then calls a helper routine twice: first with a source pointer and dimensions 2 by 56, then with a different source pointer and dimensions 116 by 28.
- `unpack_bitmapped_sprites_to_chip`: Stops both Paula audio channels, toggles bit 1 of CIAA_PRA for the duration, then scans a table at absolute address 846 for ten entries marked by the magic value 17545.
- `pulse_disk_data_lines`: Sets CIAB_PRB to all-ones then clears bits 7, 3, and 0 in sequence with delay calls between each, calls a subroutine, sets bit 1 of CIAB_PRB, then tests CIAA_PRA bit 4; if clear it branches away, otherwise it pulses bit 0 low-high with delays and finally calls another routine before branching onward.
- `pulse_ciab_data_lines`: Sets bit 2 of the CIAB parallel register, reads a count from d0 shifted right by one, then loops that many times clearing bits 1 and 0, calling two subroutines with bit 0 set between each pair, restoring bit 2 on early exit.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `init_audio_and_wait_dma`: Writes configuration values to two audio chip registers, calls a subroutine, sets up DMA control and count registers for an audio channel, enables the channel, then polls a status register waiting for bit 1 to become set before writing final values.
- `frag_bchg_btst_bne_bclr_bsr_bset_rts`: Short code fragment that flips bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then calls another routine, then sets bit 7 of a fixed memory address, then calls another routine, then clears bit 3 of a fixed memory address, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 10240 to d7, then pauses for one no-operation step (2 times in a row), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `handle_interrupt_with_cia_check_2`: Saves all registers on the supervisor stack, checks whether a global function pointer matches a known address and skips processing if so, then calls another routine and tests a global word for zero.
- `handle_interrupt_with_cia_check`: Saves all registers on the supervisor stack, tests a global word for zero, and if nonzero calls another routine then writes 2048 to hardware address a fixed address.
- `initialize_sprite_coordinate_tables`: Writes pairs of 16-bit values into multiple global word arrays starting at offsets from a base address, using constants incremented by fixed strides such as 7520 and 800, and stores absolute memory addresses as word pairs in other global locations.
- `poll_joystick_serial_port`: Checks bit 3 of the CIAA interrupt control register; if set, reads the CIAA serial data register, rotates and inverts it to produce a button state stored in a global byte, then pulses the CIAA control register bit 6 to clock the shift and acknowledges the interrupt.
- `extract_two_nibbles_via_subroutine`: Reads a 16-bit word from a global variable into d0, saves it on the stack, masks d0 with 15 to isolate the low nibble, loads a table address into a0, and calls another subroutine.
- `frag_lea_asl_andi_adda_move_addq_dbra_r`: Short code fragment that loads the address of a fixed memory address into a1, then shifts d0 left by 3, then masks d0 with 65528, then adds d0 to a1, then copies 7 to d7, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 1 to a1, then loops back while counting down d7, then returns.
- `read_joystick_fire_buttons`: Reads the CIAA peripheral register, extracts and cross-shifts bits 0 and 8 to combine two joystick lines into a single global word.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 13199 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1919 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_clr_bsr`: Short code fragment that copies 65535 to a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 3 to a fixed memory address, then copies 12288 to a fixed memory address, then clears a fixed memory address (3 times in a row), then calls another routine.
- `reset_state_and_copy_tables`: Clears 32 consecutive 16-bit words starting at a global table, calls an initialization routine, then checks two global state variables in sequence; if both match expected values it sets a global word to 16640 decimal, copies 16 words from one global table to another and 16 words from a second source table into the same destination, calls three subroutines, and sets a final global flag to -1.
- `clear_entity_structure_array`: Loops 6 times over a table of 22-word structures starting at a global address.
- `initialize_level_and_spawn_entities`: Calls two initialization subroutines, sets up player entity coordinates at offsets 2 and 46 of a structure at a fixed address to -24 with velocity 136, then iterates over level data tables starting at a fixed address or a fixed address (depending on a game state variable) spawning entities via a helper routine until a terminator byte is found.
- `handle_state_transition_setup`: Calls a helper routine on an entity structure, increments a global frame counter, then calls another routine.
- `frag_lea_bsr_move_cmp_bpl_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then copies a fixed memory address to d0, then compares d0 with 249, then branches if the last result was not negative, then returns.
- `increment_nibble_values_in_table`: Loops 31 times comparing each of three 4-bit nibbles (bits 0-3, 4-7, 8-11) from a source table against corresponding nibbles in a destination table, incrementing the destination nibble by 1, 16, or 256 respectively when they differ.
- `decrement_nibble_table_and_advance_state`: Loops 32 times over a table starting at a fixed address, decrementing each nonzero 4-bit nibble within every 16-bit word (bits 0-3, 4-7, and 8-11 independently).
- `handle_state_transition_delay`: Calls a helper routine on an entity structure, increments a global frame counter, then calls another routine.
- `update_entity_animation_state`: Checks a global word; if equal to 1 it stores 65535 at offset 44 of the structure in a0, increments the word at offset 46, and when that counter is below 150 loads two constants into offsets 48 and 50 and copies a long from a table indexed by the counter.
- `frag_move_addq_andi_lea_rts`: Short code fragment that copies 65535 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then masks d0 with 4, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `frag_move_addq_andi_asl_lea_rts`: Short code fragment that copies 65535 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then masks d0 with 6, then shifts d0 left by 1, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `tick_counter_and_copy_display_buffers`: Increments a global tick counter, calls another routine, then when the counter reaches 6 resets it to zero, looks up a long offset from a table at a fixed address, adds it to a base address to form a source pointer, and calls a copy routine twice to transfer data from that source to a destination buffer at a fixed address.
- `frag_move_andi_beq_bsr_addi_bra`: Short code fragment that copies the memory at a6 (advancing a6) to d2, then masks d2 with 255, then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_andi_bsr_addi_bra_rts`: Short code fragment that copies the memory at a6 (advancing a6) to d2, then branches if the last result was negative, then masks d2 with 255, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 127 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_sprite_data_to_buffer`: Saves registers d0-d2, d6-d7, a0-a3 on the stack, then computes a source address by adding an index from a global table (scaled by 4) and a byte offset in d0 to a base at address 684 decimal.
- `frag_move_movea_adda_dbra_rts`: Short code fragment that copies 3 to d7, then copies a0 to a3, then copies 7 to d6, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 40 to a0, then loops back while counting down d6, then adds 7520 to a3, then copies a3 to a0, then loops back while counting down d7, then returns.
- `copy_entity_data_to_buffer`: Saves registers d0-d2 on the stack, computes a source address by indexing into a global table with d1 scaled by 4 and adding the offset in d0 to a base at address 684 decimal.
- `frag_move_adda_dbra_rts`: Short code fragment that copies 7 to d6, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 40 to a0, then loops back while counting down d6, then returns.
- `build_sprite_display_list`: Waits until bit 0 of the CIAA interrupt control register is clear, then loops 7 times over entity structures.
- `increment_bcd_counter_pair`: Increments a 16-bit global variable by one, then performs two BCD additions: adds the byte at offset 3 of a global block to the byte at offset 1 (storing the result back), and adds the byte at offset 2 to the byte at offset 0 (storing the result back).
- `decrement_bcd_counter_pair`: Decrements a 16-bit global variable by one, then performs two BCD subtractions: subtracts the byte at offset 1 of a global block from the byte at offset 3 (storing the result back), and subtracts the byte at offset 0 from the byte at offset 2 (storing the result back).
- `frag_move_lea_addq_dbra_rts`: Short code fragment that copies 30 to d7, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `frag_move_lea_addq_dbra_rts_2`: Short code fragment that copies 30 to d7, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to a1, then loops back while counting down d7, then returns.
- `initialize_level_from_table_data`: Clears two large memory regions (60 words and 449 words) to zero, sets several global constants, then iterates over a byte-encoded table starting at a fixed address.
- `advance_level_and_reset_timers`: Increments a global level index, copies 16 words of level data into a display buffer at a fixed address, then builds an 8-by-14 grid of 4-byte tile entries from a type table at a fixed address into a sprite area starting at a fixed address with stride 60 bytes.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 46144 to d0, then clears a fixed memory address (3 times in a row), then copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then copies 2544 to a fixed memory address, then copies 8212 to a fixed memory address, then returns.
- `run_main_frame_update_loop`: Calls an initialization routine, then copies every other word from a table of 48 entries starting at a global address into consecutive positions.
- `process_input_flags_and_select_direction`: ORs three bytes from consecutive global addresses into three separate flag bytes, clears a 16-bit global, then conditionally sets two globals to -1 or 1 based on those flags.
- `frag_addq_andi_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 1, then adds 1 to a fixed memory address, then masks a fixed memory address with 1, then calls another routine (2 times in a row), then returns.
- `check_counter_and_reload_state`: Reads a 16-bit global variable and compares it to 128; if equal, stores -8 back into that variable and sets another global to 1.
- `advance_counter_check_transitions`: Reads a signed 16-bit global counter; if nonzero, loops that many steps (in the direction of its sign) incrementing a second global position variable each iteration, and at every step where the position is aligned to an 8-step boundary calls another routine to look up a transition type.
- `check_adjacent_tile_type_pairs`: Reads a global word, decrements it by one to form an index in d6 and stores another global word into d5, then calls a lookup routine.
- `frag_move_add_cmp_bcs_bcc_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then adds d1 to d0, then compares d0 with 5, then branches if the carry flag is set, then compares d0 with 236, then branches if the carry flag is clear, then copies d0 to a fixed memory address, then returns.
- `lookup_indexed_byte_from_table`: Saves registers d0-d1/a0-a2 on the stack, then shifts d6 right by 3 and masks to 16 bits.
- `wrap_eight_word_values_cyclically`: Loads a pointer to a global structure and loops 8 times over entries spaced 44 bytes apart.
- `initialize_inactive_scroll_slots`: Calls a helper routine and masks its return value with 31; if the result is nonzero it returns immediately.
- `frag_move_add_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies a fixed memory address to d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `update_scroll_position_with_vposr`: Reads two global words, applies rotate-right operations to combine them into a delta value, reads the VPOSR hardware register at a fixed address, and adds the computed delta (with bit 7 forced set) to VPOSR. It then updates both global words with the new position using XOR and complement operations.
- `frag_lea_move_bsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 4 to d7, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_fragment_position`: Updates a fragment structure pointed to by a0, handling three modes based on fields at offsets 34, 38, and 42.
- `assign_slot_from_proximity_check`: Checks that a structure pointed to by a0 has a nonzero word at offset 0 and a zero word at offset 42.
- `update_fragment_animation_frame`: Loops five times over fragment structures starting at a fixed address, incrementing the word at offset 40 of each and selecting a long value from a table at a fixed address using bits masked by 6 shifted left by one, storing it at offset 8.
- `update_entities_and_check_collisions`: Loops four times over a table of 22-word structures starting at a global address, checking each entity's active flag at offset 42.
- `update_scroll_and_check_collisions`: Updates horizontal and vertical scroll positions using a speed value from a global variable, checks tile collisions at the new position by calling a lookup routine with offsets of -5 and +3, and processes a countdown timer that decrements a counter each frame, triggering boundary clamping and direction reversal when it reaches zero.
- `frag_addq_cmpi_bcs_clr_move_andi_asl_le`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 12, then branches if the carry flag is set, then clears a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 65534, then shifts d0 left by 1, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a fixed memory address, then returns.
- `check_proximity_and_advance_state`: Loops four times over entity structures at a global address calling a proximity-check routine on each.
- `reset_state_and_advance_intro_frame`: Clears a global word, masks the low bit of another global word to zero, clears two more globals, then calls an input-processing routine and an intro-advance routine.
- `advance_intro_frame_and_load_pointer`: Compares a word at offset 34 of a global block against 15; if below, increments it.
- `increment_frame_counter_and_transition`: Calls an input-processing routine, then increments a word at offset 34 of a global block.
- `initialize_level_state_and_counters`: Calls two subroutines, copies three global words and sets one to -1, then decrements a two-byte BCD counter pair using sbcd.
- `increment_bcd_counter_and_display`: Adds 1 in BCD mode to a byte at a fixed global address, then adds zero in BCD mode to an adjacent byte below it, effectively incrementing a two-digit BCD counter.
- `clear_flag_on_proximity`: Tests the word at offset 42 of the structure in a0; if zero it returns immediately.
- `select_next_animation_frame`: Calls a random number routine, masks the result to 3 bits, rejects values of 5 or above and repeats of the current selection, then loads two words from a table indexed by the chosen value into global variables and cycles a counter modulo 6 to load a longword from a second table.
- `check_proximity_update_timer`: Computes the absolute difference between two pairs of global word values and checks whether each is less than 16.
- `copy_inverted_bytes_to_chip_memory`: Reads a global word, masks the low 4 bits, shifts left by 3 to compute a byte offset into a global table.
- `copy_word_pairs_to_chip_memory`: Increments a global counter, masks bits 1-2 (via AND with 6 then shift left by 1) to select one of four pointers from a global table.
- `display_two_nibble_word`: Reads a 16-bit word from a global variable, splits it into two 4-bit nibbles (low and high), then calls another routine four times to write each nibble as a digit character at consecutive screen positions in two separate display areas.
- `display_two_nibble_word_2`: Reads a 16-bit word from a global variable, extracts the low and high nibbles, and calls another routine twice to render each nibble as a digit at consecutive positions in a single display area.
- `display_counter_and_decrement_bcd`: Reads a 32-bit value from a global variable, extracts six 4-bit nibbles by repeated shifts and masks, writes each as a digit character to screen positions, then if the value is nonzero performs a multi-byte BCD decrement across four consecutive bytes of the counter.
- `display_six_digit_counter`: Reads a 32-bit value from a global variable and extracts seven 4-bit nibbles by repeated right shifts and masks, calling another routine to write each nibble as a digit character at consecutive screen positions in reverse order.
- `add_bcd_counter_pair_and_compare`: Adds four pairs of BCD bytes from two global addresses using abcd with carry propagation across offsets 73/77, 72/76, 71/75, and 70/74.
- `fill_bitmask_rows_with_pattern`: Reads a count from a global variable and fills that many rows of a 41-byte-stride bitmap starting at a fixed address with 255 bytes, then ORs a byte from an 8-entry lookup table (indexed by the low 3 bits of the count) into the first and last byte of the filled region.
- `copy_data_and_increment_bcd_counters`: Copies 32 words from one global buffer to another, clears a flag, decrements a byte countdown timer with clamping at 55, then increments three BCD counter pairs by adding 273 each when below thresholds of 2184, 2730, and 3549 respectively, rolling over a frame counter at 16.
- `increment_bcd_digits_in_place`: Loops 32 times over two parallel arrays of 16-bit words, comparing each nibble (low, mid, high) of a destination word against the corresponding nibble of a source word and incrementing it by one in that digit's position if they differ, then calls another routine.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decrement_bcd_counters_and_timer`: Clears two global flags, decrements a byte timer that adds its value to a global variable when below 207, then decrements three BCD counter pairs by subtracting 273 each if nonzero, rolling over a frame counter at 16 and copying a longword from one global address to another on overflow.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decrement_bcd_digits_in_place`: Loops 31 times over an array of 16-bit words, decrementing each nonzero nibble (low, mid, high) by one in its respective digit position, then calls another routine.
- `check_entity_screen_alignment`: Tests that a word at offset 54 is nonzero, then compares two global words shifted right by 3 (one with an offset of 2 added) for equality.
- `process_scoring_and_update_frame`: Repeatedly checks a long at offset 78 of a global block; while nonzero it calls a display routine, sets another long to 1, and calls a BCD-addition routine, up to four times.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `decompress_run_length_data`: Looks up a pointer from a table indexed by a global variable, reads a control byte and copies literal bytes or run-length encoded sequences (a repeated byte followed by a count) into a buffer at a fixed address, calling another routine to advance the output when 30 bytes have been written.
- `frag_clr_addq_cmp_beq_adda_rts_movea`: Short code fragment that clears d6, then adds 1 to d7, then compares d7 with 152, then branches if the last result was zero, then adds 10 to a1, then returns, then clears d7, then adds 7520 to a6, then copies a6 to a1, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (8 times in a row), then returns.
- `initialize_level_and_load_graphics`: Calls several subroutines to clear buffers and load graphics data from two byte tables at fixed addresses, skipping entries equal to 255.
- `run_frame_update_and_wait`: Calls two subroutines, increments a global word by 2 and toggles a bit-0 counter.
- `blit_bitmaps_to_screen`: Reads tile indices from a source list pointed to by a1, selects an 8-byte-wide bitmap pattern from a table at a fixed address (offset by index times 16), and copies it into a screen buffer with 40-byte row stride using bit-by-bit selection from a 32-bit mask in d6; processes two interleaved passes per entry then recurses for the next.
- `blit_bitmaps_from_pattern_table`: Reads tile indices from a source list in a1; for each non-negative byte, uses the value shifted left by 4 as an offset into a pattern table at a fixed address, then copies 8 bytes per row across 4 rows with a stride of 40 bytes between rows and 1280 bytes between row groups, advancing the destination pointer by 1 after each tile.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_word_arrays_between_buffers`: Looks up a pointer from a table indexed by a global variable and copies eight 16-bit words into one buffer, then copies 32 16-bit words from another fixed buffer to a third, using dbra loops for both transfers.
- `decrement_timer_and_reset_state`: Decrements a global countdown word; when it reaches zero, checks if another global equals a specific value, and if not, resets several globals to fixed constants while running two busy-wait delay loops of 300 and 100 iterations respectively.
- `poll_input_and_dispatch_command`: Clears three global variables, calls joystick polling routines, checks that both returned zero and a third value is non-negative, then calls several sub-routines in sequence before invoking an indirect function pointer from a global variable and clearing it.
- `initialize_display_and_copy_data`: Clears several global variables, calls two subroutines, stores function pointers into globals, then programs the Blitter by writing source addresses, lengths, and control words to fixed hardware registers in two loops of two iterations each.
- `frag_move_lea_add_lsr`: Short code fragment that copies 9 to d6, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2 to d7, then copies 9424 to d0, then adds the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then shifts d1 right by 3, then adds d1 to d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_op_words`: Contains thirteen sixteen-bit words whose value decodes as ori.b with immediate zero to various data registers, each of which is a no-op; this range is most likely a data table referenced by address from other code rather than executable instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_lea_dbra_rts`: Short code fragment that copies d0 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `initializes_blitter_display_regions`: Loops 9 times over two tables of offsets and sizes to compute source addresses, then for each entry loops twice writing Blitter and Display control registers (base address at offset 80, height at offset 66, stop at offset 84, modulo at offset 88) with a base value incremented by 16000 per inner iteration.
- `sets_up_blitter_with_sprite_data`: Loops 9 times reading from three tables to compute source and destination addresses, then for each entry loops twice writing Blitter control registers including a fixed destination pointer, a computed source pointer, dimensions derived from table values shifted left by 8 and 4, and a stop value of 4042 plus the height, advancing the source by 234 bytes per inner iteration.
- `copies_and_wraps_tile_coordinates`: First copies 9 longwords between two pairs of tables, then loops 9 times performing bounce-style wrapping on two coordinate values against fixed boundary limits, negating the velocity when out of range, reading a 12-bit masked word from one wrapped address and a 16-bit word from another, storing both results into output tables.
- `copies_words_to_sprite_buffer`: Copies 48 consecutive words from a source table (offset by a global index) into a destination buffer at stride 6 bytes per entry, then increments the global index by 2 and resets it to zero when it reaches 96.
- `generates_color_gradient_arrays`: First rotates four words in a small table, then loops 5 times reading from a source array; if the value equals 3549 it writes a fixed descending sequence (3549, 2987, 2457, 1911, 1365, 819) into six output arrays at stride 2, otherwise it stores the value minus successive multiples of 273 into those same arrays.
- `renders_digit_characters_with_wrapping`: Three sequential loops (15, 49, and 7 iterations) each read a pointer to a word, add 57 to convert it to an ASCII digit, store the byte into one of three output buffers at stride 12 or 8, advance a position by a signed delta from a velocity table with bounce wrapping against two boundary addresses, negating the velocity when out of range.
- `clear_buffer_and_load_next_segment`: Clears 160 longwords at a fixed address to zero, then reads a word index from a global variable to look up a pointer in a table; if the pointer is not -1 it advances the index by 4 and calls a tile expansion routine, otherwise it resets the index to zero and loops back.
- `expands_tile_indices_to_buffer`: Reads bytes from a source list in a1; for each byte that is not 255, it uses the value shifted left by 4 as an offset into the table in a0 and copies 14 consecutive bytes into a destination buffer pointed to by a2 at stride 40, then loops back to process the next source byte.
- `copies_rows_with_frame_counter`: Increments a global frame counter; if it is below 16, copies (counter minus 1) groups of 9 longwords from a fixed source table to a destination at offset 1024, otherwise it stores a routine address into a global function pointer and clears the counter.
- `frag_addq_cmpi_bcs_move_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the carry flag is set, then copies an address to a fixed memory address, then returns.
- `initializes_display_and_blitter`: Sets a control register to 15, writes 65535 to a flag, then loops 3 times initializing 60-byte blocks with a default data pointer, width of 64, height of 1, color of 124, and several cleared fields; afterwards it writes matching values into four Blitter channel register sets and initializes four sprite descriptor structures with pointers to name tables and a shared terminator.
- `process_entities_and_update_display`: Checks if a global equals 217 decimal, toggling bit 1 of another global and clearing it if so.
- `decrement_timer_and_advance_position`: Decrements a 16-bit countdown at offset 32 of the structure in a0, reloading it from offset 34 when it goes negative.
- `advance_position_with_conditional_clamp`: Reads a signed velocity from offset 10 of the structure in a0, adds it to the position at offset 8, and if a flag at offset 46 is zero checks whether the position exceeds an upper bound at offset 12, clamping and resetting both bounds on overflow.
- `read_entity_command_pair`: Reads the command pointer from offset 24 of the structure in a0, fetches a byte; if non-negative it indexes two tables to load words into offsets 8 and 14, advances the pointer, and stores it back.
- `update_blitter_and_wait_vposr`: Loops four times over entity structures and a Blitter read buffer, testing bits of a global mask shifted right each iteration.
- `load_entity_sprite_from_table`: Reads a byte from the command stream in a2, shifts it left by one for a word index and by two for a long index, stores the result at offset 54 of the structure in a0.
- `frag_move_bra`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `initialize_entity_command_state`: Clears the word at offset 52 of the structure in a0, stores a2 into offset 24, then reads the word at offset 54 as an index to load a long from one table into offset 48 and a word from another table (indexed by half that value) into offset 50.
- `parse_entity_command_bytes`: Reads two bytes from a2 into d0 and d1, stores the updated a2 pointer at offset 24 of the structure in a0, compares the first byte against a value at offset 0 of that structure, and if less, sets offset 16 to -1 and stores both bytes at offsets 18, 34, and 32 before branching.
- `frag_move_bra_2`: Short code fragment that copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `parse_entity_command_stream`: Reads two bytes from the command stream pointed to by a2, stores them into global words and advances the pointer at offset 24 of the structure in a0.
- `adjust_four_values_by_direction`: When a direction flag in d7 is zero and two global words differ, decrements a countdown timer and reloads it from another global on underflow; then either decrements or increments four 16-bit fields at offsets 0, 60, 120, and 180 of the structure in a0 depending on whether the current value exceeds a threshold.
- `build_joystick_adf09e_register_value`: When a global flag in d7 is zero, reads the current word at hardware address a fixed address, clears its low byte, then tests eight 16-bit fields at offsets 200, 140, 80, 20, 202, 142, 82, and 22 of the structure in a0, setting individual bits (bit 6 twice, bit 5, bit 4, bit 2 twice, bit 1, bit 0) for each nonzero field.
- `frag_move_andi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then masks d0 with 255, then copies d0 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_andi_asl_lea_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then masks d0 with 255, then shifts d0 left by 1, then loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then returns.
- `load_word_from_indexed_table`: Reads a byte from the pointer in a2, zero-extends and doubles it as an index into a table at a fixed address, stores the resulting 16-bit word to offset 14 of the structure in a0, saves the incremented pointer to offset 24 of that structure, and writes a fixed address to offset 160 and the value 1 to offset 164 of the structure in a1.
- `frag_move_bra_5`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a0 (2 times in a row), then copies a2 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies a2 to the memory at an offset from a0, then clears the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
