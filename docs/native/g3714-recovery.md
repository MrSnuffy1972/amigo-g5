# Game 3714 (frankenstein (1992)(zeppelin)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03714). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915520 top-level bytes in 43 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 72 raw-word lines |
| Functions named and described | pass, 358 of 358 named (0 author symbols), 358 of 358 described (129 by rule, 215 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2008 of 2008 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 491520 bytes, 197 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8354 of 8677 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3985 |
| code | 11664 |
| data | 473045 |
| padding | 5962 |
| unused | 420864 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 401 | 2 |
| WAIT | 2 | 392 | 12 |
| Frankenstein (1992)(Zeppelin).adf:Frankenstein | 2 | 79 | 3 |
| Frankenstein (1992)(Zeppelin).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2043 | 126 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 309 | 13 |
| Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked (raw code file, load address unknown) | 1 | 5775 | 197 |
| Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (3264 -> 15360 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (14244 -> 35840 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (53736 -> 61440 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (17684 -> 20480 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (48276 -> 61440 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (26864 -> 35840 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (186096 -> 414720 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (10564 -> 35840 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (6264 -> 10240 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (6676 -> 10240 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (9612 -> 15360 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (2176 -> 5120 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (10316 -> 20480 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (8388 -> 15360 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (14300 -> 35840 bytes)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address: ByteKiller Data (xfd)-packed, unpacked with ancient (7068 -> 15360 bytes)
- runtime segment an address (play-rs-m1500): 1571 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 303 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:Frankenstein: ByteKiller 2.0 (xfd) stream found by ancient scan (2696 -> 63420 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- frankenstein (1992)(zeppelin)/Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate+address, 2 immediate, 1 displacement
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 2 never-loaded region(s), 76800 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### WAIT

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found via field at offset 4 of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_fragment_time_string`: Parses a time string associated with a fragment entry: it reads digit characters from a table indexed by an offset stored at word offset 108 of the structure in a1, converts each ASCII digit to its numeric value and accumulates the result into offset 136 of that structure.
- `parse_digit_characters_from_table`: Reads a byte from a table indexed by a value at offset 220 of the structure in a1, stores it at offset 224, then loops through subsequent bytes checking each against ASCII range 48 to 57; non-digit bytes trigger two library calls via a dispatch pointer and the digit value is subtracted by 48 and accumulated into offset 216.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_fragment_scroll_bounds`: Divides the value at offset 216 of the structure in a1 by two, stores it at offset 212 and copies it to offset 220, then calls a routine with half that value as argument and subtracts the result from offset 220 to store a bound at offset 208.
- `parse_fragment_coordinates_from_buffer`: Reads a fragment index from offset 12 of a table indexed by the value at offset 0 of the structure in a1, stores it at offset 220, then validates and parses ASCII-encoded coordinate digits from the character buffer in a0 using helper routines to extract digit pairs.
- `parse_digit_pair_from_buffer`: Reads two consecutive bytes from the character buffer in a0 at an index computed from fields at offsets 220 and 236 of the structure in a1, checks whether both are ASCII digits (48 to 57), and if so calls a routine via a function pointer with parameters 3 and 252 after adjusting a pointer at offset 868 of a4.
- `parse_fragment_coordinates_and_wrap`: Reads four ASCII-encoded bytes from a data table indexed by a fragment index stored at offset 220 of the structure in a1, subtracting 48 to convert each digit, and combines pairs into two coordinate values stored at offsets 224 and 228.
- `iterate_rows_calling_display_routines`: Sets a row limit of 60 at offset 228 and a counter of 1 at offset 232, then loops making two library calls via a dispatch pointer with parameters loaded from offsets in a2.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Frankenstein (1992)(Zeppelin).adf:Frankenstein

- `unpack_bitstream_to_chip_ram`: Decodes a packed bitstream into chip RAM at a fixed address using a Huffman-style scheme: reads 1-bit flags to choose between literal bytes (assembled from individual bits via the bit reader) and back-reference copies, where a 2-bit code selects either a short match or an 8-bit offset plus a length read with the bit reader.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Frankenstein (1992)(Zeppelin).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 8 into (a3), then returns.
- `frag_move_rts_2`: Short code fragment that copies d1 to the memory at an offset from a1, then copies d1 to the memory at an offset from a5, then returns.
- `set_index_scaled_clear_counter`: Stores the input word multiplied by four into an index field of the record and resets a counter field to zero.
- `frag_move_rts_3`: Short code fragment that copies d1 to the memory at an offset from a0, then returns.
- `apply_speed_to_position`: Copies a nonzero speed byte from the record into a stored field, then adds scaled multiples of that byte to a 16-bit and a 32-bit position field of the same record.
- `frag_move_lsr_add_andi_jmp`: Short code fragment that copies d1 to d0, then shifts d0 right by 4, then adds d0 to d0, then copies a location in the code to d0, then masks d1 with 15, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `write_amiga_audio_registers`: Disables audio DMA by writing to ADKCON, computes an offset from a source table at address 34734 based on d0, optionally stores d3 and d4 into the table entry, then looks up DMA control values from a dispatch table indexed by d2.
- `update_audio_sample_timer`: Decrements a global counter at offset 0 of a local structure by 1 and returns if still positive.
- `render_audio_channel_block`: Sets a global variable to 33558 and returns if a counter is zero; otherwise decrements that counter.
- `reload_audio_sample_period`: Decrements a global counter and returns if still positive.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 8 to d0, then calls another routine, then copies 17584 to the memory at an offset from a6, then copies 17586 to the memory at an offset from a6, then copies 17582 to the memory at an offset from a6, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_audio_channels`: Calls a subroutine six times with incrementing x-coordinates starting at 120 and y-coordinates of 40 or 64 to set up channel positions.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_adda_move_bsr_addi_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d2 to a0, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then adds 480 to d2, then returns.
- `populate_audio_structure_fields`: Calls two subroutines, then stores three long-word addresses (17584, 17802, 17582) at offsets 2, 6, and 10 of the structure in a6.
- `frag_move_bsr_addi_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then copies the memory at an offset from a6 to d2, then calls another routine, then adds 32 to d0, then calls another routine, then returns.
- `frag_lea_adda_move_bsr_addi_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then adds d2 to a0, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then adds 480 to d2, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 8 to d0, then calls another routine, then copies 120 to the memory at an offset from a6, then copies 104 to the memory at an offset from a6, then copies 17910 to the memory at an offset from a6, then copies 17944 to the memory at an offset from a6, then copies 17908 to the memory at an offset from a6, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bne_subq_move_rts`: Short code fragment that compares a fixed memory address with 18054, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a6, then compares the memory at an offset from a6 with 65472, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then returns.
- `frag_lea_move_bsr_addi_adda_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then copies a0 to a fixed memory address, then calls another routine, then adds 32 to a fixed memory address, then adds 480 to a0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `initialize_audio_event_structure`: Clears a global variable, calls two subroutines, then stores values 120 and 88 at offsets 14 and 16 of the structure in a6, three long-word addresses at offsets 2, 6, and 10, and returns.
- `advance_audio_frame_index`: Returns immediately if a global variable is nonzero.
- `draw_audio_visualization_bars`: Loads a table address adjusted by a global offset from 17994, reads x and y coordinates from offsets 14 and 16 of the structure in a6, then calls a drawing subroutine three times: first with parameters from the table and the original coordinates, second with x incremented by 32, and third with y decremented by 24, x decremented by 16, and a fixed color value of 960.
- `frag_lea_adda_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d2 to a0, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `read_fields_and_call_handler`: Reads four consecutive 16-bit words from offsets 27900 through 27906 of a structure pointed to by a global variable, then loads a pointer from offset 27896 and reads two long-words through it.
- `reset_globals_and_dispatch_entities`: Clears multiple global variables to zero, sets several others to constants including 90, 39321, 65535, 8, and 3, then calls a series of subroutines.
- `check_position_bounds_and_clamp`: Tests a global flag and clears a counter if set, then calls three subroutines.
- `dispatch_audio_channel_mode`: Calls several sub-routines, sets two global variables to 32 and 24, then branches on a global mode value.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `set_audio_channel_position`: Reads a global variable, uses it to index into a table at 27360 to fetch a word offset, adds that offset to the base address 19951 E, and stores the resulting pointer into a global variable.
- `frag_move_lsr_subq_bsr_dbra_rts`: Short code fragment that copies a fixed memory address to d7, then shifts d7 right by 3, then subtracts 1 from d7, then calls another routine, then loops back while counting down d7, then returns.
- `add_bcd_pair_and_set_flag`: Stores the value 2 into a global word, clears bit 12 of the status register, then performs two successive BCD addition operations using pre-decremented pointers from two PC-relative tables.
- `subtract_bcd_with_carry_check`: Stores 2 into a global word, clears bit 12 of the status register, performs a subtract-with-carry BCD operation between two table entries pointed to by PC-relative addresses, then compares a global byte against 96; if below it returns, otherwise stores 89 into that byte and decrements a global counter.
- `dispatch_timed_subroutine_sequences`: Checks three global counters; for each nonzero counter it decrements the counter and calls one or two subroutines in sequence, with the first block also setting a global variable to a computed value based on another global divided by 3.
- `deinterleave_nibble_rows_128byte`: Uses the low nibble of d0 shifted left by 7 as an offset into a source table at a fixed address, copying four bytes per iteration at offsets 0, 40, 80, and 120 into the destination pointed to by a1.
- `deinterleave_nibble_rows_64byte`: Uses the low nibble of d0 shifted left by 6 as an offset into a source table at a fixed address, copying four bytes per iteration at offsets 0, 40, 80, and 120 into the destination pointed to by a1.
- `setup_blt_chip_registers_for_copy`: Compares a shifted global value against a stored word and returns if equal; otherwise decrements a counter, calls a subroutine, then writes BltCon0, Blt1Apth, Blt1Dpth, BltSize, BltAMod, BltDMod, BltCon1, and a mask register at chip memory offset 68 to configure a blit of size 5892 with source modulo 32.
- `copy_interleaved_rows_from_table`: Loads a base pointer from a global word at offset 9C6, adds an offset of 25600 decimal to it as the destination, and selects a source table by adding 304 for each threshold (4, 8, 12) that a global value exceeds.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (addq.w, lea.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (ori.b, addq.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (ori.l, addi.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs three instructions (ori.b, bset.b, bset.b) and then falls through into the code that follows, with no return of its own.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies 184 to a fixed memory address, then copies 104 to a fixed memory address, then copies 1 to a fixed memory address, then copies 22646 to a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 1920 to a fixed memory address, then returns.
- `run_main_loop_with_handler_dispatch`: Increments a global frame counter, copies two global position words into previous-position globals, then calls a setup routine.
- `select_offset_and_call_handler`: Selects one of two offsets into a global variable based on whether a flag at another global address is nonzero, then overwrites that same global with a value loaded from a separate global minus 16, loads a word from a fixed memory location, and calls an external routine.
- `increment_counter_reset_timers`: Increments a global word counter; if it reaches 20 decimal, stores the address of that counter into another global, resets two globals to zero and two others to 2, then calls another routine.
- `frag_bsr_lea_move_clr`: Short code fragment that calls another routine (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then clears a fixed memory address.
- `select_speed_by_frame_counter`: Increments a global counter and uses a series of range comparisons against thresholds such as 10, 13, 24, 25, 32, 35, 46, 50, 57, 62, 65, 96, and 98 to select one of several speed values (21600, 1920, or 22080) stored into a global variable, calling subroutines at specific counter values.
- `advance_timer_and_trigger_event`: Adds 12 to a global word at offset 4E7C; if the result is below 320 decimal it checks whether it equals 193, and if so calls another routine then sets that word to 193, stores 3 at offset 4E80, and stores negative 8 at offset 4E82.
- `initialize_entity_state_and_handler`: Compares a global word against 128 and branches if it is greater or equal.
- `manage_phase_timers_transitions`: Manages phase progression by incrementing a timer counter until it reaches 184, then evaluates a current phase value against thresholds of 64 and other constants to trigger transitions.
- `manage_speed_and_timer_by_phase`: Reads a phase global and branches through multiple comparisons against thresholds 1, 2, 40, 80, and 100 to adjust a speed variable by adding 480 with clamping at 21632, reset a timer to 4096, decrement a counter, or call two subroutines; also stores an address and sets a flag to minus one in certain paths.
- `initialize_audio_event_structure_variant`: Clears a global variable, calls two subroutines, then stores three long-word addresses at offsets 2, 6, and 10 of the structure in a6, clears offset 24, and writes value 17760 to offset 20.
- `increment_speed_clamp_position`: Reads a 16-bit value at offset 24 of the structure in a6; if it is less than 16 decimal, increments it by 1 and stores it back.
- `initialize_audio_channels_state`: Clears a global word, then repeatedly calls another routine with varying parameters (channel indices 1 through 3, value 378 decimal) to configure audio channels.
- `update_scroll_and_entity_position`: Tests a global word for negative; if non-negative, sets a scroll offset to 9952 or 10080 depending on a direction flag, toggles that flag, stores 8 into another global, calls a position-update subroutine, decrements the entity X coordinate by 8, and advances Y by 8 clamped at 104.
- `adjust_speed_with_clamping`: Reads two input flags at fixed addresses to choose between three modes that increment or decrement a global speed word by 1 or 2, clamping it within bounds of -3 to 3 or 0 to 3 depending on the mode, and sets a direction flag accordingly.
- `frag_clr_tst_bne_bsr_cmp_move_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then compares d7 with 2, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then returns.
- `update_position_with_phase_check`: Checks a global word at offset 4E80; if nonzero or if another global at offset 4E7A does not equal 480 or 1920 decimal, it zeroes a counter at offset 5606 and returns.
- `compute_scroll_target_position`: Computes a scroll target value in d0 by checking a global flag and comparing two handler addresses; if the flag is set it adds an offset of 3840 or 480 depending on the comparison, optionally calling two subroutines when another global speed word is nonzero, otherwise sets the base to 2880 plus 480 if a direction flag is active, and stores the final result into a global word.
- `add_table_offset_to_base`: Reads a global word at offset 4E78 as an index, adds the corresponding word from a PC-relative table to d0, then checks a global flag; if that flag is zero it increments the index by 2 and resets it to zero when it reaches 8.
- `frag_tst_beq_addi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 1440 to d0, then returns.
- `update_positions_with_collision_checks`: Loops over entities checking two handler addresses against a global value, calling collision-check subroutines; then adjusts a vertical speed by doubling it and clamping with boundary checks via helper calls, and adjusts a horizontal position similarly using addition or subtraction of 8 with alignment masking and collision detection.
- `update_positions_and_dispatch_handler`: Reads two global words as x and y positions, subtracts 8 from x and adds 4 to y, then stores the results plus offsets into four consecutive global words.
- `frag_tst_beq_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 1920 to a fixed memory address, then jumps to another point in the code, then copies 480 to a fixed memory address, then copies 22674 to a fixed memory address.
- `initialize_entity_and_set_speed`: Checks two global flags; if both are nonzero it calls a spawn routine, otherwise if the first flag is set it calls another subroutine, selects a speed value of either 2880 or 3360 based on a third global, stores it, and sets a fourth global to minus nine.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 3360 to d0, then jumps to another point in the code, then copies 2880 to d0, then copies d0 to a fixed memory address, then copies 22752 to a fixed memory address.
- `frag_move_addq_tst_blt_cmp_ble_rts`: Short code fragment that copies a location in the code to d0, then adds 1 to d0, then tests d0, then branches if the comparison was less, then compares d0 with 15, then branches if the comparison was less or equal, then copies 15 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then calls another routine, then returns.
- `frag_lea_tst_beq_movea_jsr_cmpa_blt_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was zero, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then loads the address of the memory at an offset from a6 into a6, then compares a6 with 23534, then branches if the comparison was less, then returns.
- `iterate_and_call_all_entries`: Walks a table of 18-word entries starting at a global address, calling the function pointer at offset 6 of each entry when its first word is nonzero, and continues until the pointer passes a fixed upper bound.
- `frag_move_clr_rts`: Short code fragment that copies d0 to the memory at a6, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then returns.
- `frag_move_lea_tst_beq_dbra_rts`: Short code fragment that copies d7 to the stack, then loads the address of a fixed memory address into a6, then copies 19 to d7, then tests the memory at a6, then branches if the last result was zero, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a6), then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 19 to d7, then clears the memory at a6, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `call_up_to_n_table_entries`: Iterates up to 19 entries of the same table, calling the function pointer at offset 10 of each entry whose first word is nonzero, and stops early if that call returns a negative value.
- `update_position_with_direction_bounce`: Computes the absolute difference between a global target and offset 16 of the structure in a6; if within range it adjusts the position at offset 14 by plus or minus 2 based on a direction flag at offset 22, bouncing when bounds at offsets 24 and 26 are reached, then calls one of two subroutines depending on a global flag.
- `frag_move_addi_cmp_blt_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 480 to d0, then compares d0 with 1920, then branches if the comparison was less, then clears d0, then copies d0 to the memory at an offset from a6.
- `compute_combined_offset_value`: Reads a word at offset 18 of the structure in a6; if it equals 1440 it substitutes 480, then adds the word at offset 32 (plus an additional 1440 when the word at offset 22 is nonzero) and stores the sum into offset 20.
- `advance_timer_and_bounce_index`: When a global flag is zero, increments the word at offset 18 by 480 wrapping at 1920, computes a combined value from offsets 32 and 22 into offset 20; then increments or decrements the word at offset 14 by one depending on direction at offset 22, toggling that direction when bounds at offsets 26 or 24 are reached.
- `advance_timer_wrap_960_bounce`: When a global flag is zero, increments the word at offset 18 by 480 wrapping at 960, computes a combined value from offsets 32 and 22 into offset 20; then increments or decrements the word at offset 14 by one depending on direction at offset 22, toggling that direction when bounds at offsets 26 or 24 are reached.
- `frag_bsr_2`: Short code fragment that calls another routine.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_moveq_adda_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds d0 to a0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `store_state_and_call_handler`: Stores the words from offsets 14 and 16 of the structure in a6 into two global variables, computes an address by adding the word at offset 20 to a fixed base, stores that address into another global, then calls a routine via branch-to-subroutine.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies 1 to d0, then calls another routine, then copies the memory at a0 (advancing a0) to the memory at an offset from a6, then copies 24212 to the memory at an offset from a6, then copies 24250 to the memory at an offset from a6, then copies 24200 to the memory at an offset from a6, then returns.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then returns.
- `step_word_table_and_load_value`: When a global flag is zero, increments the word at offset 18 by 2, checks whether the corresponding entry in a table starting at a fixed address is negative (wrapping to index 0 if so), and copies that table word into offset 20.
- `frag_tst_beq_move_lea_adda_bsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then adds d0 to a0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `frag_bsr_move_rts_4`: Short code fragment that calls another routine, then copies 2 to d0, then calls another routine, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (2 times in a row), then copies 24382 to the memory at an offset from a6, then copies 24502 to the memory at an offset from a6, then copies 24376 to the memory at an offset from a6, then returns.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `advance_scroll_and_decrement_position_2`: If a global flag is zero, adds 480 to the word at offset 18 of the structure in a6 wrapping at 1920 and stores the result plus 5280 at offset 20; then increments the counter at offset 14, replacing the handler pointer at offset 2 with another routine's address when it reaches the limit stored at offset 26.
- `advance_scroll_and_decrement_position`: If a global flag is zero, adds 480 to the word at offset 18 of the structure in a6 wrapping at 1920 and stores the result plus 5280 at offset 20; then decrements the position at offset 14 by 1, replacing the handler pointer at offset 2 with another routine if it drops to or below the value at offset 24.
- `select_sprite_data_and_blit`: Chooses between two sprite data addresses based on whether a longword at offset 2 of the structure in a6 equals a specific value.
- `initialize_structure_with_defaults`: Calls two helper routines, then populates the structure in a6 by storing three function pointers at offsets 2, 6, and 10, reading two bounds from a data source into offsets 24 and 26, zeroing offset 20, copying values from offsets 14 and 16 into offsets 28 and 30, and setting offset 32 to 32768.
- `initialize_entity_with_three_handlers`: Calls two setup subroutines, stores three function pointers at offsets 2, 6, and 10 of the structure in a6, copies two words from the data table pointed to by a0 into offsets 24 and 26, and fills offsets 32 and 20 with the constant value 49920.
- `initialize_audio_event_with_data_words`: Calls two subroutines, stores three long-word addresses at offsets 2, 6, and 10 of the structure in a6, copies two consecutive words from the buffer in a0 into offsets 24 and 26, then writes value 36000 to both offsets 32 and 20.
- `initialize_sprite_with_type_twelve`: Calls a setup routine, then another routine with type code 12 in d0.
- `bounce_index_at_bounds`: Reads a 16-bit index at offset 16 of the structure in a6 and steps it by plus or minus 2 depending on the direction flag at offset 22; when stepping up, if the new value reaches or exceeds the upper bound at offset 26, or when stepping down, if the new value reaches or falls below the lower bound at offset 24, the direction flag is toggled by XOR with 1.
- `initialize_structure_with_step_4`: Calls two helper routines, then stores three function pointers at offsets 2, 6, and 10 of the structure in a6, reads a bound from data into offset 24, adds 4 to a second value for offset 26, and sets both offsets 32 and 20 to the constant 45600.
- `frag_bsr_move_cmp_blt_subi_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d0, then compares d0 with 47040, then branches if the comparison was less, then subtracts 1440 from d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_move_rts_5`: Short code fragment that calls another routine, then copies 11 to d0, then calls another routine, then copies 25686 to the memory at an offset from a6, then copies 24080 to the memory at an offset from a6, then copies 25662 to the memory at an offset from a6, then copies 21600 to d0, then copies d0 to the memory at an offset from a6 (2 times in a row), then returns.
- `initialize_sprite_with_type_nine`: Calls a setup routine, then another routine with type code 9 in d0.
- `initialize_sprite_variant_nine_b`: Calls a setup routine, then another routine with type code 9 in d0.
- `initialize_sprite_variant_nine_c`: Calls a setup routine, then another routine with type code 9 in d0.
- `initialize_sprite_with_bounds_check`: Calls a setup routine, then another routine with type code 4 in d0.
- `frag_move_addi_cmp_blt_clr_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 480 to d0, then compares d0 with 1920, then branches if the comparison was less, then clears d0, then copies d0 to the memory at an offset from a6.
- `update_scroll_position`: Reads a position word at offset 18 of the structure in a6, adds a constant offset (9120 or 11040 depending on a direction flag at offset 22), and stores the result into a scroll position at offset 20.
- `initialize_entity_with_high_position`: Calls two setup subroutines, copies two words from a0 into offsets 24 and 26 of the structure in a6, stores the counter at offset 14 into offset 28, sets three handler pointers at offsets 2, 6, and 10, and fills offsets 32 and 20 with the constant value 25920.
- `initialize_entity_with_low_position`: Calls two setup subroutines, copies two words from a0 into offsets 24 and 26 of the structure in a6, stores the counter at offset 14 into offset 28, sets three handler pointers at offsets 2, 6, and 10, and fills offsets 32 and 20 with the constant value 2880.
- `call_stub_2`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `adjust_position_within_bounds`: Computes the absolute difference between a global coordinate at 20094 and the word at offset 16 of the structure in a6; if the distance exceeds thresholds (32 or 24), it moves the position word at offset 14 toward or away from the bound at offset 28 by one unit, setting the direction flag at offset 22 accordingly.
- `advance_scroll_with_wrap`: Adds 480 to the position word at offset 18 of the structure in a6, wrapping it to zero if it reaches or exceeds 960.
- `frag_lea_move_adda_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then adds the memory at an offset from a6 to a0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 65535 to a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 19 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d7, then returns.
- `initialize_entity_table_entries`: Loops 19 times over a table starting at a fixed address, comparing each entry's first word against a global value.
- `frag_move_beq_lea_clr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads the address of a fixed memory address into a1, then copies 65535 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_move_beq_lea_clr_rts_2`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies an indexed entry from a0 to an indexed entry from a1 (2 times in a row), then clears a fixed memory address, then returns.
- `spawn_entity_from_queue`: Reads a slot index from a global variable and if nonzero, writes a type identifier from a global into the entity table at that offset along with two coordinate values derived from other globals.
- `frag_lea_move_adda_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then adds the memory at an offset from a6 to a0, then copies a0 to a fixed memory address, then calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_trap_exception_vector`: Loads the address of a data block 10 bytes ahead into a0, stores that pointer into a global long-word at offset 128, then executes a software trap instruction number 0.
- `initialize_display_and_load_graphics`: Disables interrupts and DMA via custom registers, then clears all 32 color registers in a loop.
- `copy_display_and_init_graphics`: Copies 4000 words from chip RAM at address 1024 into four interleaved destination buffers spaced 32768 bytes apart in fast RAM, then configures Amiga custom registers for display geometry (DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP), sets a COPPER list pointer, waits for the vertical retrace beam position to clear, and toggles DMA via DMACON with a COPJMP1 kick.
- `frag_jsr_clr_rts`: Short code fragment that calls another routine, then clears d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `resolve_compressed_chunk_references`: Reads a count and seed bytes from a global table, computes a hash over that many entries multiplied by thirteen masked to eleven bits, then uses the result as an index into a chunk directory.
- `frag_move_bra_3`: Short code fragment that copies 253 to the memory at a5, then copies 231 to the memory at a5, then jumps to another point in the code.
- `write_bytes_and_loop`: The routine writes two bytes to a memory location using a pointer in a5 and then enters a loop that decrements a counter from 3328 until it reaches zero.
- `read_disk_track_data`: Calls a subroutine, then polls bit 4 of CIAA parallel register at offset 3841 in a loop, calling another routine while the bit is set.
- `frag_bclr_bset_btst_bne_rts`: Short code fragment that clears bit 2 of the memory at a5, then sets bit 0 of the memory at an offset from a3, then tests bit 0 of d0, then branches if the last result was not zero, then sets bit 2 of the memory at a5, then clears bit 0 of the memory at an offset from a3, then returns.
- `compare_and_loop_counts`: Compares a word in d0 with a byte at offset 21 of a3, and depending on the comparison, enters one of two loops that call other routines or executes two separate routine calls.
- `frag_addq_bclr_bra`: Short code fragment that adds 2 to the memory at an offset from a3, then clears bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_subq_bset_bclr`: Short code fragment that subtracts 2 from the memory at an offset from a3, then sets bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5.
- `loop_and_test_bit`: The routine enters a loop that decrements a counter from 4864, then loops until bit 5 of a byte at offset 3841 of a structure in a5 is set.
- `verify_chunked_data_checksums`: Scans a source buffer for a magic value of 17545, then iterates through ten chunks of data.
- `decompress_bitstream_data`: Copies a block of literal bytes from the input buffer pointed to by a0 to the output buffer, then performs bitstream decompression by reading bits from a control word (refilled via shift_pointer_value when exhausted) to decide whether each token is a back-reference copy or a multi-byte literal run.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `frag_subq_clr_lsr_bne_move_roxr_roxl_db`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d0, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Frankenstein (1992)(Zeppelin).adf:QUARTEX.an address#unpacked (raw code file, load address unknown)

- `initialize_amiga_hardware_registers`: Writes to Amiga custom chip registers including BPLCON0, BPLCON1, BPLCON2, DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP, COP1LCH, and DMACON to configure the display mode, DMA channels, and coprocessor jump.
- `frag_move_jsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `advance_cyclic_counters`: Calls another routine, then swaps two consecutive long words at global offsets 9c2 and 9c6.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `clear_buffer_conditionally`: Reads a word from global offset 9d6 and compares it with 1 against the word at offset 9d4; if the comparison fails or they are equal, clears offset 9d4 to zero and returns.
- `frag_lea_tst_beq_subq_bsr_rts_movea`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then calls another routine, then returns, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (movea.l, movea.l) and then falls through into the code that follows, with no return of its own.
- `configure_dma_and_copy_buffers`: Sets up two blitter DMA transfers with word arguments 320 and 100, then adjusts source and destination pointers by an offset of 16000.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then copies 7999 to d0, then clears the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `copy_tile_data_blocks`: Copies 2237 long words from a fixed source table to a destination area starting at a global base plus offset 5a00.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `frag_movea_cmpa_beq_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then compares a0 with a fixed memory address, then branches if the last result was zero, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `build_offset_table_from_word_array`: Loops 16 times writing pairs of values into a table at global offset 2290: an incrementing word starting at 384 (increasing by 2 each iteration) and the value read from successive words in the array pointed to by a0, shifted left by one bit.
- `lookup_entry_in_first_table`: Clears a long at global offset d02, loads a PC-relative lookup table into a0 and an index from a nearby constant into d0.
- `process_scene_transition_state`: Calls a setup routine then checks a global counter against 15 and a phase variable against 2; if both conditions allow, it decrements the phase variable.
- `lookup_entry_in_second_table`: Clears a long at global offset d02, loads a different PC-relative lookup table into a0 and an index from a nearby constant into d0.
- `process_scene_transition_and_init`: Calls a setup routine, then checks a global counter against 15 and another flag against 1 to decide whether to skip.
- `frag_bsr_cmpi_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 3, then returns.
- `update_counters_render_text`: Calls several subroutines in sequence, then sets global words at offsets 60 decimal and 8 decimal.
- `process_sprite_placement_records`: Initializes two global words at offsets 1d6c and 1d6e to 16, then loops reading short values from a record list pointed to by a0.
- `draw_five_fixed_sprites`: Sets global words at offsets 1d6c and 1d6e to 32 and 24, stores a base address of 3883e into offset 1d64, then calls another routine five times in sequence.
- `find_free_slot_in_table`: Initializes a global at offset 1354 to -1, then scans a table of 6-byte entries (up to 5 slots) comparing each entry's first word against a value from global offset 4b48.
- `cycle_character_display_entries`: Checks a global flag at offset 1356 and returns if zero or if another flag at offset 816 is set.
- `render_text_lines_and_string`: Sets global screen position to column 64 row 52 and renders a text string from a data table.
- `render_menu_text_columns`: Saves a global pointer to the stack, then sets screen position to column 76 row 48 and renders a text string.
- `render_four_glyphs_from_data_word`: Saves registers d0 through d7, skips two bytes in the data pointer, calls a setup subroutine, increments a global word by 16, then extracts a 4-bit field from a data word and renders four glyphs starting at index 91 using a loop of three iterations followed by two more glyph draws, before restoring registers.
- `render_text_string_characters`: Reads bytes from a null-terminated string pointed to by a0 in a loop; for each non-space character it calls a sprite rendering routine, and when it encounters a space (byte value 32) it adds 16 to a global variable at offset 7528 to advance the horizontal position before continuing.
- `render_single_sprite_by_index`: Saves all registers on the stack, subtracts 65 from d0 (the incoming character code), multiplies the result by 128, adds it to a base address of 5735a to form a pointer stored at global offset 1d64.
- `copy_sprite_word_blocks`: Copies words from the source buffer in a0 into a three-level nested loop structure: an innermost loop of 16 iterations writes four words per pass at offsets 0, 40, 80, and 120 bytes with a stride of 160 bytes between entries, a middle loop of 9 iterations advances the destination by 2 bytes, and an outer loop of 9 iterations advances by 2560 bytes.
- `frag_addq_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_bsr_move_rts_6`: Short code fragment that calls another routine (3 times in a row), then copies 33590 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `dispatch_by_mode_and_draw_sprites`: Reads a global mode word and branches on three cases: zero, one, or two.
- `frag_move_addi_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then adds 640 to d2, then jumps to another point in the code.
- `draw_sprite_pair_at_position`: Reads a word from the pointer in a0, adds it to a base address to form a sprite data pointer, stores the x and y coordinates from d0 and d1 into global variables, stores the sprite pointer, then calls a drawing routine.
- `frag_move_addi_bra_2`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then adds 640 to d2, then jumps to another point in the code.
- `draw_sprite_at_coordinates`: Reads a word from the pointer in a0, adds it to a base address to form a sprite data pointer, saves all registers, stores d0 and d1 as screen coordinates, sets the sprite source pointer, configures dimensions to 16 by 16, calls a blit routine, then changes dimensions to 32 by 24 and restores registers before returning.
- `frag_addq_move_cmp_blt_btst_beq_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with 80, then branches if the comparison was less, then tests bit 0 of d0, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `increment_packed_bcd_counters`: Loops over 16 consecutive 16-bit words starting at a global address, incrementing each nibble as a BCD digit with rollover: the low nibble wraps from 7 to 0, the middle nibble wraps from 7 to 0, and the high nibble wraps from 7 to 0.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (7 times in a row), then returns.
- `process_sprite_table_entries`: Reads a global frame counter masked to 4 bits, then loops 8 times over two parallel tables.
- `frag_move_clr_rts_2`: Short code fragment that copies 7040 to a fixed memory address, then copies 7044 to a fixed memory address, then copies 7042 to a fixed memory address, then copies 7284 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `copy_quad_words_to_buffer`: Reads a word index from a global pointer, then copies four consecutive 16-bit values from a fixed global source block into a destination buffer at the offset given by that index.
- `iterate_sprite_list_and_swap_pointers`: Reads a count from a global variable at offset 6776 and loops that many times in steps of eight, copying four consecutive words from an entry table into global variables at offsets 7528 through 7534 and calling a configuration routine each iteration; after the loop it zeroes the count and swaps two pairs of longword pointers between global locations.
- `blit_sprite_with_clipping`: Checks boundary conditions against global coordinate variables, then selects one of several sub-routines via indirect jumps through function-pointer globals based on a direction or mode value stored in a global.
- `blit_sprite_with_clipping_variant`: Similar to the previous blit routine but uses a different row stride of 20 bytes per source entry and applies masks at offsets 0, 40, 80, and 120 within each row.
- `blit_sprite_with_masked_bitshift`: Computes source row offset and bit-shift from a horizontal position, then reads 20-byte-wide sprite data, applies masks at offsets 0, 40, and 80 via logical shifts, and writes the result to the destination using a blit routine.
- `blit_sprite_with_clipping_variant_2`: Blits a sprite across multiple rows using three bitplane pointers (a0, a1, a2) with a row stride of 40 words (80 bytes), applying horizontal clipping masks derived from the source data at a6 and shift amount in d2.
- `check_scroll_bounds_then_blit`: Saves all registers, stores decimal 32 into a global word, decrements another global word by 7, then checks that value against upper limits of decimal 200 and decimal 320 and a lower limit of negative decimal 32; if all bounds are satisfied it calls two subroutines to copy data and blit sprites, otherwise it restores registers and returns.
- `configure_blitter_for_sprite`: Computes width and height from global coordinate variables, clamping them to valid ranges.
- `apply_transparency_mask_to_sprites`: Triple-nested loop iterates over sprite data using global pointers and offsets.
- `deinterleave_sprite_word_planes`: Reads a row count from a global variable and iterates that many times (minus one), each time reading a byte index from a table pointed to by a second global pointer, multiplying it by 128 to select a source plane within a buffer.
- `render_screen_transition_effect`: Reads a transition mode from a global variable at offset 11312, saves and restores two pointer values at offsets 2502 and 2506, then loops in steps of 16 pixels to blit rectangular regions between two bitmapped screen buffers using chip memory copy routines.
- `frag_movem_lsr_mulu_add_move_rts`: Short code fragment that saves registers on the stack, then shifts d0 right by 3, then multiplies d1 by 160 (unsigned), then adds d1 to d0, then copies d0 to d4, then restores saved registers from the stack, then returns.
- `configure_blitter_dma_transfer`: Checks that two word arguments in d2 and d3 are both positive, then computes a line-modulus value from them and writes BltApth, BltDpth, BltAmOD, BltDMOD, BltCon0 (set to 9F0 hex), BltCon1 (zeroed), BltSize, and a long -1 to the BLTDMRDY register at custom offset 68.
- `initialize_pointer_table_once`: Checks a global flag and returns if already set, otherwise sets the flag to one and loops ten times adding a constant offset of decimal 34844 to each longword in a table starting at address 34734 with stride 10.
- `copy_chip_memory_tile_data`: Copies eight bytes per iteration from a fixed chip-memory source starting at 1EEBA to a destination at 6E3C0 in an initial loop.
- `copy_chip_memory_sprite_data`: Contains two sequential copy blocks separated by an unconditional return.
- `blit_sprites_with_masking`: When a global flag is nonzero, decrements it by 16 and calls another routine then restores it.
- `frag_move_cmp_beq_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then copies a0 to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies d0 to a fixed memory address, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_cmp_beq_lea_move_bsr_rts`: Short code fragment that compares d0 with a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `disable_dma_check_and_restore`: Raises the interrupt priority level to 7, disables all DMA and interrupts by writing 32767 to the custom chip DMACON, INTENA, and INTREQ registers, then sets DMACON to bit pattern enabling blitter, sprites, and CPU only.
- `configure_cia_and_poll_joystick`: Sets up a bitmask from two global words (rotating one by 3 bits, optionally setting bit 2) and writes it to a global byte at offset 13418.
- `frag_move_rts`: Short code fragment that copies 255 to the memory at an offset from a4, then copies 191 to the memory at an offset from a4, then copies 223 to the memory at an offset from a4, then copies 239 to the memory at an offset from a4, then copies 247 to the memory at an offset from a4, then copies 255 to the memory at an offset from a4, then returns.
- `frag_btst_beq_moveq_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `frag_move_tst_bpl_bsr_sub_beq_add_neg`: Short code fragment that copies d0 to d6, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then subtracts a fixed memory address from d6, then branches if the last result was zero, then adds d6 to a fixed memory address, then copies d6 to d0, then branches if the last result was not negative, then negates d0.
- `flash_display_registers`: Loops d0 times, each iteration reading a global byte and writing its bitwise complement (ORed with 80 or 82 hex) alternately to offset 256 of the structure in a4.
- `copy_vector_call_and_loop`: Copies a longword from global address 12628 to chip RAM at a fixed address, jumps through the pointer stored at a fixed address, and returns zero.
- `init_audio_channels_wait_flag`: Initializes audio channel parameters in the structure pointed to by a6, writing constants to offsets 36, 156, 32, 158, and 126, then polls bit 1 of the word at offset 30 up to 65536 times waiting for it to become set.
- `validate_and_decode_data_block`: Loads a pointer from a global word and checks for a magic value of decimal 17545 at the start.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d5, then masks d1 with d5, then adds d0 to d0, then merges d1 into d0, then returns.
- `decode_mfm_word_run`: Reads a pair of longwords from two halves of a buffer, decodes them into one longword, writes it through an output pointer, and repeats for a count derived from a register.
- `frag_lsr_move_subq_eor_dbra_and_rts`: Short code fragment that shifts d1 right by 2, then copies the memory at a0 (advancing a0) to d0, then subtracts 2 from d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d5, then returns.
- `compute_scroll_adjusted_coordinates`: Divides a word at offset 20 of the structure in a6 by 60 to get an index, then loads four words from offsets 14 and 16 of that structure into d0-d3.
- `frag_cmp_bgt_blt_move_rts`: Short code fragment that compares d0 with a fixed memory address, then branches if the comparison was greater, then compares d2 with a fixed memory address, then branches if the comparison was less, then compares d1 with a fixed memory address, then branches if the comparison was greater, then compares d3 with a fixed memory address, then branches if the comparison was less, then copies 65535 to d7, then returns.
- `frag_move_subq_bra`: Short code fragment that copies a location in the code to d0, then copies a location in the code to d1, then subtracts 8 from d0, then jumps to another point in the code.
- `check_tile_collision_at_offsets`: Reads two coordinate words from globals at offsets 19068 and 19070, adds 8 to the horizontal coordinate.
- `check_tile_pair_left_offset`: Reads two coordinate words from globals at offsets 20092 and 20094, adds 24 to vertical and subtracts 2 from horizontal.
- `check_tile_pair_right_offset`: Reads two coordinate words from globals at offsets 20092 and 20094, adds 2 to vertical and subtracts 2 from horizontal.
- `look_up_byte_via_pointer_table`: Shifts two word arguments right by 4 bits, computes an offset into a structure pointed to by a global variable (adding the first shifted value plus 20 times the second), reads a single byte from that location, and uses it as an index into a second global table to produce the result in d7.
- `validate_coordinate_bounds`: Checks whether d0 is non-negative and less than 320 decimal and whether d1 is non-negative and less than 144 decimal.
- `play_next_audio_slot_cycling`: Checks two global flags for zero and verifies d0 is non-negative before proceeding.
- `update_and_dispatch_current_object`: Calls a setup routine, then checks if the returned pointer in a0 equals decimal 52 or matches a stored global pointer.
- `frag_clr_bsr_lea_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `resolve_linked_list_pointer`: Stores the word at offset 1B4 of the structure in a0 into a global variable, reads a short index from offset 1B2, uses it to fetch a long displacement from a table at offset 1C0, adds that displacement to the base address in a0 and stores the result at offset 1BA. Finally clears the word at offset 1BE.
- `write_interrupt_control_sequence`: Clears one flag bit and writes a fixed sequence of control words to the interrupt enable and DMA registers, setting the low four bits last.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a6, then calls another routine (2 times in a row), then returns.
- `process_scene_frame_and_advance`: Decrements a countdown byte at offset 441 of the structure in a0; when it reaches zero, copies four sprite descriptor records via a helper subroutine, sets CIAB register CRA to 25, and decrements a word timer at offset 438.
- `start_audio_dma_playback`: Reads a global flag and returns immediately if zero; otherwise clears it, waits through two delay loops of 300 iterations each, writes the flag ORed with 7C0 hex to DMACON to enable DMA audio channels, then loads length and control values from a data table into all four AUD0LCH through AUD3LEN registers.
- `process_quartex_event_record`: Increments a word counter at offset 40 of the record in a1, copies event data from the stream in a2 into the record, then looks up a sprite definition via a jump table indexed by the byte at offset 0 and populates fields including position (offsets 8, 16), pointer (offset 4), secondary pointer (offset 10), and nibble level (offset 19).
- `adjust_nibble_level_with_clamp`: Adjusts a byte level at offset 19 of the record in a1 from a packed argument in d1, subtracting the low nibble and clamping at zero when the high nibble is zero, or adding the high nibble and clamping at 64 otherwise.
- `update_position_from_byte_offset`: Reads a byte from offset 3 of the record in a1, stores it at offset 32, then shifts it left by 7 and subtracts that value from the word at offset 8 while adding twice that value to the long at offset 4.
- `configure_audio_channel_parameters`: Sets ADKCON to all-ones, computes an offset from d0 multiplied by 10 plus a doubled value, then reads period and volume words from a table at absolute address 87AE.
- `decrement_counters_and_compute_timing`: Decrements a word counter at offset 0 of a local data block by 1 and returns if still positive.
- `frag_move_lea_tst_beq_subq_clr_bra_rts`: Short code fragment that copies 33558 to a fixed memory address, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then copies 33622 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code, then returns.
- `advance_sprite_scroll_offset`: Calls another routine with 8, resets two global word values to 16, reads a signed offset from a table indexed by a global counter (wrapping it to zero if the value equals negative 32768), then loops 8 times advancing through a sprite data table using per-entry offsets stored at a global address.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_timed_scroll_counter`: Decrements a word at a local code-relative address; when it reaches zero or below, reads a global value, shifts it right by 3, subtracts from decimal 24 to compute a new count, stores that count back, toggles a flag at offset 17886, and calls a setup routine with d0 equal to decimal 4.
- `init_tiles_and_draw_sprites`: Calls a setup routine, stores three longword values at offsets 2, 6, and 10 of the structure in a6, then issues six tile-drawing calls with coordinates starting at (120, 40) spaced by 32 pixels.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_adda_move_bsr_addi_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then adds d2 to a0, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then adds 480 to d2, then returns.
- `initialize_object_with_coordinates`: Calls a setup routine, stores three code pointers at offsets 2, 6, and 10 of the structure in a6, then saves data registers d1, d2, and d3 into word fields at offsets 20, 14, and 16 respectively.
- `frag_lea_adda_move_bsr_addi_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then adds d2 to a0, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then adds 480 to d2, then returns.
- `initialize_entity_and_check_trigger`: Calls a setup routine, writes constants 120 and 104 to offsets 14 and 16 of the structure in a6, stores three code pointers at offsets 2, 6, and 10.
- `init_sprite_display_table`: Stores a table address and clears an index word, calls two subroutines, then sets position offsets 120 and 88 at offsets 14 and 16 of the structure in a6 along with three pointer values.
- `store_params_and_call_handler`: Computes an address by adding d2 to a base at absolute address 50BFE and stores it as a long at global offset 1D64.
- `initialize_level_and_dispatch`: Reads four words from a data table at chip address 27888 indexed by a global offset, stores them into global variables, then reads two long words and a pointer from a sub-table via an indirect pointer.
- `check_position_bounds_and_set_direction`: Tests a global flag; if set, clears another global word and calls three subroutines.
- `run_frame_with_direction_adjustment`: Calls several setup subroutines, stores values 32 and 24 into two global words, then branches on a direction flag to adjust a coordinate pair by subtracting or adding 320 in x or 146 in y, or replacing it from another global.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (3 times in a row), then returns.
- `setup_sprite_blit_from_index`: Loads a word from a global variable used as an index into a table at an absolute address, adds that value to a fixed base address to form a source pointer stored in a global.
- `frag_ori_lsr_subq_bsr_dbra_rts`: Short code fragment that merges 1 into d3, then merges 57 into d0, then merges 172 into d0, then shifts d7 right by 3, then subtracts 1 from d7, then calls another routine, then loops back while counting down d7, then returns.
- `subtract_bcd_counters_with_abcd`: Writes 2 to a global word at absolute address 4BB6, clears bit 4 of the status register, then performs two abcd.b subtractions of byte pairs from two PC-relative data blocks pointed to by a0 and a1 before returning.
- `subtract_bcd_timer_and_check_limit`: Writes 2 to a global word at absolute address 4BB4, clears bit 4 of the status register, then performs an sbcd subtraction with constant 8109 on two PC-relative byte operands.
- `update_background_and_effects`: Tests a global word flag; if nonzero it selects between two source addresses based on another flag, computes a vertical offset by dividing a global by 3 and subtracting from 88, stores blit parameters into globals, and calls a blit routine.
- `expand_bitmapped_sprite_rows`: Reads bytes from a source table at absolute address 1E93A using the low nibble of d0 shifted left by 7 as a row offset, copying four bytes per iteration into output positions spaced 40 bytes apart in the buffer pointed to by a1.
- `expand_bitmapped_sprite_rows_variant`: Reads bytes from a source table at absolute address 58A1A using the low nibble of d0 shifted left by 6 as a row offset, copying four bytes per iteration into output positions spaced 40 bytes apart in the buffer pointed to by a1.
- `scroll_tilemap_and_copy_rows`: Reads a global word, shifts it right by 3 to get a tile row index, compares it to a stored previous value and updates a countdown byte if changed.
- `copy_16_byte_tiles_to_screen`: Loads a pointer from a global word variable and adds 25600 as the destination base.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs three instructions (bset.b, bset.b, bset.b) and then falls through into the code that follows, with no return of its own.
- `frag_bsr_3`: Short code fragment that calls another routine.
- `reset_scroll_state_variables`: Calls a setup routine, then writes constants to several global words: 184 and 104 at offsets 4e7c and 4e7e, 1 at offset 4e8e, a pointer value at offset 4e6e, clears two words at offsets 4e88 and 4e72, clears another word at offset 4e78, and stores 1920 at offset 4e7a.
- `run_frame_loop_with_dispatch`: Increments a global frame counter, copies two global position words into previous-position globals, then calls a setup routine.
- `setup_scroll_and_blit_background`: Computes a tile-map address by adding a global scroll offset to a base address, optionally adding 7680 if a direction flag is nonzero.
- `advance_level_counter_and_reset`: Increments a global word at offset 20292; when it equals decimal 20, stores a code address into a global pointer, clears an index word, loads the address of a data block into a0, sets five separate global words to decimal 2, and calls a setup routine.
- `frag_bsr_lea_move_clr_2`: Short code fragment that calls another routine (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then clears a fixed memory address.
- `dispatch_event_by_step_counter`: Increments a global step counter and compares it against a series of thresholds from 10 up to 98 using multiple range checks.
- `increment_scroll_counter_check_thresholds`: Adds decimal 12 to a global word counter, then compares it against thresholds of decimal 320 and decimal 193.
- `update_scroll_direction_counter`: Checks two flag bytes at global addresses and branches accordingly.
- `frag_clr_tst_bne_bsr_cmp_move_rts_2`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then compares d7 with 2, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then returns.
- `cycle_position_from_counter`: Reads a word counter from a global variable and checks whether it equals 480 or 1920.
- `compute_scroll_offset_by_scene`: Clears d0 and d1, tests a global flag; if set it adds 3840 to d1.
- `add_table_offset_to_value`: Reads a word index from a global variable at offset 20088, loads a table address via PC-relative addressing, and adds the indexed word from that table to d0.
- `frag_tst_beq_addi_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 1440 to d0, then returns.
- `update_vertical_and_horizontal_position`: Checks a state variable at offset 20078; if it matches one of two constants, calls collision and movement routines to update vertical position at offset 20094 with tile snapping.
- `update_camera_and_check_bounds`: Reads two global position words, subtracts 8 from x and adds 4 to y, then stores the results plus offsets of 16 and 20 into four consecutive globals.
- `set_position_and_clamp_counter`: Tests a direction flag in a global variable; if nonzero it selects position constant 3360, otherwise 2880.
- `frag_clr_bsr_rts_2`: Short code fragment that clears a fixed memory address (3 times in a row), then calls another routine, then returns.
- `call_first_handler_in_table`: Loads a base address into a6 and iterates over a table of entries each 18 words wide, up to an end boundary.
- `call_second_handler_in_table`: Loads a base address into a6 and iterates over a table of entries each 18 words wide, up to an end boundary.
- `frag_move_clr_rts_3`: Short code fragment that copies d0 to the memory at a6, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then returns.
- `validate_table_entry_flags`: Saves d7 on the stack, then iterates up to 19 times over a table starting at a fixed address, advancing by 18 words each iteration.
- `tiny_clr_rts_2`: Small routine of 2 instructions that clears (a6), then returns.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies 19 to d7, then clears the memory at a6, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `iterate_entity_table_call_handlers`: Loads the address of an entity table into a6 and loops up to 19 times over entries 36 bytes wide, calling the function pointer at offset 10 of each entry whose first word is nonzero.
- `frag_move_addi_cmp_blt_clr_3`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 480 to d0, then compares d0 with 1920, then branches if the comparison was less, then clears d0, then copies d0 to the memory at an offset from a6.
- `manage_entity_phases_and_blit`: Contains multiple entry points for different entity behavior phases.
- `dispatch_object_state_handler`: Tests the word at offset 20 of the structure in a6; if nonzero it calls compute_scroll_adjusted_coordinates and returns.
- `handle_vertical_scroll_wrap`: Calls compute_scroll_adjusted_coordinates then checks a global flag; if clear it adds 480 to the word at offset 18 of the structure in a6, wraps it when it reaches 1920 by clearing offset 18 and setting offset 20 to 7168, then increments the counter at offset 14 clamped against the bound at offset 26 and stores a function pointer.
- `select_sprite_by_state_pointer`: Compares the long at offset 2 of the structure in a6 against a constant; if equal it loads one sprite-table address into a0, otherwise it loads a different address.
- `initialize_object_with_bounds`: Calls validate_table_entry_flags then a move-clear helper with d0 equal to 2, reads two words from the returned pointer into offsets 24 and 26 of the structure in a6, stores three function pointers at offsets 2, 6, and 10, clears offset 20, copies coordinates from offsets 14 and 16 into offsets 28 and 30, and sets offset 32 to 32768.
- `call_compute_scroll_adjusted_coordi`: Call stub: calls compute_scroll_adjusted_coordinates, then returns to its own caller.
- `calls_counter_toggle_routine`: A short routine of eighteen instructions that is unreached by any caller but decodes as valid code.
- `decrement_counter_toggle_direction`: Decrements d0 by one and compares it against the bound at offset 24 of the structure in a6; if within bounds it toggles bit 0 of the word at offset 22, stores d0 into offset 28 and copies that value to offset 14.
- `init_fragment_with_pointers`: Calls two subroutines, then stores three long-word pointers at offsets 2, 6, and 10 of the structure in a6, reads two words from the buffer pointed to by a0 into offsets 24 and 26 of that structure, and writes the constant 23040 as a word into offsets 32 and 20.
- `frag_bsr_move_rts_7`: Short code fragment that calls frag_move_clr_rts_3, then copies 13 to d0, then calls validate_table_entry_flags, then copies 24860 to the memory at an offset from a6, then copies 24080 to the memory at an offset from a6, then copies 24858 to the memory at an offset from a6, then copies 54720 to d0, then copies d0 to the memory at an offset from a6 (2 times in a row), then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `wrap_scroll_offset_at_480`: Tests a global flag; if nonzero it adds 480 to the word at offset 18 of the structure in a6 and checks whether the result equals 1920.
- `init_object_type_with_7620`: Calls validate_table_entry_flags then a move-clear helper with d0 equal to 13, stores three function pointers at offsets 2, 6, and 10 of the structure in a6, reads two words from the returned pointer into offsets 24 and 26, and sets both offsets 32 and 20 to the constant 30240.
- `init_object_type_with_b7c0`: Calls validate_table_entry_flags then a move-clear helper with d0 equal to 13, stores three function pointers at offsets 2, 6, and 10 of the structure in a6, reads two words from the returned pointer into offsets 24 and 26, and sets both offsets 32 and 20 to the constant 47040.
- `init_object_with_scaled_check`: Tests a global flag; if clear it calls validate_table_entry_flags and a move-clear helper with d0 equal to 13, stores three function pointers at offsets 2, 6, and 10, reads two words into offsets 24 and 26, then reads a third word, shifts it left by 3, and compares it against a global value.
- `frag_lea_moveq_movea_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads 255 into d0, then copies d0 to a6, then returns.
- `call_tiny_clr_rts_2`: Call stub: calls tiny_clr_rts_2, then returns to its own caller.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `check_scroll_and_update_counter`: Calls compute_scroll_adjusted_coordinates, then checks that d7 is negative, a global variable equals 22674, and another global is zero.
- `initialize_object_type_d`: Calls another routine, then passes type 13 to a second routine.
- `initialize_object_type_d_variants`: Contains two sequential blocks that each call validate_table_entry_flags, pass type 13 to another routine, store three code addresses at offsets 2, 6, and 10 of the structure in a6, copy two words from the table in a0 into offsets 24 and 26, and write a distinct constant (39840 or 50944) into offsets 32 and 20.
- `initialize_object_type_d_alt`: Calls another routine, then passes type 13 to a second routine.
- `initialize_and_bounce_object_type_c`: Contains an initialization block that calls validate_table_entry_flags, passes type 12 to another routine, stores three code addresses at offsets 2, 6, and 10 of the structure in a6, copies two words from the table in a0 into offsets 24 and 26, and writes 22560 into offsets 32 and 20.
- `frag_bsr_move_cmp_blt_subi_bra_2`: Short code fragment that calls frag_move_addi_cmp_blt_clr_3, then copies the memory at an offset from a6 to d0, then compares d0 with 47040, then branches if the comparison was less, then subtracts 1440 from d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_move_rts_8`: Short code fragment that calls frag_move_clr_rts_3, then copies 11 to d0, then calls validate_table_entry_flags, then copies 25686 to the memory at an offset from a6, then copies 24080 to the memory at an offset from a6, then copies 25662 to the memory at an offset from a6, then copies 21600 to d0, then copies d0 to the memory at an offset from a6 (2 times in a row), then returns.
- `frag_movem_bsr_tst_bge_move_rts`: Short code fragment that saves registers on the stack, then calls compute_scroll_adjusted_coordinates, then tests d7, then branches if the comparison was greater or equal, then copies 22080 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_rts_9`: Short code fragment that calls frag_move_clr_rts_3, then copies 10 to d0, then calls validate_table_entry_flags, then copies 25738 to the memory at an offset from a6, then copies 24116 to the memory at an offset from a6, then copies 24074 to the memory at an offset from a6, then copies 18720 to d0, then copies d0 to the memory at an offset from a6 (2 times in a row), then returns.
- `check_flags_adjust_scroll_position`: Tests two global words at absolute addresses 2512 and 2510, branching to exit if either is nonzero.
- `frag_subq_move_cmp_beq_bgt_addq_bra`: Short code fragment that subtracts 1 from d0, then copies 1 to the memory at an offset from a6, then compares d1 with a fixed memory address, then branches if the last result was zero, then branches if the comparison was greater, then adds 1 to d1, then jumps to another point in the code.
- `decrement_timer_and_init_type_9`: The first block decrements d1 by 1 and subtracts 16 from d0, storing both results at offsets 14 and 16 of the structure in a6.
- `initialize_two_type_9_variants`: Contains two sequential blocks that each call validate_table_entry_flags, pass type 9 to another routine, copy two words from the table in a0 into offsets 24 and 26, store three code addresses at offsets 2, 6, and 10 of the structure in a6, and write distinct constants (52800 or 28320) into offsets 32 and 20.
- `frag_bsr_move_rts_10`: Short code fragment that calls frag_move_clr_rts_3, then copies 4 to d0, then calls validate_table_entry_flags, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (2 times in a row), then copies 26046 to the memory at an offset from a6, then copies 26248 to the memory at an offset from a6, then copies 26040 to the memory at an offset from a6, then returns.
- `call_compute_scroll_adjusted_coordi_2`: Call stub: calls compute_scroll_adjusted_coordinates, then returns to its own caller.
- `compare_scroll_bounds_adjust_position`: Subtracts the value at offset 16 of the structure in a6 from a global word at address 20094; if the result is negative it takes the absolute value and branches away when it exceeds 16 or 40.
- `frag_move_cmp_ble_subq_tst_bne_bsr_bra`: Short code fragment that copies 1 to the memory at an offset from a6, then compares d0 with the memory at an offset from a6, then branches if the comparison was less or equal, then subtracts 2 from the memory at an offset from a6, then tests a fixed memory address, then branches if the last result was not zero, then calls frag_move_addi_cmp_blt_clr_4, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `test_flag_and_bounce_vertically`: Tests a global word at absolute address 40464 and branches if nonzero, otherwise calls another routine.
- `frag_subq_cmp_bgt_eori_move_rts`: Short code fragment that subtracts 1 from d0, then compares d0 with the memory at an offset from a6, then branches if the comparison was greater, then exclusive-ors 1 into the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_addi_cmp_blt_clr_4`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 480 to d0, then compares d0 with 1920, then branches if the comparison was less, then clears d0, then copies d0 to the memory at an offset from a6.
- `update_entity_position_and_bounds`: Contains multiple entry points: one computes a combined scroll value by adding a direction-dependent constant to a field at offset 18 of the structure in a6 and stores it at offset 20.
- `frag_bsr_move_rts_11`: Short code fragment that calls frag_move_clr_rts_3, then copies 5 to d0, then calls validate_table_entry_flags, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (2 times in a row), then copies 26326 to the memory at an offset from a6, then copies 26248 to the memory at an offset from a6, then copies 26040 to the memory at an offset from a6, then returns.
- `wrap_scroll_and_toggle_direction`: Tests a global word at address 2512 and branches away if nonzero.
- `decrement_frame_and_init_type_6`: The first block decrements d0, compares it against the lower bound at offset 24 of the structure in a6, toggles direction bit at offset 22 if below, and stores d0 into offset 14.
- `update_scroll_position_with_bounds`: Calls compute_scroll_adjusted_coordinates then returns immediately (dead code entry).
- `compute_combined_offset_from_frame`: Reads two words from offsets 18 and 32 of the frame pointed to by a6, adds 480 to each, and clamps the first to 0 if it reaches or exceeds 960.
- `copy_block_to_destination`: Stores -1 (as a word) into a global variable, then sets up two pointer registers to source and destination addresses.
- `initialize_entity_table_entries_2`: Loads a table base address and a global word index, then loops 19 times comparing the index to each table entry.
- `copy_scroll_data_and_reset_counter`: Reads a 16-bit scroll counter from a global variable at absolute address 20086; if it is zero the routine returns immediately.
- `write_sprite_entry_and_dispatch_by_size`: If a global index is nonzero, writes three words (a value from another global, a second global minus 12, and a third global) into a table at a fixed address indexed by that value, clears the index, calls two subroutines to process the new entry, then stores an offset, a word from the entry, three pointer constants, and a word from a global into the structure in a6.
- `init_sprite_position_and_velocity`: Initializes a sprite or object structure pointed to by a6: reads two global coordinates, subtracts fixed offsets (12 and 8), stores them as position at offsets 14 and 16, saves velocity from d2 and d3 into offsets 26 and 28, sets a timer field at offset 20 to 23328, clears counters at offsets 18 and 24, stores three pointers into the structure, toggles a global flag by XOR with 1, and calls two subroutines.
