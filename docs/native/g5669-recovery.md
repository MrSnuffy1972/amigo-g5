# Game 5669 (Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05669). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (920256 top-level bytes in 47 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 338 of 338 named (0 author symbols), 338 of 338 described (75 by rule, 159 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1996 of 1996 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 490097 bytes, 192 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11277 of 11444 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 556619 |
| code | 35852 |
| data | 271185 |
| padding | 9496 |
| unused | 47104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR | 1 | 103 | 4 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:LEMMINGS!!! | 1 | 154 | 1 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 260 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 568 | 76 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1018 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 490 | 23 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR#unpacked | 1 | 1219 | 23 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:LEMMINGS!!!#unpacked | 1 | 7 | 1 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:main (raw code file, load address unknown) | 1 | 858 | 39 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:Code (raw code file, load address unknown) | 1 | 6757 | 129 |
| Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:Ground2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E75) A7=an address (A7)=an address, slid to exec.library -an address): 495 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-k2-rs-m1500): 231 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 272 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 793 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 453 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR: crunched executable unpacked with ancient scan (emu (own depacker stub), 25512 -> 278483 bytes), 16 of 16 windows confirmed in reference RAM, loaded at an address: recovered as u7
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:LEMMINGS!!!: crunched executable unpacked with ancient scan (TryIt Cruncher 1.01 (xfd), 4580 -> 12288 bytes), 4 of 4 windows confirmed in reference RAM, loaded at an address: recovered as u8
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:main: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:Code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:Ground2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Lemmings (demo-playable) (1990)(Psygnosis)[cr SR]/Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 3 never-loaded region(s), 332971 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR

- `unpack_bitstream_and_update_display`: Saves the current DMA control and interrupt enable registers into global variables, sets both to all-ones, then sets bit 1 of CIAA PRA. Calls a routine to unpack a bit-packed sprite row into chip RAM, stores pointers to two data addresses into four global locations, restores the saved DMA and interrupt values, calls another routine, clears bit 1 of CIAA PRA, and restores all registers.
- `decode_bitpacked_sprite_row_2`: Decodes a bit-packed sprite row from a compressed source table into a destination buffer at chip RAM offset a fixed address, reading one bit per pixel via helper calls to refill the bit stream when exhausted.
- `decode_bitpacked_sprite_row`: Pops a long from the stack pointed to by a0, writes d4 to the COLOR00 hardware register, sets the extend flag in the condition code register, and rotates the popped value right through carry by one bit.
- `copy_block_from_source_buffer`: Reads a marker byte from a1 and compares it against minus 95; if it matches, reads a count byte, then copies that many bytes plus one terminator from a1 to the destination at address 3C000, looping until the source pointer reaches 7FF00.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:LEMMINGS!!!

- `decompress_level_data`: Decompresses level data using an LZ-style scheme with a bit-tree lookup table, writing the result into a chip-RAM buffer and updating the background color register.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_level_header_compute_checksum`: Counts bytes from a null-terminated string in a0, computes a checksum by summing decoded nibbles over a table of 13-byte entries (masking to 11 bits), divides by 72 and stores the result plus 6 into a global word.
- `frag_cmpi_bcs_bhi_subi_rts`: Short code fragment that compares d2 with 97, then branches if the carry flag is set, then compares d2 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d2, then returns.
- `frag_lea_bsr_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine (2 times in a row), then clears a fixed memory address (2 times in a row), then returns.
- `convert_ticks_to_disk_track_sector`: Multiplies a tick count in d0 by 512, divides by 5632 to obtain a track number stored as a global word, and extracts the remainder as a sector offset stored in another global.
- `frag_btst_bne_bclr_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_btst_beq_bset_bclr_mulu_bsr_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then sets bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then multiplies d7 by d7 (unsigned), then sets bit 0 of the memory at a5, then calls another routine, then returns.
- `frag_bset_btst_beq_bclr_mulu_bsr_bra_rt`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then clears bit 0 of the memory at a5, then multiplies d0 by d0 (unsigned), then sets bit 0 of the memory at a5, then calls another routine, then jumps to another point in the code, then returns.
- `decode_disk_track_to_chip_memory`: Checks a flag at offset 3841 of a5, then programs Amiga custom registers (DMACON, DSKSYNC, ADKCON, DSKLEN, DSKPTH) to configure DMA and disk reading.
- `frag_move_moveq_addq_bclr_rts`: Short code fragment that copies 127 to the memory at a5, then loads 0 into d0, then adds 3 to d0, then clears bit d0 of the memory at a5, then returns.
- `set_bit_two_by_parity`: Sets bit two of a byte when a counter is even and clears it when the counter is odd, writing through a base address.
- `write_control_bytes_wait_bit0`: Writes four control values to bytes at fixed offsets from an address register, then polls one of those bytes until bit zero is set.
- `convert_long_to_hex_string`: Converts the 32-bit value in d1 into eight ASCII hexadecimal characters by rotating left 4 bits at a time, extracting the top nibble, adding 48 (or 55 if greater than 9), and storing each byte sequentially into a buffer starting at a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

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
- `initialize_disk_and_cia_hardware`: Saves registers d0-d4 and a0-a6 on the stack, sets a6 to the custom chip base address at a fixed address, loads a table pointer into a5, and calls two subroutines to configure disk and CIA hardware.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `store_halved_bounds_per_index`: Selects a per-index table entry, calls an unnamed routine, then stores half of two words from a source record and two buffer pointers into that entry, the second pointer offset by a width value.
- `search_four_byte_pattern_in_buffer`: Scans a null-terminated buffer pointed to by a0, comparing four bytes from d0 (rotated through successive byte positions) against consecutive bytes in the buffer.
- `frag_suba_movem_rts`: Short code fragment that subtracts a0 from a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_tst_beq_bsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `store_data_to_struct_offsets`: Uses an index in d0 to look up a word from a table, then computes an address into a structure array.
- `frag_movem_movea_tst_beq_bsr_addq_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_four_records_via_helper`: Doubles the input index in d0, reads a word offset from a table at a5 plus that doubled index, and adds it to a base pointer in a4 to locate a record.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `update_cia_timer_registers`: Doubles the input index in d0, reads a word offset from a table at a5, and adds it to a base pointer in a4 to locate a record.
- `frag_btst_beq_move_sf_ror_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then clears the memory at an offset from a2, then rotates d0 right by 1, then returns.
- `process_four_data_blocks`: Sets a6 to the custom chip base address and loads a table pointer into a5.
- `store_bytes_into_record`: When bit zero of the second data register is set, writes the second and third bytes of the first data register into fixed record fields, adds the top byte to another field unless a flag is set, and clears a further field.
- `configure_dma_audio_channels`: Sets a6 to the custom chip base address and locates a byte at offset 58 of a record via a4.
- `update_four_data_blocks`: Loads a table pointer into a5 and then calls another routine four times with a4 set to offsets 140, 172, 204, and 236 from a5, passing each block address for processing.
- `frag_btst_beq_move_st_ror_rts`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag_byte`: Decrements the input index in d0 by one, doubles it, and reads a word offset from a table at a5 plus that doubled index.
- `frag_movem_lea_subq_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_main_update_sequence`: Sets a6 to the custom chip base address and loads a table pointer into a5.
- `frag_tst_bne_move_rts_subq`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then copies 5 to the memory at an offset from a5, then returns, then subtracts 1 from the memory at an offset from a5, then returns.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `copy_three_bytes_from_table`: When a flag byte in the referenced sub-record is zero, copies three consecutive bytes from a buffer, starting at an index taken from the data register, into fields of the current record.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then returns.
- `advance_pointer_after_countdown`: Decrements a byte counter in the referenced record, and once the counter is zero, including when it already was, advances the record's first longword by twelve.
- `call_routine_four_times`: Sets a register to 32769, then loads four pairs of source and destination addresses and calls another routine on each pair in turn, then returns.
- `copy_record_and_write_dma`: When a field in the source record is set, copies about fourteen bytes of the record to a destination, writes the argument to the DMA control register, clears the source field and sets a status byte in a linked block to minus one.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `step_value_with_delay_counter`: After one call to an unnamed routine, runs a delay counter; when it expires it reloads the counter and steps a 16-bit value up toward 63 or down toward zero, depending on a mode byte, and writes the result to a second record.
- `select_output_pair_from_record`: When a flag byte in the record is clear, writes a longword and a word to the output: the record's stored values if its count is nonzero, otherwise the source longword with a count of one.
- `call_routine_four_times_2`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_next_table_entry`: When a counter byte in the record is nonzero, writes the data register to the DMA control register, looks up the next table entry from two index bytes, copies its longword and words into the record, clears the counter and returns the low byte rotated left by one bit.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `frag_tst_bne_subq_move_rts`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then subtracts 3 from d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a3, then returns.
- `frag_subi_move_rts`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_2`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `store_byte_at_offset`: Subtracts 187 from a byte in d0, masks the lower 16 bits of d0, and stores a byte at the address calculated by adding the result to offset 270 of the structure in a5 and returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_move_subi_rts`: Short code fragment that compares the memory at an offset from a2 with 255, then branches if the last result was not zero, then copies the memory at an offset from a2 to the memory at an offset from a2, then subtracts 209 from d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts_move`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32772 to the memory at an offset from a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32784 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies 32800 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32832 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_engine_tables_2`: Populates several lookup tables in memory with calculated values, including bit-shifting patterns, linear increments scaled by forty, mathematical scaling factors derived from division, and fixed multi-word records for a ninety-one-entry entity table.
- `parse_sprite_metadata_and_populate`: Parses a compressed bitstream of character codes from a lookup table at offset 10090 in A5, mapping each code to an index and storing paired offsets and metadata values into two parallel arrays starting at offsets 11676 and 11804.
- `decrement_counter_scan_linked_list`: Decrements a countdown byte at offset 15512 of the global data area; when it reaches zero, resets it to 8 and advances a read pointer through a null-terminated linked list of data segments, reading the next byte.
- `clear_and_populate_entity_slots`: Clears four words at offsets 6, 10, 14, and 18 of each of a 91-entry table of 20-byte records starting at offset 4310 in the base register.
- `init_audio_channels_and_tables`: Sets a shared flag, clears the four audio volume registers and writes a fixed value to the DMA control register.
- `advance_channels_and_wait_raster`: Advances two byte counters as its sibling routine does, calls a set of routines for each channel while a limit holds, then writes the DMA control register and waits on the raster position.
- `process_object_attributes`: Iterates through a list of pointers to update structure members, including bitwise inversions and coordinate adjustments based on internal flags.
- `load_animation_frame_fields`: Uses one byte of the caller's record as an index into three lookup tables, storing the looked-up frame values into the record's animation fields and clearing a flag byte.
- `advance_channel_position_by_speed`: Calls a byte-comparison routine on the pointer stored at offset 64 of the structure in a2, then stores the returned pointer back.
- `select_highest_byte`: Compares bytes within a list and stores the largest byte found into a structure, while decrementing a counter.
- `initialise_voice_and_write_entry`: When the record's trigger field is set, it clears the record's counters, sets its state to 4, looks up an entry in the sequence table and a starting value in a second table, then writes a longword and two words into the output buffer.
- `update_voice_and_clamp_output`: Calls seven unnamed update routines, adds the record's slide value to its pitch, keeps the pitch between about 95 and 5760, and writes the result into the output buffer at offset 6.
- `step_repeat_counter`: While a table count is non-zero, it increments the record's counter until it reaches the table's limit, then adds the table count to the record's offset field.
- `update_entity_state_attributes`: Extracts a command index from a word at offset 50 of a structure in a2 and performs conditional operations based on that index.
- `update_value_with_clamping`: Updates a value by adding a signed offset and clamps the result between a minimum and maximum range.
- `set_pitch_from_command_table`: Computes a table index from the command word and a byte in the caller's data, then loads the pitch value at that index into the record.
- `frag_move_neg_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then negates d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `update_counter_with_clamp`: Checks that the word at offset 18 of the structure in a2 is zero and that a byte at offset 4 of the object in a0 is also zero.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_byte_to_two_locations`: Copies a single byte from a table into two consecutive byte locations in another structure.
- `frag_move_rts_8`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a0, then returns.
- `frag_move_add_cmpi_blt_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to an indexed entry from a6, then adds d0 to d0 (2 times in a row), then compares d0 with 255, then branches if the comparison was less, then copies 255 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then masks d0 with 15, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then returns.
- `frag_movea_tst_beq_move_cmp_addq_rts`: Short code fragment that copies the memory at an offset from a2 to a4, then tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to d6, then compares d6 with the memory at an offset from a2, then branches if the last result was zero, then adds 1 to the memory at an offset from a2, then returns.
- `step_envelope_and_compute_pitch`: Advances a tick counter at offset 39 of the voice structure in a2 by one.
- `advance_sample_envelope_segment`: Steps a sample envelope: when its counter reaches the limit it reloads the counter and, if the table rate byte is non-negative, writes a longword and word for the new sample into the output buffer; a negative rate just backs the counter off by one.
- `frag_bsr_move_lsr_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a2 to d0, then shifts d0 right by 2, then copies d0 to an indexed entry from a6, then returns.
- `run_envelope_state_machine`: Advances the record's level envelope one step according to its state: a ramp up, a ramp down, a counted pause, or a timed hold, moving to the next state when each one finishes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_up_chip_memory_display_pointers`: Disables interrupts by writing 32767 to INTENA and DMACON, clears several global variables, then calls subroutines that write opcode-like words into chip memory at calculated offsets from a base pointer.
- `frag_move_bsr_bra`: Short code fragment that copies d1 to d2, then calls another routine, then jumps to another point in the code.
- `frag_beq_move_bsr_dbra_bra`: Short code fragment that branches if the last result was zero, then copies 5000 to d0, then copies 4095 to the memory at an offset from a6, then calls another routine, then copies 0 to the memory at an offset from a6, then calls another routine, then loops back while counting down d0, then copies d2 to d1, then jumps to another point in the code.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_st`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then sets the memory at an offset from a5 to all ones, then returns.
- `busy_wait_on_beam_position`: Reads the vertical beam position word at offset 6 of the structure in a6, masks to extract the high byte, adds 512 decimal, and compares against the original masked value.
- `decompress_chip_memory_data`: Searches chip memory at address 70000 for a four-byte tag, then decodes a run-length compressed stream into a buffer starting at 60000.
- `frag_move_bls_ori`: Short code fragment that copies the memory at a0 (advancing a0) to a fixed memory address, then branches if the comparison was lower or same (unsigned), then merges 136 into d6, then merges 96 into d6, then merges 12 into d6, then merges 0 into d0.
- `increment_bcd_counters_to_target`: Calls another routine twice, then iterates over an array of word-sized target values from a0 and 4-byte entries pointed to by a1.
- `decrement_bcd_counters_to_zero`: Calls another routine twice, then iterates over d0 entries of 4 bytes each pointed to by a0.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then copies 32 to the memory at an offset from a6, then returns.
- `process_level_object_list`: Scans a null-terminated string at a0 character by character, then iterates over a linked list of objects from a global table, calling helper routines to compare object type bytes and process each entry.
- `frag_cmpi_bcs_bhi_subi_rts_2`: Short code fragment that compares d2 with 97, then branches if the carry flag is set, then compares d2 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d2, then returns.
- `frag_lea_bsr_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine (2 times in a row), then clears a fixed memory address (2 times in a row), then returns.
- `convert_ticks_to_disk_address_copy`: Identical logic to R2 but operating on a separate set of global variables: multiplies a tick count in d0 by 512, divides by 5632 to get a track number stored globally and a sector remainder stored globally.
- `frag_btst_bne_bclr_bra_2`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_btst_beq_bset_bclr_mulu_bsr_rts_2`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then sets bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then multiplies d7 by d7 (unsigned), then sets bit 0 of the memory at a5, then calls another routine, then returns.
- `frag_bset_btst_beq_bclr_mulu_bsr_bra_rt_2`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then clears bit 0 of the memory at a5, then multiplies d0 by d0 (unsigned), then sets bit 0 of the memory at a5, then calls another routine, then jumps to another point in the code, then returns.
- `configure_dma_and_decode_disk`: Waits until a flag in a global variable clears, then programs Amiga custom chip registers: sets DMACON to 8210, DSKSYNC to 4489, ADKCON to 9500, and loads a disk parameter table address into DSKPTH.
- `frag_move_moveq_addq_bclr_rts_2`: Short code fragment that copies 127 to the memory at a5, then loads 0 into d0, then adds 3 to d0, then clears bit d0 of the memory at a5, then returns.
- `set_bit_two_by_parity_2`: Sets bit two of a byte when a counter is even and clears it when the counter is odd, writing through a base address.
- `write_control_bytes_wait_bit0_2`: Writes four control values to bytes at fixed offsets from an address register, then polls one of those bytes until bit zero is set.
- `store_rotated_nibbles`: Performs a loop that extracts nibbles from a register, applies a transformation, and stores the results into a table.
- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:SKR#unpacked

- `init_tables_and_cop`: Saves the DMA-convention and interrupt-enable registers into globals, disables all interrupts, then fills several chip-RAM lookup tables with arithmetic sequences: a 320-entry table of bitfield pairs, a 200-entry word table stepping by 40, a 256-byte table computed from adjacent bytes, a mirrored pair of short tables, and further tables of scaled values.
- `initialize_engine_tables`: Populates several lookup tables in memory with calculated values, including bit-shifting patterns, linear increments, and mathematical scaling factors.
- `parse_and_load_bitstream_metadata`: Parses a compressed bitstream from a data table to build a lookup table of offsets, then iterates through this table to populate a structure with calculated coordinates and color information for sprite rendering.
- `process_compressed_bitstream_metadata`: Decrements a counter at offset 15512 of the structure in a5 and, when it reaches zero, resets it to eight and reads the next byte from a linked list starting at offset 15514, wrapping to a second pointer at offset 15518 when the current segment is exhausted.
- `clear_and_populate_entity_slots_2`: Clears four 16-bit fields at offsets 6, 10, 14, and 18 of a 91-entry table of 20-byte records starting at offset 4310 in the global base, then decrements a countdown word at offset 10956, resetting it to 180 when it reaches zero.
- `init_audio_channels_and_tables_2`: Sets a shared flag, clears the four audio volume registers and writes a fixed value to the DMA control register.
- `advance_channels_and_wait_raster_2`: Advances two byte counters as its sibling routine does, calls a set of routines for each channel while a limit holds, then writes the DMA control register and waits on the raster position.
- `process_object_attributes_2`: Iterates through a list of pointers to update structure members, including bitwise inversions and coordinate adjustments based on internal flags.
- `load_animation_frame_fields_2`: Uses one byte of the caller's record as an index into three lookup tables, storing the looked-up frame values into the record's animation fields and clearing a flag byte.
- `advance_channel_position_by_speed_2`: Calls a helper routine that returns a pointer stored at offset 64 of the record in a2, then tests a word at offset 46; if non-zero it adds a speed value from offset 14 to a global accumulator and increments a byte counter at offset 71 within the low byte of the word at offset 46.
- `select_highest_byte_2`: Compares bytes within a list and stores the largest byte found into a structure, while decrementing a counter.
- `initialise_voice_and_write_entry_2`: When the record's trigger field is set, it clears the record's counters, sets its state to 4, looks up an entry in the sequence table and a starting value in a second table, then writes a longword and two words into the output buffer.
- `update_voice_and_clamp_output_2`: Calls seven unnamed update routines, adds the record's slide value to its pitch, keeps the pitch between about 95 and 5760, and writes the result into the output buffer at offset 6.
- `step_repeat_counter_2`: While a table count is non-zero, it increments the record's counter until it reaches the table's limit, then adds the table count to the record's offset field.
- `update_entity_state_attributes_2`: Extracts a command index from a word at offset 50 of a structure in a2 and performs conditional operations based on that index.
- `update_value_with_clamping_2`: Updates a value by adding a signed offset and clamps the result between a minimum and maximum range.
- `set_pitch_from_command_table_2`: Computes a table index from the command word and a byte in the caller's data, then loads the pitch value at that index into the record.
- `set_negative_pitch`: Negates a pitch value and stores it in a structure field, then returns immediately without further processing.
- `step_volume_envelope_counter`: Reads an instrument pointer from offset 22 of the voice record in a2, checks that its field at offset 9 is non-zero and that its field at offset 11 matches a counter at offset 43; on a match it resets the counter, increments a loop index at offset 45, and adds a table-derived value to a word at offset 10 of the voice record.
- `step_pitch_envelope_counter`: Reads an instrument pointer from offset 22 of the voice record in a2, checks that its field at offset 5 is non-zero and that its field at offset 7 matches a counter at offset 39; on a match it resets the counter, increments a loop index at offset 41, and loads a pitch value from a two-level lookup table into the word at offset 10 of the voice record.
- `advance_sample_envelope_segment_2`: Steps a sample envelope: when its counter reaches the limit it reloads the counter and, if the table rate byte is non-negative, writes a longword and word for the new sample into the output buffer; a negative rate just backs the counter off by one.
- `frag_bsr_move_lsr_rts_2`: Short code fragment that calls another routine, then copies the memory at an offset from a2 to d0, then shifts d0 right by 2, then copies d0 to an indexed entry from a6, then returns.
- `run_envelope_state_machine_2`: Advances the record's level envelope one step according to its state: a ramp up, a ramp down, a counted pause, or a timed hold, moving to the next state when each one finishes.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:LEMMINGS!!!#unpacked

- `frag_move_clr_movem_jmp`: Short code fragment that copies 32767 to a fixed memory address (2 times in a row), then clears a fixed memory address (3 times in a row), then copies several registers to or from memory, then jumps to another point in the code.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:main (raw code file, load address unknown)

- `initialize_chip_and_copy_boot_code`: Clears the DMA control register at offset 384 of chip RAM, sets both interrupt enable and DMA enable to all-ones, then copies 1718 words from a local table into chip RAM starting at address an address.
- `initialize_display_and_load_sprites`: Sets up display parameters by writing values into a table of four 8-byte entries, stores the table pointer and configuration words at offsets 128 through 150 of the structure in a6, then calls sprite decompression and loading routines multiple times before jumping to chip memory at offset 1024.
- `pulse_disk_motor_with_delays`: Saves d1, calls a wait routine and tests its result, branching out if zero.
- `wait_for_disk_ready_signal`: Loops 1000 times, each iteration calling a wait routine and then reading a long from offset 4 of the structure in a6, masking to bits 8 through 15, shifting right by 8, and comparing against 300.
- `wait_for_beam_position_match`: Busy-waits by repeatedly reading a 16-bit hardware register at offset 6 in a6, masking to its high byte, and comparing it against itself plus 512; loops until the two masked values are equal, then restores registers and returns.
- `decompress_sprite_row_data`: Searches chip memory at address an address for a four-byte tag, builds a table of five destination addresses, then decodes compressed sprite row data by reading count bytes from the source; positive counts copy literal bytes and negative counts repeat a single byte, filling rows of 44 bytes each.
- `increment_bcd_counters_to_target_2`: Calls a helper twice, then loops over an array comparing each 16-bit source word against a corresponding counter at offset 2 of successive 4-byte entries; when they differ it increments the counter nibble-by-nibble in BCD fashion until all four nibbles match, and repeats the entire pass if any counter was changed.
- `decrement_bcd_counters_to_zero_2`: Calls a helper twice, then loops over an array of 4-byte entries decrementing each 16-bit BCD counter at offset 2 nibble-by-nibble toward zero; repeats the entire pass as long as any counter was non-zero.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then copies 32 to the memory at an offset from a6, then returns.
- `dispatch_disk_initialization_tasks`: Saves registers, initializes a global structure by clearing its status word at offset 20, saving the custom audio register value at offset 22, and setting a counter at offset 16 to 65535, then dispatches through a cascading series of decrement-and-branch tests on d1 to select one of eight disk-related sub-tasks.
- `load_disk_sectors_and_toggle_motor`: Reads four consecutive disk sectors of 1024 bytes each from a buffer pointer stored at offset 4 of the structure in a5, calling a sector-read routine for each.
- `read_consecutive_disk_sectors_with_retry`: Calls a motor routine, then reads four sectors of 1024 bytes each from the buffer in a1 using block indices zero through three, checking an error flag at offset 20 of the structure in a5 after each read and branching out on error; if no error occurs it increments d1 and loops back until d1 reaches six.
- `frag_moveq_bclr_move_bsr_tst_bne_rts`: Short code fragment that loads 0 into d0, then clears bit 2 of a fixed memory address, then copies 1 to the memory at an offset from a5, then calls another routine (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was not zero, then calls another routine, then returns.
- `fill_buffer_with_ones_write_header`: Loads a pointer from offset 4 of the frame pointer, fills 1024 longwords starting at that address with all-bits-set values in a loop, then overwrites the first four longwords with two ASCII-encoded bytes forming a string, a zero, and the value 40.
- `reset_disk_motor_and_read_sectors`: Saves registers, calls a helper routine, clears bit 2 of CIAB_PRB to stop the disk motor, sets offset 16 of the structure in a5 to one, then reads four consecutive sectors of 1024 bytes each from the buffer pointer at offset 4 of a5, checking an error flag at offset 20 after each read and branching out on error; restores registers and returns if all reads succeed.
- `step_disk_head_and_read_track`: If d0 is non-negative it adds 3, stores the result at offset 2 of the structure in a5, calls two helper routines and returns.
- `search_string_in_name_table`: Compares a null-terminated input string in a0 against up to 65 entries of 16-byte records pointed to by offset 4 of a global structure, comparing up to 12 bytes per entry; returns the matching index in d1 on success or zero if no match is found.
- `clear_entry_and_flag_table`: Writes four consecutive longwords of minus one at the entry computed by shifting d1 left by 4 and adding to the base pointer from offset 4 of a5, then loops over 960 bytes starting at offset 3072 of that same base, setting each byte whose value matches the low byte of d1 to minus one.
- `scan_entries_for_negative_byte`: Loops up to 66 times stepping 16 bytes through the table at offset 4 of a5, checking whether the first byte of each entry is negative; if any is found it exits early, otherwise it stores minus three as a word at offset 20 of a5 and returns zero in d1.
- `write_sector_blocks_with_disk_motor`: Copies up to 12 bytes from a0 into a 16-byte record slot indexed by d1 in the data buffer, stores a value at offset 12 of the slot, then computes the number of 1024-byte blocks needed.
- `read_sector_blocks_from_track_map`: Looks up a record from a table indexed by d1 shifted left by 4, then scans a byte map starting at offset 3072 of the data buffer for a matching sector number.
- `verify_checksum_and_signal_error`: Computes an address by multiplying d1 by 2052 and adding to the pointer at offset 86 of the structure from offset 8 of a5, calls a helper routine twice with different parameters, then if the result equals 1024 calls another routine and compares; if the values differ it stores minus four as a word at offset 20 of a5.
- `write_checksum_and_data_block`: Saves registers, computes a pointer into a table at offset 86 of the structure in a5 by multiplying d1 by 2052 and adding it, then calls a routine with that pointer.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `fill_chip_memory_pattern`: Writes the value 43690 into 40 consecutive words starting at the pointer stored in offset 8 of a5, then writes the words 17545 and an address, and finally fills 6156 more words with 43690.
- `initialize_single_chip_bank`: Writes configuration values to hardware registers at offsets 158, 150, and 154 from a6, stores the pointer from offset 8 of a5 into offset 32 of a6, calls two subroutines with bank-select values written to offset 36, then resets offset 150 to 16.
- `transform_bit_stream_block`: Loops over blocks reading words from a1 and writing transformed results to a0, using masks an address and an address to separate even and odd bits, carrying one bit forward between iterations via the byte at offset minus one of a0, and combining them with rotate and XOR operations.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_with_retry_loop`: Writes configuration values to hardware registers from a6, fills 40 words at the pointer from offset 8 of a5 with 43690 plus a marker word, then loops up to 5 times calling two subroutines per iteration and checking for the long value an address; if not found after all attempts it stores minus five at offset 20 of a5.
- `step_motor_toward_target`: Compares d0 against the word at offset 18 of a5 and loops until they match, toggling bits 0 and 1 of the CIAB port register with delays between each toggle to drive a stepper motor, incrementing or decrementing the counter at offset 18 depending on direction.
- `reset_counter_while_button_held`: Tests bit 4 of CIAA_PRA in a loop; while that bit is set it toggles bits 0 and 1 of CIAB_PRB with delays to drive a motor, then clears the word at offset 18 of a5 to zero before returning.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### Lemmings (demo-playable) (1990)(Psygnosis)[cr SR].adf:Code (raw code file, load address unknown)

- `load_library_and_trap`: Loads the address of an inline string into a0, stores it to a global pointer at offset 132 in the system base page, then executes a software trap instruction.
- `main_game_initialization_loop`: Initializes Amiga hardware registers, CIA chips, and interrupt handlers, then enters a main loop calling initialization subroutines, setting up display parameters in a global structure at offset 90, checking flags at offsets 9, 13, 14, and 20 of that structure, rendering status text via percentage formatting, configuring split-screen scroll positions, and dispatching keyboard input.
- `format_and_render_status_numbers`: Reads two 16-bit values from offsets 120 and 122 of a global structure, formats each through helper routines into separate text buffers, then calls a tile-overlay routine with a command stream from a local table to render the results.
- `increment_frame_and_check_thresholds`: Calls another routine, then increments a 32-bit counter at offset 168 of the structure in a5 and checks it against thresholds 15, 35, and 55.
- `count_entities_in_screen_region_2`: Loops over an entity count read from offset 42 of a global structure, testing each entity's position against a rectangular region derived from offsets in a descriptor structure, and increments a counter at offset 20 for entities inside the region.
- `count_entities_in_screen_region`: Loops over a count read from offset 42 of a global structure, testing each entity's position against a rectangular region derived from offsets 0 and 2 of the entity record; increments a counter at offset 20 when inside bounds and stores an index at offset 12 under certain flag conditions, advancing by 44 bytes per iteration.
- `configure_split_screen_scroll_positions`: Stores 52224 at offset 52 of the hardware register block in a6, then checks a byte at offset 16 of the structure in a5.
- `dispatch_scroll_event_handler`: Dispatches an event based on a type value in d0 and a threshold comparison against 176 in d1, routing through multiple branches that test flags at offsets 16 and 25 of the structure in a5 and a byte at offset 0 of the structure in a3.
- `advance_scroll_position_with_bounds`: Reads a scroll position from offset 4 of the structure in a3, computes a maximum limit of 1280 or 1440 depending on a flag at offset 16 of a global structure, and advances the position by 4 or 16 bytes toward that limit without exceeding it.
- `decrement_counter_and_dispatch`: Reads a word at offset 4 of the structure in a3 and decrements it by 4, with an additional conditional decrement path when a byte at offset 1 is zero.
- `process_level_event_actions`: Processes multiple event-action branches selected by counters at offsets 12, 30, 36 and 32 of the structure in a3; each branch calls a helper to fetch an object from a table, validates its type byte against several tile-type tables, modifies flags and velocity fields, and copies saved bytes into the object.
- `frag_move_bsr_rts`: Short code fragment that copies 3098 to the memory at an offset from a5, then calls another routine, then returns.
- `frag_lea_subq_mulu_adda_rts`: Short code fragment that loads the address of a location in the code into a0, then subtracts 1 from d0, then multiplies d0 by 44 (unsigned), then adds d0 to a0, then returns.
- `pack_position_into_word_pair`: Packs a row and a column into two 16-bit words after adding fixed offsets and shifting the column, and returns the pair.
- `pack_position_into_word_pair_2`: Packs a row and a column into two 16-bit words after adding fixed offsets and shifting the column, and returns the pair.
- `pack_position_into_word_pair_3`: Packs a row and a column into two 16-bit words after adding fixed offsets and shifting the column, and returns the pair.
- `pack_position_with_offset`: Packs the row and column into the first word, then copies the result to d1 and adds an address to it before returning.
- `frag_move_lsr_addi_bsr_rts`: Short code fragment that copies the memory at an offset from a3 to d1, then shifts d1 right by 4, then adds 207 to d1, then copies 176 to d2, then calls another routine, then copies d0 to a fixed memory address, then adds an address to d0, then copies d0 to a fixed memory address, then returns.
- `toggle_display_mode_with_timer`: Checks a flag byte at offset 8 of a global structure; if set, reads the value at offset 7 into d0, clears the flag, and stores it to a global variable (or writes dash character 45 if zero); otherwise decrements a countdown word at offset 44 and re-arms the flag when the counter reaches zero.
- `dispatch_key_input_codes`: Calls a helper routine to read an input code into d0, then compares it against constants 20, 17, 9, 122, 120, 3, 4, and 112 to branch to different handlers.
- `apply_tile_bitmask_overlay`: Reads a command stream from a0 where each entry specifies a column, row, and tile type; for each valid tile (type >= 32), it looks up a three-word bitmask pattern from a table at offset 48142 and applies those masks to a 16-column by 16-row region of the bitmap buffer pointed to by offset 172 in a5.
- `service_keyboard_interrupt_request`: Saves registers d0, d1, a4, and a6 on the stack, loads a pointer to a global data area into a5 and the custom chip base address into a6, then reads the CIAA interrupt control register.
- `poll_keyboard_modifier_keys`: Reads the CIAA serial data register, rotates and inverts it to produce a key-state byte stored at offset 6 of the structure in a5, then toggles bit 6 of the CIAA control register and sets the serial data register to 1 to trigger keyboard polling via another routine.
- `frag_lea_jsr_rts_clr_move`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then returns, then clears the memory at an offset from a5 (2 times in a row), then copies 10 to the memory at an offset from a5, then returns.
- `frag_divu_move_swap_bsr_rts`: Short code fragment that divides d0 by 10000 (unsigned), then copies d0 to d2, then copies d2 to the stack, then swaps the halves of d2, then calls another routine, then copies d0 to d1, then copies the top of the stack to d2, then calls another routine, then returns.
- `format_high_word_four_digits`: Converts the upper 16-bit half of a value into four decimal digit characters and packs them into one 32-bit result, most significant digit first.
- `toggle_flag_and_fill_table_entries`: Toggles a byte at offset 1 of the structure in a5 and selects one of two pairs of long values based on the result, storing them at offsets 144 and 148.
- `frag_move_not_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then inverts d0, then masks d0 with 192, then branches if the last result was zero, then returns.
- `handle_interrupt_and_countdown_timers`: Saves all registers, sets the custom INTREQ register to mask interrupt request bits 4 and 5, zeroes a byte at offset 0 of a global structure, increments a word counter at offset 28, and calls two subroutines.
- `wait_until_flag_set`: Clears a flag byte and then busy-waits until another code path sets it to a nonzero value.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 49 to d0, then calls another routine, then loops back while counting down d0, then returns.
- `snap_table_entries_to_grid`: Reads a countdown word at offset 90 of a5, returns if zero, otherwise decrements it and loads a pointer from offset 164.
- `fill_grid_cells`: Sets up nested loops to process grid cells, calling a routine for each cell and storing computed values at offset 2 of structures in a1.
- `snap_value_to_nibble_grid`: Compares two 16-bit values in d0 and d1 nibble by nibble (bits 0-3, 4-7, 8-11); when a nibble differs it adjusts d1 up or down by the corresponding power of four to move that nibble closer to the matching nibble in d0.
- `frag_bsr_movea_move_tst_rts`: Short code fragment that calls another routine, then copies 26108 to a0, then copies a0 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then tests the memory at an offset from a6, then returns.
- `frag_bsr_movea_move_tst_rts_2`: Short code fragment that calls another routine, then copies 26560 to a0, then copies a0 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then tests the memory at an offset from a6, then returns.
- `initialize_position_data`: Writes fixed 16-bit values into a table starting at a PC-relative address, setting up coordinate pairs at offsets 2 through 14 unconditionally.
- `frag_lea_move_moveq_swap_addi_addq_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then loads 3 into d1, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then adds 16640 to d0, then adds 8 to a0, then loops back while counting down d1.
- `populate_vertex_table`: Writes specific word values to a table located at a PC-relative address, setting up four entries of vertex data for rendering operations with incrementing offsets of 136 between each pair.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies 74940 to d0, then jumps to another point in the code.
- `fill_table_from_structure_pointer`: Reads a long value from offset 160 of the structure in a5 and loops four times writing it as a pair of 16-bit words into consecutive 8-byte entries of a global table, incrementing the source value by 3200 each iteration.
- `clear_memory_block`: Clears a block of memory by writing zeros to each location in a loop that iterates 256 times, using a pointer that advances through the memory region.
- `frag_lea_move_bsr_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 320 to d0, then copies 48 to d1, then calls another routine, then loads 0 into d0, then calls another routine, then returns.
- `clear_bitplane_memory_block`: Zeroes a large block of memory by writing zero longwords in pairs for a fixed number of iterations.
- `frag_lea_bsr_tst_beq_rts`: Short code fragment that loads the address of a location in the code into a3, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then loads the address of the memory at an offset from a3 into a3, then calls another routine, then returns.
- `initialize_viewport_position_data`: Reads a word from offset 10 of the structure in a6 and packs it via a helper, then reads row and column from offsets 6 and 8 of the structure in a3, subtracts 8 from each, calls two packing helpers, and stores the resulting position words into multiple global address pairs; finally selects one of two global addresses based on a flag at offset 12 and writes it into a local data record.
- `initialize_secondary_viewport_position`: Reads a word from offset 12 of the structure in a6 and packs it via a helper, then reads row and column from offsets 6 and 8 of the structure in a3, adds 168 to the row and subtracts 8 from the column, calls a packing helper, stores the result into two global locations, and writes one of those addresses into a local record based on a flag at offset 12.
- `apply_scroll_delta_with_clamping`: Reads a word from offset 10 of the structure in a3, stores d1 there, then computes the byte-wise difference between old and new values.
- `render_statistics_and_check_completion`: Loads a pointer from offset 160 of a5, adds an offset of 10961, and calls a helper to format statistics into a buffer.
- `render_level_statistics`: Formats multiple numeric fields from structures in a3 and a5 into string buffers using digit-formatting helpers, computes a percentage by multiplying a value at offset 16 of a3 by 100 and dividing by the value at offset 34 of a5, stores the result at offset 36 of a5, then conditionally sets a flag byte at offset 13 of a5 based on a global variable comparison before copying the assembled text to screen.
- `write_status_label_for_state`: Reads a status value from offset 12 of the structure in a3 and, when it is zero, writes three groups of colon bytes to the buffer in a1.
- `frag_move_lsr_swap_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then swaps the halves of d0, then copies d0 to the memory at a1, then returns.
- `frag_move_lsr_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at a1, then returns.
- `format_word_as_four_digits`: Converts a 16-bit value into four decimal digit characters and packs them into one 32-bit result, most significant digit first.
- `copy_digit_glyph_rows_to_screen`: Divides d0 by 10 to get a tens digit index and uses the remainder for the units digit.
- `update_level_statistics`: Loops 32 times over two parallel tables, checking flags in each entry; when a level's counter reaches its target and an active flag is set, resets the counter to zero and computes a pointer via multiplication by a stride value stored at offset 10 of the statistics record.
- `initialize_scroll_and_iterate_layer_table`: Checks a byte at offset 16 of the structure in a5; if nonzero it clears a word at offset 82, loads a value from a descriptor table into d6, calls a routine, then stores 22 at offset 82 and processes a second descriptor.
- `iterate_display_layer_entries`: Loops 32 times over a table at an absolute address with stride 8, reading two words and a long from each entry.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8567 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `fill_tile_block_with_pattern_byte`: Loops 16 times reading 8-byte entries from a global table at absolute address.
- `fill_screen_blocks_with_nine_byte`: Calls a helper routine, then loops 32 times reading long entries from a global table at absolute address.
- `spawn_entry_from_sprite_table`: Decrements a countdown at offset 54 of the structure in a5 and reloads it from offset 40 when it reaches zero, then checks two flag bytes at offsets 25 and 10 for early exit.
- `initialize_level_data_on_change`: Calls an initialization subroutine, then checks whether a word at offset 32 of the level structure differs from the stored value at offset 76; if so it stores the new value, shifts it right by 2, calls another routine to convert it, writes three bytes of the result to global variables, and copies data blocks via two further subroutine calls.
- `copy_level_data_block`: Selects one of four source blocks by extracting the low two bits of a global variable at offset 32 in a5, shifting left by 11 to compute the byte offset into a table at a fixed address.
- `copy_word_array_by_index`: Reads a 16-bit index from offset 26 of a global structure, multiplies it by 1424 to compute a byte offset into a source table, then copies 711 consecutive words from that computed address to a fixed destination buffer using a post-increment loop.
- `initialize_level_structure_fields`: Calls three subroutines, then reads words from an absolute address to populate fields in the structure pointed to by a5, including width, height, and computed values using arithmetic with constants 99, 53, and 57.
- `copy_fields_between_structures`: Copies nine 16-bit values from non-contiguous offsets in the structure pointed to by a0 into specific offsets of the structure pointed to by a3, then zeroes four 16-bit fields at offsets 12, 14, 16, and 18 of the destination and clears one byte at offset 2.
- `setup_display_planes_from_descriptor`: Calls two setup subroutines, then walks a longword table at an absolute address until it finds the sentinel value minus one, processing each entry.
- `process_descriptors_and_run_post_load`: Calls two setup subroutines, then walks a longword table at an absolute address comparing the low word of each entry against minus one as a sentinel.
- `copy_byte_rows_from_table`: Iterates over 32 entries in a source array of 8-byte records; for each entry whose first word is nonzero, it reads the second word as an index multiplied by 34 and copies 33 consecutive bytes from a lookup table into a destination buffer.
- `compute_plane_parameters_from_packed_word`: Splits a 32-bit value in d0 into two 16-bit halves, extracts bits from the upper half to build a control word in d5 with conditional bit tests at positions 6 and 15 that set or clear specific flags.
- `initialize_state_and_wait_flag`: Stores a pointer value at offset 84, clears words at offsets 116, 66, and 102, stores 496 at offset 64, then repeatedly writes the constant 21555 to offset 88 while testing bit 6 of the byte at offset 2 in a6.
- `fill_index_table_and_clear_words`: Writes 179 consecutive 16-bit values into a global table, each equal to its zero-based index multiplied by 204.
- `format_statistics_and_copy_text`: Calls helper routines to format several numeric values from global structures into string buffers, including a percentage computed by multiplying one value by 100 and dividing by another.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 0 into d1, then calls another routine, then returns.
- `set_up_fixed_display_regions`: Calls a subroutine with width 640 and height 208 to configure a region, then loads two absolute addresses into a0 and a1.
- `build_coordinate_pairs_from_entries`: Scans 32 entries of 8 bytes each, and for every entry whose type word equals 1, packs two coordinates (offset by 14 and 24 respectively) into a 32-bit pair stored at offset 124 in the structure pointed to by a5.
- `find_entry_by_type_and_store`: Scans up to 32 entries of 8 bytes each looking for one whose type word at offset 4 equals 2.
- `encode_bit_fields_into_bytes`: Reads two 16-bit values from offsets 32 and 70 of the structure in a5, extracts individual bits and nibbles from each, shifts and combines them into ten output bytes written sequentially to a buffer.
- `handle_level_selection_input`: Initializes a level selection screen by setting up display parameters in the structure at a5, filling a 10-element grid with dash characters from two data tables via drawing routines, then enters a keyboard input loop that reads key codes and navigates a cursor index stored at a global byte address.
- `process_level_selection_input_2`: Decrements a countdown word at offset 72 of the structure in a5, reloading it with 4 when it reaches zero and toggling a character byte between an underscore and a saved value.
- `search_and_register_data_entry`: Reads a linked-list head pointer from offset 184 of a5 and walks entries of stride 20 comparing up to 12 bytes from a0 against each entry's name field.
- `copy_bytes_loop_with_setup`: Copies bytes one at a time from the buffer pointed to by a1 to the buffer pointed to by a3 for a count in d1 using post-increment pointers and a branch-back loop.
- `process_level_selection_input`: Calls several initialization subroutines, clears bytes at offsets 16 and 19 of the structure in a5, stores a longword constant at offset 160, then polls CIAA_PRA bit 6 in a loop waiting for it to clear.
- `initialize_level_display_state`: Calls two setup subroutines, stores constants 80 and 208 as words at offsets 94 and 96 of the structure in a5, writes a longword value at offset 172, sets byte 18 to all-ones, then calls additional initialization subroutines.
- `cycle_animated_display_entries`: Loads a table of six 8-byte entries from an absolute address and a destination buffer, then calls a setup routine.
- `set_initial_map_parameters`: Stores constants into the structure in a5: offset 96 gets 16, offset 94 gets 160, offset 172 gets a longword value, and offset 100 gets 200.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_word_rows_to_bitplane`: Copies 16 consecutive words from a source table at an absolute address into a destination buffer pointed to by a1, spreading them across offsets spaced 160 bytes apart (0, 160, 320, up to 2400).
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `clear_bitmaps_and_set_pixels`: Checks a flag at offset 16 of the structure in a5 for early exit, then clears twenty rows of fifty-four bytes each to zero starting from an offset within the pointer stored at offset 160.
- `build_sprite_pointer_table`: Checks two flag bytes at offsets 19 and 14 of the structure in a5, then computes an index from the word at offset 32 divided by 4 multiplied by 24 to select a base entry.
- `register_effects_data_entries`: Calls a subroutine to copy a string identifier to an absolute buffer, then loads a dispatch table address and calls through offset 8 of that table with type 20 and a source pointer.
- `toggle_flag_and_call_handler`: Tests a byte at offset 14 of the structure in a5 and, if nonzero, compares a global word plus 160 against the word at offset 92 to decide which flag byte (offset 22 or 23) to toggle with a bitwise NOT. Finally it calls a routine through a pointer loaded from a fixed address.
- `decompress_chunky_format_data`: Reads a pointer from an absolute address, stores it and derived pointers into offsets 184, 188, and 192 of the structure in a5, then fills 256 five-longword blocks with negative ones.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `decompress_rle_bitplane_data`: Searches memory at a fixed address for the four-byte marker 'BODY', then reads compressed data consisting of run-length and literal segments.
- `wait_for_disk_access_count`: Loops twice, calling another routine with d0 set to 2 each iteration, then reads a longword from offset 4 of the structure in a6, masks it to extract bits 8 through 15, shifts right by 8, and compares the result against 300.
- `frag_move_tst_beq_addq_addi_rts`: Short code fragment that copies 3 to the memory at an offset from a5, then copies 49 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then adds 1 to the memory at an offset from a5, then adds 10 to the memory at an offset from a5, then returns.
- `initialize_level_display_parameters`: Loads a word from a PC-relative data table into offset 30 of the structure in a5, sets several hardware-like registers in a6 (offsets 96 through 102) to sentinel values including negative two and forty, then branches on a flag at offset 16 of a5.
- `setup_sprite_display_entries`: Iterates over sprite entries indexed by a counter at offset 42 of the level descriptor in a5, computing each sprite's screen position from its coordinates relative to a camera offset and validating bounds.
- `dispatch_bitmask_lookup_table`: Contains a jump table of 16 longword branch targets at the entry point, each branching to one of 16 code blocks.
- `initialize_scroll_view_from_entity`: Reads a pointer from offset 140 of the global structure, clears it, and checks the low nibble at byte offset 25 of the pointed entity, returning early if it equals 9, 5, or 1.
- `display_sprite_with_blitter_wait`: Loads a sprite data address and a descriptor table pointer, checks a byte at offset 16 of the global structure to select between two blitter control words (10262 or 10251) and different viewport offsets.
- `set_blitter_coordinates_with_wait`: Reads a 16-bit value at offset 4 of the structure in a3, computes a nibble-based shift and adjusts a pointer in a1 accordingly.
- `load_sprite_data_with_wait_loop`: Reads a pointer from offset 160 of a5 and initializes blitter control registers in the structure at a6 (offsets 64, 66, 100, 102, 70).
- `pack_tile_columns_into_buffer`: Checks that a byte at offset 16 of the global structure is zero, then loads a pointer from offset 160 plus an offset of 1492 as the destination and a fixed address as the source.
- `pack_single_tile_column_with_wrap`: Checks that a byte at offset 16 of the global structure is zero, reads a column index from offset 46 of the global structure, and computes source and destination pointers using that index.
- `pack_source_bits_per_row`: Loops over twenty rows, reading eight source bytes per iteration and OR-ing bit 3 of each into the corresponding bit of one output byte, then storing that byte and advancing both pointers.
- `frag_lea_move_moveq_movea_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 407 to d1, then loads 0 into d0, then copies a0 to a1, then adds 33456 to a1, then copies d0 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `convert_bitplane_words_to_pixels`: Expands each 32-bit bitplane word into byte values by weighting selected bit positions, then writes four results into destination rows at fixed offsets.
- `initialize_blitter_for_four_buffers`: Sets blitter control word at offset 64 to a fixed value, clears words at offsets 66, 116, and 102 of the structure in a6.
- `paint_edge_masks_for_column`: Computes a byte offset from a stored value at offset 16 of a3 (subtracted from 160 and shifted left by 2).
- `clear_plane_edge_bits_rows`: Loops over 160 rows, clearing and setting edge bits in the first and last words of four bitplanes.
- `advance_scroll_and_refresh_viewport`: Reads a scroll offset from offset 98 of the global structure and adds 4; if the result equals 640 it decrements a counter at offset 100, resets both to 200 and 0 when that counter reaches zero, calls another routine, clears a byte at the pointer in offset 176, and conditionally replaces it with a default value of 40.
- `advance_scroll_and_setup_planes`: Increments a counter at offset 104 of the structure in a5, masks it to five bits, then computes an offset by halving the value and multiplying by 384 to index into a base address.
- `process_entity_type_dispatch_loop`: Iterates over entities pointed to by a5, copying a word from offset 42 to offset 58 as a countdown, then loops through each entity reading its position (offsets 0 and 2), type field (offset 14), and timer (offset 21), calling a helper when the timer is nonzero.
- `update_entity_collision_and_state`: Increments a counter at offset 10 of the entity structure in a0 masked to a small range, then tests bitmaps in a1 using row offsets from a lookup table indexed by d4 to detect collisions along the entity's path.
- `decrement_timer_and_reset_entity`: Decrements a countdown byte at offset 21 of the entity structure in a0, and when it reaches zero checks bits 15 and 3/2 of the type field in d6; if neither is set, resets velocity fields at offsets 4 and 6 to -8 and -10, clears counters at offsets 10 and 42, sets offset 38 to 73256, and sets bit 16 of the type word stored at offset 14.
- `update_entity_state_and_mask_bitplanes`: Manages entity state by incrementing a counter at offset 10 of the structure in a0, branching on threshold values to set flags or velocity words.
- `mask_bitplane_rows_and_check_tiles`: Masks four longwords at successive negative offsets from a3 (spaced by 8544 bytes) with a mask in d5.
- `handle_entity_collision_and_state`: Computes a pixel position from coordinates in d0 and d1 by subtracting offsets, dividing by 4, and indexing through a lookup table in a4 to produce a byte offset into the buffer in a2.
- `process_terrain_tile_interaction`: Reads a tile type byte at offset 25 of the structure in a0 from a lookup table indexed by d0 and d1, then dispatches on its lower nibble to negate a speed value at offset 8, set animation properties and call a statistics handler, or assign movement parameters and a graphic pointer based on difficulty flags in d6.
- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `setup_display_layer_planes`: Computes tile dimensions from the level descriptor in a5, stores them at offsets 14 and 16 of that structure, then iterates over d4 display layers writing copper-list control words (offsets 64-70), source pointers (offsets 72-84) and a combined size/shift word (offset 88) into the layer structure in a6.
- `compute_scroll_offset_from_bounds`: Tests bit 2 of d5 to decide whether to clamp a position in d0 against two boundary words at offsets 4 and 6 of the structure in a5, accumulating a count of 2-unit steps into d7 and storing it at offset 18.
