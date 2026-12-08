# Game 6365 (nucleus (1990)(microtec)(pd)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06365). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (928228 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 124 raw-word lines |
| Functions named and described | pass, 123 of 123 named (0 author symbols), 123 of 123 described (46 by rule, 72 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2821 of 2821 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5059 of 5059 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 11807 |
| code | 45156 |
| data | 787535 |
| padding | 274 |
| unused | 83456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Nucleus (1990)(Microtec)(PD).adf:bootblock | 1 | 33 | 3 |
| logged disk load from Nucleus (1990)(Microtec)(PD).adf boot-block load | 1 | 0 | 0 |
| logged disk load from Nucleus (1990)(Microtec)(PD).adf boot-block load | 1 | 94 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1731 | 41 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2671 | 54 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 500 | 20 |
| Nucleus (1990)(Microtec)(PD).adf bytes 11264-12800 (code never loaded by a reference run) | 1 | 0 | 0 |
| Nucleus (1990)(Microtec)(PD).adf bytes 66048-66560 (code never loaded by a reference run) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |

## Cases handled

- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: custom-format (non-DOS) disk, 1595 non-empty blocks: matched against track-loaded segments
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: the boot block reads 3584 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: the boot block reads 3584 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1282 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1200 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 338 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: bytes 11264-12800 look like code no run loaded: recovered position-independently (load address unknown)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: bytes 66048-66560 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: runtime segment an address +37C8
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: runtime segment an address +37C8
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: 4 logged loads cover 9216 bytes of the image
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: 47 track-loaded blocks found in recovered runtime segments and classified through them
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 9-10 (bytes 4608-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 18-21 (bytes 9216-11264) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 26-52 (bytes 13312-27136) outside the filesystem hold data, not code (opcode density 0.026, entropy 4.79)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 69-99 (bytes 35328-51200) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.11)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 125-126 (bytes 64000-65024) outside the filesystem hold data, not code (opcode density 0.033, entropy 4.02)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 134-719 (bytes 68608-368640) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.85)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 721-722 (bytes 369152-370176) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.48)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 724-1101 (bytes 370688-564224) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.89)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1103-1106 (bytes 564736-566784) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.75)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1109-1163 (bytes 567808-595968) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.94)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1165-1218 (bytes 596480-624128) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.71)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1221-1275 (bytes 625152-653312) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.61)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1277-1303 (bytes 653824-667648) outside the filesystem hold data, not code (opcode density 0.007, entropy 4.67)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1319-1319 (bytes 675328-675840) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1323-1331 (bytes 677376-681984) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.68)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1333-1387 (bytes 682496-710656) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.65)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1389-1581 (bytes 711168-809984) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.97)
- nucleus (1990)(microtec)(pd)/Nucleus (1990)(Microtec)(PD).adf: blocks 1583-1627 (bytes 810496-833536) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.48)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 52 bytes, added as run-time units
- 2 never-loaded region(s), 2048 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Nucleus (1990)(Microtec)(PD).adf:bootblock

- `boot_block_init_io_request`: Boot block entry that writes value 2 to offset 30 of an IORequest structure, calls a subroutine, sets up IORequest fields at offsets 44, 36, and 40 with values 5632, 3584, and an address respectively, calls another routine through the library, stores a value to a global address, loads an address into a0, stores it to another global, and executes a trap.
- `frag_move_lea_jmp`: Short code fragment that copies 0 to a fixed memory address, then loads the address of a fixed memory address into a7, then copies 32767 to d0, then copies d0 to a fixed memory address (3 times in a row), then copies 0 to a fixed memory address, then jumps to another point in the code.
- `send_two_io_requests`: Configures an IORequest structure pointed to by a1 with offset 44 set to 1024, offset 36 set to 3584, and offset 40 set to an address, then calls the library function at offset -456 from a6.

### logged disk load from Nucleus (1990)(Microtec)(PD).adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_bne_bsr_bra_move`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `poll_joystick_fire_button`: Tests bit 6 of CIAA_PRA (the fire button on joystick port 1); if the button is pressed, it clears two global byte variables, sets a third to 1, and clears a fourth.
- `frag_btst_beq_clr_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `advance_animation_frame_counter`: Checks a global byte; if it is not already 1, calls another routine twice and increments the global byte.
- `initialize_level_object_layout`: Clears several fields at offsets 100, 98, 96, 102, 66 and 42 of a structure, sets a global variable to 2544, then calls two sub-routines.
- `update_scroll_position_and_bounds`: Selects horizontal and vertical step sizes (4 or 8) and a scroll amount (160 or 320) based on a game-mode byte, then adjusts a global position variable and a word at offset 74 of a structure in a1 by those amounts depending on which direction bits are set in a joystick-port register at 54052.
- `spawn_object_type_zero_slot_zero`: Stores 0 and 160 into two consecutive global words, computes an address from a table base plus a global index, loads a pointer from that table entry, increments the index by 4 wrapping at 16 back to 0, then calls a shared initialization subroutine.
- `frag_movea_move_bsr_clr_rts`: Short code fragment that copies a6 to a2, then copies 0 to a fixed memory address, then copies 160 to a fixed memory address, then calls another routine, then clears a fixed memory address, then returns.
- `initialize_object_list_with_links`: Initializes fields in a structure pointed to by a0 (clearing offsets 96, 98, 100, setting offset 102 to 8, and storing 2544 at offset 64).
- `init_object_fields_loop`: Clears several 16-bit fields in the structure pointed to by a0 (offsets 100, 98, 96 set to zero, offset 102 set to 8) and sets the 16-bit value at offset 64 to 256 and offset 66 to zero.
- `initialize_object_slot_pairs`: Tests six consecutive global flag bytes starting at offset 51662; for each pair of flags that is not set to 1, it stores a type value (6, 6, 4, 4, 0, or 0) and a position value (0 or 320) into two global words, calls a spawn sub-routine, clears associated counter variables, and zeroes two consecutive 16-bit fields at successive offsets (80 through 102) in the structure pointed to by a5.
- `advance_table_index_call_init`: Stores 6 into a global word at offset 17640 and 0 into the next global word at offset 17644, then increments a separate global index by 4, wrapping it to 0 when it exceeds 15.
- `frag_bchg_ori`: Short code fragment that flips bit d1 of the memory at a4 (advancing a4), then merges 252 into d1, then merges 156 into d1, then merges 60 into d1.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `spawn_object_type_six_conditional`: Stores 6 and 320 into two global words, computes an address from a table base plus a global index, loads a pointer, then conditionally advances the index by 4 (wrapping at 16) only if a local flag byte or one of two external flags equals 1; sets the flag when the second external condition is met, clears both on wrap, and calls a shared initialization subroutine.
- `spawn_object_type_four_conditional`: Stores 4 and 0 into two global words, computes an address from a table base plus a global index, loads a pointer, then conditionally advances the index by 4 (wrapping at 16) only if a local flag byte or one of two external flags equals 1; sets the flag when the second external condition is met, clears both on wrap, and calls a shared initialization subroutine.
- `spawn_object_type_four_alt_conditional`: Stores 4 and 320 into two global words, computes an address from a table base plus a global index, loads a pointer, then conditionally advances the index by 4 (wrapping at 16) only if a local flag byte or one of two external flags equals 1; sets the flag when the second external condition is met, clears both on wrap, and calls a shared initialization subroutine.
- `clear_counters_and_advance_table_index`: Clears two global 32-bit variables to zero, then loads a pointer from a table using a global index stored at offset 18672, increments that index by 4, and wraps it back to zero when it exceeds 19.
- `frag_bclr_ori`: Short code fragment that clears bit d4 of the memory at a4 (advancing a4), then merges 60 into d1, then merges 220 into d1, then merges 124 into d1, then merges 28 into d1.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `reset_counter_and_call_subroutine`: Clears a global variable to zero and stores 320 into another global variable, then increments a counter at a third global address by 4 and wraps it to zero when it exceeds 19.
- `resolve_sprite_graphic_pointers`: Iterates over multiple sprite slots, searching a table for entries with type tag 14 (14) or 15 (15), and resolves each slot's graphics data by combining a base address from one global pointer table with an offset from another.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (and.w, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 48 into d0, then merges 1 into d0, then merges 80 into d0, then merges 107 into d0.
- `frag_ori_2`: Short code fragment that merges 64 into d0, then merges 32 into d0, then merges 133 into d0, then merges 107 into d0.
- `frag_ori_3`: Short code fragment that merges 32 into d0, then merges 0 into d0, then merges 160 into d0, then merges 107 into d0.
- `frag_ori_4`: Short code fragment that merges 32 into d0 (2 times in a row), then merges 185 into d0, then merges 107 into d0.
- `frag_ori_5`: Short code fragment that merges 0 into d0, then merges 1 into d0, then merges 210 into d0, then merges 107 into d0.
- `frag_ori_6`: Short code fragment that merges 0 into d0, then merges 33 into d0, then merges 210 into d0, then merges 107 into d0.
- `pack_nibbles_and_spawn_entries`: Checks whether a global counter at offset 4692 exceeds 99998 and resets it to zero if so, then packs four bytes from a source block into five destination bytes by extracting and reordering their upper and lower nibbles.
- `frag_lea_adda_moveq_move_mulu_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then adds 18 to a2, then adds 480 to a2, then loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then multiplies d0 by 160 (unsigned), then adds d0 to a1, then calls another routine, then returns.
- `clamp_index_and_spawn_entry`: Compares a global byte at offset 7135 against 9; if it exceeds 9, clamps it to 9.
- `iterate_table_with_wrapping_offset`: Loops through entries in a table at a fixed address using a global byte offset at 4666, incrementing it by 160 each iteration and calling another routine with the computed address.
- `initialize_object_and_loop_entries`: Clears and sets several word fields at offsets 98, 64, 62, 66, and 2544 in the structure pointed to by a0, then enters a loop that stores values from a1 and a2 into offsets 80 and 84 of the structure, sets offset 88 to 1025, calls another routine, increments a1 by 32 and a2 by 1600 each iteration, and continues until the called routine returns zero.
- `subtract_four_bcd_bytes_with_carry`: Loads two pointers into global memory (offsets 21084 and 21080) and performs four successive BCD subtraction-with-carry operations, each time decrementing both pointers by one byte to process a pair of adjacent bytes from the end of each region backward.
- `run_repeated_pack_spawn_passes`: Reads a 16-bit count from a global word at offset 21122 into d7, stores the constant 5 into a global word at offset 21080, then loops that many times calling a sub-routine five times per iteration via bsr.
- `frag_bsr_cmpi_bne_beq_bra`: Short code fragment that calls another routine, then compares a fixed memory address with 1, then branches if the last result was not zero, then compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `check_ten_flags_set_flag`: Compares ten consecutive bytes at global addresses from offset 8956 through 8965 against the value 1; if all ten equal 1, it stores 1 into a global byte at offset 8934, otherwise it clears that byte to zero.
- `reset_and_advance_counters`: If a global flag equals one, clears a block of bytes and longs in a data table, then increments two counters by 28 and 48 respectively and a byte counter by one, wrapping the first counter to zero when it exceeds 139 (decrementing the byte counter by five) and the second to zero when it exceeds 239.
- `advance_pointer_past_matching_entries`: Loops through a sequence of pointers stored at consecutive offsets in a global area, checking a byte at offset 25534 of each pointed-to structure; while that byte equals 15 it resets the current pointer slot to zero, and once a non-matching entry is found it increments the pointer by 4 and returns.
- `process_with_conditional_increment`: Calls another routine twice, then checks whether a byte at offset 26374 of a structure is equal to 15; if so it calls another routine and increments a global variable by 1, otherwise it calls yet another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_fragment_activation_flags`: Repeatedly checks five fragment state flags; for each inactive one, reads source coordinates from a table at offsets 12, 20, 28, 36, and 44, adds 8 to produce destination values stored at offsets 52 through 70, computes direction bytes via a helper, sets the active flag, and sends the result to two subroutines.
- `frag_moveq_lea_move_adda_cmpi_bne_rts`: Short code fragment that loads 0 into d7, then loads 0 into d0, then loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then adds d0 to a1, then compares the memory at a1 with 1, then branches if the last result was not zero, then copies 1 to d7, then returns.
- `advance_index_with_wraparound`: Loads a base address into a6, adds a global index value from offset 41740 to a pointer in a1, then compares the index to 10; if equal it clears the index to zero, otherwise it increments the index by 2.
- `compare_and_set_direction_bytes`: Compares two pairs of 16-bit values in registers d3/d5 and d4/d6; stores byte value 3 or 253 into d0 depending on whether d3 is below d5, and stores byte value 1 or 255 into d1 depending on whether d4 is below d6.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs three instructions (bchg.b, andi.l, bchg.b) and then falls through into the code that follows, with no return of its own.
- `process_entity_spawn_queue`: Checks a global state byte and a counter at offset 25788; when the counter equals 30 it sets the state flag, then iterates through pointer tables indexed by two global offsets to read type bytes from entries, skipping types 14 and 15, calling two subroutines with data bytes for other types, and resetting all counters and a structure's coordinate fields to 400 when done or on failure.
- `compute_distance_and_select_value`: Stores a longword from one address into the location pointed to by a1, ORs d0 with 255, then checks global flags and a counter; if conditions are met it computes signed differences between two pairs of memory values, compares their absolute magnitudes against thresholds of 15 and 16, and conditionally calls another routine or returns a value from memory.
- `or_immediate_sequence_data_block`: Contains fourteen consecutive ori.b instructions that OR d0 with immediate values 1, 2, 5, 6, 3, 4, 7, 8, 2, 5, 6, 3, 7, and 9 in sequence; this block is referenced by address rather than called as a routine.
- `check_pair_proximity`: Reads a global state byte and if it is not 1, returns -1 immediately.
- `dispatch_state_machine_step`: Reads a global byte and branches on its value from 1 through 8, performing different actions for each case such as writing constants back to the same variable or incrementing it.
- `decrement_counter_and_clear_globals`: Decrements a byte at global address 7135 by 1, then clears seven consecutive bytes from offsets 10862 through 10867, clears the byte at offset 10932, stores 1 into a byte at offset 2416, and clears bytes at offsets 13252, 13253, and 1250.
- `initialize_level_state_dispatch`: Checks a global state variable; when it equals one, resets several 16-bit fields at offsets 96, 98, 100, and 102 of the structure in a0 to zero, sets up sprite display pointers by calling another routine, then iterates through an entity list advancing a pointer by four bytes per entry until it finds a matching value.
- `check_proximity_thresholds`: Checks a global flag and returns immediately if set.
- `test_fragment_pair_proximity`: Runs a nested loop over 7 groups of 9 entries, reading two-word coordinate pairs from a position table and comparing the x-difference against thresholds of 16 or 32 and the y-difference against 16.
- `update_fragment_status_by_index`: Dispatches on an index in d7 (0 through 9) to set a status flag byte in one of two parallel tables, increment a counter in a second table at the same index, then compares that counter against a threshold byte from a third table indexed by a global offset.
- `frag_moveq_move_bsr_rts`: Short code fragment that loads 0 into d0, then copies the memory at a1 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `dispatch_level_phases`: Reads a global state variable and dispatches through values 1 to 6, each branch processing an entity list by iterating over entries with byte-type markers (14 for end-of-list, 15 for reset), calling subroutines to process sprite data, updating coordinate offsets in a shared structure at offset 10750, and selecting between two pointer tables based on a frame counter masked to 5 bits.
- `initialize_sprite_layout`: Clears several word fields at offsets 96 through 102 and offset 66 of the structure pointed to by a0, then sets up sprite entries in a loop: each iteration stores a source pointer (advancing by 960 bytes), a fixed chip memory address as destination, and a control word of 6149 at offset 88, calling a sprite-loading routine via a jump table.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (mulu.w, ori.b) and then falls through into the code that follows, with no return of its own.
- `check_entity_proximity_table`: Checks a global state variable for value 1, then iterates over a table of up to 7 word-pair entries comparing each entry's first word against a global coordinate and second word against another global coordinate, computing absolute differences and testing whether both are less than 16.
- `frag_move_addi_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then adds 1 to a fixed memory address, then copies 2 to a fixed memory address, then calls another routine, then returns.
- `dispatch_sprite_layout_state`: Checks a global state variable against one and branches into different paths; on one path it clears word fields at offsets 96 through 102 and offset 66 of the structure in a0, sets offset 96 to fifteen, then writes a long constant value into a table of four entries via a backward loop.
- `frag_move_ori`: Short code fragment that copies an indexed entry from a2 to the memory at a1, then copies a location in the code to the memory at a1, then copies d2 to the memory at a1 (advancing a1), then merges 248 into d0.
- `setup_blitter_list_structures`: Clears several 16-bit fields at offsets 96, 98, 100, 102, and 66 of the structure in a0, then sets a global variable to 2544 and calls a helper routine.
- `initialize_level_sprite_layout`: Clears several 16-bit fields at offsets 96, 98, 100, 102, and 66 of the structure in a0, then sets up sprite display pointers by calling helper routines to load chip memory addresses into a register and storing them at offsets 76, 80, and 84 with control word 2051 at offset 88, registering each via a jump through a global function pointer.
- `frag_clr_moveq_move_ror_or_rts`: Short code fragment that clears the memory at an offset from a0, then loads 0 into d0, then copies d1 to d0, then rotates d0 right by 4, then copies a fixed memory address to d1, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then returns.
- `frag_moveq_move_ror_or_rts`: Short code fragment that loads 0 into d0, then copies d1 to d0, then rotates d0 right by 4, then copies a fixed memory address to d1, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then returns.
- `adjust_position_and_compute_offset`: Adds a signed delta from d0 to a word at the structure pointed to by a1 (base plus d3), extracts the low 4 bits as a sub-offset stored in a global variable, and stores the remaining value shifted right by 3 into another global.
- `clamp_coordinates_to_upper_bounds`: Reads two words from a structure (base plus d3) at offsets 0 and 2, checks whether the first is outside the range 1 to 303 or the second is outside the range 1 to 143, and if either fails, sets both words to 400 and flags d7 as 1.
- `clamp_coordinates_with_wider_bound`: Reads two words from a structure (base plus d3) at offsets 0 and 2, checks whether the first is outside the range 1 to 303 or the second is outside the range 1 to 127, and if either fails, sets both words to 500 and flags d7 as 1.
- `initialize_display_structures_in_loop`: Clears several word fields at offsets 66 through 102 of the structure in a0, stores pointers and constants into fields at offsets 64 through 88, calls another routine to configure each entry, then loops over a second set of entries using a base address selected by a global flag, adding an offset from a global variable and iterating four times with dbra.
- `frag_nop_move_jmp`: Short code fragment that pauses for one no-operation step, then copies 20 to a fixed memory address, then jumps to another point in the code.
- `run_game_initialization_sequence`: Clears multiple global bytes across several addresses, sets a global byte to 1 and a word to 1, calls another routine, stores constants into two globals, writes values at offsets 72 and 74 of the structure at a global address, then calls a series of ten other routines in sequence before branching into a main loop.
- `frag_jsr_bra`: Short code fragment that calls another routine (6 times in a row), then jumps to another point in the code.
- `frag_move_jsr_lea_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a0, then copies 32783 to the memory at an offset from a0, then calls another routine (2 times in a row), then copies 53172 to a fixed memory address, then copies 49168 to the memory at an offset from a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 32767 to the memory at an offset from a0, then copies 15 to the memory at an offset from a0, then returns.
- `frag_movem_move_addq_cmpi_bne_jsr_rte`: Short code fragment that saves registers on the stack, then copies 16 to the memory at an offset from a0, then adds 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `store_dual_sprite_parameters`: Writes a long constant to offset 192 and words to offsets 196, 200, and 198 of the structure in a0, then repeats a similar pattern at offsets 208, 212, 216, and 214 with slightly different word values, and finally stores a word constant at offset 150.
- `frag_move_rts`: Short code fragment that copies 12 to the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to the memory at an offset from a0, then copies 2086 to the memory at an offset from a0, then copies 64 to the memory at an offset from a0, then copies 330 to the memory at an offset from a0, then copies 33288 to the memory at an offset from a0, then returns.
- `conditionally_set_sprite_parameters`: Checks three global flags; if the first is not 1, the second is 1, and the third is 0, it calls two other routines, sets the third flag to 1, then writes a long constant and words at offsets 208 through 216 of the structure in a0, plus a word at offset 150.
- `manage_sprite_state_transitions`: Tests multiple global flags; depending on their values it either calls another routine and resets counters, increments a counter and writes sprite parameters (long constant and words at offsets 208 through 216 plus offset 150) into the structure in a0, or clears several global bytes and returns.
- `set_sprite_defaults_when_idle`: Checks five global flags; if all are not equal to 1, it writes a long constant and words at offsets 208, 212, 216, and 214 of the structure in a0, plus a word at offset 150, then returns.
- `store_two_struct_blocks_and_flag`: Writes two identical four-field blocks into the structure pointed to by a0 at offsets 192 and 208 (long value an address, word 2150, word 50, then a word that is 693 in the first block and 695 in the second), then stores the word 33292 at offset 150 of the same structure.
- `check_flags_and_update_object`: Tests three global flag bytes and a word counter to decide which branch to take.
- `frag_move_rts_3`: Short code fragment that copies an address to the memory at an offset from a0, then copies 750 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies 400 to the memory at an offset from a0, then copies 33288 to the memory at an offset from a0, then returns.
- `frag_move_rts_4`: Short code fragment that copies 8 to the memory at an offset from a0, then returns.
- `decode_joystick_and_fire_button`: Reads a 16-bit joystick value at offset 12 of the structure in a0, computes an XOR-folded version by shifting right one bit and XORing with the original, then tests bits 8, 0, 9, and 1 to set individual direction or action bits (1, 2, 4, 8) in a global byte.
- `initialize_audio_and_select_data_set`: Stores fifteen long-word addresses into a table starting at an absolute address, then loops over that table clearing each pointed-to block (60 bytes total).
- `process_input_adjust_audio`: Reads a 16-bit enable flag at offset 24 of the structure in a6; if nonzero, conditionally calls two sub-routines based on bits of register d0.
- `process_input_and_adjust_values`: Reads a 16-bit enable flag at offset 24 of the structure in a6; if nonzero, conditionally calls two sub-routines based on bits of the byte at offset 25.
- `frag_add_cmpi_bmi_move_rts_clr`: Short code fragment that adds d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 64, then branches if the last result was negative, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns, then clears d0, then copies the memory at an offset from a6 to d0.
- `adjust_audio_period_from_volume`: Reads a 16-bit value from offset 18 of the structure in a6, subtracts the low byte of d0 (masked with 3855) from it, and stores the result back.
- `frag_lsl_addi_move_cmp_bne_clr_addq`: Short code fragment that shifts d0 left by 7, then adds 16 to d0, then copies d0 to a fixed memory address, then compares d0 with 1024, then branches if the last result was not zero, then clears a fixed memory address, then adds 1 to a fixed memory address, then clears d0, then copies a fixed memory address to d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_audio_sample_offset_with_wrap`: Adds 16 to d0 and stores the result in a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_audio_offset_with_loop_reset`: Adds 16 to d0 and stores the result into a global variable.
- `process_audio_channel_command`: Processes one audio channel command entry by looking up its instrument index in a table, computing sample addresses with an optional offset, writing DMACON to enable DMA playback of a sound sample, and configuring ADKCON for period-based audio output according to the waveform type nibble (square, sawtooth, or other modes).
- `check_cia_and_open_library`: Checks CIAA_SDR for value 57 and CIAA_PRA bit 7 clear, then opens the intuition.library via exec.OldOpenLibrary and calls a function through offset 2 of the returned library structure.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_level_bitplane_load`: Reads a global level index byte and uses a jump table of 20 entries (indices 0 through 19) to dispatch to the appropriate level-specific routine, each setting chip-memory source and destination addresses for bitplane data loading.
- `load_level_bitplane_data`: Reads a global level index and selects source/destination chip-memory addresses and a destination pointer from a hardcoded table of 21 entries, storing them into globals.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `store_code_and_delay`: Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `compute_division_remainder_values`: Reads a global variable at offset 2612, divides it by 5632, tests bit 0 of the quotient to select between storing 0 or 65535 into a global word, then stores derived values from the quotient and remainder divided by 512 into several consecutive global words and clears one.
- `frag_bsr_bclr_move_beq_subi_dbra_rts`: Short code fragment that calls another routine, then clears bit 1 of a fixed memory address, then copies a fixed memory address to d0, then branches if the last result was zero, then subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_bset_bclr_btst_beq_bsr_bra_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 10000 to d6, then loops back while counting down d6, then returns.
- `initialize_disk_dma_channels`: Calls two subroutines, then writes to ADKCON, INTREQ, DSKSYNC, DSKLEN, DMACON, and DSKPTH registers to configure the disk DMA channels, polls INTREQR bit 1 until set, clears the interrupt request, and disables DMA.
- `frag_tst_beq_bclr_rts_bset`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then returns, then sets bit 2 of a fixed memory address, then returns.
- `process_bitplane_scroll_data`: Checks a global word flag and computes the number of rows to process by comparing remaining scroll distance against a limit of 512, then loads a source pointer from chip memory at address a fixed address.
- `frag_cmpi_bne_beq_lea_rts`: Short code fragment that compares the memory at a2 (advancing a2) with 17545, then branches if the last result was not zero, then compares the memory at a2 with 17545, then branches if the last result was zero, then loads the address of the memory at an offset from a2 into a2, then returns, then loads the address of the memory at an offset from a2 into a2, then returns.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `interleave_bit_planes_into_buffer`: Loops a number of times specified by d7, reading two longwords from source addresses offset 60 apart in a2-based memory separated by 512 bytes, masking each with a fixed address, shifting one left by 1, OR-ing them together, and storing the result into the output buffer pointed to by a6; finally stores the buffer pointer and clears a global word.
- `frag_not_bsr_tst_bne_addi_rts_lea_bra`: Short code fragment that inverts a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then adds 1 to a fixed memory address, then returns, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.

### Nucleus (1990)(Microtec)(PD).adf bytes 66048-66560 (code never loaded by a reference run)

- `frag_adda_move_cmp_beq_addq_bra_rts`: Short code fragment that adds a2 to a6, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code, then copies d2 to the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addi_moveq_move_mulu_rts`: Short code fragment that adds 140 to a fixed memory address, then adds 240 to a fixed memory address, then loads 0 into d0, then copies a fixed memory address to d0, then multiplies d0 by 5 (unsigned), then copies d0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
