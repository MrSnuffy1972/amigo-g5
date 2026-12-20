# Game 2943 (bomb fusion (1989)(virgin mastertronic)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02943). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901122 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 56 of 56 named (0 author symbols), 56 of 56 described (18 by rule, 36 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 516 of 516 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 10240 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1171 of 1171 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2532 |
| code | 5278 |
| data | 875904 |
| unused | 17408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bomb Fusion (1989)(Virgin Mastertronic).adf:bootblock | 1 | 177 | 12 |
| logged disk load from Bomb Fusion (1989)(Virgin Mastertronic).adf | 1 | 277 | 10 |
| logged disk load from Bomb Fusion (1989)(Virgin Mastertronic).adf | 1 | 693 | 32 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Bomb Fusion (1989)(Virgin Mastertronic).adf bytes 773120-783360 (code never loaded by a reference run) | 1 | 23 | 1 |

## Cases handled

- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 516 of the 516 PCs the canonical run logged (87813 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 6 64 KB pages each with >= 29491 distinct PCs executed, 87714 of its 87813 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f1000 ignored: it logged 87813 PCs the canonical run never executed (not a prefix of it)
- prefix run f2000 ignored: it logged 87813 PCs the canonical run never executed (not a prefix of it)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: 49 executed PCs whose RAM was overwritten before any snapshot match its bytes 771952-773248: recovered as a unit run at an address
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: 466 executed PCs whose RAM was overwritten before any snapshot match its bytes 783168-789104: recovered as a unit run at an address
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: bytes 773120-783360 look like code no run loaded: recovered position-independently (load address unknown)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: 3 logged loads cover 17152 bytes of the image
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1276-1285 (bytes 653312-658432) outside the filesystem hold data, not code (opcode density 0.009, entropy 1.68)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1288-1506 (bytes 659456-771584) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.52)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1542-1563 (bytes 789504-800768) outside the filesystem hold data, not code (opcode density 0.008, entropy 4.08)
- bomb fusion (1989)(virgin mastertronic)/Bomb Fusion (1989)(Virgin Mastertronic).adf: blocks 1576-1759 (bytes 806912-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.71)
- 1 never-loaded region(s), 10240 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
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

### logged disk load from Bomb Fusion (1989)(Virgin Mastertronic).adf

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_handler_dispatch`: Saves all registers, checks a global trap vector for a sentinel value, conditionally calls a subroutine, then tests a state flag and a mode variable; if the mode equals 95 it sets the flag, clears bit 1 of CIAA_PRA to enable disk motor, calls through the saved vector pointer, and writes 16 to a global word before restoring registers and returning from exception.
- `save_state_and_dispatch_trap`: Pushes all data and address registers onto the supervisor stack, tests a global word for zero, conditionally calls a subroutine, stores 2048 into a Denise register, then restores registers and returns from exception; an alternate path compares a global to 70 decimal, clears another global, and clears bit 1 of CIAA_PRA before returning.
- `fill_sprite_coordinate_tables`: Stores sequences of 32-bit values into multiple global tables starting at several offsets in chip RAM, using a base value incremented by fixed strides of 7520, 1280, or 8000 decimal, and also stores absolute addresses as pairs of 16-bit words.
- `read_keyboard_and_set_flags`: Checks bit 3 of the CIAA interrupt request register; if set, reads the keyboard serial data register, toggles the CIAA control register to strobe the keyboard, acknowledges and re-enables interrupts, then compares a global word against six specific values to set or clear three flag bytes.
- `lookup_two_nibble_tables`: Reads a 16-bit value from a global variable, extracts its low nibble and calls a subroutine with the table at 46145, then shifts right by four bits, extracts the new low nibble, and calls the same subroutine with the table at 46144.
- `frag_lea_asl_andi_adda_move_addq_dbra_r`: Short code fragment that loads the address of a fixed memory address into a1, then shifts d0 left by 3, then masks d0 with 65528, then adds d0 to a1, then copies 7 to d7, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 1 to a1, then loops back while counting down d7, then returns.
- `read_joystick_and_set_flags`: Reads the CIAA parallel register, extracts and repositions bits from masks 257 and 514 into a global word, then tests bit 1 of that word and bit 1 of an adjacent byte to set two flag bytes, and tests bit 7 of the CIAB parallel register to set a third flag.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 13199 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1919 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.

### logged disk load from Bomb Fusion (1989)(Virgin Mastertronic).adf

- `initialize_bobs_and_sprites`: Clears three consecutive global words, calls six subroutines that initialize Bob and sprite tables from source data, then tests two globals for zero and a sign condition; if met it calls five more subroutines, stores the result of an indirect call into a global function pointer, and clears another global, otherwise it writes two fixed addresses into globals.
- `init_bobs_from_tables`: Loops nine times over two source tables, computing a position from a base plus table values shifted right by three, then writes Bob control registers in chip RAM for two Bobs per iteration, incrementing the position by 16000 each inner step.
- `init_sprites_with_offsets`: Loops nine times over three source tables and a pointer table, computing sprite positions and widths from table entries, then writes custom bitplane pointer, position, width, and control registers in chip RAM for two sprites per iteration, advancing the bitplane pointer by 234 bytes each inner step.
- `copy_and_wrap_table_entries`: First copies nine longwords between two pairs of tables, then loops nine times computing wrapped positions by adding a delta to a current position and reflecting it when out of bounds, reading a 16-bit word from the resulting address masked to 12 bits or 16 bits and storing into output tables.
- `copy_words_to_strided_buffer`: Copies 48 consecutive 16-bit words from a source pointed to by a global offset into a destination table, advancing the destination pointer by 6 bytes per word.
- `expand_values_into_six_tables`: Shifts a 5-element queue left by one entry, then reads 5 words from the shifted queue and writes each value minus successive multiples of 273 (273) into six separate destination tables at 28-byte intervals.
- `update_positions_and_write_digits`: Runs three sequential loops of 15, 49, and 7 iterations respectively.
- `clear_table_and_advance_index`: Clears 160 longwords starting at a fixed chip RAM address using a counted loop, then reads an index from a global word, uses it to look up a pointer in a table; if the pointer is not negative it increments the index by four, calls a copy routine, stores a function address into a global pointer, and clears another global word.
- `copy_indexed_records_from_table`: Reads an index byte from a source buffer in a1; if not 255, multiplies it by 16 to form an offset into a source table in a0 and copies 14 bytes into a destination buffer in a2 at 40-byte strides.
- `copy_rows_or_swap_handler`: Increments a global counter; if it is still below 16, copies (counter minus 1) groups of 10 longwords from a fixed source table to a destination at chip RAM address 1024.
- `frag_addq_cmpi_bcs_move_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 200, then branches if the carry flag is set, then copies an address to a fixed memory address, then returns.
- `initialize_sprite_structures`: Initializes three 60-byte blocks starting at a fixed address by clearing multiple fields, setting a data pointer to a shared table, and writing constant values for type, color, and dimensions.
- `process_active_sprite_entries`: Checks if a global counter equals 217, toggling a bit in a control flag and clearing the counter if so.
- `decrement_timer_and_update_position`: Decrements a 16-bit timer at offset 32 of the structure in a0; when it reaches zero, reloads it from offset 34.
- `advance_position_with_boundary_check`: Reads a signed velocity from offset 10 of the structure in a0; if nonzero, adds it to the position at offset 8.
- `read_sprite_command_stream`: Reads bytes from a stream pointed to by offset 24 of the structure in a0; if the first byte is non-negative it uses it as an index into two lookup tables (at offsets 8 and 14 of the entry), advances the stream pointer, and loops while the next byte equals 140.
- `update_sprite_display_registers`: Loops over four entries of a structure in a0 (stride 60 bytes) and a corresponding display buffer in a1 (stride 16 bytes), checking a bitmask register shifted right each iteration; when the low bit is set and fields at offsets 56 and 58 of the entry match conditions, it copies position data from the entry into the display buffer and clears offset 56.
- `load_sprite_type_from_stream`: Reads a byte from the stream in a2, masks it to eight bits, doubles it for a word index and quadruples it for a longword index.
- `frag_move_bra`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `reset_and_load_alternate_sprite_data`: Clears the word at offset 52 of the structure in a0, saves the stream pointer from a2 into offset 24, reads the type index from offset 36, and uses it to load a four-byte value from one table into offset 48 and a two-byte value from another table into offset 50.
- `parse_two_bytes_set_direction`: Reads two bytes from a2, stores the advanced pointer at offset 24 of the structure in a0, then compares the first byte against the value at offset 0; if equal it branches out, otherwise it sets a direction flag (negative or positive) at offset 16, stores the first byte at offset 18 and the second byte at offsets 32 and 34.
- `frag_move_bra_2`: Short code fragment that copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `read_bytes_and_set_position_globals`: Reads two bytes from the stream in a2, stores the advanced pointer at offset 24 of the structure in a0, masks both to 16 bits, then writes the first value into a global word and the second into two other globals; branches to a shared handler.
- `decrement_or_increment_position_values`: Tests d7 for zero; if nonzero returns immediately, otherwise reads two global words and compares them; based on direction it decrements or increments a global timer, reloads it from another global when it underflows or overflows, then conditionally decrements or increments four word fields at offsets 0, 60, 120, and 180 of the structure in a0 depending on whether each is above or below the current position value.
- `build_joystick_mask_register`: When a control word in d7 is zero, reads the current value of a hardware register, clears its low byte, then tests eight 16-bit fields at various offsets from a0 and ORs individual bits (64, 32, 16, 4, 2, 1) into the low byte based on whether each field is nonzero.
- `frag_move_andi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then masks d0 with 255, then copies d0 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_andi_asl_lea_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then masks d0 with 255, then shifts d0 left by 1, then loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then returns.
- `load_sprite_data_and_pointer`: Reads a byte from a2, zero-extends and doubles it to index into a table at a fixed address, then stores the fetched 16-bit word at offset 14 of the structure in a0.
- `frag_move_bra_5`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a0 (2 times in a row), then copies a2 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies a2 to the memory at an offset from a0, then clears the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Bomb Fusion (1989)(Virgin Mastertronic).adf bytes 773120-783360 (code never loaded by a reference run)

- `check_input_and_clear_memory`: Shifts d2 left by one, ORs it with d1, stores the result in a global word, then tests bits 1 of two consecutive bytes and bit 7 of CIAA_PRA; if any test matches its condition, it branches to a loop that zeroes 1600 or 5120 longwords at chip RAM addresses depending on which branch was taken.
