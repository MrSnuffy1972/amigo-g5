# Game 3920 (high noon (1997)(seasons classic)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03920). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910784 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 329 of 329 named (0 author symbols), 329 of 329 described (198 by rule, 129 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3334 of 3334 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5569 of 5575 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 285066 |
| code | 21478 |
| data | 66478 |
| padding | 1698 |
| unused | 536064 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| High Noon (1997)(Seasons Classic).adf:1 | 3 | 4985 | 234 |
| High Noon (1997)(Seasons Classic).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 788 | 86 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 86 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |

## Cases handled

- 11 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- high noon (1997)(seasons classic)/High Noon (1997)(Seasons Classic).adf:Highnoon.HOF: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### High Noon (1997)(Seasons Classic).adf:1

- `initialize_program_startup`: Finds the current task via exec, waits on its message port if a message is pending, then opens dos.library and stores the library pointer in a global variable.
- `forbid_unload_segment`: Calls an initial routine via a function pointer, saves the current library base, then calls another routine.
- `run_round_match_loop`: Initializes round configuration variables, sets up two entity structures with specific offsets, and enters a main loop that decrements a countdown timer from 200.
- `process_queued_copy_requests`: Checks a global counter byte; if nonzero, decrements it and loops reading four longwords (index, count, source pointer) from a global queue, calling a copy routine for each entry until a negative index terminates the loop.
- `frag_cmpi_beq_rts_subq_bra`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was zero, then returns, then compares a fixed memory address with 65535, then branches if the last result was zero, then returns, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then jumps to another point in the code.
- `initialize_game_state_and_subsystems`: Clears a global byte, calls a function pointer at offset 4 of a table in a0 with d0=4 and d1=0.
- `decrement_countdown_timer`: Decrements a 16-bit global counter by one and returns if it is not yet zero.
- `frag_tst_beq_subq_bne_rts_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then returns, then jumps to another point in the code.
- `initialize_entity_structures`: Checks two mode bytes in globals; for each active mode it loads a structure pointer from a3, sets fields at offsets 4, 127, and 134, conditionally writes values to sub-structure offsets 26 and 28, stores a function pointer at offset 60, copies four longwords from a source table to offset 136 using a loop, and clears the word at offset 92.
- `frag_cmpi_beq_rts`: Short code fragment that compares d0 with 65535, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 65535, then branches if the last result was zero, then returns.
- `process_entity_state_result`: Returns immediately unless d0 equals negative one.
- `frag_tst_bne_movem_lea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_indexed_data_bytes`: Reads a global byte, subtracts 1, shifts the result left by 2 to form an index into a source table, then copies four consecutive bytes from that indexed location to a fixed destination address in global memory.
- `frag_moveq_move_subq_lsl_lea_rts`: Short code fragment that loads 0 into d0, then copies a location in the code to d0, then subtracts 1 from d0, then shifts d0 left by 3, then loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to a fixed memory address (4 times in a row), then returns.
- `load_round_config_and_run_frame`: Loads six 16-bit values from a table indexed by a global round counter (multiplied by 10) into consecutive global variables at offsets 882 through 88C, then calls two subroutines and a function pointer via a jump table.
- `frag_cmpi_bge_rts_clr_beq_addq_bra`: Short code fragment that compares the memory at an offset from a0 with 10000, then branches if the comparison was greater or equal, then returns, then clears the memory at an offset from a0, then compares the memory at an offset from a0 with 9, then branches if the last result was zero, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `check_conditions_and_trigger_event`: Tests several global flags and structure bytes at offsets 126 across multiple structures; if all required conditions are met it saves registers, calls a routine through a function pointer table with arguments 3 and 0, sets a global byte to 255, restores registers, and sets two more global bytes to 255 before returning.
- `update_alternating_countdown_timer`: Decrements a 16-bit counter; when it reaches zero it reloads the counter with 25 decimal and decrements a byte counter.
- `initialize_entity_from_template`: Loads an entity structure address into a3 and a template address into a0, calls an initialization routine to copy defaults, then checks a global mode byte; if equal to 2 it tests another flag and either returns or falls through to initialize a second entity from a different template.
- `initialize_entity_with_defaults`: Writes 8 to offset 4 of the structure in a3, sets byte 127 to 255, clears bytes 115 and 134, copies four longwords from a0 to offset 136 using a loop, stores a function pointer at offset 60, and clears the word at offset 92 before returning.
- `setup_entities_for_game_mode`: Initializes two entity structures from templates via a copy routine, then conditionally sets fields at offsets 0, 1, 34, 26, and 28 based on a global mode value; finally calls a timed routine with argument 100, stores the result plus 150 into a global word, and clears two adjacent bytes.
- `initialize_entity_with_parameters`: Copies four longwords from a0 into the structure in a3 at offset 136 using a loop, clears the word at offset 92, stores a function pointer at offset 60, writes two table addresses to offsets 36 and 44, then sets multiple byte fields: offset 114 and 110 to 1, offset 107 to 7, offset 130 to 129 decimal, and clears bytes at offsets 112, 108, 115, 131, 128, and 134.
- `check_flags_and_decrement_timer`: Tests multiple global flags and structure bytes at offset 134; if conditions pass it checks a byte at offset 109 of two structures, decrements a 16-bit global counter, and when that counter reaches zero sets a flag to 255, writes 153 decimal to a sub-structure field at offset 30, calls another routine with argument 30, adds 40 to the result, and stores it in a global word.
- `check_flags_and_spawn_entity`: Tests several global flag bytes in sequence, returning early if any are set.
- `frag_moveq_movea_movem_move_subq_addi_b`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a3 to a0, then copies several registers to or from memory, then copies 7 to d2, then subtracts 4 from d0, then adds 10 to d1, then jumps to another point in the code, then returns.
- `frag_tst_bne_cmpi_beq_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then compares d0 with 1, then branches if the last result was zero, then returns.
- `frag_st_clr_rts`: Short code fragment that sets the memory at an offset from a3 to all ones, then clears the memory at an offset from a3, then returns.
- `frag_st_move_clr_movea_rts`: Short code fragment that sets the memory at an offset from a3 to all ones, then copies 7 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then copies the memory at an offset from a3 to a0, then copies 152 to the memory at an offset from a0, then sets the memory at an offset from a3 to all ones, then returns.
- `frag_cmpi_beq_rts_3`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a3 with 64, then branches if the last result was not zero, then copies 4 to the memory at an offset from a3, then jumps to another point in the code.
- `initialize_entity_type_a_fields`: Checks if the byte at offset 128 of the structure in a3 equals 'A' (65).
- `frag_tst_bne_rts_movea_addi`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies a location in the code to a3, then copies the memory at an offset from a3 to a0, then adds 43 to the memory at an offset from a0, then returns.
- `frag_tst_bne_rts_movea_subi`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies a location in the code to a3, then copies the memory at an offset from a3 to a0, then subtracts 43 from the memory at an offset from a0, then returns.
- `initialize_inactive_entity_slot`: Checks a global counter against 4, then loops over 12 entity slots of stride 43 bytes looking for one whose byte at offset 126 is zero.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.w) and then falls through into the code that follows, with no return of its own.
- `frag_ori_btst`: Short code fragment that merges 0 into d0, then merges 44 into d1, then merges 0 into the memory at a0 (advancing a0), then tests bit d0 of the memory at an offset from a4, then merges 21 into d0, then merges 65535 into the memory at a2.
- `handle_entity_event_dispatch`: Dispatches on a word parameter in d0 to handle entity events for the entity pointed to by a3.
- `check_state_and_decrement_timer`: Checks a global state byte against values 5 and 2, inspects two pointer-referenced structures at offset 34 for active flags, and if conditions are met decrements a 16-bit timer counter; when the timer reaches zero it loads a value from a nearby global word, calls another routine with it, and stores the returned result back into the timer.
- `select_and_spawn_projectile`: Checks that a global active flag is set, a game-state byte equals 4, a selection word is not -1, and two structure fields at offset 34 are both zero; if a cooldown counter is nonzero it decrements it and returns.
- `decrement_timer_and_copy_sprite_data`: Checks a global byte for value 4, then iterates over three four-byte entries in a table starting from a PC-relative address; for each entry whose byte at offset 2 is positive, it decrements that byte, reads the index from offset 1, and calls another routine to copy sprite data across four interleaved planes.
- `advance_display_frame_index`: Checks that a global state byte equals 4, then iterates over three four-byte table entries; for each entry whose signed byte at offset 2 is negative, it increments that byte, reads the frame index from offset 1, and calls a routine to copy word data to a display buffer.
- `decrement_countdown_timers_in_table`: Returns immediately unless a global state byte equals 4.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 12 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_cmpi_bcs_rts_lea_moveq_movea_bsr_d`: Short code fragment that compares a fixed memory address with 5, then branches if the carry flag is set, then returns, then loads the address of a location in the code into a4, then loads 12 into d4, then copies a4 to a3, then calls another routine, then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d4, then returns.
- `frag_lea_moveq_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then loads 12 into d7, then calls another routine, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d7, then returns.
- `frag_lea_moveq_movea_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a4, then loads 12 into d7, then copies a4 to a3, then calls another routine, then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a3, then loads 12 into d7, then calls another routine, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d7, then returns.
- `frag_lea_moveq_bsr_dbra_rts_3`: Short code fragment that loads the address of a location in the code into a3, then loads 12 into d7, then calls another routine, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d7, then returns.
- `manage_entity_activation_and_cleanup`: Scans up to three entity slots for an inactive one and activates it by clearing its state byte, setting a flag, and calling initialization; otherwise decrements a global countdown, sets a type byte to 2, clears several fields, and performs conditional cleanup on linked entities based on type codes at offset 130.
- `reset_entity_structure_fields`: Clears or sets numerous byte and word fields across a large structure in a3, including offsets 64 through 130.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of the memory at an offset from a3 into a1, then loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_beq_moveq_bsr_lsl_jmp`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was zero, then loads 4 into d0, then calls another routine, then shifts d0 left by 2, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `validate_and_configure_fragment`: Checks that a global state variable is at least 3 and, unless it equals 5 or a separate flag is already set, that another counter exceeds 11; otherwise returns negative.
- `frag_move_clr_lea_rts`: Short code fragment that copies 132 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then copies a location in the code to the memory at an offset from a3, then clears the memory at an offset from a3, then copies a3 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `initialize_fragment_state`: Initializes fragment state by setting a global counter, assigning a routine pointer at offset 60 of the structure in a3, and copying data from a table to offset 136.
- `spawn_entity_with_state_checks`: Performs multiple guard checks against global state bytes and returns -1 if conditions fail.
- `load_coordinates_from_indexed_table`: Selects an index of 8 or queries another routine for a value, shifts it left by 2, then uses that offset to index into one of two PC-relative tables chosen by a global state byte.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (bchg.b, ori.w, ori.l) and then falls through into the code that follows, with no return of its own.
- `frag_ori_bchg`: Short code fragment that merges 90 into d0, then merges 150 into d0, then merges 170 into d0, then flips bit d0 of the memory just below a0 (moving a0 down), then merges 352 into the memory at a2 (advancing a2), then merges an address into the memory at a6, then merges an address into an indexed entry from a4.
- `process_entity_state_flags`: Checks multiple state bytes at offsets 133, 126, 120, 109, and 127 of the structure in a3, decrementing a counter or clearing flags as early exits.
- `compare_positions_set_direction`: Compares two 16-bit position pairs at offset 26 of the structures pointed to by a3 and a selected pointer, building a 16-bit direction code from the relative ordering of each axis.
- `check_entity_visibility_bounds`: Reads a global x,y pair from offset 26 of a pointer target, then iterates over 12 entries spaced 172 bytes apart in a structure array.
- `dispatch_entity_action_handlers`: Iterates over 10 entries of a 12-byte structure starting at a global table, checking a flag at offset 9.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `process_object_event_by_type`: Dispatches on a type byte at offset 130 of the structure in a3, handling values 64, 65, 130 and 132 by setting a flag byte at offset 126, clearing a byte at offset 9 of the object in a0, updating position fields at offsets 76 and 78 of two global tables via a helper call, decrementing a countdown variable, or clearing fields through a pointer stored at offset 68.
- `dispatch_timed_table_entries`: Decrements a global timer byte; when it reaches zero, resets the timer to 3, calls a setup routine, then loops over ten 12-byte table entries checking an active flag at offset 9 and dispatching through a jump table indexed by the byte at offset 10.
- `frag_jmp_11`: Short code fragment that jumps to another point in the code.
- `frag_jmp_12`: Short code fragment that jumps to another point in the code.
- `frag_jmp_13`: Short code fragment that jumps to another point in the code.
- `frag_jmp_14`: Short code fragment that jumps to another point in the code.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code.
- `frag_jmp_16`: Short code fragment that jumps to another point in the code.
- `frag_jmp_17`: Short code fragment that jumps to another point in the code.
- `frag_jmp_18`: Short code fragment that jumps to another point in the code.
- `frag_jmp_19`: Short code fragment that jumps to another point in the code.
- `validate_coordinate_range_pairs`: Contains a series of independent comparison blocks that test two 16-bit values at offsets 0 and 2 of the structure in a0 against constants 4, 44, 88, and 196.
- `apply_positional_offsets_to_entries`: Loops 10 times over a table of 12-byte entries starting at a global address.
- `frag_lea_moveq_tst_beq_bsr_adda_dbra_rt`: Short code fragment that loads the address of a location in the code into a0, then loads 9 into d2, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then adds 12 to a0, then loops back while counting down d2, then returns.
- `frag_lea_moveq_tst_beq_bsr_adda_dbra_rt_2`: Short code fragment that loads the address of a location in the code into a0, then loads 9 into d2, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then adds 12 to a0, then loops back while counting down d2, then returns.
- `frag_movem_bra`: Short code fragment that copies several registers to or from memory, then jumps to another point in the code.
- `toggle_sprite_plane_bytes`: Clears byte at offset 8 of the structure in a0, copies the x and y words from offsets 0 and 2 into offsets 4 and 6, then computes an index as y times 48 plus x.
- `frag_cmpi_beq_move_bra`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was zero, then copies 23340 to a fixed memory address, then copies 28300 to a fixed memory address, then jumps to another point in the code, then copies 29300 to a fixed memory address, then copies 30484 to a fixed memory address, then jumps to another point in the code.
- `initialize_sprite_display_data`: Sets two global pointers, calls a setup routine twice with different pointer pairs, then registers multiple sprite definitions by passing source addresses and coordinate parameters to a helper.
- `frag_moveq_lea_bra`: Short code fragment that loads 26 into d0, then loads 15 into d1, then loads 0 into d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `copy_sprite_data_with_encoding`: Loops ten times over 12-byte source entries, calling a copy routine for each, then encodes a value from offset 10 using a lookup table and copies an additional block of data with the encoded result added to the destination offset; increments a secondary counter each iteration.
- `initialize_sprite_display`: Calls subroutines to set pointers, then loads sprite data from two structures by calling a copy routine with type 1 and type 2, storing results in global variables.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine (4 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `process_input_command_byte`: Calls another routine, then reads a command byte from a global variable and dispatches on it: value 68 triggers a reset path that writes bytes 36 and 37 into a buffer at a global index, value 65 decrements the index and writes two marker bytes, otherwise it looks up the byte in a table and stores the result into the buffer if non-negative, incrementing the index and writing a separator byte when the index is below 9.
- `shift_and_insert_data_block`: Takes an index in d0 and shifts a table of 12-byte records downward by repeatedly copying 11 bytes from each record to the next one, looping (9 minus d0) times.
- `frag_moveq_lea_cmp_bhi_addq_cmpi_bne_rt`: Short code fragment that loads 0 into d0, then loads the address of a location in the code into a0, then compares d1 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then adds 1 to d0, then loads the address of the memory at an offset from a0 into a0, then compares d0 with 10, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `frag_movea_moveq_move_addi_bra`: Short code fragment that copies a location in the code to a0, then loads 15 into d0, then copies a location in the code to d1, then adds 14 to d1, then loads 9 into d2, then jumps to another point in the code.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 9 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_display_data_in_grid`: Loads a source pointer from a global variable, then loops over 40 columns and 25 rows in nested iteration, reading a byte from the source each iteration and calling another routine to copy bytes or words to the display at a computed destination address.
- `copy_bytes_or_words_to_display`: Computes a destination address from two index registers using a stride calculation, then either copies eight bytes per slot across four interleaved rows of 48-byte spacing, or copies eleven words per slot across four rows depending on which code path is reached; advances the destination by 9600 bytes between rows.
- `copy_word_data_to_display_buffer`: Reads an index from d0, uses it to select a byte offset from a local table, and adds it to a base address loaded from a global pointer plus 4032.
- `update_state_flags_from_mode`: Checks a global mode byte against 5 and a word at offset 28 of the entity pointed to by a3.
- `find_matching_zone_index`: Reads x and y from offsets 26 and 28 of the entity in a3, adds 22 to y and 24 to x, then loops through a table of 6-byte entries checking whether the adjusted coordinates fall within each entry's bounds (y at offset 0, x at offset 2, upper bound at offsets 4).
- `select_coordinates_by_index`: Reads a 16-bit value from offset 82 of the structure in a3 and branches on it.
- `check_position_bounds_flags`: Reads a word from offset 26 of the structure pointed to by a3 and adds 24 to it, then compares both values against words at offsets 84 and 86 of the a3 structure, setting flag bytes at offsets 118 and 119 accordingly.
- `frag_tst_bne_moveq_lea_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 9 into d0, then loads 80 into d1, then loads 24 into d2, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `allocate_and_configure_bitmap_resources`: Sets up parameters (width 9, height 80, depth 24) and calls an allocation routine with a template address, then calls two more subroutines; finally loads a second template address with parameters width 7, height 0, depth 22 and tail-calls into another allocation path.
- `initialize_fragment_bitmaps_twice`: Loads constants d0=5, d1=78, d2=26 and a data-table pointer into a0, then calls two subroutines in sequence.
- `allocate_bitmaps_and_tail_call`: Loads d0=9, d1=80, d2=24 with a data-table pointer in a0, then calls two subroutines twice each.
- `advance_state_machine_step`: Checks three guard bytes at offsets 126, 115, and 0 of the structure in a3, returning early if any is nonzero.
- `frag_jmp_20`: Short code fragment that jumps to another point in the code.
- `frag_jmp_21`: Short code fragment that jumps to another point in the code.
- `frag_jmp_22`: Short code fragment that jumps to another point in the code.
- `frag_jmp_23`: Short code fragment that jumps to another point in the code.
- `frag_jmp_24`: Short code fragment that jumps to another point in the code.
- `frag_jmp_25`: Short code fragment that jumps to another point in the code.
- `frag_jmp_26`: Short code fragment that jumps to another point in the code.
- `frag_jmp_27`: Short code fragment that jumps to another point in the code.
- `apply_directional_movement_offset`: A multi-case routine that tests flag bytes at offsets 116, 117, 118, and 119 of the a3 structure to select one of nine movement directions.
- `process_event_and_update_state`: Tests a global flag byte; if nonzero it calls a handler that returns a code in d1.
- `process_event_queue_entry`: Decrements a countdown byte at offset 114 of the a3 structure, returning if nonzero.
- `dispatch_script_state_machine`: Checks guard flags at offsets 0, 132, 129, 122, and 126 of the structure in a3 to select a script action branch; when none match it reads a state index from offset 107, compares it with a target at offset 108, sets a countdown byte at offset 114 to 1 if they differ, then jumps through a local jump table indexed by the state value.
- `frag_jmp_28`: Short code fragment that jumps to another point in the code.
- `frag_jmp_29`: Short code fragment that jumps to another point in the code.
- `frag_jmp_30`: Short code fragment that jumps to another point in the code.
- `frag_jmp_31`: Short code fragment that jumps to another point in the code.
- `frag_jmp_32`: Short code fragment that jumps to another point in the code.
- `frag_jmp_33`: Short code fragment that jumps to another point in the code.
- `frag_jmp_34`: Short code fragment that jumps to another point in the code.
- `frag_jmp_35`: Short code fragment that jumps to another point in the code.
- `dispatch_script_opcode`: Dispatches via jump table at the start, then decrements a countdown at offset 114 of the structure in a3; if nonzero it reads a word from a data table indexed by offset 112 and branches on sentinel values to either store the word at offset 30 of the output buffer, add it to offset 28, or reset the index.
- `copy_word_and_store_flags`: Reads a word from the address in a0 with post-increment, stores the low byte at offset 71 of the structure in a3, sets byte at offset 72 to 1, saves the updated a0 pointer at offset 8, and clears byte at offset 70.
- `allocate_sprite_bitmap_buffers`: Computes a pointer into a lookup table indexed by two input parameters, then calls a system library function (offset -228) twice to allocate memory buffers.
- `allocate_bitmap_planes`: Computes a base address from a chip-memory table using two input indices, then calls into a graphics library via a global pointer to allocate memory with dimensions 40 by 1680 pixels and four planes, storing the returned handle at offset 68 of the structure in a5.
- `allocate_fragment_bitmaps`: Computes an offset into a global table by multiplying a value by 48 and adding a doubled index, then calls a library function at offset -228 from a loaded base pointer with size 1008 (1008) and tag 44 to allocate memory, storing the returned pointer at offset 100 of the structure in a5.
- `allocate_and_store_bitmap_buffer`: Computes a pixel buffer address from a base table indexed by d1 and an offset in d0, then calls the graphics library twice via a jump table pointer to allocate memory (first call with dimensions 36 wide and 2512 tall, second call likely freeing or querying).
- `allocate_and_store_sprite_data`: Computes a pointer into a global table indexed by a parameter, then calls through a graphics library base to allocate memory and stores the returned pointer at offset 100 of the structure in a5.
- `allocate_sprite_frame_pointers`: Computes a packed color value from a constant, looks up a sprite entry in a table indexed by d0 and a count from offset 32 of the structure in a3, then calls into a library through a global pointer to allocate memory.
- `allocate_bitplane_and_fill_pointers`: Computes a bitplane address from a base table and an index in d0, calls the graphics library twice to allocate chip memory for a 40-column by 268-row planar image, then loops three times storing the source pointer at offset 80 of the structure in a5, the destination pointer at offset 84, a packed color value at offset 64, and a word constant at offset 88, advancing both pointers each iteration.
- `allocate_bitplane_and_store_pointers`: Similar to R1 but swaps the roles of registers a0 and a1 when storing into offsets 80 and 84 of the structure in a5; it allocates graphics memory via two library calls, stores the returned handle at offset 100, then loops three times writing source and destination pointers along with a packed color value and a word constant, advancing pointers by fixed increments each iteration.
- `setup_sprite_display_resources`: Checks a flag byte at offset 0 of the object pointed to by a3; if zero or if a type field at offset 28 is not equal to 82, it clears a status byte at offset 34 and returns.
- `frag_btst_bne_beq_rts`: Short code fragment that tests bit 0 of the memory at an offset from a5, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then returns.
- `copy_word_table_with_stride`: Copies ten consecutive 16-bit words from a source table pointed to by a global pointer into a destination buffer in chip memory starting at a fixed address, advancing the destination by 4 bytes after each word so that each word occupies every other slot in a zero-filled array.
- `frag_not_move_rts`: Short code fragment that inverts a fixed memory address, then copies a location in the code to d7, then copies a location in the code to a fixed memory address, then copies d7 to a fixed memory address, then copies a location in the code to d7, then copies a location in the code to a fixed memory address, then copies d7 to a fixed memory address, then returns.
- `build_address_lookup_tables`: Reads two global base addresses and builds two lookup tables of four entries each; for each table it stores the high and low words of the address, then adds 9600 to advance to the next entry, looping four times per table.
- `dispatch_state_handler_indirectly`: Checks a byte at offset 0 of the object pointed to by a3; if nonzero it returns immediately.
- `frag_jmp_36`: Short code fragment that jumps to another point in the code.
- `frag_jmp_37`: Short code fragment that jumps to another point in the code.
- `frag_jmp_38`: Short code fragment that jumps to another point in the code.
- `frag_jmp_39`: Short code fragment that jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `read_cia_pra_joystick_state`: Tests a global flag; if set, it clears a byte at offset 106 of the structure in a3 and reads bit 7 of the CIA Parallel Register A at address a fixed address to set a boolean at offset 109.
- `read_cia_pra_fire_button_state`: Nearly identical to R7 but reads from offset 10 of the structure in a5 instead of offset 12, and tests bit 6 of the CIA Parallel Register A at a fixed address instead of bit 7 at a fixed address; it builds the same index from bits 8 and 9, looks up a byte into offset 106 of a3, and stores the complement of that different CIA bit as a boolean at offset 109.
- `copy_data_block_to_entity`: Compares d0 against -1 and 1, returning early if not equal to 1; otherwise copies seven longwords from a fixed code table into the entity structure at offset 12 of a3 using a dbra loop, then sets byte 127 of the entity to nonzero.
- `activate_entity_with_slot_search`: Compares d0 against -1 and 1, returning early if not equal to 1; otherwise calls another routine to find a free slot, and if the result is non-negative sets byte 127 of the entity, stores cross-references between the two entities at offsets 68 and 64, then copies words from offsets 26 and 28 of the source into a2.
- `frag_cmpi_beq_rts_4`: Short code fragment that compares d0 with 65535, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then returns.
- `initialize_fragment_state_2`: Called by frag_cmpi_beq_rts_4, 1 unnamed routines.
- `frag_cmpi_beq_rts_5`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then returns.
- `process_fragment_state_dispatch`: Clears a 16-bit field at offset 92 of the structure in a3, then dispatches on a type byte at offset 130 (values 3, 6, 84, or 83) to different handler blocks.
- `frag_bsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `init_sprite_pool_entries`: Loops 12 times, initializing each entry in a table by setting three pointers spaced 528 bytes apart from a global base address, storing a stride of 336, clearing several fields, setting two bytes to -1, and writing the value 22 at offset 32.
- `frag_moveq_lea_st_dbra_rts`: Short code fragment that loads 10 into d0, then loads the address of a location in the code into a2, then sets the memory at an offset from a0 to all ones (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_moveq_lea_clr_adda_dbra_rts`: Short code fragment that loads 9 into d0, then loads the address of a location in the code into a0, then clears the memory at an offset from a0, then adds 12 to a0, then loops back while counting down d0, then returns.
- `initialize_two_control_structures`: Loads the address of two control structures via PC-relative lea.
- `initialize_player_control_structure`: Stores four code pointers into offsets 44 through 56 of the structure in a3, clears a long at offset 60 and two words at offsets 80 and 82, sets several byte fields to small constants (1, 2, 4, or 22), clears approximately twenty status bytes across offsets 106 through 133, then copies seven long values from a global table into consecutive slots starting at offset 12 of the structure.
- `init_struct_array_entries`: Loops four times over consecutive structures of 172 bytes each, setting default values at fixed offsets including type 8, pointer references, flags, and copying seven longs from a template table into the structure starting at offset 12.
- `initialize_entity_structures_2`: Loops twice over two entity structures at base plus 172-byte stride, copying template data from a table into each structure at offset 136, storing a handler pointer and various default field values, then copies seven longwords from another table into the structure at offset 12.
- `frag_tst_bmi_rts`: Short code fragment that tests d0, then branches if the last result was negative, then returns.
- `frag_clr_movea_move_rts`: Short code fragment that clears the memory at an offset from a3 (2 times in a row), then copies the memory at an offset from a3 to a0, then copies 2 to the memory at an offset from a0, then returns.
- `initialize_single_entity_structure_fields`: Sets up one entity structure at a global address by writing 8 to offset 4, storing a data pointer at offset 48, setting byte -1 at offsets 127 and 108, writing value 4 to offset 130, word 2 to offset 100, word 1 to offset 102, bytes 1 to offsets 110, 111, and 114, byte 8 to offset 107, then copying seven longwords from a source table into offset 12.
- `configure_entity_with_sprite_pointers`: Sets up one entity structure at a global address by writing 12 to offset 4, setting bytes -1 at offsets 115, 127, 128, and 132, writing value 5 to offset 130, bytes 1 to offsets 110, 111, and 114, then loading the pointer stored at offset 0 of that structure and writing two absolute addresses into its offsets 2 and 6, setting byte -1 at its offset 35, and word 42 at its offset 32.
- `configure_entity_with_alternate_pointers`: Sets up one entity structure at a global address by writing 8 to offset 4, setting bytes -1 at offsets 115, 127, 128, and 133, writing value 6 to offset 130, bytes 1 to offsets 110, 111, and 114, clearing bytes at offsets 107 and 108, then loading the pointer at offset 0 and writing two absolute addresses into its offsets 2 and 6, setting byte -1 at its offset 35, and word 42 at its offset 32.
- `sort_entities_by_combined_position`: Clears a table of 12 longword pointers, then iterates over 12 entity records advancing through memory in steps of 36 bytes; for each record it reads two words at offsets 28 and 32, sums them, and compares against the running maximum; when a larger sum is found the count increments, and if the count reaches 13 the table is shifted upward by one slot before inserting the current pointer at the counted position.
- `allocate_bitmaps_for_inactive_entries`: Clears a global counter byte, sets d4=12 as a loop counter, then iterates over 13 entries by walking backward through a pointer table.
- `allocate_bitmaps_for_uninitialized`: Sets up a pointer to a table and d4=12 as a loop counter.
- `allocate_bitmaps_and_update_counters`: Similar to the previous routine but checks both byte at offset 1 (skip if nonzero) and sign of byte at offset 0 (skip if negative) before processing.
- `init_graphics_and_dos`: Finds the current task, raises its priority to 127, accesses chip memory at a fixed address, calls four helper routines via a jump table to set up graphics resources and store pointers in global variables, then opens dos.library and stores the handle.
- `frag_bsr_movea_jsr_lea_rts`: Short code fragment that calls another routine, then copies a location in the code to a6, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then returns.
- `frag_move_lea_jsr_rts`: Short code fragment that copies 15444 to d0, then loads the address of a location in the code into a4, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_lea_jsr_rts_2`: Short code fragment that copies a location in the code to d0, then copies 15444 to d1, then loads the address of a location in the code into a4, then calls another routine, then returns.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies 156 to d0, then copies a0 to the memory at a1 (advancing a1), then adds 660 to a0, then loops back while counting down d0, then returns.
- `frag_movea_lea_jsr_move_add_movem`: Short code fragment that copies a location in the code to a6, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then copies a location in the code to d0, then copies a location in the code to d1, then adds d0 to d1, then copies several registers to or from memory.
- `update_running_scaled_value`: Updates a stored running value by doubling it and adding carry terms derived from a fixed constant, stores the result back and returns it.
- `call_routine_if_nonzero_arg`: Calls one routine only when the 16-bit argument in D0 is non-zero, and otherwise returns without action.
- `frag_lsl_mulu_add_movea_adda_bsr`: Short code fragment that shifts d1 left by 3, then multiplies d1 by 48 (unsigned), then adds d0 to d1, then copies a location in the code to a1, then adds d1 to a1, then calls another routine, then copies a location in the code to a1, then adds d1 to a1.
- `copy_sprite_rows_from_source_buffer`: Loops d2 times; each iteration reads a byte from the buffer pointed to by a0, and if it is non-negative multiplies it by 8 to index into a table, then copies eight bytes from that table entry into eight positions in the output buffer at a1 spaced 48 bytes apart (offsets 0, 48, 96, 144, 192, 240, 288, and 336); if the byte is negative it skips the copy; advances a1 by 1 each iteration.
- `copy_sprite_frames_to_buffer`: Computes an offset into a global buffer from two index registers, then loops over a count in d2, reading a byte from the source list in a0 and copying eight bytes at stride 48 from a sprite data table into consecutive slots of the buffer.
- `copy_sprite_rows_to_fixed_buffer`: Loops 40 times reading a byte from a source pointer in a0; if non-negative it multiplies by 8 to index into a table and copies eight bytes into eight positions spaced 48 bytes apart starting at an address derived from a global variable plus the loop counter; advances the source pointer each iteration and decrements the counter until done.
- `frag_moveq_cmpi_bne_lea_bra`: Short code fragment that loads 4 into d0, then loads 0 into d1, then compares a fixed memory address with 2, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code, then loads the address of a location in the code into a0, then loads 39 into d2, then jumps to another point in the code.
- `initialize_sprite_data_from_structures`: Saves registers d0-d4 and a0-a3 on the stack, then reads a word from offset 76 of the first control structure into d0, sets d1=5, loads a table address, and calls a subroutine.
- `conditionally_load_sprite_table_entry`: Compares a global byte at an absolute address against 1; if not equal it returns immediately.
- `initialize_display_with_mode_check`: Saves registers, loads a word from a global variable into d0 and calls an initialization routine with d1=4 and a local data pointer.
- `configure_entities_by_mode`: Checks a global mode byte and branches accordingly.
- `push_registers_onto_stack`: Pops four longwords from a4 and three from a5, pushing five of them onto the stack pointed to by a2 while loading two into d2 as temporary values.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_st_sub_ror_btst_bne_rts_clr`: Short code fragment that copies a fixed memory address to d0, then sets d1 to all ones, then subtracts d0 from d1, then rotates d1 right by 1, then tests bit 7 of d1, then branches if the last result was not zero, then copies d1 to a fixed memory address, then returns, then clears a fixed memory address, then returns.
- `frag_move_st_sub_ror_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then sets d1 to all ones, then subtracts d0 from d1, then rotates d1 right by 1, then tests bit 7 of d1, then branches if the last result was zero, then returns.
- `encode_value_into_byte_table`: Computes an index from d1 using a PC-relative offset table, then repeatedly subtracts table entries from d0 counting how many times it can before going negative, storing the count as a byte into the buffer at a0 and advancing through the table until a zero entry is reached.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `call_add_int_server`: Library stub: loads its arguments and the exec library base, calls AddIntServer and returns its result to the caller.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `frag_movem_lea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `open_read_file_data`: Opens the file Highnoon.HOF via the DOS library using a filename from a global pointer, reads up to 120 bytes into a buffer at a PC-relative address, and closes the file; if the open fails or the read size is not 120, it falls through to copy 30 longwords from a source table into the destination buffer.
- `open_write_file_data`: Opens the file Highnoon.HOF via the DOS library in write mode (access key 1006), writes 120 bytes from a global buffer to the file, then closes it and returns zero.
- `frag_jmp_40`: Short code fragment that jumps to another point in the code.
- `frag_jmp_41`: Short code fragment that jumps to another point in the code.
- `frag_jmp_42`: Short code fragment that jumps to another point in the code.
- `frag_jmp_43`: Short code fragment that jumps to another point in the code.
- `frag_jmp_44`: Short code fragment that jumps to another point in the code.
- `frag_jmp_45`: Short code fragment that jumps to another point in the code.
- `frag_jmp_46`: Short code fragment that jumps to another point in the code.
- `frag_jmp_47`: Short code fragment that jumps to another point in the code.
- `frag_jmp_48`: Short code fragment that jumps to another point in the code.
- `open_graphics_and_intuition_libraries`: Saves address registers, sets up a structure with parameters including a tag list value of a fixed address, then opens graphics.library via the exec OpenLibrary call.
- `close_libraries_and_reset_hardware`: Contains three sub-fragments: the first closes two libraries through exec.CloseLibrary if their handles in a table are nonzero; the second calls library functions at offsets -222 and -270 twice on a library handle; the third writes a value from the table to custom chip register offset 128 (COP1LCH) and zeroes registers at offsets 136 and 138.
- `initialize_coprocessor_and_fill_tables`: Contains multiple sub-fragments: one calls library functions to set up the coprocessor by writing to COP1LCH; another fills a table of 8-byte entries by storing a pointer at offsets 2 and 6 in a loop controlled by d1; a third fills 8 entries with a fixed value in the same pattern; the last allocates memory via exec, stores a word result into a global variable.
- `free_memory_and_load_program`: Contains two sub-fragments: the first frees a memory block using exec.FreeMem with a pointer in d0 and size in d1; the second loads a program segment by calling library functions at offsets -510, -708, and -378, setting up a load descriptor at offset 22 of a global structure with flags a fixed address and a count of 1, then triggers execution via offset -390.
- `unload_program_segment`: Checks if a pointer at offset 18 of a global table is nonzero; if so, it restores a saved value from offset 38 into offset 26, calls a library function at offset -708 to unload the segment, then calls functions at offsets -378 and -516 on another library handle to release resources.
- `frag_jmp_49`: Short code fragment that jumps to another point in the code.
- `frag_jmp_50`: Short code fragment that jumps to another point in the code.
- `frag_jmp_51`: Short code fragment that jumps to another point in the code.
- `frag_jmp_52`: Short code fragment that jumps to another point in the code.
- `dispatch_entity_subcommand`: Jumps through a table to handle entity subcommands including loading sprite data from a level table, spawning units with sound effects via CIAA_PRA and DMACON, setting up unit pointers in a slot array at stride 70, and processing movement or action opcodes from byte streams.
- `frag_jmp_53`: Short code fragment that jumps to another point in the code.
- `frag_jmp_54`: Short code fragment that jumps to another point in the code.
- `frag_jmp_55`: Short code fragment that jumps to another point in the code.
- `frag_jmp_56`: Short code fragment that jumps to another point in the code.
- `dispatch_entity_command_handler`: A jump-table dispatcher that handles multiple commands via byte stores to offsets 51, 69, and 55 of a structure in a0.
- `frag_jmp_57`: Short code fragment that jumps to another point in the code.
- `initialize_entity_from_command_data`: Processes an entity command structure in a0: reads a byte from offset 53 to compute a lookup-table value stored at offsets 30 and 40, multiplies offset 55 by a stride from a5 to set offset 48, initializes fields at offsets 58 through 66, then iterates through command sub-entries decrementing counters and reading indexed data; it also writes to the DMACON register with bit 15 set to enable DMA channels.

### High Noon (1997)(Seasons Classic).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_rts_6`: Short code fragment that compares a fixed memory address with 65535, then branches if the last result was zero, then returns.
- `frag_subq_beq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_move_bra_2`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was zero, then copies 12 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 192 to a fixed memory address, then copies 17698 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_cmpi_beq_rts_7`: Short code fragment that compares d0 with 65535, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_rts_8`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 65535, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_rts_9`: Short code fragment that compares d0 with 65535, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_move_clr_st_rts`: Short code fragment that compares the memory at an offset from a3 with 64, then branches if the last result was not zero, then copies 4 to the memory at an offset from a3, then clears the memory at an offset from a3, then sets a fixed memory address to all ones, then returns.
- `frag_move_clr_st_rts`: Short code fragment that copies 0 to the memory at an offset from a3, then clears the memory at an offset from a3, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_move_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 3 to a fixed memory address, then copies 1280 to d0, then loads 0 into d2, then jumps to another point in the code.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_movem_lea_jsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_bytes_from_indexed_table`: Reads a byte counter from a global variable, decrements it by 1, uses it as an index shifted left by 2 into a PC-relative table, then copies four bytes from the computed table entry to a fixed destination address.
- `frag_moveq_move_subq_lsl_lea_rts_2`: Short code fragment that loads 0 into d0, then copies a location in the code to d0, then subtracts 1 from d0, then shifts d0 left by 3, then loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to a fixed memory address (4 times in a row), then returns.
- `check_flags_and_call_handler`: Clears a global byte, then tests several condition flags at different addresses; if all conditions pass (two are zero and two are nonzero in a specific pattern), it calls a function pointer from the exec library at offset 4 with arguments 3 and 0, then sets three global bytes to 255.
- `frag_move_rts_2`: Short code fragment that copies 192 to a fixed memory address, then returns.
- `frag_roxl_rts`: Short code fragment that rotates d2 left through the extend flag by 2, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 17678 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_bsr_cmpi_beq_rts`: Short code fragment that loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then calls another routine, then compares a fixed memory address with 2, then branches if the last result was zero, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `initialize_object_state_fields`: Stores the value 8 at offset 4 of the structure in a3, sets bytes at offsets 127 and 115 and 134, then copies five longwords from the source buffer in a0 into the destination starting at offset 136 of that structure.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_subq_beq_rts_2`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `check_flags_and_spawn_entry`: Tests several global flag bytes and branches accordingly; when conditions are met it sets flag bytes to all-ones, calls another routine, then checks a global value against 2.
- `frag_moveq_movea_movem_move_subq_addi_b_2`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a3 to a0, then copies several registers to or from memory, then copies 7 to d2, then subtracts 4 from d0, then adds 10 to d1, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_cmpi_beq_rts_2`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then compares d0 with 1, then branches if the last result was zero, then returns.
- `frag_st_clr_rts_2`: Short code fragment that sets the memory at an offset from a3 to all ones, then clears the memory at an offset from a3, then returns.
- `frag_st_move_clr_movea_rts_2`: Short code fragment that sets the memory at an offset from a3 to all ones, then copies 7 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then copies the memory at an offset from a3 to a0, then copies 152 to the memory at an offset from a0, then sets the memory at an offset from a3 to all ones, then returns.
- `frag_cmpi_beq_rts_10`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares the memory at an offset from a3 with 64, then branches if the last result was not zero, then copies 4 to the memory at an offset from a3, then jumps to another point in the code.
- `reset_state_on_type_match`: Compares the byte at offset 130 of the structure in a3 with the value 65; if equal it zeroes the longword at offset 4, sets the byte at offset 115 to all-ones, clears bytes at offsets 127 and 107, stores 8 at offset 108, clears the word at offset 92, loads a pointer from offset 0 of the structure into a0, writes 9 as a word at offset 30 of that pointed-to object, and sets the byte at offset 134 to all-ones.
- `frag_tst_bne_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movea_addi_rts`: Short code fragment that copies a location in the code to a3, then copies the memory at an offset from a3 to a0, then adds 43 to the memory at an offset from a0, then returns.
- `frag_tst_bne_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movea_subi_rts`: Short code fragment that copies a location in the code to a3, then copies the memory at an offset from a3 to a0, then subtracts 43 from the memory at an offset from a0, then returns.
- `frag_cmpi_ble_rts`: Short code fragment that compares a fixed memory address with 4, then branches if the comparison was less or equal, then returns.
- `frag_lea_movea_tst_bmi_rts`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a0, then tests the memory at an offset from a0, then branches if the last result was negative, then returns.
- `frag_lea_moveq_tst_bne_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then loads 12 into d0, then tests the memory at an offset from a3, then branches if the last result was not zero, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d0, then returns.
- `initialize_sub_structure_fields`: Loads a pointer from offset 0 of the structure in a3, stores a code address into offset 26 of that sub-structure, then stores a3 at offset 72 of a global location.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.w) and then falls through into the code that follows, with no return of its own.
- `frag_ori_btst_2`: Short code fragment that merges 0 into d0, then merges 44 into d1, then merges 0 into the memory at a0 (advancing a0), then tests bit d0 of the memory at an offset from a4, then merges 21 into d0, then merges 65535 into the memory at a2.
- `frag_cmpi_beq_rts_11`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 65535, then branches if the last result was zero, then returns.
- `frag_movea_st_rts`: Short code fragment that copies the memory at an offset from a3 to a0, then sets the memory at an offset from a0 to all ones, then returns.
- `reset_state_and_check_status`: Writes byte value 2 through the pointer at offset 0 of the structure in a3, then loads the pointer from offset 48 into a3 and clears offset 48.
- `decrement_timers_and_signal_completion`: Processes two structures: for each it checks a 16-bit countdown at offset 98, clears a global flag if the countdown is nonzero, decrements the countdown when a byte at offset 126 is set, and on reaching zero sets a global flag to all-ones and writes 2 into a byte through a pointer.
- `frag_cmpi_bne_st_rts`: Short code fragment that compares a fixed memory address with 65535, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_lea_moveq_clr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads 12 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `clear_state_and_decrement_counter`: Decrements a global byte by 1, writes 2 through the pointer at offset 0 of the structure in a3, then clears bytes at offsets 129, 106, 125, 126, and 115.
- `frag_cmpi_bne_subq_rts`: Short code fragment that compares the memory at an offset from a3 with 130, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_cmpi_bne_clr_rts`: Short code fragment that compares the memory at an offset from a3 with 131, then branches if the last result was not zero, then clears the memory at an offset from a3, then clears a fixed memory address, then returns.
- `clear_all_state_fields`: Zeroes d0 then clears or initializes numerous bytes and words across the structure in a3, including offsets 64, 68, 80, 82, 92, 129, 115 through 119, 127, 126, 106, 108, 122, and sets several bytes to 1 at offsets 111, 114, 107, 120, 123, and 124.
- `frag_lea_moveq_move_dbra_rts_3`: Short code fragment that loads the address of a location in the code into a0, then loads the address of the memory at an offset from a3 into a1, then loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_st_movea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 1 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones (2 times in a row), then copies the memory at an offset from a0 to a0, then clears the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then returns.
- `frag_subq_beq_rts_3`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_bra`: Short code fragment that copies 3 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_lea_moveq_tst_beq_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 9 into d4, then tests the memory at an offset from a0, then branches if the last result was zero, then adds 12 to a0, then loops back while counting down d4, then returns.
- `frag_move_st_lsr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then shifts d0 right by 3, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then returns.
- `iterate_entries_and_call_handlers`: Loops 10 times over a table of 12-byte entries starting at a fixed address.
- `frag_cmpi_ble_rts_2`: Short code fragment that compares the memory at an offset from a0 with 88, then branches if the comparison was less or equal, then returns.
- `frag_cmpi_ble_rts_3`: Short code fragment that compares the memory at an offset from a0 with 88, then branches if the comparison was less or equal, then compares the memory at an offset from a0 with 4, then branches if the comparison was less or equal, then returns.
- `frag_cmpi_ble_bge_rts`: Short code fragment that compares the memory at an offset from a0 with 88, then branches if the comparison was less or equal, then compares the memory at an offset from a0 with 44, then branches if the comparison was greater or equal, then returns.
- `frag_cmpi_bge_rts`: Short code fragment that compares the memory at an offset from a0 with 196, then branches if the comparison was greater or equal, then returns.
- `frag_cmpi_bge_ble_rts`: Short code fragment that compares the memory at an offset from a0 with 196, then branches if the comparison was greater or equal, then compares the memory at an offset from a0 with 4, then branches if the comparison was less or equal, then returns.
- `frag_cmpi_bge_rts_2`: Short code fragment that compares the memory at an offset from a0 with 196, then branches if the comparison was greater or equal, then compares the memory at an offset from a0 with 44, then branches if the comparison was greater or equal, then returns.
- `frag_cmpi_ble_rts_4`: Short code fragment that compares the memory at an offset from a0 with 4, then branches if the comparison was less or equal, then returns.
- `frag_cmpi_bge_rts_3`: Short code fragment that compares the memory at an offset from a0 with 44, then branches if the comparison was greater or equal, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then returns.
- `apply_offsets_to_active_entries`: Loops 10 times over a table of 12-byte entries starting at a fixed address.
- `frag_lea_moveq_tst_beq_bsr_adda_dbra_rt_3`: Short code fragment that loads the address of a location in the code into a0, then loads 9 into d2, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then adds 12 to a0, then loops back while counting down d2, then returns.
- `frag_movem_bra_2`: Short code fragment that copies several registers to or from memory, then jumps to another point in the code.
- `xor_obfuscate_entry_pair`: Clears the active flag at offset 8 of the entry structure in a0, copies the word at offset 0 to offset 4 and the word at offset 2 to offset 6, then computes an index as the value at offset 2 multiplied by 48 plus the value at offset 0.
- `frag_cmpi_beq_move_bra_3`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was zero, then copies 39924 to a fixed memory address, then copies 44884 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 45884 to a fixed memory address, then copies 47068 to a fixed memory address, then jumps to another point in the code.
- `search_table_for_threshold_match`: Loops up to 10 times over a table of 12-byte entries starting at a fixed address, comparing the unsigned word at offset 10 of each entry against d1.
- `copy_data_table_in_nested_loops`: Loads a pointer to a data table into a0, then runs two nested loops: the inner loop iterates 40 times (d0 from 0 to 39), reading a byte from the table and calling another routine each iteration; the outer loop iterates 25 times (d1 from 0 to 24).
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (adda.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_bytes_to_interleaved_slots`: Computes a destination offset from two index registers d0 and d1 using a stride of 48 bytes, then copies five bytes from a source buffer indexed by d2 into the destination at offsets 0, 48, 96, 144, and 192.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_movea_jsr_lea_rts_2`: Short code fragment that calls frag_move_lea_jsr_rts_4, then copies a location in the code to a6, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then loads the address of a location in the code into a4, then calls another routine, then returns.
- `frag_move_lea_jsr_rts_3`: Short code fragment that copies 15444 to d0, then loads the address of a location in the code into a4, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_lea_jsr_rts_4`: Short code fragment that copies a location in the code to d0, then copies 15444 to d1, then loads the address of a location in the code into a4, then calls another routine, then returns.
- `frag_lea_move_adda_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies 156 to d0, then copies a0 to the memory at a1 (advancing a1), then adds 660 to a0, then loops back while counting down d0, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.
