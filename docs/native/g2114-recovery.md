# Game 2114 (walker (1993)(psygnosis)(disk 1 of 3)[cr scx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02114). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2716000 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 318 of 318 named (0 author symbols), 318 of 318 described (65 by rule, 73 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2173 of 2173 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 16892 bytes, 89 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7533 of 7539 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 36930 |
| code | 26660 |
| data | 1802111 |
| padding | 7035 |
| unused | 843264 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:WALKTRO | 4 | 2483 | 51 |
| startup | 1 | 882 | 62 |
| Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1330 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 885 | 81 |
| code (raw code file, load address unknown) | 1 | 1949 | 89 |

## Cases handled

- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf: file game/ends.ppc (header 156222 bytes, blocks hold 20962): its blocks are judged as raw blocks outside the filesystem
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/logodd.ppc: high-entropy data file (7.98 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/nwalkedd.ppc: high-entropy data file (7.99 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/nwalkedd.ppd: high-entropy data file (7.99 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/gmanagdd.ppp: high-entropy data file (7.89 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/nwalkedd.ppp: high-entropy data file (7.96 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/nwlevdd.ppc: high-entropy data file (7.98 bits/byte), classified as packed data
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:game/nwlevdd.ppp: high-entropy data file (7.96 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev2/nwlev2.ppc: high-entropy data file (7.96 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev2/nwlev2.ppp: high-entropy data file (7.97 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev3/nwlev3.ppc: high-entropy data file (7.99 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev3/nwlev3.ppp: high-entropy data file (7.99 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev4/nwlev4.ppp: high-entropy data file (7.98 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf:nwlev4/nwlev4.ppc: high-entropy data file (7.97 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf:nwlev1/nwlev1.ppc: high-entropy data file (7.95 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf:nwlev1/nwlev1.ppp: high-entropy data file (7.97 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf:game/ends.ppd: high-entropy data file (7.98 bits/byte), classified as packed data
- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf:game/speech.ppp: high-entropy data file (7.96 bits/byte), classified as packed data
- 7 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- walker (1993)(psygnosis)(disk 1 of 3)[cr scx]/Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:s/code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 12 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 11 immediate, 1 displacement
- walker (1993)(psygnosis)[cr flt](disk 2 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 2 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- walker (1993)(psygnosis)[cr flt](disk 3 of 3)/Walker (1993)(Psygnosis)[cr FLT](Disk 3 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 5 packed track region(s), 164352 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `update_render_parameters_and_expand` (runtime segment an address): Initializes a memory region with a specific pattern using a loop, then performs a series of conditional updates to a structure in a6. Kind: disk hardware/track check. Pass path: the loop continues or the routine completes normally without triggering a crash/reset/sabotage.

## Functions


### Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:WALKTRO

- `initialize_hardware_at_entry`: Program entry routine that disables multitasking around opening graphics.library through the exec library calls.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into (a6).
- `service_fire_button_interrupt`: Interrupt-style handler reached through a vector stored in data.
- `tiny_ori_2`: Small routine of 1 instruction that merges 0 into d0.
- `advance_ring_indices_and_accumulate`: Advances two ring-buffer offsets and recomputes two stored values from table entries shifted right by nine bits.
- `tiny_subi`: Small routine of 1 instruction that subtracts 0 from d0.
- `initialize_tables_with_stride`: Fills a 31-entry table of 32-bit values that rise by 680 per step, then makes helper calls.
- `reset_tables_with_stride`: Has the same body as the initialisation routine at the neighbouring address: fills a 31-entry table with a 680 step, makes helper calls, then clears a 98-entry word table with helper calls for each entry.
- `rotate_three_buffer_pointers`: Rotates three stored buffer pointers, updates a pointer pair, then waits while a status bit in one structure is set.
- `advance_position_and_fill_pointers`: Advances a counter and, when the counter reaches seven, sets a flag instead.
- `set_status_and_refresh_entries`: Sets the high bit of a status byte held in an address register, advances a ring index, and refreshes eight entries.
- `refresh_entries_with_status_set`: Has the same body as the neighbouring routine: sets the high bit of a status byte, advances a ring index, and refreshes eight entries from the lookup table.
- `tiny_ori_3`: Small routine of 1 instruction that merges 128 into (a4).
- `refresh_entries_without_status`: Refreshes the same eight entries from the lookup table without setting the status bit.
- `refresh_entries_single_lookup`: Refreshes eight entries from the lookup table, storing address halves and copying three lookup words into each entry's trailing fields.
- `wait_then_program_blitter`: Waits until the blitter-busy bit in the DMA status register is clear, then writes control and mask words and two address fields into the chip register block.
- `program_blitter_and_copy_block`: Waits for the blitter-busy bit to clear, writes control and mask words, then copies a run of table values into a memory region at descending offsets.
- `store_registers_to_table_unrolled`: Saves the eight data and six address registers onto the stack, then stores the same sixteen register values into sixteen consecutive longwords of a table at descending offsets, repeating the store for a long run of values.
- `transform_triplets_to_points`: Advances three ring-buffer indices, reads table entries at those indices and builds several fixed-point coefficients from pairs of them.
- `compute_face_shade_entries`: Waits until the blitter-busy bit is clear, then sets fields in the chip register block.
- `store_clamped_face_values`: Waits until the blitter-busy bit clears, sets the same chip register fields as its neighbouring routine, then walks the record list.
- `tiny_ori_4`: Small routine of 1 instruction that merges 31 into d0.
- `clip_and_setup_line_draw`: Orders two endpoints and clips the segment against two horizontal limits using interpolated intersections.
- `clip_and_setup_line_unmasked`: Performs the same clipping and line-term calculation as its neighbouring routine, but takes the endpoint values without the low-bit masking.
- `setup_unclipped_line_draw`: Orders two endpoints without any clipping, computes the octant and step terms of the line, and writes them to blitter-style chip registers.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `store_helper_words_in_loop`: Loops a count from a data register, calling a helper on each pass and storing its word result at the address held in an address register.
- `copy_word_then_fill_loop`: Copies one word from the source address register to the destination, then loops a count, calling a helper on each pass and storing its word result at the destination.
- `fill_word_pairs_from_helper`: Loops a count, calling a helper on each pass and writing its word result into two consecutive words at the address register.
- `process_packed_nibble_triples`: Reads a packed 12-bit value from the table pointed to by a0, splits it into three 4-bit fields, calls a helper to step each field one move toward its target, then stores the resulting word into two consecutive words at the address pointed to by a1 before looping until the counter in d7 is exhausted.
- `step_three_nibbles_toward_target`: Splits a 12-bit value into three four-bit fields and moves each field one step toward its corresponding target value held in other registers.
- `accumulate_pairs_and_set_bits`: On the first call with a zero flag it initialises a pair table.
- `advance_offset_and_reload_stream`: Advances a stored offset by 368 and, when it passes its limit, resets it and reads a fresh byte stream.
- `compute_scaled_pair_differences`: Walks two paired tables of 32-bit values and stores the shifted-right-by-four difference of each pair in a destination table.
- `recompute_scaled_pair_differences`: Has the same body as the neighbouring routine: stores the shifted-right-by-four differences of paired table values into a destination table, with the loop count taken from a data register.
- `decode_byte_stream_into_entries`: Reads a byte stream until a zero byte.
- `clear_init_flag`: Clears a global flag that marks the pair table as initialised, then returns.
- `load_next_text_glyph_columns`: Once every sixteen calls it reads the next text byte, converting values above 96 to uppercase by subtracting 32, and fills three buffers of 14 entries from a character table.
- `reset_pointer_list_after_scan`: Scans a byte table for the first entry above a running threshold.
- `clear_audio_dma`: The routine writes to the four audio volume registers and to the DMA control register, setting the audio channels off and clearing DMA enables.
- `advance_audio_tick_state`: Advances a tick counter, and on the wrap runs a short delay and writes eight pointer words into the custom chip audio channel registers.
- `update_audio_channel_effects`: Calls four helpers, then reads a command word and branches on its low nibble.
- `process_tracker_channel_row`: Reads a packed command word for one channel when its state is empty, then loads a sample pointer, length, volume and period from tables for a non-zero instrument.
- `apply_tracker_effect_command`: Applies one effect command to a channel state.
- `copy_channel_word_to_register`: Copies one 16-bit field from a channel state record into a register-block field and returns.
- `find_target_period_entry`: Searches a per-instrument table of 16-bit period values for the first entry above the channel's current period, stepping back one entry when a flag bit is set.
- `slide_channel_value_toward_target`: Moves a stored channel value toward its target by a per-tick increment, clearing the target once it is reached.
- `apply_waveform_offset_to_register`: Computes an offset from a phase counter using one of three waveform modes selected by two bits: a table lookup, a signed ramp, or a constant.
- `interpret_channel_effect_code`: Calls a helper, then reads the low nibble of a channel command byte as an effect code.
- `store_low_nibble_parameter`: Copies the low four bits of a parameter byte into a state byte of the channel record and returns.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### startup

- `run_program_entry_sequence`: Program entry routine that calls a helper and compares its result with 31.
- `mark_data_region`: The routine contains no executable instructions; the bytes at this location are data rather than code, so there is nothing for it to do.
- `return_zero_handler_value`: Returns zero without any other work.
- `return_zero_callback_value`: Returns zero without any other work.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_routine`: This routine is empty; it performs no operations and returns immediately.
- `clear_state_and_run_setup`: Clears a run of 91 bytes in a structure, then runs a chain of helpers that stop at the first failure.
- `open_workbench_when_flagged`: Calls three helpers, then calls the intuition library's OpenWorkBench through a library vector when a flag bit is set.
- `probe_dos_file_handle`: Opens a file through the DOS library and, when the handle is valid, passes it to a second DOS call before closing it.
- `parse_hunk_records_into_buffer`: Walks AmigaDOS hunk records, returning at once unless the first word is the header type.
- `load_hunk_code_records`: Walks AmigaDOS hunk records, skipping relocation records by their stored count and copying code record contents into the destination.
- `return_empty_gap_routine`: Contains only a return with no operations.
- `copy_counted_long_block`: Reads a count from the first long of a source block, then copies that many longs following it into the destination pointer.
- `scan_hunk_and_copy_code`: Walks hunk records by their stored lengths until it reaches a code record, then copies that record's longs into the destination.
- `accumulate_through_pointers`: Reads a marker value and, when it matches a specific constant, adds a base register to a pointed-to value and stores the sum back through the same pointer.
- `return_stack_value_unchanged`: Returns the value taken from the stack without changing it, so it has no effect.
- `return_stack_value`: Returns the value held at the top of the stack to its caller without modifying it.
- `run_three_checks_then_cleanup`: Calls a helper, and if it returns zero calls a second helper and then a third.
- `own_blitter_and_forbid`: Calls the graphics library's OwnBlitter through a vector in the caller's structure, then calls exec's Forbid through the exec base held in a global slot.
- `permit_and_disown_blitter`: Calls exec's Permit through the exec base held in a global slot, then calls the graphics library's DisownBlitter through a vector in the caller's structure.
- `call_disable`: Library stub: loads its arguments and the exec library base, calls Disable and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `reset_registers_and_jump`: Calls two helper routines, stores a routine address into a global variable, triggers a processor trap, and writes reset values into custom chip registers.
- `reset_cia_and_custom_registers`: Writes interrupt and DMA reset values through the custom chip base register, zeroes a block of 32 words, and then calls through a jump table the decompiler could not recover.
- `display_intuition_beep`: Calls the intuition library's DisplayBeep through a vector in the caller's structure and returns the register value unchanged.
- `count_and_invoke_routine`: It counts the characters in a null-terminated string and, when the count is zero, returns a fixed nonzero code.
- `invoke_two_routines_checked`: Checks a stack value and, when nonzero, invokes a routine from a structure twice.
- `write_two_chunks_checked`: Makes two calls through the DOS Write vector, returning 16 if the first fails, 24 if the second fails, and zero when both succeed.
- `write_one_chunk_checked`: Makes one call through the DOS Write vector and returns 24 when it fails, or zero when it succeeds.
- `return_stack_value_callback`: Returns the value taken from the stack without changing it, so it has no effect.
- `store_request_and_autorequest`: Saves a word from the caller's structure and a second argument into global slots, then calls the intuition library's AutoRequest through a vector in that structure.
- `tiny_ori_ori_ori`: Small routine of 3 instructions that merges 0 into d1, then merges 13 into d6, then merges 0 into d0.
- `call_intuition_auto_request`: Saves the registers, copies the two incoming arguments into d2 and d3, zeroes d0 and d1, loads the intuition library base from a5, calls the AutoRequest routine at offset -348, copies the result into d1, restores the registers, and returns that result.
- `conditionally_call_via_structure`: Checks a register value and, when nonzero, calls a routine looked up through a structure held in a register.
- `validate_size_arguments`: Returns error code 21 when the second argument is zero or negative, zero when the first argument is below 42, and error code 22 otherwise.
- `check_result_and_store`: Calls a routine through a global structure and inspects a field of its result.
- `invoke_table_routine_conditionally`: Reads a pointer from a global table and calls the routine it references.
- `poll_task_message_slot`: Calls exec's FindTask, and if a field of the returned task is zero it calls FindTask again and then GetMsg.
- `open_three_libraries`: Opens three libraries through exec's OpenLibrary, storing each base in the caller's structure.
- `close_stored_libraries`: Closes each of up to three stored library bases through exec's CloseLibrary when its pointer is nonzero, clearing each stored pointer after closing.
- `open_misc_resource_and_setup`: Opens the misc resource through exec's OpenResource, storing it and returning error 4 when that fails.
- `allocate_misc_resources`: Claims two misc resources through the first entry of the misc resource vector, recording each claim in a flag byte.
- `claim_misc_resource_pair`: Claims two misc resources through the first entry of the misc resource vector, recording each claim in a flag byte.
- `allocate_potgo_resource`: Opens potgo.resource through exec's OpenResource and returns error 7 when it is missing.
- `run_three_setup_helpers`: Calls three helpers in sequence and returns, with no checks on their results.
- `free_misc_resources`: For each misc resource whose claim flag byte is set, calls the resource's release entry at offset minus 12 and clears the flag.
- `free_misc_resource_pair`: Releases two misc resources through the release entry at offset minus 12 for each claim flag byte that is set, clearing each flag as it goes.
- `free_potgo_bits`: When the potgo claim value is nonzero, clears it and calls the potgo resource's release entry at offset minus 12.
- `remove_named_device_if_present`: Disables multitasking, looks up a named node with exec's FindName, removes it with RemDevice when it is found, and then re-enables multitasking.
- `install_interrupt_servers`: Copies three stored values from the caller's structure and removes an existing interrupt server through exec when one is set.
- `remove_interrupt_servers_and_release`: Removes an interrupt server through exec's RemIntServer when its flag is set, then calls exec's entry at offset minus 12 for two further flagged blocks.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `store_result_or_return_value`: Checks a field of a structure and, when nonzero, calls a routine through a global structure and stores its result into another structure field.
- `allocate_memory_then_continue`: Has the same body as the neighbouring allocation routine: allocates a memory block through exec's AllocMem when a size field is nonzero, returns error 32 on a null result, and otherwise passes control to a helper.
- `allocate_blocks_with_checks`: Calls a helper to allocate memory for a block whose size field at offset 4 is nonzero, storing the returned pointer at offset 112, then does the same for the block whose size field at offset 16 is nonzero, storing its pointer at offset 116.
- `find_region_with_free_size`: Walks the list of memory regions from a global root and returns the free size of the first region whose attribute flags match and that is large enough for the requested size.
- `record_memory_stats_and_allocate`: Records four values from exec's AvailMem into the caller's structure, then allocates optional blocks through AllocMem.
- `allocate_three_optional_blocks`: Allocates up to three optional blocks through AllocMem, storing each pointer and returning error 12, 13 or 14 for the first allocation that fails.
- `allocate_two_optional_blocks`: Allocates up to two optional blocks through AllocMem, storing each pointer and returning error 13 or 14 when one fails.
- `allocate_final_optional_block`: Allocates one optional block through AllocMem when its size field is nonzero, storing the pointer and returning error 14 when it is null.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `free_five_memory_blocks`: Frees up to five stored memory blocks through exec's FreeMem, clearing each stored pointer after it is released.

### Walker (1993)(Psygnosis)(Disk 1 of 3)[cr SCX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_and_process`: Initializes memory locations with sequential values, calls other routines multiple times, clears memory regions, and performs additional processing operations before returning.
- `load_and_store_data`: Loads three longwords from a memory location, stores the first one at offset 8, moves the second and third to the original location, then writes multiple values to global variables based on a bit test result.
- `frag_lea_cmpi_bne_move_bra`: Short code fragment that loads the address of a fixed memory address into a1, then compares a fixed memory address with 7, then branches if the last result was not zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `calculate_and_copy_values`: Performs arithmetic operations on word values from tables, updates counters and accumulators, divides values, and copies calculated results into a structure through a loop with decrementing counter.
- `update_bitmasks_and_structure`: Sets a bit in a byte at offset 496 of a structure and in a global variable, clears specific bits in two words at offsets 0 and 1 of that structure, writes a value to a memory location, and then writes several values to a structure based on a bit test result.
- `save_context`: Saves the processor context registers and state information to a structure, including program counter and stack pointer values, then waits for a specific bit in a control structure to clear before returning.
- `transform_vector_matrix`: Calculates a 3x3 transformation matrix by performing cross-products and arithmetic on three 16-bit values retrieved from a table, then uses this matrix to transform a series of 3D vectors through multiplication and division, storing the resulting coordinates back into a table.
- `process_coordinate_cross_product`: Sets several pointers and global values, then enters a loop that reads indices from a table, fetches coordinate pairs from a table in a6, calculates the difference between cross products of these coordinates, and if the result is non-positive, calls another routine to update a destination table.
- `update_interpolated_data`: Calculates a value by dividing a negative d5 by the high word of a global variable, clamps it to 50, and copies a word from a source table at a calculated offset to two different locations in a destination table, then enters a loop that processes a list of indices and calls another routine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `filter_and_update_coordinates`: Initializes several pointers and global values, then enters a loop that reads indices from a table, fetches coordinate pairs from a table in a4, calculates the difference between cross products, and if the result is non-negative, writes a scaled value to a destination table and calls another routine.
- `write_scaled_index`: Calculates a value by shifting d5 right by 4, clamps it to 50, and writes the result multiplied by 2 to a destination table at an offset derived from d7, then enters a loop that processes a list of indices and calls another routine.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `interpolate_coordinate_range`: Performs linear interpolation between two coordinate pairs based on a global value and updates the resulting values.
- `interpolate_and_update_coordinates`: Performs linear interpolation between two points based on a global value and updates a structure in a6 with the resulting coordinate data, including calculated offsets and bit-packed values.
- `calculate_coordinates`: Performs coordinate calculations using bit manipulation and arithmetic operations to determine positions, stores results in memory locations, and handles conditional processing based on flags.
- `process_tile_data`: Processes tile data by extracting and masking word values from a source pointer, then calling another routine with the processed data before storing results back to memory.
- `copy_and_process_words`: Copies word values from one memory location to another while applying bit masking operations to extract specific components, then calls a processing routine and stores the result.
- `process_and_store_data`: Processes data by extracting and masking word values, calling a processing routine, then storing the results to two consecutive memory locations before decrementing a loop counter.
- `duplicate_and_process`: Duplicates processed word values by copying them to two consecutive memory locations after applying bit masking and calling a processing routine, then decrements a loop counter.
- `frag_move_andi_cmp_beq_bgt_addq_bra`: Short code fragment that copies d0 to d1, then copies d0 to d2, then masks d0 with 15, then masks d1 with 240, then masks d2 with 3840, then compares d0 with d3, then branches if the last result was zero, then branches if the comparison was greater, then adds 1 to d0, then jumps to another point in the code.
- `frag_subq_cmp_beq_bgt_addi_bra`: Short code fragment that subtracts 1 from d0, then compares d1 with d4, then branches if the last result was zero, then branches if the comparison was greater, then adds 16 to d1, then jumps to another point in the code.
- `frag_subi_cmp_beq_bgt_addi_bra`: Short code fragment that subtracts 16 from d1, then compares d2 with d5, then branches if the last result was zero, then branches if the comparison was greater, then adds 256 to d2, then jumps to another point in the code.
- `frag_subi_or_rts`: Short code fragment that subtracts 256 from d2, then merges d2 into d0, then merges d1 into d0, then returns.
- `update_render_parameters_and_expand`: Initializes a memory region with a specific pattern using a loop, then performs a series of conditional updates to a structure in a6.
- `setup_render_parameters`: Sets up rendering parameters by writing specific values to memory locations, performs conditional checks on flags, and updates various graphics-related registers before returning.
- `calculate_differences`: Calculates differences between corresponding values from two memory regions, shifts the results right by four bits, and stores them in a third memory region while decrementing a loop counter.
- `expand_bitmask_to_coordinate_table`: Reads a sequence of bytes from a table, converts each byte into a series of 8-bit character values via a nested loop, and then expands these values into a larger table of coordinate pairs based on bitwise flags.
- `update_and_process_data`: Updates data by performing bit tests and arithmetic operations, stores results in memory, handles loop control with decrementing counters, and performs conditional processing based on comparisons.
- `frag_move_rts`: Short code fragment that copies 27580 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_not_add_lea_movea_jsr_bra`: Short code fragment that copies a0 to a fixed memory address, then inverts d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `find_max_byte_in_table`: Scans 128 bytes starting at offset 952 of a global structure pointed to by an absolute address, finding the maximum byte value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.
- `frag_move_lea_jsr_cmp_beq_tst_bne_rts`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5, then loads the address of a fixed memory address into a5, then calls another routine, then compares d0 with 31, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `copy_and_jump_to_routine`: Calls a routine and stores the result in a global variable, then if the result is zero, calls another routine, performs a byte-wise copy from a source at offset 108 of the structure in a5 to a destination at offset 116 of the structure in a5 using a loop, and finally jumps to the address at offset 112 of the structure in a5.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_movea_moveq_rts`: Short code fragment that merges 0 into d0, then copies an address to a0, then loads 0 into d0, then returns (3 times in a row).
- `clear_state_and_run_setup_2`: Clears 90 bytes starting at offset 40 of the structure in a5 using a loop, then executes a sequence of four helper routines that stop at the first non-zero result.
- `call_library_function_if_flagged`: Calls three routines in sequence, then checks if bit 4 is set in a value at offset 36 of the structure pointed to by a5; if set, it calls a function via a pointer at offset 44 of that structure, then calls a final routine before returning.
- `call_library_and_branch`: Calls a library function at an offset from a base pointer found in a structure, and if the result is zero, sets d0 to 33 and branches to another location; otherwise it sets d0 to 33 and branches to another location.
- `call_library_conditionally`: Calls a library function at an offset from a base pointer found in a structure, and if the result is negative, calls another library function at a different offset from the same base pointer before returning a specific value.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `frag_movem_move_cmp_beq_adda_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 1011, then branches if the last result was zero, then adds d1 to a0, then jumps to another point in the code.
- `frag_bsr_move_cmp_beq_bra`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 1001, then branches if the last result was zero, then compares d0 with 1004, then branches if the last result was zero, then compares d0 with 1010, then branches if the last result was zero, then jumps to another point in the code.
- `frag_addq_rts`: Short code fragment that adds 4 to a0 (5 times in a row), then returns.
- `frag_bsr_move_subq_bne_bra`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_addq_lsl_adda_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d7, then adds 8 to a0, then shifts d7 left by 2, then adds d7 to a0, then jumps to another point in the code.
- `accumulate_offset_values`: Reads a count and a marker from a list in a0; if the marker matches 972, it loops a specified number of times, adding the value in a1 to values located at offsets determined by subsequent entries in the list.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `execute_conditional_subroutines`: Copies d0 to d1, calls three different routines sequentially, and only continues to the next call if the previous routine returned zero.
- `frag_jsr_movem_rts`: Short code fragment that calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a5 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a5, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies a5 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a5, then copies the memory at an offset from a5 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `call_disable_2`: Library stub: loads its arguments and the exec library base, calls Disable and returns its result to the caller.
- `call_enable_2`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `initialize_hardware_and_memory_2`: Calls two routines, loads a value from a global variable into a0, sets a0 to a constant, stores that constant into the global variable, and then executes a trap.
- `initialize_hardware_and_memory`: Sets specific hardware registers for CIAA and CIAB, modifies a value at an offset in a structure, and clears a 32-word block of memory starting at an offset in a structure before jumping to a location in a register.
- `frag_movem_movea_suba_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a6, then subtracts a0 from a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_tst_beq_addq_bra`: Short code fragment that saves registers on the stack, then copies d2 to a0, then loads 0 into d3, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d3, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d3, then branches if the last result was not zero, then loads 15 into d0, then jumps to another point in the code.
- `frag_move_movea_jsr_tst_bpl_moveq_bra`: Short code fragment that copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to a6, then copies a5 to the stack, then calls another routine, then copies the top of the stack to a5, then tests d0, then branches if the last result was not negative, then loads 16 into d0, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_tst_bpl_bra`: Short code fragment that copies an address to d2, then loads 1 into d3, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to a6, then calls another routine, then tests d0, then branches if the last result was not negative, then loads 24 into d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `store_return_address_and_call_intuition`: Saves the caller's registers, stores a value from a pointer in a structure and the current return address into two global variables, sets up arguments and calls a function via a vector at offset 68 in a structure pointed to by an offset of 44 in the structure pointed to by a5, then restores the registers and returns.
- `frag_movem_tst_beq_bpl_moveq_bra`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was zero, then branches if the last result was not negative, then loads 25 into d0, then jumps to another point in the code.
- `calculate_and_call_library_function`: Performs arithmetic operations on input values to calculate an address offset, sets up parameters for a library function call, and executes the function.
- `frag_movem_tst_beq_bpl_moveq_bra_2`: Short code fragment that saves registers on the stack, then tests d1, then branches if the last result was zero, then branches if the last result was not negative, then loads 21 into d0, then jumps to another point in the code.
- `frag_cmpi_ble_moveq_bra`: Short code fragment that compares d0 with 41, then branches if the comparison was less or equal, then loads 22 into d0, then jumps to another point in the code.
- `frag_subq_mulu_lea_moveq_movem_rts`: Short code fragment that subtracts 1 from d0, then multiplies d0 by 64 (unsigned), then loads the address of a location in the code into a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `poll_task_message_slot_2`: Saves a5, loads the task list base from a global variable, and calls FindTask; when the returned task has a zero field at offset 172 it calls FindTask again and then GetMsg, storing the resulting message pointer at offset 72 of the caller's structure, and always returns zero.
- `frag_move_lea_moveq_movea_jsr_bne_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a1, then loads 33 into d0, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a5, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 1 into d0, then returns.
- `frag_move_lea_moveq_movea_jsr_bne_rts_2`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a1, then loads 33 into d0, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a5, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 2 into d0, then returns.
- `frag_move_lea_moveq_movea_jsr_bne_rts_3`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a1, then loads 33 into d0, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a5, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 3 into d0, then returns.
- `frag_tst_bne_move_movea_jsr_moveq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then copies a5 to the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a5, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 4 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `close_three_library_pointers`: Checks three consecutive longwords at offsets 40, 44, and 48 of a structure pointed to by a5; if a pointer is non-zero, it calls a library function to close that library and clears the pointer to zero.
- `remove_named_device_if_present_2_2`: Calls a routine, then if the result is not zero, stores d0 at offset 60 of the structure in a5; otherwise it sets d0 to 4 and returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `set_byte_and_call_library_2`: Sets the byte at offset 121 of the structure in a5 based on the carry flag, calls a library function using a pointer at offset 60 of the structure in a5, and if the result is zero, sets d0 to 5; otherwise it sets d0 to 5 and returns.
- `set_byte_and_call_library`: Sets a byte at offset 121 of a structure, sets the carry flag based on the previous byte at offset 120, and calls a library function using a base pointer from a structure; it then returns a value based on the result.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a5 to all ones, then returns.
- `set_byte_and_call_library_alt_2`: Sets the byte at offset 123 of the structure in a5 based on the carry flag, calls a library function using a pointer at offset 60 of the structure in a5, and if the result is zero, sets d0 to 27; otherwise it sets d0 to 27 and returns.
- `set_byte_and_call_library_alt`: Sets a byte at offset 123 of a structure, sets the carry flag based on the previous byte at offset 122, and calls a library function using a base pointer from a structure; it then returns a value based on the result.
- `frag_st_rts_2`: Short code fragment that sets the memory at an offset from a5 to all ones, then returns.
- `frag_move_lea_movea_jsr_bne_moveq_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a1, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a5, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 7 into d0, then returns.
- `update_resource_status`: Disables multitasking, sets a byte at offset 124 of a structure to zero, calls a routine at offset minus 6 of a library pointed to by offset 64 of the structure, updates the byte at offset 124 with the returned value, and if the returned value is not 65537, calls Permit and returns; otherwise it calls Permit and returns.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `free_misc_resources_2`: For each of two claim flag bytes at offsets 120 and 121 of a structure, if the byte is non-zero, calls a routine at offset minus 12 of a library pointed to by offset 60 of the structure and clears the flag.
- `release_flagged_resources`: Checks two consecutive bytes at offsets 122 and 123 of a structure; if a byte is non-zero, it calls a function via an offset of minus 12 from a pointer located at offset 60 of the structure and clears that byte to zero.
- `frag_tst_beq_sf_move_movea_jsr_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then clears the memory at an offset from a5, then copies a5 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a5, then clears the memory at an offset from a5, then returns.
- `remove_named_device_if_present_2`: Disables multitasking, looks up a named node with FindName, removes it with RemDevice when it is found, and then re-enables multitasking.
- `set_memory_and_call_library_2`: Copies two longwords from the structure in a5 to global variables, then if the second longword is non-zero, calls a library function at offset minus 168; it then sets the byte at offset 128 of the structure in a5 to 255, copies two more longwords to global variables, and if the second longword is non-zero, calls a library function at offset minus 6; if that result is zero, it returns 29.
- `set_memory_and_call_library`: Sets a byte at offset 129 of a structure to all ones, copies a longword from offset 0 and another from offset 32 of the structure into global variables, and if the value from offset 32 is non-zero, calls a routine at offset minus 6 of a library with a pointer to a constant, then sets offset 82 of the structure to all ones if the call returns zero.
- `frag_st_moveq_rts`: Short code fragment that sets the memory at an offset from a5 to all ones, then loads 0 into d0, then returns.
- `remove_interrupt_servers_and_release_2`: Removes an interrupt server through exec's RemIntServer when its flag is set at offset 128, then calls a routine at offset minus 12 for two further flagged blocks at offsets 129 and 130, clearing each flag after acting on it.
- `allocate_memory_and_store`: Loads a longword from offset 20 of a structure into d0, and if it is non-zero, calls a routine at offset minus 198 of a library, then stores d0 into offset 108 of the structure; otherwise it sets d0 to 32 and returns.
- `frag_bsr_rts_3`: Short code fragment that calls another routine, then returns.
- `frag_movem_move_beq_bsr_tst_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to d2, then branches if the last result was zero, then copies 2 to d1, then calls another routine, then tests d0, then branches if the last result was zero, then loads 35 into d0, then jumps to another point in the code.
- `frag_move_beq_bsr_tst_bne_bra`: Short code fragment that copies a0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d2, then branches if the last result was zero, then copies 4 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_add_bsr_tst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then adds the memory at an offset from a5 to d2, then copies 2 to d1, then calls another routine, then tests d0, then branches if the last result was zero, then loads 37 into d0, then jumps to another point in the code.
- `frag_move_add_moveq_movem_rts`: Short code fragment that copies a0 to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a5 to d1, then adds d1 to the memory at an offset from a5, then loads 31 into d0, then restores saved registers from the stack, then returns.
- `search_memory_list`: Iterates through a linked list, checking if a bitwise AND of d1 and the successor's name length is zero or if the difference between the name length and a value at offset 20 of the current node is less than d2, returning the difference or minus 1 if the end of the list is reached.
- `frag_movea_move_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies d3 to d1, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `query_and_allocate_memory`: Calls a library function four times to store values at offsets 76, 80, 84, and 88 of a structure in a5, then conditionally calls another library function and stores the result at offset 92 if a value at offset 4 is non-zero, repeating this process in a loop.
- `allocate_memory_if_nonzero`: Checks a longword at offset 8 of the structure in a5, and if it is not zero, calls a library function and stores the result at offset 96 of the structure in a5.
- `allocate_memory_and_store_2`: If the longword at offset 12 of the structure in a5 is non-zero, calls a library function at offset minus 198 and stores the result at offset 100 of the structure in a5; otherwise it sets d0 to 13 and returns.
- `call_library_and_store_result`: Loads a longword from offset 16 of a structure into d0, and if it is non-zero, calls a routine at offset minus 198 of a library and stores the result in offset 104 of the structure; otherwise it sets d0 to 14 and returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `free_five_memory_blocks_2`: Frees up to five stored memory blocks through exec's FreeMem, clearing each stored pointer at offsets 92, 96, 100, 104, and 108 after it is released.
- `frag_move_addq_movem_rts`: Short code fragment that copies an address to d0, then adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.

### code (raw code file, load address unknown)

- `run_boot_block_entry`: Start of the boot block code, which calls the boot entry routine that finds the DOS library's resident module.
- `reset_interrupt_and_dma_registers`: The decompiler produced no body, but the listing shows this routine touches the interrupt enable and request registers, the DMA control register and the background colour register, and it calls one other routine.
- `process_listed_game_files`: Works through a loop of helper calls that handles the three game file names referenced in its text, repeating while a helper result is nonzero.
- `clear_memory_and_reset_custom`: Writes DMA, interrupt-enable and interrupt-request control values through the custom chip base, clears a large block of memory and a second block addressed by pointer, then fills table entries.
- `clear_bitplane_rows`: Walks a table of six-pointer groups and, for each pointer, clears a byte at three fixed offsets that look like bitplane spacing.
- `dispatch_table_step_or_reset`: If a counter is nonnegative, calls through a dispatch table entry indexed by that counter and returns.
- `write_plane_pixel_and_advance`: ORs a mask into a plane byte and ANDs a second mask into the same position on two other planes spaced at fixed offsets.
- `update_wave_column_heights`: Toggles a parity flag, selects one of two 64-entry tables, and for each entry computes a height from a table value multiplied by a delta and offset.
- `advance_scroll_velocity`: Advances a phase counter by two within 0 to 255 and calls a helper.
- `store_argument_in_global`: Stores its address-register argument in a global slot and returns.
- `compare_and_update_column_entries`: Walks 64 three-word entries from one of two buffers and compares the low byte of each entry with a stored value.
- `reset_flags_and_wait_counter`: Sets two state flags, calls a helper, then waits in a loop until a counter reaches 2048.
- `service_interrupt_request_bits`: Checks two interrupt request bits in the custom chip registers.
- `probe_disk_units`: Writes a digit character into a name template at offset 8 for each of a small number of attempts, calling a helper that probes a device and returns success in d0.
- `read_joystick_axes_and_button`: Stores the previous two bytes read from a state structure and derives a change for each axis by halving the difference.
- `shift_feedback_register_32_steps`: Runs 32 shift steps on a 32-bit global register.
- `decode_message_header`: The routine calls another routine to obtain a value and, depending on a flag in a register, selects different code paths that call other routines and assemble a 64-bit result from two 32-bit parts.
- `copy_segmented_data_blocks`: Performs a multi-level nested copy of data from a source table to a destination buffer.
- `decrement_counter_and_call`: Checks a counter and a flag in a structure; if the counter is zero and the flag is set, it calls another routine and returns its result, otherwise it decrements the counter and returns zero.
- `build_chunked_transfer_records`: Fills a buffer with records, each starting with a fixed tag, a running index and a payload length capped at 488 bytes, and copies the payload bytes from the source until the remaining total is used up.
- `store_value_into_selected_slot`: When a flag global is zero, it writes a 32-bit value built from two globals into a table slot chosen by a stored offset.
- `poll_until_counter_clears`: Calls a helper repeatedly while a 16-bit value is non-zero, then checks a field in the structure.
- `set_flag_in_bitfield`: The routine computes an index from the high and low parts of an input value, selects a 32-bit word from a table pointed to by A6, and sets a single bit within that word corresponding to the low bits of the index.
- `decrement_and_poll_until_match`: Decrements a 16-bit register value once, then repeatedly passes the updated value to a helper and stops when the returned value equals the constant 1759.
- `wait_for_specific_value`: Calls a routine once, then enters a loop that repeatedly calls another routine, checking if a short register value equals a specific constant until the condition is met.
- `combine_registers_into_pair`: Returns its two 32-bit register inputs unchanged as one 64-bit value, with the first input as the high half and the second as the low half.
- `clear_bit_from_table`: The routine clears a single bit in a 32-bit word table indexed from a 32-bit value in D0.
- `forward_single_helper_result`: Calls one helper routine and returns the value it produces.
- `copy_name_string_capped`: Copies a zero-terminated string into a fixed buffer inside the structure, stopping after 30 characters, and stores the number of bytes copied in a byte just before that buffer.
- `copy_bytes_from_table`: Iterates over a table of pointers and copies a fixed-size block from a global table into a buffer via a pointer.
- `clear_longword_table`: Writes zero into 1536 consecutive 32-bit slots of the structure, starting at a fixed offset.
- `initialize_disk_transfer_block`: Writes a few fixed values into a request block, waits in a loop until a helper returns the constant 1759, and then stores two helper results into the block.
- `process_disk_path_segments`: Checks if a pointer is null and returns early if so.
- `parse_drive_path`: It reads characters from another routine to detect a drive letter pattern, specifically checking for 'D' and 'F' followed by a digit and a colon.
- `tiny_move`: Small routine of 1 instruction that copies (a0)+ to d0.
- `empty_routine_2`: It performs no observable work, does not access memory, registers, or other routines, and simply returns.
- `copy_path_segment_to_buffer`: It scans a null-terminated string from a base pointer, advancing until it reaches a null terminator or a slash character.
- `check_extraout_flag`: Calls another routine and stores its result, then tests a flag and two fields of a pointer passed in a register.
- `call_helper_with_status_check`: Calls a helper and, when the condition it leaves is set, calls it again and returns the fixed status 405 if that second condition is clear.
- `return_status_if_flag_clear`: Calls a helper and returns its result, unless the condition left by that call is clear, in which case it returns the fixed status 405.
- `sum_negate_longword_array`: Adds up 128 consecutive 32-bit values starting at the address register and returns the negated total in the high half of the result.
- `clear_and_store_helper_result`: Clears a 32-bit field at offset 20 of the structure addressed by the address register, then calls a helper and stores its result in the same offset of the address register left after that call.
- `clear_and_copy_longword`: It clears a longword at a fixed offset from the address passed in an input register, then copies a longword from that same location into another location and stores it.
- `clear_and_copy_slot_field`: Clears a 32-bit field at offset 20 of the structure pointed to by the incoming address, then copies a 32-bit value from a field at offset 20 of one structure into a field at offset 20 of another structure.
- `clear_and_copy_struct_fields`: Clears the four bytes at offset 20 of the structure pointed to by the incoming pointer, copies a value from a global variable into that same location, then stores a second value from another global variable into a different structure's offset 20.
- `clear_and_copy_struct_offsets`: Clears the four bytes at offset 20 of the structure pointed to by the passed address, copies a value from that same structure into a second structure, and then clears the four bytes at offset 20 of that second structure.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d2.
- `call_one_routine_and_return`: Calls one routine and returns, with no other work of its own.
- `forward_into_following_routine`: A single-instruction entry whose decompiled body repeats the code of the routine that follows it, so it adds no separate behaviour of its own.
- `tiny_moveq_2`: Small routine of 1 instruction that loads 0 into d3.
- `calculate_buffer_offsets`: Saves several registers into a structure in a6, performs arithmetic involving division by eleven and multiplication by eleven on values derived from the stack and registers, and calls several other routines to update or verify memory offsets and pointers within the structure before returning.
- `read_disk_sector_with_retries`: Tries up to four times to read a disk sector: it clears the buffer fields, checks a disk-ready bit in the CIA-A port register, and writes the standard MFM sync words into the target buffer before calling helpers that wait for and transfer the data.
- `wait_cia_timer_flag`: Checks a bit in a hardware register and, if set, enters a loop that repeatedly calls three other routines to update custom chip registers and CIA timer settings until a counter expires or a condition is met.
- `render_park_view`: The routine writes a constant to a memory location derived from a pointer, then repeatedly calls other routines to update a flag, toggle a flag, and compute a checksum using a decrementing counter.
- `validate_input_with_retry`: Repeatedly calls helper functions to check a flag and decrement a counter, returning early if the flag is clear or the counter expires.
- `verify_track_sectors_against_reference`: Checks each of the eleven sectors on a track in turn: it waits for data to be ready, compares a value read from the buffer with a stored reference, and returns zero when the sector matches.
- `empty_stub_routine`: It performs no observable work, contains no references to memory, registers, or other routines, and simply returns.
- `set_bit_and_increment_counter`: Sets one bit in a 16-bit word stored four bytes before the base pointer, using the low five bits of the input register as the bit index.
- `clear_strided_longwords`: Writes zero into ten 32-bit slots spaced 272 bytes apart, starting from the address held in the A5 register.
- `extract_high_byte_pair`: It calls another routine to obtain a 32-bit value and reassembles it so the low 16 bits come from the result and the high 8 bits come from the original high byte.
- `interleave_alternating_bit_lanes`: Takes two consecutive 32-bit words from the address register and merges them by bit lanes: the masked lanes of the second word are kept, and the masked lanes of the first word are shifted up by one bit and combined with them.
- `obtain_value_and_pass_on`: Obtains a 32-bit value from a helper and hands it to another routine, then returns.
- `xor_fold_ten_words_masked`: XORs ten consecutive 32-bit words, starting eight bytes past the base pointer in the A5 register, and returns the result masked to every other bit.
- `compute_masked_xor_checksum`: XORs a run of 32-bit words from the address register into an accumulator.
- `fill_memory_pattern`: The routine clears a block of memory by writing a repeated 32-bit pattern to each word.
- `interleave_word_bits`: It interleaves the low and high bits of two 32-bit word streams pointed to by two input pointers.
- `loop_clear_flag_bitwise_mix`: Receives two arguments and loops a number of times derived from the first argument.
- `update_top_bit_after_helpers`: Calls two helpers, then updates a byte at the address register using a flag bit from the byte before it.
- `update_top_bit_from_flag`: Updates a byte at the address register using a flag bit from the byte before it.
- `bitwise_mix_store_word`: The routine mixes the input word with a transformed mask derived from the low bits of the input, optionally clears the sign bit based on a flag byte before the output pointer, and stores the resulting word through the pointer.
- `set_audio_dma_control`: The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable.
- `configure_cia_timer_loop`: Checks a global flag and input register, then writes constant values to CIA timer hardware registers in a loop until a specific bit condition is met.
- `write_control_on_negative`: Writes a fixed control word.
- `set_port_bit_from_index`: Computes a bit position from a 16-bit field in the structure plus 3, sets that bit in the byte passed in the data register, and writes the result to the CIA-B port register.
- `poll_port_busy_bit`: Writes an all-ones value to the CIA-B port register, calls a helper, and then waits while bit 0 of that register is set.
- `update_table_entry`: Reads a word from a global table using an index, conditionally calls another routine if the value is negative, computes the absolute difference against a register, and writes the result back to the table.
- `wait_for_input_flag_clear`: Polls bit four of a global input-status byte up to 86 times, calling a helper between polls.
- `set_port_bit_wait_ack`: Builds a control byte from a helper result, clearing bit 1 when the input byte is non-negative, and writes it to the CIA-B port register with bit 0 set.
- `write_helper_value_to_port`: Calls a helper and writes the byte it returns to the CIA-B port register.
- `mask_input_byte`: It builds a mask from a global variable and a byte taken from a structure, clears one bit in that mask based on a byte from the structure, and optionally clears another bit if a flag in a table indexed by the structure is set.
- `poll_until_helper_returns_one`: Calls a helper repeatedly, waiting while bit 0 of a global port register is set between calls, and returns zero once the helper returns 1.
- `write_timer_control_if_idle`: If bit 0 of a global control byte is clear and the input value is not 1, it writes three control values, 8, 204 and 2, in order to the same register.
- `write_timer_control_sequence`: Writes three fixed control values, 8, 204 and 2, in order to the same register.
- `unpack_rnc_compressed_block`: Checks a four-byte header against the ASCII signature RNC followed by version byte one.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `mask_word_or_call_helper`: ANDs two 16-bit inputs together.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `read_four_bytes_big_endian`: Reads four consecutive bytes from the address register and combines them into one 32-bit value, with the first byte in the top position, and returns it.
- `decode_and_fill_table`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
