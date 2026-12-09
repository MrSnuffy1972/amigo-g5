# Game 6181 (dr. mario (1994)(trash)(pd)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06181). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908608 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 166 of 166 named (0 author symbols), 166 of 166 described (39 by rule, 100 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 344 of 344 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 199956 bytes, 71 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3815 of 3817 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 504 |
| code | 6066 |
| data | 113073 |
| padding | 485 |
| unused | 788480 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dr. Mario (1994)(Trash)(PD).adf:DRMario.exe | 1 | 80 | 4 |
| Dr. Mario (1994)(Trash)(PD).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1468 | 90 |
| Dr. Mario (1994)(Trash)(PD).adf:DRMario.exe#unpacked | 1 | 2251 | 71 |

## Cases handled

- runtime segment an address: 266 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- dr. mario (1994)(trash)(pd)/Dr. Mario (1994)(Trash)(PD).adf:DRMario.exe: crunched executable unpacked with ancient scan (ByteKiller 3.0 (xfd), 102472 -> 199956 bytes), 76 of 76 windows confirmed in reference RAM, loaded at an address: recovered as u3
- 1 never-loaded region(s), 199956 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dr. Mario (1994)(Trash)(PD).adf:DRMario.exe

- `decompress_rle_to_vram`: Reads a bitstream from a packed source using two helper routines for bit extraction, decoding RLE-style tokens (literal bytes copied backward with an offset, or repeated runs), and writes the decompressed output downward into video memory at chip address a fixed address.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `shift_packed_longword_right`: Returns the longword four bytes before the address register shifted right by one bit, with the top bit set from a flag bit in a data register, which is a single step of a bit reader.
- `shift_bits_from_packed_longwords`: Shifts a register right by a count given in the argument, reloading from the previous packed longword whenever the register empties and feeding a flag into the top bit, which is a bit-reader loop.

### Dr. Mario (1994)(Trash)(PD).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_enter_loop`: Reads the vertical beam position from the custom chip, masks it with 2046, and stores the result into several global variables.
- `populate_value_table`: Calls two initialization routines, updates a global pointer twice, then enters a loop that stores the high and low words of a 32-bit value into a table, incrementing the source value by 40 each iteration for three entries.
- `populate_data_table`: Loops seven times to store the high word and low word of a value from d0 into a table starting at a fixed address, incrementing the source value by 72 each iteration.
- `frag_movea_bsr_move_rts`: Short code fragment that copies a fixed memory address to a0, then calls another routine (2 times in a row), then copies an address to the memory at an offset from a0, then returns.
- `setup_structure_and_call_routines`: Loads a longword from offset 242 of the structure in a0 and calls another routine with it.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 68034 to a fixed memory address, then copies 55234 to a fixed memory address, then copies 80 to a fixed memory address (2 times in a row), then clears a fixed memory address (2 times in a row), then returns.
- `frag_move_beq_cmp_bne_addq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_subi_cmpi_beq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then compares the memory at a0 with 1, then branches if the last result was zero, then compares the memory at a0 with 2, then branches if the last result was zero, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `check_trigger_and_initialize`: Reads CIAA_PRA and ANDs it with a word at offset 280 of the structure in a0; if nonzero and a flag at offset 278 is zero, clears several fields, sets the flag to 1, calls two subroutines, and zeroes three additional words.
- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `check_trigger_and_set_state`: Reads CIAA_PRA and ANDs it with a word at offset 280 of the structure in a0; if nonzero and a flag at offset 278 is zero, sets the first word to 1, writes 2 to offset 340, clears two words, then calls two subroutines.
- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `check_trigger_and_increment_counter`: Reads CIAA_PRA and ANDs it with a word at offset 280 of the structure in a0; if nonzero and a flag at offset 278 is zero, increments a counter at offset 294, sets the first word to 1, clears two words, calls two subroutines, and zeroes offset 308.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `process_entries_with_loop`: Loads a longword from offset 242 of the structure in a0, adds 6400, calls another routine, and stores results into offsets 76, 84, 88, 98, and 102 of the structure in a5.
- `iterate_sprite_data_entries`: Loops twelve times calling a subroutine with incrementing index and data from a pointer at offset 348 of the structure in a0, then checks a counter at offset 352; when it reaches 16, resets it and reloads the pointer or reads a new entry from a table indexed by a byte.
- `frag_move_rts_4`: Short code fragment that copies d0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `initialize_structure_fields`: Calls another routine, then conditionally stores a fixed address and zeroes two words in global memory if a returned pointer matches a global variable.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `update_game_state_structures`: Calls another routine twice to retrieve values used to populate multiple fields in a structure pointed to by a5, then updates values in a structure pointed to by a0 and decrements a counter at offset 342; if that counter reaches zero, it clears several 16-bit fields and sets a value of 50 at offset 270.
- `calculate_offset_values`: Increments a 16-bit value read from offset 294 in the structure pointed to by a0, stores its quadruple at offset 248, clears offset 246, and stores twelve minus half the incremented value at offset 298.
- `update_sprite_frame_and_spawn`: Decrements a 16-bit counter at offset 354 of the structure in a0, then compares the value at offset 306 with the frame index at offset 294; if they differ it branches to another routine.
- `spawn_fragment_and_initialize_fields`: Tests bit 1 of d1; if set and the word at offset 294 of a0 is not greater than 19, it loads a longword from offset 242 of a0, adds 1922 to it, calls another routine with that value, then writes the result into offsets 80 and 84 of the structure in a5, stores fixed constants at offsets 64, 68, 88, 100, and 102 of a5, increments the word at offset 294 of a0 by 1, sets offset 270 to 1, and calls two more subroutines.
- `adjust_sprite_index_with_cooldown`: Reads a 16-bit index at offset 296 of the structure in a0, computes a parity-based direction from d1 (bit 8 of d1 XORed with d1 shifted right by one), and if bit 8 is set increments the index while if clear decrements it, but only when a cooldown counter at offset 354 is zero; after adjusting, it resets the cooldown to 6 and calls another routine.
- `decrement_counter_and_copy_word`: Tests bit 0 of d1 and checks that the word at offset 354 of a0 is zero and that d3 is nonzero; if all conditions are met it decrements d3 by 1, stores the result as a word at offset 296 of a0, writes 6 to offset 354, calls another subroutine, and then copies the word from offset 294 of a0 to offset 306 of a0 before returning.
- `initialize_sprite_descriptor`: Adds 1922 to a long value at offset 242 of the structure in a0, calls another routine with the result, then stores that value and several constants into fields of the structure pointed to by a5.
- `frag_move_divu_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies d1 to d2, then divides d2 by 10 (unsigned), then copies the memory at an offset from a0 to d3, then copies 10 to d4, then returns.
- `frag_move_andi_lea_eor_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 65534, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d1, then copies a fixed memory address to d2, then exclusive-ors d2 into d1, then returns.
- `scan_matching_blocks_2`: Scans a table to find matching byte sequences using computed indices, updates a structure field with the result, and if a counter reaches a limit stored at offset 248, resets several structure fields and sets a global variable to all-ones.
- `configure_display_parameters_2`: Reads a long value from offset 242 of the structure in a0, increments a counter when a global mode word has its low two bits clear, computes display coordinates via multiplication and subtraction, calls a conversion routine, and writes position and attribute values into the structure pointed to by a5.
- `configure_display_parameters`: Adds 25600 to a long value at offset 242 in the structure pointed to by a0, calls another routine with the result, then stores a fixed address and the returned value along with several constants into fields of the structure pointed to by a5.
- `initialize_state_and_toggle_flag`: Stores values at offsets 278, 264, and 266 of the structure in a0, calls another routine twice with different table pointers and d7 values, then tests a global word; if negative and matching another global word, it toggles bit 0 of that global and calls a third routine.
- `tiny_move_rts`: Small routine of 2 instructions that copies 3 to (a0), then returns.
- `rearrange_bitfield_bits`: Reads a 16-bit word from offset 264 in the structure pointed to by a0, masks bits 9-10 and shifts them left by two, masks bits 11-12 and shifts them right by two, ORs both groups with the remaining bits, and writes the modified word back to the same offset.
- `frag_subi_tst_beq_bne_move_rts`: Short code fragment that subtracts 1 from d7, then tests d6, then branches if the last result was zero, then tests an indexed entry from a0, then branches if the last result was not zero, then tests an indexed entry from a0, then branches if the last result was not zero, then copies d7 to the memory at an offset from a0, then copies 1 to d6, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to d6, then returns.
- `decode_and_store_block_attributes`: Reads a word from offset 264 of a0, calls two subroutines with values from offsets 264 and 266, and sets flags at offsets 268 and 274 to 1.
- `write_block_data_and_scan_table`: Writes the byte from d4 into three indexed positions of the table at a0 (offsets 2, 114, and 122), then reads an index from offset 264 masked to 7 bits, fetches a byte, calls another routine, and if the result in d7 is not greater than 3 tests bit 11 of the index before branching.
- `frag_addi_andi_move_bsr_cmpi_bgt_tst_bp`: Short code fragment that adds 8 to d3, then masks d3 with 127, then copies an indexed entry from a0 to d5, then calls another routine, then compares d7 with 3, then branches if the comparison was greater, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then returns.
- `frag_bsr_rts_3`: Short code fragment that calls another routine, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then calls another routine, then returns.
- `scan_table_and_update_counters`: Clears the word at offset 282 of a0, then loops downward from index 119 to 0 reading bytes from offsets 122 and 2 of the structure.
- `process_matching_condition`: Clears d7, compares two global words for equality, and if equal calls another routine with a fixed address in a1, increments a 16-bit field at offset 294 clamping it to 20, increments a counter at offset 338, and calls yet another routine.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies 1 to d7, then loads the address of a fixed memory address into a1, then calls another routine, then copies 1 to the memory at an offset from a0, then returns.
- `scan_matching_blocks`: Stores two 16-bit values into global variables, then scans a table at a0 using d3 as an index to find consecutive bytes matching d5, updating d1 and d7 based on match counts in groups of eight entries across the table.
- `process_active_tile_and_scan`: Sets a flag at offset 270 of the structure in a0, rotates three linked pointers through offsets 72, 144, and 216 of a table entry, then if the index at offset 290 is non-negative reads a type byte from offset 122 plus that index, clears it, writes 3 to offset 2 plus the index, masks the type with 7, and dispatches to different sub-routines based on whether the masked value equals 1 or not.
- `frag_cmpi_bne_subi_bsr_bra`: Short code fragment that compares d5 with 2, then branches if the last result was not zero, then subtracts 8 from d7, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_addi_bsr_bra`: Short code fragment that compares d5 with 3, then branches if the last result was not zero, then adds 1 to d7, then calls another routine, then jumps to another point in the code.
- `scan_index_clear_entry`: If d5 equals 4 it decrements d7 by one and calls another routine, then stores -1 at offset 290 of a0.
- `frag_subi_cmpi_bne_clr_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then compares the memory at an offset from a0 with 2, then branches if the last result was not zero, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 10 to the memory at an offset from a0, then returns.
- `compute_address_and_store`: Decrements d0 by one and stores it at offset 286, writes byte value 3 into the table at a0 at that index, then computes two address values from d0 using masking, multiplication, and addition with constants.
- `frag_or_addi_bcc_ori_move_rts`: Short code fragment that merges d1 into d0, then adds 4096 to d1, then branches if the carry flag is clear, then merges 2 into d1, then copies d0 to the memory at a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_tst_beq_andi_ori_move_lsl_bsr_rts`: Short code fragment that tests an indexed entry from a0, then branches if the last result was zero, then masks an indexed entry from a0 with 8, then merges 5 into an indexed entry from a0, then copies an indexed entry from a0 to d6, then shifts d6 left by 3, then merges 5 into d6, then calls another routine, then returns.
- `frag_subq_move_clr_beq_btst_bne_bra`: Short code fragment that subtracts 2 from the memory at an offset from a0, then copies 119 to d7, then clears a fixed memory address, then copies an indexed entry from a0 to d4, then branches if the last result was zero, then tests bit 4 of d4, then branches if the last result was not zero, then jumps to another point in the code.
- `dispatch_fragment_tile_type`: Stores the fragment index from d7 into a global variable, then reads the low nibble of the tile-type byte at offset 114 in the structure pointed to by a0 indexed by that value and branches on it: types 5, 1, or 2 jump to one handler, type 3 to another, type 4 to a third, and any other value falls through to a default path.
- `frag_move_beq_btst_bne_bra`: Short code fragment that copies an indexed entry from a0 to d4, then branches if the last result was zero, then tests bit 4 of d4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_beq_btst_bne_bra_2`: Short code fragment that copies an indexed entry from a0 to d4, then branches if the last result was zero, then tests bit 4 of d4, then branches if the last result was not zero, then jumps to another point in the code.
- `process_fragment_tile_interactions`: Sets bit 4 of the status byte at offset 114 for the current fragment slot, then if the word at offset 274 is negative, swaps tile data between offsets 122 and 2, marks the fragment type as 3, clears the status byte, composes a combined value from the tile and slot index, stores it at offset 336 with an added offset of 4, calls two subroutines to process it, then clears offset 336 and sets a global flag to 1.
- `frag_tst_bpl_addi_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then adds 12 to the memory at an offset from a0, then returns.
- `frag_move_tst_bpl_cmp_bne_bsr_rts`: Short code fragment that copies 1 to the memory at an offset from a0, then tests a fixed memory address, then branches if the last result was not negative, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address, then calls another routine, then returns.
- `update_digit_display_fields`: Stores 1 at offset 308 of a0, then reads two bytes from a table indexed by the word at offset 294 of a0, ORs each with 48 to convert to ASCII digits, and writes them to consecutive global byte locations.
- `process_pending_fragment_data`: If a 16-bit counter at offset 326 of the structure in a0 is nonzero, clears it, decrements it as a loop count, sets flags at offsets 292 and 274, calls another routine to get a position value stored at offset 250, then loops to find an empty slot by checking a byte table at offset 122 indexed by the low three bits of the counter.
- `update_nibble_table`: Increments a global counter and uses its value in a nested loop that processes nibbles from two tables, combining them with the counter value and storing results back into a third table.
- `update_fragment_state`: Calls another routine, then enters a loop that updates a 16-bit value at offset 250 of a0 based on the returned value plus 2 masked to 11 bits, repeating until specific bit patterns in d1 (bits 11 and 10 both set, or bits 8 and 7 both set) are no longer matched.
- `clear_global_and_compute_xor`: Clears a global word variable, calls another routine, tests bit 7 of d1, and if clear stores a fixed value into the global then XORs it with the word at offset 280 of a0; finally copies values from d3, d4, and d5 into d0, d1, and d2 before branching to shared code.
- `calculate_fragment_position`: Clears a global 16-bit variable, calls another routine, then calculates a 32-bit position value by multiplying d0 by 12 and adding scaled offsets derived from the return values in d0 and d1 to a base address loaded from offset 242 of a0.
- `frag_move_subi_bra`: Short code fragment that copies the memory at an offset from a0 to d6, then subtracts 3840 from d6, then jumps to another point in the code.
- `set_fragment_scroll_parameters_2`: Reads a base address from offset 242 of a0, computes a scroll position using indexed table lookups and arithmetic with offsets 330 and 328, stores the result at offsets 84 and 76 of the structure in a5 and at offsets 256 and 260 of a0, then branches on bit 8 of d7 to select between two sets of fixed values written into the a5 structure including color fields, dimensions, and scroll constants.
- `set_fragment_scroll_parameters`: Loads a base address into d2, shifts d7 right by 3 and masks it to index into a table of word offsets, adds the offset to the base, and stores the result at offset 80 of a5.
- `set_fragment_static_values`: Stores d2 at offset 80 of a5, then writes fixed values: 34 at offsets 98, 100, and 102, d4 at offset 64, zero at offsets 66 and 70, -1 at offset 68, and 3011 at offset 88 of a5.
- `set_fragment_parameters`: Calls another routine, then checks if the word at offset 262 of a0 is nonzero; if so, it populates offsets 80, 76, and 84 of a5 with values derived from a0 fields and global pointers.
- `calculate_mask_and_offset`: Calculates a 32-bit value by adding a byte from a table indexed by d7 masked with 7 to a base address from offset 242 of a0, then adds a scaled column offset derived from d7 shifted right by 3 and multiplied through several factors.
- `execute_dual_updates`: Performs two separate calculations involving a table indexed by d7 and a base address from offset 242 of a0, generating position values and bitmasks.
- `update_fragment_with_mask`: Calculates a 32-bit position value using d7 indexed into tables via a4 and a base from offset 242 of a0, then generates a bitmask by rotating -1 by the lower nibble of a table byte.
- `frag_move_clr_dbra_rts`: Short code fragment that copies 119 to d0, then copies 3 to an indexed entry from a0, then clears an indexed entry from a0, then loops back while counting down d0, then returns.
- `update_sprite_attribute_structure`: Calculates a sprite position from values read via a global structure pointer and indexed tables, then writes position, color, priority, and control fields into the sprite attribute structure pointed to by a5.
- `fetch_sprite_attributes`: Loads a 16-bit value from offset 294 of a0, uses it as an index into a table to fetch a byte at offset 0, calls another routine with d0 set to 10 and d1 set to 0, then repeats the lookup fetching a byte at offset 23 of the same table, stores that byte to a global variable, and calls another routine again with d0 set to 11.
- `update_multiple_sprites`: Reads a 16-bit value from offset 296 of a0 as an index into a table, then performs four consecutive calls to another routine, each time fetching a byte from offsets 0, 3, 6, and 9 of the indexed table entry and passing d0 values 5 through 8 with d1 set to 23.
- `loop_sprite_updates`: Checks if the byte at the pointer in a1 is not 255; if so, it calculates values for d0 and d1 using d7, fetches a byte from a1 and increments the pointer, calls another routine, increments d7, and loops if d7 is less than 192.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `process_table_index_entry`: Reads a word from offset 310 of the structure in a0, uses it to index a table at an absolute address, XORs the fetched value with a global variable and masks it with 127, then subtracts 8; if the result is non-negative and the byte at offset 122 plus that index equals 6, it calls two subroutines after loading data from offsets 2 and the computed index.
- `propagate_carry_across_digits`: Reads a word from offset 314 of the structure in a0 and returns if zero, otherwise clamps it to 6 and uses it as an index into a table at a fixed address combined with a base from offset 296.
- `frag_tst_bpl_cmpi_bne_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then compares a fixed memory address with 2, then branches if the last result was not zero, then compares a fixed memory address with 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_movea_addi_move_subi_tst_beq_b`: Short code fragment that clears d7, then copies 0 to a3, then adds 316 to d7, then copies an indexed entry from a0 to d2, then subtracts 316 from d7, then tests d2, then branches if the last result was zero, then copies 1 to a3, then jumps to another point in the code.
- `frag_cmpa_bne_move_bsr_addq_cmpi_rts`: Short code fragment that compares a3 with 0, then branches if the last result was not zero, then copies 32 to d2, then copies d7 to d0, then copies 65486 to d1, then calls another routine, then adds 1 to d7, then compares d7 with 8, then branches if the last result was not zero, then returns.
- `initialize_display_structure_fields`: Reads a long from offset 242 of the structure in a0, adds a constant offset, and stores it into the structure in a5 at offsets 80 and 84.
- `initialize_audio_data`: Populates a table with incrementing values, finds a maximum value in a byte array, and clears several memory locations and audio-related structures.
- `frag_moveq_lea_move_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to a fixed memory address, then returns.

### Dr. Mario (1994)(Trash)(PD).adf:DRMario.exe#unpacked

- `initialize_hardware_and_enter_loop_2`: Reads the vertical beam position from offset 6 of the custom chip registers via a5, masks it with 2046, stores it into two global variables and two more globals, then calls three subroutines.
- `populate_value_table_2`: Calls two initialization routines, stores two global addresses into a pointer variable calling another routine after each store, then enters a loop of three iterations that writes the high and low words of a 32-bit value starting at a fixed address into successive 8-byte entries of a table, incrementing the source value by 40 decimal each iteration.
- `populate_data_table_entries`: Loops seven times to store the high word and low word of a value from d0 into a table starting at a fixed address, advancing by 8 bytes each iteration.
- `frag_movea_bsr_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then calls another routine (2 times in a row), then copies an address to the memory at an offset from a0, then returns.
- `setup_display_and_call_subroutines`: Loads a longword from offset 242 of the structure in a0 and passes it to a subroutine, then writes several fixed constants into offsets 64, 68, 80, 84, 88, 100, and 102 of the structure in a5.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `update_nibble_tables`: Increments a global word, calls two routines, and if two global words match a specific value, clears them and sets two global longwords to either a fixed address/a fixed address or a fixed address/a fixed address.
- `frag_move_beq_cmp_bne_addq_rts_2`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `handle_system_events`: Loads a pointer from a global variable, checks a 16-bit value at offset 270 and based on the value of the pointer calls various routines to handle different state transitions.
- `handle_input_reset`: Reads the word at offset 280 of a0 and ANDs it with the CIAA_PRA hardware register; if the result is nonzero and the word at offset 278 is zero, it clears fields at offsets 0, 306, 300, 302, and 304, sets offset 278 to 1, and calls two other routines; otherwise it stores the masked value back to offset 278.
- `handle_input_trigger`: Reads a word from offset 280 of the structure in a0, masks it with the low byte of CIAA_PRA, and if the result is nonzero while the word at offset 278 is zero, stores 1 at offset 0, 2 at offset 340, clears words at offsets 300 and 302, then calls two other routines; otherwise it stores the masked value into offset 278.
- `handle_input_increment`: Reads a word from offset 280 of the structure in a0, masks it with the low byte of CIAA_PRA, and if the result is nonzero while the word at offset 278 is zero, increments the word at offset 294, stores 1 at offset 0, clears words at offsets 300 and 302, calls two other routines, then zeroes the word at offset 308; otherwise it stores the masked value into offset 278.
- `update_sprite_attributes`: Computes sprite position via a coordinate helper, writes position and color data into the sprite attribute structure at offsets 64 through 102 of a5, then iterates over twelve entries from a pointer in a0 calling a hash routine for each.
- `process_input_and_state`: Checks two 16-bit values at offsets 342 and 304 of the structure in a0; if both are zero, calls several subroutines, checks a bit in CIAA_PRA against offset 280, and if that bit is set and offset 278 is zero, performs input processing, resets multiple fields, XORs a global variable with a value from another global, and updates the structure accordingly.
- `update_state_and_clear_counters`: Calls another routine twice to compute values stored into fields at offsets 76, 80, and 84 of the structure in a5, setting control words at offsets 64, 88, 98, 100, and 102 between calls.
- `calculate_offset_values_2`: Increments a 16-bit value read from offset 294 of the structure in a0, stores its quadruple at offset 248, clears the word at offset 246, and stores twelve minus half the incremented value into offset 298.
- `update_sprite_animation_state`: Decrements a cooldown counter at offset 354 of the structure in a0, then checks sprite attribute bits to set position and color data via table lookups, incrementing or decrementing a phase index at offset 294 or a sub-index at offset 296 with a six-frame cooldown, and calls two routines to refresh sprite attributes.
- `frag_move_divu_rts_2`: Short code fragment that copies the memory at an offset from a0 to d1, then copies d1 to d2, then divides d2 by 10 (unsigned), then copies the memory at an offset from a0 to d3, then copies 10 to d4, then returns.
- `frag_move_andi_lea_eor_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 65534, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d1, then copies a fixed memory address to d2, then exclusive-ors d2 into d1, then returns.
- `scan_matching_blocks_3`: Calls another routine, stores the result masked at offset 250 of the structure in a0, then decodes d1 into block coordinates and checks them against table entries and a threshold at offset 298.
- `process_timer_and_update_fields`: Checks the low two bits of a global variable; if zero, increments a 16-bit counter at offset 300 of the structure in a0.
- `update_fragment_status`: Checks several 16-bit flags in the structure at a0 (offsets 340, 282, 292) and returns early if any are nonzero; otherwise calls a sub-routine and reads the status word at offset 268.
- `process_fragment_logic`: Checks a 16-bit value at offset 332 of the structure in a0, performs arithmetic on offset 330, and if certain conditions are met, iterates through a grid to check byte values and calls other routines to update offsets 264, 274, or 328.
- `process_input_and_update_state`: Reads input states from a structure in a0, checks for specific bit patterns and empty cells in a grid, and updates internal counters and status flags.
- `frag_bsr_move_tst_beq_btst_bne_rts_clr`: Short code fragment that calls another routine, then copies the memory at an offset from a0 to d7, then tests d6, then branches if the last result was zero, then tests bit 11 of d7, then branches if the last result was not zero, then calls another routine, then returns, then clears the memory at an offset from a0, then returns.
- `frag_bsr_move_tst_beq_btst_rts_clr`: Short code fragment that calls another routine, then copies the memory at an offset from a0 to d7, then tests d6, then branches if the last result was zero, then tests bit 11 of d7, then branches if the last result was zero, then calls another routine, then returns, then clears the memory at an offset from a0, then returns.
- `rearrange_bitfield_bits_2`: Reads a 16-bit word at offset 264 of the structure pointed to by a0, masks it with three bitmasks (bits 0-6 and 11 kept as-is, bits 9-10 shifted right by two, bits 7-8 shifted left by two), recombines the groups with OR, and writes the result back to the same offset.
- `check_fragment_movement_blocked`: Reads a 16-bit movement word at offset 264 of the structure in a0, extracts direction bits via masks (bit 11 for forward/backward split, low 3 or 78 mask for sub-direction), and tests byte flags at offsets 98, 106, 113, 115, 121, 122, and 123 at two computed tile indices to determine whether movement is blocked.
- `update_fragment_state_2`: Updates a structure by calling another routine, setting specific 16-bit values at offsets 268 and 274, and performing bitwise manipulations on a 16-bit value from offset 264 to write bytes into a table at an offset calculated from that value.
- `process_block_type_flags`: Clears a 16-bit flag at offset 282, then loops downward from index 119 over a byte table at offset 122 of the structure in a0, checking bits 0-2 and calling another routine for matching entries; if a fourth condition is met it sets bit 3 on the entry, stores flags, decrements a counter at offset 246, increments one at offset 314, then checks a global variable and conditionally calls yet another routine.
- `compare_and_update_counters`: Clears a global word, then compares two global 16-bit values; if equal it calls another routine with a pointer to a data table at one address, increments the word at offset 294 of the structure in a0 up to a cap of 20, increments the word at offset 338, and calls yet another routine.
- `scan_matching_block_indices`: Stores two 16-bit values from d1 and d3 into global variables, then scans a table at a0 using d3 as an index to find consecutive bytes matching d5.
- `update_piece_data_and_calculate_offset`: Updates a structure by setting a status byte at offset 270, rotates three linked entries in a table pointed to by a base address plus an offset from the structure, then reads a direction byte from offset 122 indexed by a value at offset 290 and adjusts that index by calling another routine based on the masked direction.
- `frag_tst_beq_andi_ori_move_lsl_bsr_rts_2`: Short code fragment that tests an indexed entry from a0, then branches if the last result was zero, then masks an indexed entry from a0 with 8, then merges 5 into an indexed entry from a0, then copies an indexed entry from a0 to d6, then shifts d6 left by 3, then merges 5 into d6, then calls another routine, then returns.
- `process_fragment_state_table`: Decrements a 16-bit counter at offset 274 of the structure in a0, then loops downward from index 119 over fragment entries, checking type and status bytes at offsets 114, 115, and 121 for bit 4.
- `set_state_and_render_digits`: Sets the word at offset 278 of the structure in a0 to 1, then checks whether a global longword is negative and equal to another global; if so it copies from one global into the other and calls another routine.
- `process_fragment_spawn_data`: If a 16-bit counter at offset 326 of the structure in a0 is non-zero, it clears that value, decrements it by one, sets values at offsets 292 and 274 to 1 and 10 respectively, calls another routine to compute a position stored at offset 250, then loops over up to five fragment slots.
- `update_nibble_table_entries`: Checks a global counter, adds it to another global offset, then runs a nested loop over 16 entries processing nibbles from two tables.
- `update_fragment_state_loop`: Calls another routine, adds 2 to the result, masks it with 2046, and stores it at offset 250 of a0.
- `compute_fragment_position_variant`: Clears a global variable, calls another routine, then tests bit 7 of d1.
- `calculate_fragment_position_2`: Clears a global variable, calls another routine, then computes a 32-bit position by multiplying d0 by 12 and combining with a value from offset 242 of a0.
- `frag_move_subi_bra_2`: Short code fragment that copies the memory at an offset from a0 to d6, then subtracts 3840 from d6, then jumps to another point in the code.
- `calculate_complex_fragment_offset`: Computes a 32-bit value by combining a byte from a table indexed by d7 with values at offsets 330 and 328 of a0, using multiplication and shifts.
- `set_fragment_parameters_from_a0`: Calls another routine, then checks if the 16-bit value at offset 262 of a0 is nonzero.
- `calculate_dual_fragment_offsets`: Performs two calculation sequences using table lookups indexed by d7 masked with 7, bit rotations of bytes from offset 8 of a4, and multiplications involving offset 336 of a0.
- `update_fragment_with_bitmask`: Stores d7 in a global variable, computes a 32-bit position from a table at a4 and offset 336 of a0, then generates a bitmask by rotating a nibble from the table into a 20-bit value stored globally.
- `frag_move_clr_dbra_rts_2`: Short code fragment that copies 119 to d0, then copies 3 to an indexed entry from a0, then clears an indexed entry from a0, then loops back while counting down d0, then returns.
- `update_sprite_attribute_structure_2`: Calculates sprite position and color values from a global structure and lookup tables, then writes these into the sprite attribute structure pointed to by a5 including position fields, control words, and color/priority masks.
- `fetch_sprite_attributes_from_table`: Loads a 16-bit index from offset 294 of the structure in a0, uses it to fetch two bytes from a lookup table at offsets 0 and 23.
- `update_multiple_sprite_attributes`: Loads a 16-bit index from offset 296 of the structure in a0 and uses it to fetch four bytes from a lookup table at offsets 0, 3, 6, and 9.
- `loop_sprite_updates_2`: Checks if the byte at the pointer in a1 is not 255; if so, it calculates values for d0 and d1 using d7, fetches a byte from a1 and increments the pointer, calls another routine, increments d7, and loops if d7 is less than 192.
- `frag_bsr_rts_5`: Short code fragment that calls another routine (2 times in a row), then returns.
- `process_table_index_and_advance`: Reads a 16-bit value at offset 310 of the structure in a0, uses it to index into a table to fetch another 16-bit value, XORs with a global word, masks with 127 and subtracts 8; if non-negative and the byte at offset 122 plus that index equals 6, calls two subroutines.
- `increment_decimal_display_with_carry`: Reads the 16-bit value at offset 314 of the structure in a0, clamps it to a maximum of 6, uses it minus one (shifted left by 2) plus the word at offset 296 to index into a table and fetch a byte containing two decimal digits.
- `manage_fragment_loop_and_display`: Checks a global 16-bit value for negative sign; if not negative or if two other globals are not both equal to 2, it enters a loop over eight indices that reads bytes from offset 476 of the structure in a0, optionally calls another routine with d0 set to 32 and d1 set to -50, then returns.
- `initialize_data_structures`: Fills a table with incrementing values, finds a maximum byte value in a buffer to calculate an offset, clears a series of memory locations, sets a bit in a hardware register, and resets audio volume registers to zero.
- `update_audio_and_state`: Increments a global byte counter, wrapping it to zero with a reset of a 16-bit field when it exceeds a limit, then calls four sprite-update routines for entries at offsets 0, 16, 32 and 48 from a base in chip RAM.
- `update_sprite_and_dispatch_command`: Loads an entity pointer from a table indexed by a register offset, combines high and low nibbles of two bytes at offsets 0 and 2 to select a graphics descriptor from a lookup table, then loads position, animation frame count, and other fields into the entity structure.
- `update_position_with_bounds`: Updates a position value based on a speed parameter, checks against bounds, and updates related counters and memory locations when the position exceeds or falls below specified limits.
- `frag_move_beq`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a4.
- `compute_offset_from_table`: Reads a byte at offset 25 of the structure in a4, uses bits to index into a lookup table and multiply by a nibble from offset 24, then adds the resulting value to a word at offset 16 and stores it at offset 6 of the structure in a5.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a4, then returns.
- `frag_moveq_move_beq_cmpi_lsr_bra`: Short code fragment that loads 0 into d0, then copies a location in the code to d0 (2 times in a row), then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_andi_asl_lea_cmp_blt_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then masks d0 with 15, then shifts d0 left by 1, then copies the memory at an offset from a4 to d1, then loads the address of a location in the code into a0, then compares d1 with the memory at a0 (advancing a0), then branches if the comparison was less, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5, then returns.
- `dispatch_sprite_command_type`: Reads a command type from the low nibble of the word at offset 2 of the structure in a4 and branches to one of several handlers based on its value (1 through 6, plus 0 for a default path).
- `decrement_and_clamp_word`: Subtracts a byte value from a 16-bit word at a specific offset in a structure, clamps the result to a minimum value of 113, and stores the final result.
- `frag_moveq_move_add_cmpi_bmi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then adds d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then compares d0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a5, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_counter_and_copy_word`: Calls another routine, then reads a byte from offset 3 of the structure in a4, shifts it right by 4 bits, and if nonzero adds it to the byte at offset 19, clamping that byte to 64 if it exceeds 63.
- `dispatch_input_command`: Subtracts a masked byte from a counter at offset 19 of the structure in a4, clamping to zero if negative, then dispatches on the low nibble of the byte at offset 2 to set joystick fire bits in CIAA_PRA or write values to global variables.
