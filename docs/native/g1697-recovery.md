# Game 1697 (blues brothers, the (1991)(titus)[cr company][t +5 legend]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01697). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910460 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 515 of 515 named (0 author symbols), 515 of 515 described (62 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6690 of 6690 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 19052 of 22502 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 87206 |
| code | 84308 |
| data | 694395 |
| padding | 7 |
| unused | 44544 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf:bootblock | 1 | 31 | 1 |
| logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load | 1 | 92 | 2 |
| logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load | 1 | 470 | 15 |
| logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load | 1 | 19695 | 496 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2335 | 1 |

## Cases handled

- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: custom-format (non-DOS) disk, 1606 non-empty blocks: matched against track-loaded segments
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: the boot block reads 18432 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: the boot block reads 47616 bytes from disk offset 805888 to an address (found statically); recovered as a unit
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: the boot block reads 98304 bytes from disk offset 707584 to an address (found statically); recovered as a unit
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 2335 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 54 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 54 immediate
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: 3 logged loads cover 164352 bytes of the image
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 2-4 (bytes 1024-2560) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.73)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 6-7 (bytes 3072-4096) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.77)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 9-12 (bytes 4608-6656) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.77)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 16-531 (bytes 8192-272384) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.41)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 538-786 (bytes 275456-402944) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.88)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 790-870 (bytes 404480-445952) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.80)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 874-902 (bytes 447488-462336) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.01)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 904-904 (bytes 462848-463360) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.59)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 906-966 (bytes 463872-495104) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.95)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 968-968 (bytes 495616-496128) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.18)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 970-970 (bytes 496640-497152) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.38)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 972-1158 (bytes 497664-593408) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.67)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1160-1162 (bytes 593920-595456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.94)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1164-1164 (bytes 595968-596480) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.30)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1166-1232 (bytes 596992-631296) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.86)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1234-1238 (bytes 631808-634368) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.77)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1240-1268 (bytes 634880-649728) outside the filesystem hold data, not code (opcode density 0.005, entropy 2.18)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1270-1270 (bytes 650240-650752) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.55)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1272-1272 (bytes 651264-651776) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.57)
- blues brothers, the (1991)(titus)[cr company][t +5 legend]/Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf: blocks 1274-1381 (bytes 652288-707584) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.43)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `set_shared_byte_to_247` (Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load +an address to an address (98304 bytes)): Stores the value 247 into a shared variable. Kind: memory integrity/checksum trap. Pass path: sub_E164.
- `read_disk_track_sectors` (Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load +an address to an address (98304 bytes)): Computes a track position from registers, sets disk DMA parameters in the custom chip, and enters a loop that copies 512-byte blocks of data from a source to a destination buffer, incrementing a global byte value until a block is complete. Kind: track/sector validation and custom block loader. Pass path: The loop continues to the next sector/block via the `dbra` instruction in the caller, provided the `iVar6` counter reaches zero and the function returns successfully..
- `update_cia_registers` (Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load +an address to an address (98304 bytes)): Saves registers, clears and sets bits in the CIAA register, and enters a loop that calls other routines to increment or decrement a global byte based on bitwise comparisons of d0 and the global byte. Kind: checksum/integrity trap. Pass path: the loop completes and the bitwise operations on pbVar2 are applied to the data/state.

## Functions


### Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf:bootblock

- `read_disk_blocks_into_memory`: Issues a sequence of read requests through the exec library's DoIO call, setting each request's command, length, byte offset and destination, and then hands control to the loaded code.

### logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load

- `start_loaded_program_entry`: Entry point of the loaded program: it sets the system interrupt enable bits, makes a system trap call, initialises a few pointers and a counter, then loops waiting for the beam to reach a line until the counter reaches zero.
- `initialise_display_copper_list`: Clears a memory block, builds a copper list of wait and move entries covering 200 lines, and sets up the blitter, sprite and display registers through helper calls.
- `clear_block_and_wait_frames`: Clears a block of 456 words, sets two stored addresses and a count, then loops waiting for the beam to reach a line, calling helpers on each pass.
- `run_step_sequence_until_done`: Advances a step counter by two per pass until it reaches 348, calling helpers each pass.
- `run_frame_step_loop_entry`: Entry into the frame step loop: it sets a state byte, selects the next source pointer from a table (using a default when the entry is the end marker), and runs the loop that clears a block and waits for frames once the state reaches two.
- `step_back_frame_sequence`: Steps a counter back by two and, when it reaches zero, clears the state and runs one helper.
- `reset_frame_sequence_state`: Clears the state byte, runs a helper, selects the next source pointer, and then runs the wait-and-finish loop that returns once the state reaches two.
- `advance_colour_step_frame`: Counts down a frame counter and, when it reaches zero, moves a step index forward by two, wrapping after 456 entries.
- `run_frame_wait_loop_fragment`: Fragment of the frame loop that selects the next source pointer from a table.
- `remap_row_colours_to_copper`: Waits for a raster line, advances the source row pointer by 160 bytes, and for each of 160 bytes searches a small palette list for the matching value.
- `remap_row_colours_without_wait`: Advances the source row pointer and, for each of 160 bytes, searches a small palette list for the matching value, writing the match into a copper list entry with a fixed value of 4 beside it.
- `write_indexed_list_block_entries`: When the input value is not the end marker 640, writes two groups of words into a list record, each group taken from pointer tables at that index, together with fixed control words and an offset computed from a parameter.
- `fade_palette_towards_targets`: Counts down a frame counter, then moves each of a list of colour entries one step toward its target in each of the three 4-bit components.
- `copy_system_view_pointers`: Forbids task switching while it reads view pointers from the graphics library, copies eight pointer and word entries into the copper block, sets the wait count and frame counter, then waits for frames until the counter reaches zero.
- `clear_and_copy_bytes`: Clears specific bits in a word value at a calculated offset, copies a byte from a buffer to a memory location, and then enters an infinite loop that continuously sets bit 5 of bytes in the buffer.

### logged disk load from Blues Brothers, The (1991)(Titus)[cr Company][t +5 Legend].adf boot-block load

- `initialize_video_system`: Sets up video display registers and waits for vertical blanking intervals, then configures multiple global variables with specific values related to graphics and sound subsystems.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `copy_interleaved_records`: Reads a record count and a multiplier from a structure, calculates a total number of records, and then copies four-byte records from two separate source locations into a destination by interleaving their words in a loop.
- `pack_and_interleave_table`: Reads a byte length from a global variable and packs its bytes into two separate sequences of 16-bit words by shifting each byte into the high half of a word, then interleaves these two sequences into a single output buffer by copying groups of four source bytes into six consecutive output words.
- `initialize_table_and_pointer`: It writes the value sixteen into two consecutive words of a global table in a loop that runs six times, then stores the address of that table into two consecutive global variables.
- `dispatch_display_setup_by_mode`: Dispatches on a mode byte.
- `initialize_entity_tables`: Initializes entity data tables by copying word values from two source tables to corresponding locations in two destination tables, incrementing a counter after each copy until it reaches 29.
- `frag_tst_beq_move_pea_jsr_addq_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `copy_entity_data`: Copies entity sprite data from two source tables to a destination table, iterating through 29 entries and storing word values at specific offsets.
- `frag_tst_beq_move_pea_jsr_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then pushes the address of a location in the code onto the stack, then calls return_empty_routine, then adds 8 to a7, then jumps to another point in the code.
- `copy_prison_data`: Copies prison sprite data from two source tables to a destination table, iterating through 29 entries and storing word values at specific offsets.
- `frag_tst_beq_move_pea_jsr_addq_bra_3`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then pushes the address of a location in the code onto the stack, then calls return_empty_routine, then adds 8 to a7, then jumps to another point in the code.
- `copy_egout_data`: Copies egout sprite data from two source tables to a destination table, iterating through 29 entries and storing word values at specific offsets.
- `frag_tst_beq_move_pea_jsr_addq_bra_4`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then pushes the address of a location in the code onto the stack, then calls return_empty_routine, then adds 8 to a7, then jumps to another point in the code.
- `copy_ville_data`: Copies ville sprite data from two source tables to a destination table, iterating through 29 entries and storing word values at specific offsets.
- `frag_tst_beq_move_pea_jsr_addq_bra_5`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then pushes the address of a location in the code onto the stack, then calls return_empty_routine, then adds 8 to a7, then jumps to another point in the code.
- `copy_entity_data_2_2`: Copies data from multiple source locations to a destination structure, performing various arithmetic operations and function calls on the coordinates.
- `copy_and_interleave_words`: Copies a variable-length block of words from a source table into a global buffer, then interleaves those words into a second buffer by copying pairs of values with a two-word gap.
- `store_linked_list_pointers`: Calls a routine, then reads a count from a buffer and walks a list of linked entries, storing each pointer into a table at offset 0 of a table in a0 while advancing the pointer by a stride calculated from the entry contents.
- `store_linked_list_entries`: Calls a routine, then reads a count from a buffer and walks a list of linked entries, storing each pointer into a table at offset 0 of a table in a0 while advancing the pointer by a stride calculated from the entry contents, and finally increments a global long by 6.
- `fill_table_with_offset`: Fills a table of 256 words by writing the sum of an index times 26 and a fixed address into each slot.
- `scatter_bytes_nibbles`: Reads a source block described by a header and scatters its bytes into a destination table, splitting each nibble into separate slots.
- `pack_bytes_with_zeros`: Reads a source block described by a header and packs its bytes into a destination table, storing a zero after each inner row.
- `index_fixed_stride_records`: Loads a resource through a helper, then stores pointers to a counted list of records in a pointer table, stepping 32 bytes per record.
- `load_fixed_resource_block`: Calls a helper with one fixed resource address and returns.
- `call_other_routine`: Calls another routine with a specific constant passed as an argument.
- `lookup_table_entry_value`: Returns the value held in the entry at the given index of a pointer table, read from a word at a fixed offset behind the entry's address.
- `load_table_entry`: Reads a word value from a table using an index parameter, then returns the value after adjusting the index offset.
- `run_conditioned_loop`: Selects initial values for a loop counter and step based on whether a flag is zero, then runs a loop that repeatedly calls two other routines and a third routine.
- `copy_buffer_fields`: Copies a fixed number of spaced fields from one buffer to another in a loop.
- `copy_plane_rows_from_state`: Calls the row copy routine with the parameter and two stored values.
- `locate_iff_body_and_cmap`: Searches an IFF file's chunk list for the BODY and CMAP chunks through a chunk-finder helper, stores the data address of each, and returns one when both are found and zero otherwise.
- `unpack_packbits_row`: Decodes PackBits-style run-length data: a negative header byte repeats the next byte, and a non-negative header copies that many plus one literal bytes, until the requested output length is reached.
- `expand_and_copy_strings`: Repeatedly invokes another routine over a range of source offsets and then advances the source pointer by a fixed amount, expanding and copying characters into a destination.
- `pack_nibbles_from_bytes`: Reads three bytes at a time and packs their nibbles into consecutive output words.
- `compare_zero_terminated_text`: Compares a zero-terminated string with a second string character by character.
- `clear_and_or_global`: Clears a global variable ten times in a row, then calls another routine and performs a series of bitwise OR operations on the variable.
- `extract_and_pack_nibbles`: Scans nibbles of each word in a source sequence, accumulates the highest nibble into a destination word, and repeats this pass over a fixed number of words while refreshing the source.
- `copy_and_unpack_nibbles`: Copies a sequence of words into a global buffer and then reduces each nibble of every word by one when it is nonzero, packing the result back into the same words.
- `init_entity_state_tables`: Loads two table entries, calls two setup routines, and fills a 256-byte table with values from 0 to 255.
- `setup_and_copy_block`: Runs a chain of setup calls that initialize a global variable and a coprocessor, then copies an adjusted block of words from a source array into a destination.
- `run_dual_counter_loops`: Optionally calls a routine when a flag is set, then runs two fixed-count loops that increment a counter and pass it along with a global value to another routine.
- `fill_memory_with_alternating_patterns`: Fills two adjacent blocks of 16-bit words with alternating patterns of 65535 and 0, walking through each block in fixed-size chunks until both are completely written.
- `reduce_value_modulo_ten`: Reduces the low byte of its second argument modulo ten, then passes the result to two helper routines.
- `copy_buffer_fields_spaced`: Copies a set of spaced fields from one buffer to another using a fixed offset pattern.
- `scatter_copy_global_source`: Copies a fixed block of 16-bit words from a global source table into a destination structure, using the same scattered offsets as the copy routine and additionally selecting between two source tables based on a flag.
- `scatter_copy_structures`: Copies a fixed block of 16-bit words from one structure to another using a set of scattered offsets, moving the first word and then the surrounding fields in a fixed pattern.
- `scatter_copy_indexed_source`: Computes a table offset from part of an argument, selects a source pointer from either a global table or a fixed address based on a flag, and copies a block of 16-bit words into a destination structure using scattered offsets.
- `scatter_copy_fixed_table`: Computes a table offset from part of an argument, then copies a block of 16-bit words from a fixed RAM table into a destination structure using scattered offsets.
- `set_initial_position_values`: Sets two stored values to 160 and 1, the initial state of the position pair.
- `reset_sentinel_values`: Sets one stored value to zero and another to the largest 16-bit value, all ones.
- `clear_and_load_names`: Invokes a routine at a fixed address, then clears a global variable ten times while applying a series of bitwise OR operations to it.
- `initialize_and_loop_table_setup`: Initializes several global variables and stack counters, then enters a loop that repeatedly calls another routine, adjusts two index counters based on its result, writes a byte and a value of one hundred into two adjacent memory slots, and clears several blocks of a table.
- `compute_plane_byte_address`: Returns an address made from a row value multiplied by 128 plus a column value offset by a stored base.
- `spread_words_from_shifted_value`: Shifts the two halves of a passed value apart and feeds each half into another routine through a pointer, copying a block of 64-bit data and spreading its 16-bit words across a destination table in a nested loop, then writes sixteen into two consecutive words of a global table.
- `copy_table_block`: Computes a source address by adding a scaled index from a byte to a base address, then copies 64 words from that source to a destination buffer at specific, non-contiguous offsets.
- `adjust_table_pointers`: Moves the stored scroll offsets by 16 units in one step, wraps a counter after 38 steps back to 20, and redraws the affected columns through helper routines.
- `dispatch_copy_by_global_value`: Redraws the edge blocks of a scrolling display by calling a helper with block offsets derived from the scroll position, choosing among four cases.
- `encode_flag_run_length`: Packs six nonzero tests into a flag byte, then extends the current run while the flags match the previous entry, up to 255, and otherwise starts a new run record.
- `append_flag_run_entry`: Packs six nonzero tests into a flag byte and extends the current run when it matches the previous flags, up to 255; otherwise it starts a new run record.
- `update_flag_run`: Updates a byte at a pointer by setting specific bits based on a global variable, or advances a table pointer and resets a byte if a condition is met.
- `start_new_flag_run_record`: Starts a new run record in the output by writing a zero count and the saved flag byte, then advances past both.
- `load_and_mask_global_byte`: Loads a byte from a global variable, advances the pointer by two, then stores a second byte, and finally masks the value with several single-bit constants.
- `increment_and_wrap_global_byte`: Compares a global variable against a value in a fixed table, increments it and wraps it to one when it reaches five, otherwise clears it.
- `update_entity_states`: Iterates over a table of entity structures, updating their coordinate fields and status flags, then dispatches each entity to a state handler that advances its position and selects its next behavior.
- `step_record_value_sequence`: Reads the table entry for the record's current index.
- `load_record_table_pair`: Copies two bytes from a table, at offsets one and two past the record's step, into two fields of the record.
- `reset_record_step_state`: Sets a record's step to one and clears its counter and two flag bytes.
- `initialize_structure_fields`: Initializes several fields of a structure, conditionally clears one based on a comparison, and toggles a bit in an existing field.
- `decode_and_build_coordinates`: Decodes a packed value from a global variable by repeatedly extracting nibbles and subtracting table offsets, then builds a small data structure with two coordinates derived from lookup tables.
- `invoke_pointer_from_indexed_table`: Combines two structure fields into a single value and passes it to another routine, then reads a pointer from a global table using a computed index and invokes the routine stored there with the structure.
- `load_byte_from_indexed_table`: Computes a table index from a parameter, reads a byte from a global variable, multiplies it by a fixed stride, and loads a word from a computed address in a data table, returning the low byte of that word.
- `load_byte_from_struct_indexed_table`: Reads two fields from a structure passed as a parameter, combines them into a table index, and loads a word from a computed address in a data table, returning the low byte of that word.
- `update_text_struct`: Updates a text structure by decoding a string field and applying per-character effects, recursing into sibling entries when needed.
- `process_structure_fields`: Reads a byte from a structure and, if it is below ten, loops a number of times proportional to that byte while calling another routine.
- `copy_tile_block`: Writes a byte into a global table and, if certain coordinate bounds checks pass, copies a 64-word block of data from a source location to a destination location using a fixed offset pattern.
- `read_table_byte_add_two`: Indexes into a table using a value taken from a structure and a masked field, then reads the byte stored there and adds two to it.
- `read_table_byte_at_offset`: Indexes into a table using a shifted byte and a high half of the argument, then reads the byte stored at a fixed offset from that entry.
- `copy_transformed_table_block`: Walks a linked list of node structures, following a chain of child pointers and recording a computed value into a field.
- `copy_and_merge_data_blocks`: Iterates over a table of source data and destination offsets, copying and bitwise-merging word-sized blocks into scattered locations in a large output buffer.
- `clip_and_fill_table`: Clamps two coordinate pairs into a fixed range and writes the resulting rectangle corners into a table, producing a set of clipped entries.
- `dispatch_record_update_by_type`: Clears a flag on the record, runs the update routine for its type, then draws it.
- `draw_record_by_type`: Draws a record through a helper, choosing a path by its type byte and a flag: types 100 or below 3 are drawn one unit further along, and other types use the table entries for their index.
- `process_record_logic`: Checks a value at a pointer and branches to different subroutines, potentially passing data retrieved from a table using an index and an offset.
- `validate_and_copy_block`: Calls a routine, and based on the value at offset 0 of a3, either jumps to a specific location or performs a series of checks and calls a routine to copy data from tables at offsets 0 and 22 of a3, or calls a routine to copy data using values from offsets 51, 52, and 104 of a3.
- `frag_move_jsr_addq_bra`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `process_structure_data`: Updates structure state and index, then performs multiple conditional checks on byte values at specific offsets, calls different functions based on these conditions, and manages parameters for block copying operations.
- `clamp_and_store_indexed_entry`: Clamps a structure byte using a table maximum and stores a table entry through it, then adjusts several coordinate fields and, when a flag is set, either increments a counter or resets a block of fields and writes a marker byte.
- `select_record_animation_table`: Chooses which animation table the record uses from its flags, its speed magnitude and its state, then advances the record's frame through that table.
- `select_and_copy_string`: Selects a string from a table of pointers based on various flags and index bytes within a structure, then copies the next character from that string into a buffer at offset 1 of the structure while incrementing a length counter at offset 2.
- `update_record_from_neighbour_cells`: Reads the map cells around the record through helper lookups, then updates the record's state flags and delay from what it finds, advancing its frame.
- `advance_frame_and_maybe_activate`: Sets the record's mode to two, advances its frame through a table at offset 92, and when the record is idle and the argument reaches eleven it switches the record to an active state with new timing values.
- `advance_frame_mode_from_state`: Sets the record's mode from whether its state is two, advances its frame through the table at offset 92, and applies the same activation check as the other frame routines.
- `advance_frame_mode_one_activation`: Sets the record's mode to one, advances its frame through the table at offset 92, and activates the record when it is idle and the argument reaches eleven.
- `select_mode_and_frame_table`: Sets the record's mode and frame table from its state, using a helper lookup to switch to another table when the cell reads thirteen, then advances the frame.
- `advance_frame_mode_two`: Sets the record's mode to two, advances its frame through the table at offset 100, and activates the record when it is idle and the argument reaches eleven.
- `advance_frame_by_cell_code`: Sets the record's mode from its state, selects a table at offset 96 or 100, switching to offset 104 when the cell lookup returns thirteen, then advances the frame.
- `advance_frame_with_cell_check`: Sets the record's mode to one, selects the table at offset 96 and switches to offset 104 when the cell lookup returns thirteen, then advances the frame index.
- `activate_record_at_offset_eight`: Sets the frame to its first entry and, when the record is idle and the argument reaches eleven, activates it and moves it eight units in its direction.
- `spawn_offset_record`: Creates a companion record at the given record's position shifted by eight units in each direction, copies its position fields, sets its state to one, and stores a helper-provided address.
- `forward_to_frame_helper`: Calls a helper routine and returns with no other work.
- `process_record_state_transitions`: Compares the record's state with its companion's state and calls helpers for any transition, then selects a frame table from the state and sets the record's mode to idle.
- `advance_frame_with_flag_step`: Steps the record's frame index forward by the low bit of a global flag, wrapping to one at the table end, and copies the entry's value into the record.
- `select_frame_table_for_state`: Chooses the record's frame table from its state and its type-seven flag, using a fixed table for state seven and ordered tables for the other states.
- `advance_frame_by_flag_step`: Advances the record's frame through the table at offset four, stepping by the low bit of a global flag.
- `select_frame_table_by_type`: Chooses a frame table from the record's type and state, with the default being the table at offset 44.
- `advance_frame_by_state_code`: Chooses a frame table from the record's state code, then advances the frame index by the low bit of a global flag.
- `advance_frame_table_at_44`: Advances the record's frame index through the table at offset 44, stepping by the low bit of a global flag.
- `advance_frame_table_at_32`: Advances the record's frame index through the table at offset 32, stepping by the low bit of a global flag.
- `advance_frame_table_at_zero`: Advances the record's frame index through its first table, stepping by the low bit of a global flag.
- `advance_frame_by_mode_parameter`: Selects a frame table from a parameter value, using the table at offset 32 for two and the default table at offset 44 otherwise, then advances the frame by the flag step.
- `advance_frame_preselected_table`: Advances the record's frame through the table already selected for it, stepping by the low bit of a global flag.
- `advance_frame_first_table`: Loads the record's first frame table and advances the frame index by the low bit of a global flag.
- `store_byte_indirect`: Stores a byte into a memory location determined by an offset and a pointer.
- `initialize_and_update_fields`: Initializes pointers to memory locations, tests byte values at various offsets, calls a string selection function when certain conditions are met, clears specific fields in a structure, and updates movement parameters based on calculated values.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmp_bne_movea_move_bra`: Short code fragment that compares d4 with 6, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_cmp_bne_movea_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then compares d4 with 6, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmp_bne_movea_move_bra_2`: Short code fragment that compares d4 with 6, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `copy_pointer_and_store_indexed_byte`: Copies a double pointer through a register, then increments a counter byte using a global flag before storing a table byte through a computed address.
- `store_indexed_byte`: Sets a byte at offset 2 of a structure to one, then reads a byte from a table indexed by that value through a pointer found at offset -8 of another structure and stores it at offset 1 of the first structure.
- `advance_and_select_table_index`: Loads a pointer from a table using an index, then advances or resets that index depending on the current value and a flag.
- `dispatch_update_helper`: Checks a value within a structure and calls one of many different routines based on that value.
- `forward_to_update_helper`: Calls one update helper and returns.
- `frag_move_jsr_addq_bra_2`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_3`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_4`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_5`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_6`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_7`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_8`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_9`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_10`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_11`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `set_movement_parameters_2`: Pushes a pointer to a structure onto the stack, calls a movement parameter setting function, sets a word value at offset 54 of the structure, and then branches to a specific location based on comparison results.
- `check_bounds_set_velocity`: Marks the record off-screen when its horizontal position is outside 1 to 320 or its vertical position is outside the playfield.
- `set_leftward_velocity_flag`: Sets bit two of the record's flag byte, gives it a horizontal velocity of minus 128, clears two position fields, sets its vertical step to 128, and returns zero.
- `reset_record_to_idle`: Sets the record's state to idle, clears its flag and timing fields, and returns one.
- `reset_and_clear_fields`: Clears a byte field in a structure, compares a word value with 32, and if the condition is met, sets multiple fields including a byte to 100 and clears several other fields.
- `frag_move_movea_unlk_rts`: Short code fragment that copies 65532 to the memory at an offset from a3 (2 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `increment_and_reset_fields`: Clears a byte field in a structure, increments another byte field, compares it with 25, and if the condition is met, resets multiple fields including setting a byte to 100 and clearing several other fields.
- `frag_move_movea_unlk_rts_2`: Short code fragment that copies 65534 to the memory at an offset from a3 (2 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `validate_and_set_fields`: Clears a byte field in a structure, compares a word value with 160, and if the condition is met, compares another word value with a global variable and sets multiple fields based on these comparisons.
- `frag_move_movea_unlk_rts_3`: Short code fragment that copies 4 to the memory at an offset from a3 (2 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `snap_record_or_idle`: For record kinds 11 and 12 it sets two offsets to minus three and copies the record's position shifted down by four bits into its tile fields.
- `clear_record_to_idle`: Sets the record's state to idle and clears its two flag bytes.
- `update_structure_state_and_flags`: Loads a byte from a table using coordinates and updates structure state flags based on the result, increments a counter, and sets various structure fields depending on comparison results with fixed values.
- `frag_move_cmpi_bge_tst_bra`: Short code fragment that copies 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 65486, then branches if the comparison was greater or equal, then tests the memory at an offset from a3, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a3 (2 times in a row), then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a3 (2 times in a row), then jumps to another point in the code.
- `validate_and_set_flag`: Tests word values at specific offsets from a structure pointer, and if all conditions are satisfied, sets a word value at offset 54 of the structure to one.
- `process_structure_state_transition`: Loads a byte from a table using coordinates and updates structure state flags based on the result, increments a counter, and modifies structure fields when specific conditions are met regarding state and coordinate values.
- `update_structure_state`: Checks multiple conditions based on structure data and updates state flags.
- `frag_clr_tst_beq_movea_unlk_rts`: Short code fragment that clears the memory at an offset from a3, then tests the memory at an offset from a3, then branches if the last result was zero, then clears the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `process_structure_action`: Loads a byte from a table using calculated indices and updates structure state based on the result.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_cmpi_bne_clr_tst_beq_movem_unlk_rt`: Short code fragment that compares the memory at an offset from a3 with 16, then branches if the last result was not zero, then clears the memory at an offset from a3, then tests the memory at an offset from a3, then branches if the last result was zero, then clears the memory at an offset from a3, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `validate_and_update_structure_coordinates`: Loads a byte from a table using coordinates and updates structure state flags based on the result, increments a counter, and calls a function to update structure coordinates when specific conditions are met regarding coordinate values and state.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `validate_and_clear_flags`: Compares a byte value at offset 2 of a3 with 16, and if equal, clears a word value at offset 54 of a3, then tests the same word value and clears a byte value at offset 34 of a3 if it is zero.
- `check_and_reset_structure_state`: Validates coordinate values against fixed thresholds and updates structure state flags based on comparison results, then calls a function to update structure coordinates when specific conditions are met.
- `frag_clr_bra_4`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `check_and_reset_state`: Compares a byte value at offset 2 of a3 with 16, and if equal, clears a word value at offset 54 of a3, then tests the same word value and clears a byte value at offset 34 of a3 if it is zero.
- `advance_record_state_machine`: Runs a small state machine on the record's counter.
- `spawn_directional_record`: Creates a new record beside the given one, positioned by its direction byte, sets its vertical and horizontal position fields, and marks it with state two.
- `copy_and_transform_coordinates`: Copies coordinate data from one structure to another, calculates transformed values using bit shifts and arithmetic operations, and stores the results in specific offsets of the destination structure.
- `copy_structure_data`: Copies coordinate data from one structure to another, calculates a value using multiplication and adds a constant, then stores the result.
- `select_string_and_clear_fields`: Checks two bytes for non-zero values, then if a byte at a specific offset in a selected pointer is not decimal 100, it stores a byte at offset 81 of that pointer and clears bytes at offsets 81 and 101 of a structure.
- `dispatch_state_transition`: Reads an index from a structure at offset 51 of a pointer passed in a6, then uses this index to select a destination structure from a table.
- `check_and_update_flag`: Compares a byte at offset 4 from a pointer with 100 and branches if not equal.
- `initialize_object_data`: Copies multiple fields from one data structure to another, performs arithmetic on position coordinates, and initializes several status bytes based on conditional checks.
- `frag_move_ext_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0 (2 times in a row), then jumps to another point in the code.
- `frag_move_jsr_addq_tst_beq_clr_bra`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then branches if the last result was zero, then clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_12`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_tst_beq_subq_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 2 from d0, then branches if the last result was zero, then subtracts 6 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_ext_bra_2`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0 (2 times in a row), then jumps to another point in the code.
- `reset_structure_flags`: Sets flag at offset 52 to 3.
- `frag_move_jsr_addq_bra_13`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 100 to the memory at a3, then clears the memory at an offset from a3 (4 times in a row), then copies 2 to the memory at an offset from a3, then clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_subq_beq_bra`: Short code fragment that subtracts 2 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 5 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra_cmp_bcc_asl_move_jmp_movem_unl`: Short code fragment that jumps to another point in the code, then compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `update_animation_state`: Updates an animation state byte by incrementing it, toggling a bit in another byte, and setting specific timer values.
- `check_flag_and_update_struct`: Reads a byte from a fixed offset in a structure and looks up a value in a global table.
- `update_animation_state_2`: Updates an animation state byte by incrementing it, toggling a bit in another byte, and setting specific timer values.
- `frag_link_move_movea_clr_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then clears the memory at an offset from a3 (2 times in a row), then copies 1 to the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `update_state_counters`: Sets a word flag at offset 54 of a structure to two, performs conditional updates to counters and flags based on comparisons between byte values and thresholds, and calls an external routine for pattern calculation.
- `load_byte_from_indexed_table_2`: Loads a byte from a table using coordinates, compares it to ten, and sets flags and counters in a structure when the value equals ten.
- `update_state_flags_and_counters`: Sets a byte value at offset 64 of a structure to one, updates word values at offsets 28 and 12, compares a byte value at offset 78 with negative one, and updates flags based on the comparison result.
- `update_state_flags`: Checks a condition based on a table lookup and updates multiple flags and counters in the structure.
- `frag_move_movea_unlk_rts_4`: Short code fragment that copies 65534 to the memory at an offset from a3 (2 times in a row), then copies 1 to the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `increment_counter_and_toggle_flag`: Reads a value from a table, increments a counter, and toggles a flag when the table value equals one.
- `set_movement_parameters`: Sets movement parameters for an enemy object including coordinates, flags, and state values based on collision detection results.
- `handle_table_condition_and_update`: Processes a table lookup result and updates flags, counters, and memory locations based on whether the result equals twelve.
- `process_table_value_and_call`: Performs a table lookup operation, handles the result by toggling flags and updating counters, then calls another routine before setting additional values in the structure.
- `reset_counters_and_call`: Clears specific memory locations and calls another routine to perform operations.
- `load_and_process_table_value_2`: Loads a byte from a table using coordinates, compares it to ten, and sets flags and counters in a structure when the value equals ten, then updates state flags and counters.
- `load_and_process_table_value`: Loads a byte from a table using coordinates, compares it to ten, and sets flags and counters in a structure when the value equals ten, then performs additional operations based on comparison results with fixed values.
- `check_table_value_and_set_flags`: Performs a table lookup operation and sets flags based on whether the result equals ten.
- `initialize_animation_state`: Initializes animation state variables in a structure, including a counter and flags, then updates global variables based on conditional checks involving a byte value.
- `handle_tile_copy_operations`: Loads a byte from a table using coordinates, compares it to ten, and sets flags and counters in a structure when the value equals ten, then performs tile copy operations based on coordinate calculations and updates global variables.
- `handle_special_case_and_copy_tiles`: Checks a table value and performs special operations including tile copying when a condition is met.
- `initialize_tile_counters`: Clears a byte counter at offset 45 of a structure, sets word counters at offsets 32 and 28 to zero, and updates various flags based on conditions involving byte values at offsets 78 and 64.
- `process_tile_operations`: Performs table lookups and conditional tile copying operations based on specific conditions, updating various flags and counters in a data structure.
- `process_condition_and_copy_tiles`: Processes a table lookup result and performs tile copying operations when a specific condition is satisfied.
- `update_structure_flags`: Initializes several structure fields to zero, then performs conditional operations based on byte values at offsets 78 and 64 of a3, updating flags and counters accordingly.
- `check_table_and_update_flags`: Executes a table lookup operation and sets specific flags in a data structure when the lookup result is non-zero, then continues with conditional updates.
- `check_table_zero_and_set_flags`: Performs a table lookup operation and sets flags based on whether the result is non-zero.
- `frag_link_move_movea_ext_bra`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then copies the memory at an offset from a3 to d0, then sign-extends d0 (2 times in a row), then jumps to another point in the code.
- `frag_bset_move_ext_asr_bra`: Short code fragment that sets bit 1 of the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then sign-extends d0, then shifts d0 right by 3, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_move_ext_moveq_sub_asr_bra`: Short code fragment that sets bit 0 of the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then sign-extends d0, then loads 20 into d1, then subtracts d0 from d1, then shifts d1 right by 3, then copies d1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_move_ext_asr_neg_bra`: Short code fragment that sets bit 0 of the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then sign-extends d0, then shifts d0 right by 3, then negates d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_move_ext_moveq_sub_neg_asr_br`: Short code fragment that sets bit 1 of the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then sign-extends d0, then loads 20 into d1, then subtracts d0 from d1, then negates d1, then shifts d1 right by 3, then copies d1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `increment_and_wrap_counter`: Increments a counter and wraps it to zero when it exceeds fourteen.
- `frag_link_move_movea_ext_bra_2`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then copies the memory at an offset from a3 to d0, then sign-extends d0 (2 times in a row), then jumps to another point in the code.
- `frag_move_ext_asr_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0, then shifts d0 right by 3, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_ext_moveq_sub_asr_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0, then loads 20 into d1, then subtracts d0 from d1, then shifts d1 right by 3, then copies d1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_ext_asr_neg_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0, then shifts d0 right by 3, then negates d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_ext_moveq_sub_neg_asr_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then sign-extends d0, then loads 20 into d1, then subtracts d0 from d1, then negates d1, then shifts d1 right by 3, then copies d1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_2`: Short code fragment that compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `increment_and_wrap_counter_2`: Increments a counter and wraps it to zero when it exceeds fourteen.
- `update_record_motion_and_frame`: Updates a record's frame and motion when its flags allow it.
- `update_record_motion_variant`: Performs the same frame and motion update as the main routine, with a different branch for records whose state is a special value, using helper lookups to check the surroundings.
- `tick_record_speed_counter`: Accumulates a speed counter.
- `tick_global_speed_counter`: Accumulates the global speed counter and, each time it passes 100, raises the level counter as in the per-record version and calls a helper.
- `decrement_record_counter`: When the record's timer flag is clear, decrements its counter and calls a helper while the counter is positive, then sets the timer to 75 unless the mode is 16.
- `init_or_update_struct`: Initializes or updates a structure depending on the state of a global variable, calling a per-field setup routine for a run of fields and then a second routine with different arguments.
- `step_record_toward_target`: Moves the record toward a target by a step looked up from a distance table of six-byte entries up to twelve, adjusting its position fields accordingly.
- `clamp_and_accumulate_values`: Clamps a signed byte value into a range defined by a 16-bit field, adds this clamped value and another byte to a 16-bit accumulator, and then clamps the accumulator within the bounds of a 16-bit range.
- `adjust_tile_position`: Adjusts a tile-based position by adding a scaled movement value, clamping the result and storing the new coordinates.
- `update_flag_from_table`: Checks a bit in a structure and, depending on other flags, calls a routine to update a flag byte at offset 48 or performs a table lookup using a word from offset 36 or 38 to clear that flag byte.
- `adjust_packed_field`: Performs a table lookup and, based on the result, adjusts a packed 16-bit field at offset 24 using a value from another routine, updates a value at offset 38, and returns a computed quantity by subtracting a global variable from a value derived from the packed field.
- `adjust_table_value_by_mode`: Reads a value from a table using an offset and adjusts it based on a mode byte.
- `adjust_word_against_global`: Adjusts a word field based on comparisons with a global value and stores a difference, clearing a nearby field in some branches.
- `dispatch_object_update_by_state`: Calls the state-update helper for an object only when it is not in its special mode and its flag is clear, then calls the position update helper based on the state value.
- `scan_entity_pairs_for_collision`: Loops over 41 slots of 110-byte entity records and checks each active entry against the current object's bounding box.
- `handle_overlapping_region`: Checks whether a region overlaps a table indexed by a byte, and if so copies several fields while computing shifted differences and a flag.
- `store_min_field_differences`: Computes the difference between a global value and two short fields, then stores either those differences or their adjusted absolute values into two short fields depending on which set has the smaller magnitude.
- `frag_link_move_ext_asl_lea_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies d0 to d1, then copies an indexed entry from a0 to d0, then removes the stack frame held in a6, then returns.
- `find_entry_index`: Searches through a table of addresses starting at a fixed location, comparing each entry with a value in a6, and returns the index of the matching entry or increments the index if no match is found.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_ext_asl_lea_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies d0 to d1, then copies an indexed entry from a0 to d0, then removes the stack frame held in a6, then returns.
- `search_table_entry`: Iterates through a table of addresses starting at a fixed location, comparing each entry with a parameter value passed in a6, and returns the index of the matching entry or increments the index if no match is found.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `select_from_two_tables`: Selects a 32-bit value from one of two tables based on a word input parameter, with different handling for values below and above 128, then returns the selected value.
- `frag_link_movem_movea_move_bne_unlk_rts`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to a3, then copies a3 to d0, then branches if the last result was not zero, then copies 255 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `locate_entry_in_two_tables`: Searches through two different tables of addresses for a specific value, returning either an index from the first table or an index plus 128 from the second table depending on which match is found.
- `frag_move_ext_asl_lea_tst_beq_bra`: Short code fragment that copies d4 to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then tests an indexed entry from a0, then branches if the last result was zero, then copies d4 to d0, then jumps to another point in the code.
- `search_table_entry_2`: Searches through a table for an entry matching a specific address, returning an offset when found or a modified offset when not found.
- `frag_move_ext_asl_lea_tst_beq_add_bra`: Short code fragment that copies d4 to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then tests an indexed entry from a0, then branches if the last result was zero, then copies d4 to d0, then adds 128 to d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `fetch_table_value`: Fetches a value from a table using an index, returning zero if the index is 255 or the table entry is null.
- `check_entry_pointer_and_return`: Links a6 to the stack frame, saves registers d4 and a3, loads a pointer from offset 8 of the frame into a3, copies that pointer to d0, and if it's not zero, branches to another location.
- `scan_active_entries`: Iterates through a table of entries, checking each entry's pointer against a reference value until a match is found or the end is reached, then returns the index of the matching entry or zero.
- `frag_move_ext_asl_lea_tst_beq_bra_2`: Short code fragment that copies d4 to d0, then sign-extends d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then tests an indexed entry from a0, then branches if the last result was zero, then copies d4 to d0, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `copy_entity_data_2`: Copies data from multiple source locations to a destination structure, performing various arithmetic operations and function calls on the copied values before advancing pointers.
- `adjust_field_and_increment`: Adjusts two short fields in a structure when they are out of order, rounding a word-sized value up or down to a multiple of sixteen and storing the difference.
- `adjust_field_and_clear_flags`: If a word value at offset 12 of the structure in a3 is negative, it resets that value to zero, adjusts another word value at offset 36, and clears several byte flags at offsets 68, 73 and 97 of the same structure.
- `adjust_position_and_flags`: Checks if a value exceeds another and sets a flag accordingly, then adjusts position coordinates and clears specific flags in a data structure.
- `adjust_field_and_clear_flags_2`: If a word value at offset 12 of the structure in a3 is negative, it resets that value to zero, adjusts another word value at offset 36, and clears several byte flags at offsets 68 and 73 of the same structure.
- `handle_coordinate_adjustment`: Adjusts coordinate values based on comparison results, updates flags and counters, and performs conditional operations based on a global variable's state.
- `frag_moveq_ext_move_asl_bra`: Short code fragment that loads 0 into d0, then sign-extends d0, then copies d0 to a fixed memory address, then copies the memory at an offset from a3 to d0, then sign-extends d0, then loads 16 into d1, then shifts d0 left by d1, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `adjust_field_and_set_flag`: If a word value at offset 12 of the structure in a3 is negative, it resets that value to zero, adjusts another word value at offset 36, and clears several byte flags at offsets 68 and 73 of the same structure.
- `initialize_coordinates_and_flags`: Initializes coordinate data through arithmetic operations, sets specific flags, and performs conditional updates to a data structure based on comparison results.
- `initialize_coordinates`: Sets initial coordinate values in a data structure and performs arithmetic operations on them before storing the results back to the same structure.
- `clear_and_set_flags`: Clears specific memory locations and sets flag bytes at predetermined offsets within a data structure, then branches to another location in the code.
- `frag_move_clr_movea_unlk_rts`: Short code fragment that copies 22 to the memory at an offset from a3, then clears the memory at an offset from a3 (3 times in a row), then copies 8 to the memory at an offset from a3, then clears the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `update_position_and_state`: Compares two values in a data structure, updates position coordinates based on arithmetic operations, and modifies state flags according to conditional logic.
- `frag_cmpi_beq_move_clr_movea_unlk_rts`: Short code fragment that compares the memory at an offset from a3 with 9, then branches if the last result was zero, then copies 22 to the memory at an offset from a3, then clears the memory at an offset from a3 (4 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `frag_link_move_movea_tst_bne_clr_bra`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then tests the memory at an offset from a3, then branches if the last result was not zero, then copies 2 to the memory at an offset from a3, then clears the memory at an offset from a3, then copies 7 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_cmpi_beq_move_clr_movea_unlk_rts_2`: Short code fragment that compares the memory at an offset from a3 with 7, then branches if the last result was zero, then copies 22 to the memory at an offset from a3, then clears the memory at an offset from a3 (4 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `check_and_update_flag_2`: Reads a byte value at offset 94 of a structure, checks if it equals 2, and updates flags accordingly.
- `frag_move_bra`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_subq_beq_bra_2`: Short code fragment that subtracts 2 from d0, then branches if the last result was zero, then subtracts 5 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_movea_unlk_rts_5`: Short code fragment that copies 1 to the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `process_movement_and_flags`: Processes movement calculations by comparing values and updating coordinate data, then transfers control to another routine after setting specific flag states.
- `frag_move_bra_3`: Short code fragment that copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_3`: Short code fragment that compares d0 with 9, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_move_movea_unlk_rts_6`: Short code fragment that copies 2 to the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `reset_and_update_state`: Resets certain counters in a data structure, updates position coordinates through arithmetic operations, and sets state flags to predefined values.
- `frag_link_move_movea_clr_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then copies 3 to the memory at an offset from a3, then clears the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `adjust_movement_coordinates`: Adjusts movement coordinates by comparing values at offsets 42 and 38 of a3, updating several fields in the structure when the condition is met.
- `frag_move_bra_6`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 2 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_subq_beq_bra_3`: Short code fragment that subtracts 1 from d0, then branches if the last result was zero, then subtracts 2 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_movea_unlk_rts_7`: Short code fragment that copies 4 to the memory at an offset from a3, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `apply_clamped_position_offsets`: Iterates through a table of paired values, comparing them against two fields in a structure; if a match is found, it updates several numeric fields in the structure using clamped, incremental offsets and calls a series of helper routines to update the data.
- `decrement_word_when_underflow`: Decrements a word field when a smaller field is below another and a byte is empty, sets a flag, and clears a trailing byte.
- `frag_link_move_movea_cmpi_bne_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then compares the memory at an offset from a3 with 18, then branches if the last result was not zero, then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `check_and_modify_position`: Compares two values in a data structure and modifies position coordinates when the condition is met, then updates flag bytes accordingly.
- `check_movement_condition`: Compares a word value at offset 54 of a3 with 18, and if equal, returns immediately without modifying any data.
- `update_movement_data`: Updates movement coordinates when certain conditions are met, clears a flag byte, and sets another flag to a specific value in a data structure.
- `adjust_coordinate_and_update`: Checks a counter value and adjusts coordinate data by subtracting a constant, then performs arithmetic operations on position values before storing results back to memory.
- `modify_coordinates_with_addition`: Checks a counter value and adjusts coordinate data by adding a constant, then performs arithmetic operations on position values before storing results back to memory.
- `update_timer_fields`: Decrements a timer value and updates multiple fields in a data structure based on calculations involving a global variable and bit shifts.
- `adjust_word_by_comparison`: Adjusts a word field down or up depending on field comparisons, sets a flag, and clears a trailing byte before returning.
- `advance_frame_counter_and_snap`: Snaps the object to a row as in the neighbouring routine, then increments a shared counter and wraps it to 1 when it reaches 400.
- `advance_counter_with_indirect_object`: Performs the same row snap and counter increment as its neighbour, but reads the object through an indirect pointer rather than a fixed shared variable.
- `clamp_global_flag_to_one`: Sets a shared flag to 1 when it is nonzero.
- `reset_and_set_movement_flags_2`: Resets coordinate values based on comparison results, clears a flag byte, and sets multiple flag bytes to specific values in a data structure.
- `reset_and_set_movement_flags`: Clears a counter when it's negative, updates coordinate data through arithmetic operations, and sets multiple flag bytes to specific values.
- `update_animation_state_3`: Updates animation state variables based on comparison between two word values and a byte flag.
- `frag_link_move_movea_clr_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies a3 to the stack, then copies the memory at an offset from a6 to a3, then copies 4 to the memory at an offset from a3, then copies 1 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then copies the top of the stack to a3, then removes the stack frame held in a6, then returns.
- `adjust_position_and_state`: Adjusts a position value by adding six to it, then performs conditional updates based on comparison between two word values and a byte flag.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `increment_and_update_parameters`: Increments a value at offset 20 by seven after comparing it with five.
- `adjust_and_clear_2`: Loads a word from a structure, performs bit manipulation and arithmetic operations on it, stores the result back, then clears a byte in the same structure.
- `adjust_and_clear`: Loads a word from a structure, performs bit manipulation and arithmetic on it, stores the result back, then clears a byte in the same structure.
- `reset_negative_value_and_update_2_2`: Resets a negative value at offset 12 to zero, then increments a word at offset 24 by fifteen.
- `reset_negative_value_and_update_2_2_2`: Checks if a word value at offset 12 of a structure is negative, and if so, clears it to zero.
- `adjust_coordinates`: Adjusts coordinate values in a structure based on comparisons between fields, rounds down a value to the nearest multiple of 16, and updates multiple fields including flags and offsets.
- `round_up_coordinate`: Reads a 16-bit value from a structure, performs bit manipulation and arithmetic to round it up to the nearest multiple of 16, stores the result back, then subtracts another value from the rounded result and stores the difference in the structure.
- `update_state_and_parameters`: Updates state variables based on comparison between two word values and a byte flag.
- `process_table_data_and_update`: Processes table data through a function call, adds the result to a word at offset 24, then updates several parameters including a word at offset 22, another word at offset 38, and sets bytes at offsets 46, 30, and clears a byte at offset 49.
- `update_and_clear_flags`: Updates word-sized parameters based on a global variable and clears specific flags in a structure.
- `process_table_data_and_modify_flags`: Processes table data through a function call, adds the result to a word at offset 24, then updates several parameters including a word at offset 22, another word at offset 38, and modifies bytes at offsets 46, 49, 47, and 8.
- `update_position_data`: Clears a timer field in a structure and modifies position-related fields including x-coordinate, its shifted value, and a difference calculation.
- `calculate_and_store_position`: Calls an external function to read table data, adds it to a coordinate value, then updates position fields including x-coordinate, its shifted value, and a difference calculation.
- `decrease_position_and_update_flags`: Clears a timer field in a structure and decreases an x-coordinate value by two, then updates shifted and difference calculations.
- `process_coordinate_with_table_data`: Calls an external function to read table data, adds it to a coordinate value, then updates position fields including x-coordinate, its shifted value, and a difference calculation.
- `resolve_table_entry`: Adds a value from a structure field to a local variable, then repeatedly calls another routine until the returned value changes, and finally calls a third routine with the final result.
- `apply_offset_and_copy`: Adds a 16-bit value from offset 38 of a structure in a6 to a value from offset 12 of the same structure, then calls another routine with the sum, the constant 228, and a value from offset 76 of the structure.
- `copy_value_into_sequence`: Copies a value from a pointer into a sequence of consecutive word locations a fixed number of times, selecting the destination from a global value.
- `store_indexed_table_word`: Stores the second word of its argument into a table slot selected by the first word, scaled by four.
- `store_shared_color_word`: Stores its word argument into a shared variable.
- `copy_pair_from_indexed_table`: Copies a pair of 16-bit values from an indexed source table into a fixed layout inside a destination buffer, repeating the process in a loop until a counter reaches sixteen.
- `setup_coprocessor_constants`: Clears a global variable, then writes a 16-bit constant and a value of one hundred into two adjacent 32-bit words, and finally stores a 16-bit constant into a global variable.
- `setup_coprocessor_constants_2`: Clears a global variable, then writes a 16-bit constant and a value of one hundred into two adjacent 32-bit words, and finally stores a 16-bit constant into a global variable.
- `setup_coprocessor_constants_set_one`: Sets a global variable to one, then writes a 16-bit constant and a value of one hundred into two adjacent 32-bit words, and finally stores a 16-bit constant into a global variable.
- `set_shared_pointer_sequence`: Assigns three fixed address constants to a shared variable in turn, ending on the first one.
- `init_blitter_slots_and_wait`: Initializes four short-value slots to their maximum value and sets two other global values, then waits until a hardware status register bit clears.
- `run_callbacks_from_linked_list`: Walks a singly linked list from a shared head pointer and passes each node's word and two long fields to a handler.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a6, then returns.
- `copy_adjusted_block`: Computes adjusted source and destination offsets and lengths from a pair of coordinates, then copies a block of words from a source array into a destination array while updating the destination pointer.
- `copy_array_and_adjust_pointer`: Copies ten 32-bit words and one 16-bit word from an input array into a global array, then adjusts a pointer derived from that array and assigns a fallback value when the pointer is null.
- `toggle_and_reload_audio_tables`: Runs once per frame to set the four audio channel volumes and the first sprite pointer, then reads the fire-button and disk status bits from the CIA port to choose the next state.
- `stub_return_only`: Routine consisting only of a return, with no calls, memory access or hardware register use.
- `initialise_word_if_zero`: Stores a fixed default word into a shared variable only when that variable is currently zero.
- `wait_until_shared_flag_clear`: Busy-waits in a loop until a shared variable becomes zero, then returns.
- `copy_block_in_place`: Invokes another routine with two identical structure pointers and a fixed length value.
- `call_helper_with_table_entry`: Looks up a four-byte-stride table entry using the argument as the index, then passes that entry and a shared base value to a helper.
- `init_global_structure`: Initializes a global structure by storing fixed default values at several fixed offsets, including a small 32-bit value from a parameter and several constant words.
- `copy_and_interleave_table`: Copies a block of 64 words from a source table to a destination table, spreading the individual 16-bit words across the destination at a set of fixed offsets.
- `split_and_copy_array`: Splits a 32-bit value into its high and low halves, adds each to a global base, and shifts a second parameter left by four.
- `copy_array_and_adjust_pointer_2`: Copies ten 32-bit words and one 16-bit word from an input array into a global array, then adjusts a pointer derived from that array.
- `init_global_structure_again`: Initializes a global structure by storing fixed default values at several fixed offsets, including a 32-bit value taken from the structure itself.
- `clear_and_copy_blocks`: Clears a block of 16-bit words to zero and then copies that block into several other blocks in a loop.
- `set_shared_constant_word`: Stores one constant word into a shared variable whatever its previous value, through two branches with identical results.
- `set_shared_word_32`: Stores the value 32 into a shared variable in both branches, so the result does not depend on the prior value.
- `clear_global_table_blocks`: It clears two blocks of 16-bit words in a global table and then zeroes a 32-bit value at one of two addresses selected by the argument.
- `clip_region_and_zero_planes`: Checks that the requested column and row lie within fixed limits, and calls a fallback helper when they do not.
- `build_size_lookup_table`: Computes several size and offset values from two input lengths and a flag table, then packs them into a byte lookup table along with a control byte.
- `dispatch_table_by_flags`: Reads a series of small flag fields from a table and, based on which flags are set, looks up and calls a corresponding routine from another table.
- `masks_shifted_words_into_buffer`: Loops over a run of words read from a table selected by the index in d0, shifts each by a count in d6, inverts the result, and ANDs it into three words per iteration at the buffer in a2 (offsets 0, 2 and 256), stepping the buffer by 2 bytes each pass.
- `masks_split_longword_into_two_planes`: Shifts a longword formed from a word read through a table selected by d1 by a count in d6, inverts it, and ANDs its low and high words into two buffers at a2 and a2 plus 512, updating three words in each buffer per iteration.
- `masks_paired_table_words_into_planes`: Combines a word from the table selected by d0 with a word from the table selected by d1 into a longword, shifts it by a count in d6, inverts it, and ANDs the two halves into the buffers at a2 and a2 plus 512 across a loop of word steps.
- `masks_right_shifted_table_words`: Shifts each word read from the table selected by d2 right by a count derived from d6, inverts the result, and ANDs it into three words at the buffer at a2 plus 512 per iteration.
- `masks_two_table_sources_into_planes`: Inverts a left-shifted word from the table selected by d0 and a right-shifted word from the table selected by d2, then ANDs them into the buffer at a2 for one plane and the buffer at a2 plus 512 for the other, over a loop of word steps.
- `masks_right_shifted_longword_into_planes`: Forms a longword from words read through the tables selected by d1 and d2, shifts it right by a count in d6, inverts it, and ANDs its halves into the buffers at a2 and a2 plus 512 across a loop of word steps.
- `combines_three_table_sources_into_planes`: Builds a longword from two words from the tables selected by d0 and d1 and shifts it left, then ORs the low word with a right-shifted word from the table selected by d2, inverts both results, and ANDs them into the buffers at a2 and a2 plus 512 over a loop of word steps.
- `clear_masked_bitplane_rows`: Looks up a pointer from a table indexed by D0 and uses its 16-bit words to build inverted shifted masks by the amount in D6, then ANDs those masks into 16-bit words at pointer A2 across 16 rows, applying each mask to the word at offset 0, 2 and 256 bytes past A2 within each row.
- `bitwise_and_with_shift`: Performs bitwise AND operations between shifted and inverted values from a table and memory locations, storing results at specific offsets in two memory regions.
- `bitwise_and_with_shift_2`: Performs bitwise AND operations between shifted values from two memory locations and stores the results at specific offsets in a target memory area.
- `apply_bitmask`: Processes data from a table through a bitwise operation using a shift value derived from a global variable, applying the result as a bitmask to specific memory locations in a buffer.
- `bitwise_and_mask`: Performs bitwise AND operations between masked values from two memory locations and stores the results at corresponding offsets in a target memory area.
- `clear_masked_bits_in_planes`: Clears the bits of one mask from words in one buffer and the complementary mask from words in a second buffer, across three word positions.
- `frag_move_bra_movem`: Short code fragment that copies the status register to d0, then copies the memory just below a0 (moving a0 down) to the memory at a0, then jumps to another point in the code, then copies the memory at an offset from a6 to the memory at a3 (advancing a3), then copies the memory at an offset from a6 to the memory at a3, then restores saved registers from the stack, then jumps to another point in the code.
- `stub_infinite_loop_only`: Contains only an infinite loop that never exits, with no calls or memory access.
- `save_mask_disable_interrupts`: Increments a global counter if its value is not equal to the value at a preceding memory location, then updates a byte at an offset from that location to zero and writes a value to the interrupt enable register.
- `handle_keyboard_interrupt`: The routine manipulates global variables based on flags, writes a constant to a hardware register, and touches CIAA and custom registers.
- `store_value_toggle_flags`: Stores an input value into a global variable, conditionally writes a byte to a global variable, and toggles bits in a global flag table.
- `update_fire_button_state`: Updates a shared button-state byte from its previous value and sets the idle state when no button bits are present.
- `poll_mouse_state_and_deltas`: Reads mouse movement and the right and middle button state from the hardware registers, and updates shared delta values and a button flag.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_two_port_status_flags`: Sets or clears a direction flag bit for each of two input ports from bits of a shared status byte, calling a helper after each update.
- `set_clear_bits_in_bytes`: Manipulates individual bits in a set of adjacent memory bytes using a shift amount and an input value.
- `clear_memory_write_globals`: Clears a block of memory starting at a fixed address by repeatedly storing zero bytes until a counter reaches its limit.
- `clip_and_draw_horizontal_span`: Clips a line segment against the screen edges, using a horizontal limit of 319 pixels, and draws it through helper calls.
- `fill_memory_block_with_pattern`: Fills a block of memory with a repeating pattern, writing several fixed values to specific offsets of each entry.
- `compute_offsets_and_call_helper`: Executes a sequence of 19 instructions that manipulates registers and memory operands derived from the structure in a6 and then calls the column-buffer helper routine to copy sprite word pairs.
- `advance_digit_counter_once`: Advances a1 by one word, then repeatedly subtracts an address from d0 while it is at least that value, incrementing the byte at a1 once per subtraction and branching back to the increment step until d0 is below the limit, then returns through a branch to an earlier address.
- `advance_digit_counter_once_2`: Advances a1 by one word, then repeatedly subtracts an address from d0 while it is at least that value, incrementing the byte at a1 once per subtraction and branching back to the increment step until d0 is below the limit, then returns through a branch to an earlier address.
- `frag_addq_cmp_bmi_sub_bra`: Short code fragment that adds 1 to a1, then compares d0 with 10000, then branches if the last result was negative, then subtracts 10000 from d0, then adds 1 to the memory at a1, then jumps to another point in the code.
- `adds_hundreds_to_counter_byte_2`: Advances a1 by one word and subtracts 1000 from d0 while d0 is at least 1000, incrementing the byte at a1 once for each subtraction.
- `adds_hundreds_to_counter_byte`: Steps the address in a1 forward by one, then subtracts 100 from the word in d0 while it is at least 100 and adds one to the byte at the address in a1 for each subtraction.
- `increments_bytes_per_ten_units`: Advances the address in a1 by one, then repeatedly subtracts 10 from the word in d0 while it is at least 10, adding one to the byte at the address in a1 for each subtraction.
- `increment_byte_at_pointer_count`: Adds 1 to the address in a1, then while the word in d0 is nonzero it decrements d0 and adds 1 to the byte at the address in a1, looping back to the start of the loop until d0 reaches zero.
- `copy_bytes_from_fixed_table`: Copies a block of bytes from a fixed table into the memory at a0, reading the table backwards from a computed start offset set by d1, and returns once the count in d1 underflows.
- `convert_nibbles_to_hex_digits`: Converts the low nibble of each 4-bit group of the 32-bit value in d0 into a character from a fixed lookup table and stores eight of them, most significant last, into the buffer at offset 7 down to 0 from a1 relative to the pointer passed on the stack.
- `run_sequence_and_return_zero`: Clears a shared variable and calls a fixed sequence of helpers.
- `initialize_global_sequence`: Sets a series of values in a global variable and executes a loop that calls another routine multiple times.
- `copy_name_uppercase_skipping_dots`: Fills a ten-byte field with spaces, then copies a source string into it.
- `scan_buffer_against_table`: Walks through a buffer in fixed-size steps, comparing each entry against a table and returning early when a matching or empty entry is found.
- `copy_block_with_chunk_stepping`: Copies up to 1024 bytes from a fixed source into a destination.
- `compute_scaled_index_offset`: Computes a word-sized offset from a shared base and the argument, scaling the index by two.
- `divide_word_by_shared_value`: Divides a 16-bit argument by a shared divisor and forms the quotient and remainder, which are passed to helper routines.
- `set_shared_byte_to_243`: Stores the value 243 into a shared variable.
- `set_shared_byte_to_247`: Stores the value 247 into a shared variable.
- `read_disk_track_sectors`: Computes a track position from registers, sets disk DMA parameters in the custom chip, and enters a loop that copies 512-byte blocks of data from a source to a destination buffer, incrementing a global byte value until a block is complete.
- `decode_mfm_sector_data`: Scans a raw track buffer for the disk sync pattern, then decodes each sector's odd and even MFM bit streams into bytes.
- `combine_mfm_odd_even_bits`: Combines the odd and even bit streams held in a pair of longwords using a mask, and returns the decoded value.
- `stub_return_stack_value`: Returns an eight-byte value read from the stack, with no other work.
- `return_null_value`: The routine is empty and returns a null value to the caller.
- `update_cia_registers`: Saves registers, clears and sets bits in the CIAA register, and enters a loop that calls other routines to increment or decrement a global byte based on bitwise comparisons of d0 and the global byte.
- `pulse_control_byte_with_delay`: Sets and clears bits of a control byte in a fixed sequence, then runs a delay loop of 3584 iterations.
- `set_control_bits_delay`: Clears one bit and sets another in a control byte, then runs the same delay loop of 3584 iterations.
- `compare_and_dispatch_counters`: Reads a 16-bit global variable into d0 and compares it against -1; if equal, calls another routine.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bsr_clr_btst_bne_rts`: Short code fragment that copies 246 to the memory at a6, then copies 247 to the memory at a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_move_beq_subi_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then copies 246 to the memory at a6, then copies 247 to the memory at a6, then subtracts 1 from a fixed memory address, then calls another routine, then returns.
- `frag_movem_move_cmp_beq_dbra_rts`: Short code fragment that saves registers on the stack, then copies 245 to d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `process_input_and_check_values`: Reads a 16-bit global variable into d0 and compares it against 82; if not equal, stores bytes 244 and 245 through a6, increments the global variable by one, calls another routine, and returns.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `reset_global_and_call_helper`: Clears a shared variable and calls a helper routine.
- `load_name_table_entries`: Calculates a destination buffer address based on a maximum length found in a table, then copies a series of name entries into that buffer.
- `initialize_audio_channels`: Performs a series of loops and assignments to populate a table with values from other memory locations and interacts with audio hardware registers.
- `load_audio_channel_records`: Fills the four audio channel records with a sample pointer, length, period and volume taken from a table.
- `compare_channel_target_value`: Copies a 12-bit value from a channel record into a field and sets a flag when it is below a stored target.
- `apply_audio_effect_step`: Reads the effect code from a channel's control word and updates the period or volume field by one step.
- `initialise_audio_dma_once`: When a shared flag is clear and a second condition holds, it calls two helpers, sets the audio pointers and the audio control registers, and marks the flag set.
- `poll_interrupt_request_flag`: Checks a shared bit and, when it is set, updates a pair of shared flags and calls a helper.
- `repeat_helper_six_times`: Calls a helper six times in a loop and returns, with no other work.
- `stub_infinite_loop_on_field`: Loops forever on a comparison of a record byte with itself, which is always true, so the routine never returns.
- `set_audio_channel_period`: Clears a global variable, writes a fixed period value to the first audio channel period register and sets a control byte.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `perform_signed_division_with_negation`: Performs signed division of two 32-bit values, handling negative results by negating the dividend when necessary and incrementing a counter, then calls another routine to complete the operation.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32_by_32_unsigned`: Performs unsigned division with a 16-step shift-and-subtract loop, returning the quotient and the remainder.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `stub_infinite_loop_only_2`: Contains only an infinite loop with no effective work, so control never returns to the caller.
- `stub_infinite_loop_only_3`: Contains only an infinite loop, so control never returns to the caller.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `stub_bad_instruction_data`: The bytes at this address do not decode to a valid instruction, so there is no routine to describe.
- `empty_routine`: This routine contains no executable instructions and performs no operations.
- `empty_routine_2`: This routine is empty and contains no executable instructions.
- `stub_bad_instruction_data_2`: The listing counts many instructions here, but the bytes do not decode to a valid instruction from the start, so this is data rather than a routine.
- `encode_run_length_data`: This routine processes data to implement run-length encoding by identifying sequences of identical bytes.
- `null_routine`: This routine is empty and contains no valid instructions.
- `null_operation_placeholder`: The routine is empty and contains no executable instructions.
- `return_from_subroutine`: The routine is empty and contains no valid instructions.
- `clear_status_flags`: The routine is empty and performs no operations.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `return_from_mouse_poll`: This routine is empty.
- `calculate_mouse_delta_offset`: This routine is empty.
- `empty_routine_3`: The routine contains no valid instructions and performs no operations.
- `return_from_subroutine_7`: The routine performs a single instruction to return control to the calling function.
- `abort_execution`: The routine contains no valid instructions and terminates the current execution flow.
- `calculate_pixel_offset`: Calculates a memory offset based on sprite coordinates to facilitate clipping and drawing.
- `write_word_to_memory`: The routine writes a 16-bit word from a register into a memory location specified by a pointer.
- `return_from_subroutine_2`: The routine consists of a single instruction that exits the current function and returns control to the caller.
- `return_from_subroutine_3`: The routine performs a single return instruction to exit the current function.
- `empty_routine_4`: This routine contains no valid executable instructions and performs no operations.
- `empty_routine_5`: The routine contains no valid instructions and is empty.
- `update_global_timing_state`: This routine is empty due to corrupted instruction data at the entry point.
- `clamp_value_to_one`: Ensures a global variable is constrained to a value of zero or one.
- `return_from_subroutine_4`: The routine consists of a single return instruction that exits the current function and returns control to the caller.
- `update_record_position_table_2`: The routine is empty and contains no valid executable instructions.
- `empty_routine_6`: This routine contains no executable instructions.
- `empty_routine_7`: The routine contains no valid executable instructions and performs no operations.
- `empty_routine_8`: The routine contains no executable instructions.
- `extract_digit_from_value`: Calculates a single decimal digit from a numeric value using division and modulo operations.
- `process_bitplane_data`: This routine performs bitwise operations to manipulate or extract data from multiple bitplanes.
- `halt_execution`: The routine contains no valid instructions and terminates the control flow immediately.
- `wait_for_vblank`: The routine is empty and performs no operations.
- `return_from_interleave`: The routine is empty and serves only to return from the calling procedure.
- `return_from_interleave_2`: The routine is empty and performs no operations before returning to the caller.
- `return_from_subroutine_5`: The routine consists of a single instruction that returns control to the caller.
- `extract_bitplane_pixel`: Extracts a single bit from a source buffer using a bitmask and shifts it to prepare for bitplane composition.
- `extract_bitplane_pixel_2`: This routine is called during bitplane decoding to isolate and retrieve a single bit from a specific bitplane data stream.
- `update_timer_state`: The routine is empty due to corrupted instruction data at the entry point.
- `empty_routine_11`: This routine contains no valid instructions.
- `return_from_subroutine_6`: The routine is empty and consists only of a single instruction that terminates execution or returns control.
- `empty_routine_9`: The routine contains no valid executable instructions.
- `extract_bitplane_data`: The routine performs bitwise operations to isolate specific bits from a source value.
- `validate_memory_bounds`: The routine performs a comparison between a register and a memory address to check if a value falls within a specific range.
- `abort_execution_2`: The routine performs no operations and terminates the execution flow immediately.
- `return_empty_routine`: The routine contains no executable instructions and performs no operations.
- `empty_routine_10`: This routine contains no valid instructions and performs no operations.
- `nop_instruction`: The routine contains a single instruction that does not perform any operation or change the state of the processor.
- `execute_invalid_instruction`: The routine consists of a single byte of data that does not form a valid instruction.
- `clear_memory_block`: This routine is empty.
- `nop_placeholder`: This routine is empty and consists of a single instruction that does not perform any operations.
- `halt_execution_2`: The routine contains no valid executable instructions and terminates the control flow immediately.
- `return_from_audio_initialization`: This routine is empty and serves only to return control to the caller after the audio DMA setup is complete.
- `fetch_indirect_map_attribute`: Retrieves a byte from a memory location indexed by a value found in a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_with_oris`: Contains a large data table consisting of many instructions that perform bitwise OR operations with zero on data registers.
