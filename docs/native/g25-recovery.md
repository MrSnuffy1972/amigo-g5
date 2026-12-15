# Game 25 (BadCompany v1.1): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00025). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1554629 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 58 raw-word lines |
| Functions named and described | pass, 422 of 422 named (0 author symbols), 422 of 422 described (165 by rule, 216 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6847 of 6847 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1280 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10059 of 10062 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 207670 |
| code | 67502 |
| data | 1198442 |
| padding | 119 |
| unused | 80896 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 114 | 17 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 593 | 28 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9051 | 326 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 80 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 34 |
| Disk.0 bytes 16384-16640 (code never loaded by a reference run) | 1 | 34 | 2 |
| Disk.0 bytes 18944-19200 (code never loaded by a reference run) | 1 | 30 | 1 |
| Disk.0 bytes 36352-36608 (code never loaded by a reference run) | 1 | 36 | 2 |
| Disk.0 bytes 36864-37376 (code never loaded by a reference run) | 1 | 34 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: raw disk image (61440 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.1: raw disk image (194560 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.2: raw disk image (399360 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BadCompany_v1.1/BadCompany_v1.1.hdf: hard-disk image (AmigaDOS OFS, 1632 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree BadCompany_v1.1_hdf, which is recovered file by file; no block outside the filesystem holds data
- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 3 64 KB pages each with >= 29491 distinct PCs executed, 40581 of its 41239 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 3 64 KB pages each with >= 29491 distinct PCs executed, 40581 of its 41239 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 3 64 KB pages each with >= 29491 distinct PCs executed, 40581 of its 41239 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 3 64 KB pages each with >= 29491 distinct PCs executed, 40581 of its 41239 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 6137 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (f150): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (f150): 36 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (f150): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: bytes 16384-16640 look like code no run loaded: recovered position-independently (load address unknown)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: bytes 18944-19200 look like code no run loaded: recovered position-independently (load address unknown)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: bytes 36352-36608 look like code no run loaded: recovered position-independently (load address unknown)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: bytes 36864-37376 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (2 bytes change between runtime segment an address (f150) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 operand, 1 immediate, 1 immediate+address, 1 displacement, 1 address, 1 immediate+displacement
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: 4 logged loads cover 1280 bytes of the image
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: 151 track-loaded chunks found in recovered runtime segments and classified through them
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 0-21 (bytes 0-5632) outside the filesystem hold data, not code (opcode density 0.020, entropy 5.75)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 135-135 (bytes 34560-34816) outside the filesystem hold data, not code (opcode density 0.008, entropy 4.80)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 147-147 (bytes 37632-37888) outside the filesystem hold data, not code (opcode density 0.055, entropy 4.91)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 150-153 (bytes 38400-39424) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.14)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 159-160 (bytes 40704-41216) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.99)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 173-174 (bytes 44288-44800) outside the filesystem hold data, not code (opcode density 0.059, entropy 6.02)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 179-179 (bytes 45824-46080) outside the filesystem hold data, not code (opcode density 0.008, entropy 2.05)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 182-182 (bytes 46592-46848) outside the filesystem hold data, not code (opcode density 0.055, entropy 4.73)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.0: chunks 189-225 (bytes 48384-57856) outside the filesystem hold data, not code (opcode density 0.013, entropy 4.72)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.1: 4 logged loads cover 184320 bytes of the image
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.1: chunks 740-758 (bytes 189440-194304) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.11)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.2: chunks 0-227 (bytes 0-58368) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.91)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.2: chunks 240-579 (bytes 61440-148480) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.35)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.2: chunks 820-1120 (bytes 209920-286976) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.65)
- BadCompany_v1.1/BadCompany_v1.1_hdf/BadCompany/data/Disk.2: chunks 1140-1548 (bytes 291840-396544) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.05)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 16 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_dma_and_copy_data` (Disk.1 +an address loaded at an address (25600 bytes)): Updates several global variables, builds a sample table, calculates a delay, configures DMA or hardware registers, and copies a block of data from one location to another. Kind: track/sector-based DMA/buffer setup. Pass path: The routine configures DMA-like transfers (ADKCON/custom hardware) and copies a fixed-size block (11 or 12 words) or a variable-sized block based on a header-derived value, likely preparing a buffer for a checksum or a specific track-loadin.
- `spin_short_delay_loop` (Disk.1 +an address loaded at an address (25600 bytes)): Counts a loop variable down from five hundred and twelve to zero and returns, giving a short busy-wait delay. Kind: not judged: Unterminated string starting at: line 1 column 71 (char 70). Pass path: not determined.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `select_handler_by_status`: Calls a routine through a pointer in the structure, then compares the result of a second call with two fixed sentinel values.
- `clear_low_memory_setup`: Calls one routine through the structure, clears a block of low-memory longwords, and writes a series of fixed addresses and values into a shared location, calling a helper after each write.
- `clear_block_and_set_fields`: Calls a routine through the structure and stores its result in a field, clears a block of longwords and zeroes four state fields.
- `call_routine_three_times`: Calls one unnamed routine three times in succession and then returns, with no other work in its body.
- `start_blitter_d0_wait`: Writes the value from the first data register into the blitter size register, then spins until the blitter busy bit clears.
- `start_blitter_d1_wait`: Writes the value from the second data register into the blitter size register and waits for the blitter busy bit to clear.
- `start_blitter_d7_wait`: Writes the value from data register seven into the blitter size register and waits for the blitter busy bit to clear.
- `start_blitter_fixed_wait`: Writes a fixed blitter size constant into the blitter size register and waits until the blitter busy bit clears.
- `set_blitter_size`: Sets a value to a global variable and waits for a blitter operation to complete.
- `call_indirect_slot_return_d1`: Loads a code pointer from a fixed offset in a global table block, calls through it, and returns the second data register unchanged.
- `stub_bad_instruction_data`: Calls one unnamed routine and then ORs a constant into a word field, but decoding then runs into invalid bytes, so the body is only a stub and nothing further can be recovered.
- `scan_table_then_copy_words`: Scans a byte table for any value above 110.
- `invoke_slot_then_conditional_follow`: Calls a handler through a slot in an A2-relative table; if that handler returns nonzero it calls an unnamed routine and then a second slot of the same table, and returns the data register pair.
- `call_table_slot_after_setup`: Makes one unnamed call, then invokes the handler stored in a fixed slot of an A2-relative table and returns the data register pair unchanged.
- `stub_empty_return`: Contains only a return and does no work.
- `patch_matching_call_sites`: Walks a large memory block one word at a time and, where a word matches the data register and the following long points at the global cell, rewrites that word as a jump opcode and stores the address from the A4 register in the long.

### logged disk load from Disk.1

- `return_concatenated_registers`: Calls one unnamed routine and then returns a 64-bit value formed by joining two data registers.
- `update_audio_channels`: Advances a per-frame update for four audio channels by stepping command streams and writing period and volume values to audio registers.
- `call_once_and_return`: Calls one unnamed routine and returns, with no further work.
- `enable_channel_dma`: Builds a DMA control word based on a flag cell and writes it to the DMA register.
- `concatenate_registers`: This routine returns a value formed by concatenating two registers.
- `set_global_flags`: sets a sequence of four consecutive global bytes to one.
- `save_and_call_routine`: Pushes a3 onto the stack, calls another routine, restores a3 from the stack, and returns.
- `init_input_entry_table`: Derives an index from a value returned by an unnamed input-reading routine, then fills four 48-byte entries with default values and handler addresses taken from a table, and finally writes control values.
- `reset_audio_channel_registers`: Zeroes a group of memory cells and writes zero and full-byte values to the shared hardware cell that covers the audio volume and DMA control registers, leaving the channels silent.
- `initialize_global_flags`: Sets a sequence of four consecutive global bytes to one.
- `enable_channel_dma_if_flagged`: When a flag cell is nonzero, builds a DMA control word with the enable bit set plus one bit for each of four channels, writes it to the DMA control register, and then clears the shared cell.
- `write_short_values`: Writes the value 3 to two consecutive bytes at an offset from a pointer derived from the program counter, then branches to another routine.
- `tick_audio_channels_with_stop`: Advances a per-frame update for four audio channels: it steps each channel's command stream, writes period and volume values to the audio registers, and when the sequence ends it clears channel state and writes control values to the DMA register.
- `update_audio_sample_registers`: Calculates and writes new volume and sample-offset values to a table of audio channel registers.
- `update_audio_channel_parameters`: Updates audio channel volume, frequency, and envelope or slope parameters by reading values from a table and calculating or storing new register-like values.
- `update_audio_channels_2`: Iterates through four audio channels to update volume, pitch, and envelope parameters using a lookup table.
- `update_audio_channel_waveforms`: Iterates through active audio channels to update sample pointers, calculate new waveform amplitudes using a lookup table, and apply volume or envelope-based attenuation.
- `update_audio_channel_parameters_2`: Updates frequency, period, and volume-related parameters for multiple audio channels using a lookup table.
- `update_audio_channel_parameters_3`: Calculates and writes new frequency and volume or envelope parameters to a table of audio channel structures.
- `update_audio_channel_parameters_4`: Updates volume, pitch, and envelope parameters for multiple audio channels using a lookup table and conditional logic.
- `update_audio_channel_parameters_5`: Iterates through a set of audio channels to update volume, frequency, and envelope or slope parameters using a lookup table.
- `update_audio_channel_parameters_6`: Calculates and writes new volume and frequency-related values to a table of audio channel parameters.
- `update_audio_channel_parameters_7`: Updates audio channel registers or tables with new frequency and volume-related data, and conditionally executes envelope and slope stepping routines if certain flags are set.
- `move_and_branch`: Moves a byte from a location pointed to by a1 to an offset from a3, moves a byte from an offset from a3 to another offset from a3, and branches to another routine.
- `build_sample_table_from_headers`: Builds a table of six sample entries from a packed header list: each entry gets a data pointer, a half-length value and a period found by dividing a fixed constant by the stored rate, then a buffer is filled with a fixed pattern word and an initialised flag is set.
- `initialize_dma_and_copy_data`: Updates several global variables, builds a sample table, calculates a delay, configures DMA or hardware registers, and copies a block of data from one location to another.
- `spin_short_delay_loop`: Counts a loop variable down from five hundred and twelve to zero and returns, giving a short busy-wait delay.
- `step_channel_envelope_and_slope`: Advances one channel's envelope counter and, when it expires, writes a stored value to the DMA control cell and clears a flag; otherwise it applies a pitch slope and a vibrato step to the channel period.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_9`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_10`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_11`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_12`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_13`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_15`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_16`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_17`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_18`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_19`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_20`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_21`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_22`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_23`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_24`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_25`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_26`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_27`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_28`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_29`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_30`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_31`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_32`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_33`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_34`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_35`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_36`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_37`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_bra_exg_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code, then exchanges a6 and a4, then calls another routine, then exchanges a6 and a4, then returns.
- `parse_command_and_dispatch`: Saves all registers, calls two subroutines to set up state, then reads bytes sequentially from the buffer in a0 to build parameters in d1 through d6 using sign checks, shifts, and masks; if a byte is negative it skips parameter parsing and restores registers, otherwise it pushes a0 and a6 onto the stack, calls another routine, and branches back to restore.
- `update_sprite_positions_and_deactivate`: Loops 32 times over a chain of sprite entries starting at offset 2588 in the global structure, advancing 18 bytes per entry.
- `find_free_slot_in_table`: Loops up to 32 times through an 18-byte-per-entry table starting at offset 2588 of the structure in a5, checking each entry's first word for zero.
- `compute_sprite_scroll_offset`: Computes a vertical scroll offset for the sprite at a6 by subtracting a camera value at offset 2584 of the structure in a5 from the sprite's Y coordinate, looking up a base offset from a table and storing it at offset 14 of the sprite.
- `spawn_entity_from_scenario_data`: Reads scenario data bytes from a pointer at offset 1304 of the global data structure, extracts an entity type code and coordinate parameters, allocates an entity via a sub-routine, then sets its position, sprite pointer, movement speed, altitude, and direction fields based on the entity type code through a long chain of comparisons against known type values.
- `frag_exg_bsr_rts`: Short code fragment that exchanges a6 and a4, then calls another routine, then exchanges a6 and a4, then returns.
- `load_fragment_properties_from_table`: Stores d0 at offset 8 of the structure in a4, then indexes into a global four-byte-per-entry table using d0 shifted left by 2.
- `update_unit_batch_frame`: Loops up to 24 unit entities starting at offset 4124 of the global data block, advancing by 60 bytes per iteration.
- `process_unit_command_dispatch`: Reads a command type word at offset 8 of the unit structure in a6 and dispatches through a series of comparisons.
- `process_unit_movement_and_collision`: Processes movement for a unit entity pointed to by a6, first checking line-of-sight via a ray-cast routine when the unit has a facing value at offset 44, then decrementing a countdown timer at offset 52 of the parent object in a4 and triggering an action dispatch when it reaches negative one.
- `dispatch_object_action_command`: Reads a command word at offset 8 of the object structure in a4, decrements a countdown timer at offset 50, and when the timer expires dispatches the command through a large switch to one of many sub-handlers.
- `validate_and_spawn_unit`: Validates unit type exclusions (rejects types 8, 9, 18, 19), checks that a target structure is active, verifies horizontal and vertical distance thresholds against the source unit's dimensions plus margins, and checks a height or angle difference.
- `initialize_entity_with_defaults`: Pushes d0 onto the stack, calls another routine with d0 set to 37, stores 776 as a word at offset 18 of the entity in a4, retrieves the saved d0 and calls the type-setting routine.
- `allocate_unit_with_type_18`: Calls another routine to allocate a free structure slot, returning early if the result is null.
- `allocate_unit_with_type_20`: Calls another routine to allocate a free structure slot, returning early if the result is null.
- `allocate_multiple_sprite_fragments`: Calls an allocation routine up to three times per block, saving all registers before each call.
- `spawn_entities_from_type_table`: Contains multiple sequential blocks that each call a lookup routine with different type indices (21, 11, 4, 3) and mode 3, then if a valid entity pointer is returned in a4, copies position data from the table entry in a6 into the entity fields at offsets 0 and 2, adds 640 to offset 2, sets type and size words at offsets 24 and 26, and stores a value from offset 2194 of the global structure at offset 46.
- `adjust_pointer_by_direction_flags`: Reads a word from offset 8202 of the structure in a5, masks it with 3, and tests bit 0 twice.
- `allocate_three_fragments_with_offsets`: Saves all registers, then calls an allocation routine up to three times.
- `frag_bsr_movea_tst_beq_moveq_move`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 8 into d0, then calls another routine, then copies 12 to the memory at an offset from a4, then copies 1528 to the memory at an offset from a4.
- `initialize_fragment_and_increment_counter`: Stores 1 at offset 14 of the structure in a4, calls another routine with a table address in a0, then sets bytes at offsets 44 and 46 to -1.
- `frag_bsr_movea_tst_beq_move_clr_rts`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then copies 9 to d0, then calls another routine, then copies 65524 to the memory at an offset from a4, then calls another routine, then clears the memory at an offset from a4, then returns.
- `frag_bsr_movea_tst_beq_moveq_bra`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 10 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_2`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 11 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_3`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 12 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_4`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 13 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_5`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 14 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_6`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 15 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_7`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 16 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_bra_8`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 17 into d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_move_bra`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 44 into d0, then calls another routine, then copies 10 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_moveq_move_bra_2`: Short code fragment that calls another routine, then copies d0 to a4, then tests d0, then branches if the last result was zero, then loads 35 into d0, then calls another routine, then copies d5 to the memory at an offset from a4, then jumps to another point in the code.
- `clear_first_empty_table_entry`: Checks whether a counter at offset 2574 of the structure in a5 is below 24; if so, it scans up to 24 entries of 60 bytes each starting at offset 4124.
- `frag_exg_bsr_rts_2`: Short code fragment that exchanges a6 and a4, then calls another routine, then exchanges a6 and a4, then returns.
- `frag_move_moveq_rts`: Short code fragment that copies d0 to the stack, then copies a0 to the memory at an offset from a4 (2 times in a row), then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at an offset from a4, then copies the top of the stack to d0, then returns.
- `set_entity_type_and_pointer`: Stores the value in d0 as a word at offset 42 of the structure in a4, then selects one of four PC-relative data addresses based on whether d0 is zero, one, two, or another value.
- `execute_main_game_frame_logic`: Calls the frame update routine, increments a counter at offset 8394, and conditionally calls numerous sub-routines for entity updates, scroll processing, sprite management, and background rendering.
- `spawn_unit_from_data_record`: Reads a word from the address in a6; if zero it returns immediately.
- `emit_bitwise_or_constants`: Performs a sequence of bitwise OR operations on registers and memory: complements d0, writes constants 47 and 14592 onto the stack via a4, sets bits in d6 and at offsets from a4, a6 (post-increment), a0 (offset 100) and an indexed address from a1 with d0 as index.
- `find_and_initialize_map_entry`: Checks that a word at offset 1146 in a5 is nonzero before proceeding.
- `copy_sprite_data_into_display_buffer`: Loops up to 32 times through an 8-byte-per-entry table at offset 5564 of the structure in a5.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `blit_sprite_rows_to_bitplanes`: Computes a destination address from a row offset stored at offset 2 of the event structure in a6, then loops over rows copying sprite pixel data from a1 into four bitplanes spaced 9600 bytes apart using masked AND-then-OR writes, processing either three or seven words per row depending on a type field at offset 12.
- `initialize_four_display_regions`: Loads four different absolute addresses into a0 in sequence, calling another routine after each load to process that region.
- `frag_moveq_move_lea_dbra_rts`: Short code fragment that loads 0 into d0, then loads 15 into d7, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0 (3 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `select_address_by_counter_value`: Loads a base address into a0, then reads a word from offset 2356 of the structure in a5.
- `frag_bne_subq_addq_bsr_moveq`: Short code fragment that branches if the last result was not zero, then subtracts 1 from d0, then adds 1 to d0, then calls another routine, then loads 1 into d0.
- `copy_indexed_block_table_entries`: Multiplies a value in d0 by 28 to index into a table at an absolute address, then loops seven times copying pairs of words from the source into the destination buffer in a0 with a stride of 40 bytes between entries, advancing a0 by 80 after the loop.
- `frag_bsr_lea_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `copy_indexed_block_data`: Stores the destination pointer in a0 into offset 64 of the structure in a6, then computes a source address from a table at an absolute address using a 16-bit index at offset 62 multiplied by 1600.
- `copy_conditional_indexed_block_data`: Tests a word at offset 2194 in a5; if nonzero, selects one table base address, otherwise another.
- `copy_indexed_sub_block_data`: Computes a source address from a table at an absolute address using a 16-bit index at offset 62 of a6 multiplied by 512.
- `load_scene_and_wait_for_input`: Checks a word flag at offset 32 in a6; if nonzero, it calls several subroutines to copy data into chip memory, stores a pointer at offset 2214 in the global structure, sets initial values of 3840, 8, and 8 at offsets 2260, 2262, and 2264, then calls routines to load additional data and copy a large block.
- `interleave_copy_and_init_state`: Calls two subroutines, then copies 2000 iterations of eight words from a source table into four interleaved planes at chip memory offset 1d600 with a stride of 8000 bytes between planes.
- `update_scroll_and_redraw_frame`: Loops calling scroll update, coordinate clamping, chip memory row copy, and bitmask blit subroutines, storing a 16-bit value at offset 62 of the structure in a6 and repeating while that value is negative.
- `update_scroll_and_display_state`: Calls another routine that returns a value in d0.
- `compute_scaled_coordinate_pair`: Divides the unsigned word at offset 2298 in a5 by 64, multiplies the quotient by 4, and pushes it on the stack.
- `adjust_clamped_coordinate_pair`: Tests four byte flags at offsets 28, 27, 29, and 26 of the structure in a6; each nonzero flag adjusts either the word at offset 2296 or 2298 in a5 by plus or minus 4.
- `copy_interleaved_chip_memory_rows`: Reads a longword pointer from offset 8424 in a5, clears bit 0, then computes a source address by subtracting a fixed offset with wraparound and adding another constant.
- `blit_bitmask_to_display_planes`: Calls another routine to compute two display-plane pointers, stores the first pointer at offset 8424 in a5.
- `extract_bit_shifted_word_pairs`: Loads a base pointer from offset 2226 in a5, computes an address using the value at offset 2298 minus 4 multiplied by 40 plus the value at a global variable minus 4 as a byte offset.
- `initialize_dual_display_parameters`: Saves d0 on the stack, uses it as an index into two lookup tables to compute a string pointer, pushes that pointer, and stores it at offset 2214 in a5.
- `run_state_machine_loop`: Toggles bits in bitmask display planes using XOR operations derived from two counters, increments a scroll position by 311 at offset minus 2 from a5, and dispatches through multiple state-handling sub-routines based on a command word at offset 1178.
- `dispatch_state_machine_transitions`: Reads a state word at offset 1150 in a5 and compares it against five constants.
- `process_state_machine_counter`: Checks the word at offset 1162 in a5 against two values.
- `update_scroll_position`: Reads a scroll position from offset 1152 of the structure in a5, compares it with values at offsets 1154 and 1156, and returns early if all three match.
- `blit_chip_memory_regions`: Reads a word from offset 2210 in a5; if nonzero and non-negative, shifts it left by 6 and adds 22 to form an offset.
- `advance_scroll_position_counter`: Checks that a word at offset 1168 in a5 equals 15 before proceeding.
- `fill_bitmask_table_entries`: Loops 34 times writing pairs of 16-bit values into a table starting at a global address, advancing the pointer by 8 bytes each iteration.
- `frag_move_bmi_beq_cmp_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d7, then branches if the last result was negative, then branches if the last result was zero, then compares d7 with the memory at an offset from a5, then branches if the last result was not zero, then compares d7 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `deinterleave_sprite_tile_data_2`: Reads a 16-bit index at offset 1172 of the global structure, stores it into offsets 1174, 1176, and 2202, then computes a destination pointer from a base address at offset 2226 plus 9600 minus the index times 48.
- `reset_level_and_load_display_data`: Clears a block of memory from offset 1144 to offset 1188 in a5 via another routine.
- `increment_decrement_menu_index`: Checks a command word at offset 1178 of the structure in a5; if it equals 14, increments a menu index at offset 1180 and clamps it to 23, resetting the command to 0 on overflow.
- `update_bitmask_display_planes`: Checks a state word at offset 1178 of the structure in a5 against 15, then calls a routine with a pointer derived from a global pointer at offset 2226 plus offset 5952.
- `render_bitmask_display_planes`: Reads a row count from offset 1152 of the structure in a5 and returns immediately if it is negative.
- `apply_bitmask_to_display_planes`: Reads a row count from offset 1180 of the structure in a5, computes a source pointer into a table in a1, then loops writing masked and OR-ed 32-bit values into four display planes spaced 9600 bytes apart from the destination in a0.
- `render_game_frame_and_blit`: Compares a word at offset 1150 against 90: if above 90 it sets up Blitter source and destination pointers from a chip-memory base at offset 2226 plus fixed offsets, configures Blitter control registers with specific dimensions and strides, and tail-calls the Blitter routine.
- `dispatch_state_machine_handler`: Calls another routine multiple times, clears a word at offset 2322 of the structure in a5, increments that same word by 1, then conditionally calls five more routines if a word at offset 2494 is nonzero.
- `frag_bsr_lea_clr_addq`: Short code fragment that calls another routine (2 times in a row), then loads the address of the memory at an offset from a5 into a6, then clears the memory at an offset from a5, then calls another routine, then loads the address of the memory at an offset from a5 into a6, then adds 1 to the memory at an offset from a5.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine (5 times in a row), then returns.
- `process_wave_entity_phases`: Dispatches on a phase value at offset 4 of the structure in a6, handling entity spawn transitions, input-driven movement and scrolling with boundary checks, and selecting sprite animation frames via lookup tables before calling a wave setup routine.
- `render_entity_sprite_frames`: Decrements an animation frame counter at offset 92 of the entity structure in a6, then computes a vertical screen position using a lookup table indexed by the difference between the entity's Y coordinate and a camera value, applying perspective scaling via multiply and divide.
- `spawn_sprite_from_entity`: Saves all registers, calls another routine, then computes a vertical screen position using a lookup table indexed by the difference between entity coordinates and a global scroll value.
- `check_entity_screen_bounds_proximity`: Initializes three flag bytes at offsets 34 through 36 of the entity structure in a6 to negative one, then tests the entity's horizontal coordinate against thresholds at offsets 7184 and 29696 to set individual boundary flags.
- `compute_relative_position_deltas`: Computes signed differences between coordinates pointed to by a4 and a6, stores the results and their absolute values into offsets 1328 through 1334 of the structure in a5.
- `initialize_entity_slot_defaults`: Calls another routine with pointers to offsets 2302 and 8398 of the structure in a5, then writes default values (3, 6, 0) into offsets 2392, 2428, and 2432.
- `initialize_entity_with_shifted_masks`: Stores a constant at offset 2352 of the structure in a5, selects one of four mask values based on a counter at offset 2358, then right-shifts two mask constants by a level value from offset 2306 and stores the results at offsets 884 and 886.
- `initialize_entity_from_template`: Sets a flag byte at offset 76 of the structure in a6, then if a word at offset 32 is nonzero, copies a template word from a4 into the entity, initializes multiple fields (offsets 2, 4, 8, 12, 18, 20, 40, 50, 52, 54, 58, 74) with defaults and table lookups.
- `frag_tst_bra`: Short code fragment that tests the memory at an offset from a5, then jumps to another point in the code.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then loads the address of the memory at an offset from a5 into a4, then loads 1 into d7, then copies the memory at a4 (advancing a4) to the memory at an offset from a6 (2 times in a row), then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `dispatch_wave_entity_setup`: Reads a wave index from offset 68 of the structure in a6, looks up a type byte from a table at PC-relative offset 5105, and stores it to offset 70.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `swap_entity_pair_coordinates`: Reads a byte from offset 8391 of the structure in a5, uses it to index a lookup table to select one of two entity base addresses (offset 2360 or 2462).
- `add_offset_to_entity_field`: Saves all registers on the stack, doubles d0 to index a word table, loads that word into d2, then selects an entity base address at offset 2360 or 2494 of the structure in a5 depending on whether d1 is zero.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `advance_streaming_offset_and_clear_planes`: Tests a word at offset 32 of the structure in a6 for nonzero and checks whether the difference between the value at offset 42 and offset 98 exceeds an address; if both conditions hold, it adds an address to offset 98, increments the counter at offset 32, calls a routine with count 6 in d0 to zero out interleaved bitplane buffers, then calls another routine after clearing a5.
- `update_visible_entity_batch`: Loops over up to 16 entities starting at offset 3164 of the global data structure (stride 60 bytes), decrementing a counter at offset 1196 each iteration.
- `process_entity_state_machine`: Dispatches on the entity type at offset 8 of the structure in a6, then runs a state machine driven by the state field at offset 12 and countdown timer at offset 14.
- `process_entity_type_dispatch`: Dispatches on a type field at offset 8 of the structure in a6, comparing against several type values (99, 103, 75, 78, 6, 83, 100, 92, 7) and branching to distinct handling blocks for each.
- `dispatch_entity_type_update`: Calls an allocation routine, subtracts a global value from a structure field if the result is nonzero, then dispatches on entity type 34 to handle movement or destruction and decrements a global counter, or on entity type 36 to check horizontal proximity within 50 pixels, select a random direction masked to two bits, update a type field at offset 42, and call another routine.
- `spawn_entities_around_source`: Attempts to spawn up to four new entities near the entity in a6 by calling an entity-allocation routine with different vertical offsets (-5, -5, -4, -4) and horizontal offsets (128, -128, 384, -384), copying position fields from the source entity into each spawned one.
- `check_entity_proximity_and_interact`: Compares horizontal coordinates of two entities in a6 and a4, checking if they are within 2048 pixels.
- `process_entity_event_commands`: Calls a collision-check routine and if it returns nonzero sets bit 0 at offset 69 of an entity structure.
- `spawn_entity_and_set_movement`: Calls a routine that returns an entity pointer; if null it increments a counter at offset 14 of the structure in a6.
- `frag_bsr_move_tst_beq_subq_addi_rts`: Short code fragment that calls another routine, then copies a4 to d0, then tests d0, then branches if the last result was zero, then copies the memory at a6 to the memory at a4, then subtracts 2 from the memory at a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then adds 18 to the memory at an offset from a4, then copies 65533 to the memory at an offset from a4, then returns.
- `frag_moveq_lea_bsr`: Short code fragment that loads 0 into d7, then loads the address of the memory at an offset from a5 into a4, then calls another routine, then loads the address of the memory at an offset from a5 into a4.
- `process_entity_state_transitions`: Checks whether a word at offset 32 of the structure in a4 is nonzero and whether the horizontal distance between two entities exceeds 40 pixels, exiting early if either condition fails.
- `test_entity_collision_and_spawn`: Checks whether the horizontal distance between two entities is within 120 pixels, then branches based on a type field at offset 42 of the entity in a6.
- `check_entity_proximity_bounds`: Clears d7, then if a word at offset 32 of the structure in a4 is nonzero, computes the difference between coordinates at a6 and a4.
- `frag_lea_bsr`: Short code fragment that loads the address of the memory at an offset from a5 into a4, then calls another routine, then loads the address of the memory at an offset from a5 into a4.
- `check_proximity_and_trigger_event`: Tests whether the object in a4 is active, then checks that its position at offset 2 is within 12 units of the position stored at offset 0 of the structure in a6, and that the vertical distance plus an offset of 640 is at most 1280.
- `frag_move_sub_cmp_bcc_subi_rts`: Short code fragment that copies the memory at a6 to d0, then subtracts the memory at an offset from a5 from d0, then compares d0 with 40, then branches if the carry flag is clear, then subtracts 40 from d0, then subtracts d0 from the memory at an offset from a6, then returns.
- `compute_scaled_distance_lookup`: Computes the difference between the value at offset 0 of the structure in a6, a global value at offset 2576 in a5, and the word at offset 6 of the a6 structure; if the result is negative it clamps it to zero.
- `update_projectile_position_and_bounce`: Applies velocity components from offsets 22 and 24 to the entity's position in a6, then checks whether the horizontal coordinate is within range of a global scroll value at offset 2584.
- `iterate_objects_checking_overlap`: Loads a counter from offset 2570 of a5 into offset 2204 and iterates through a table starting at offset 5820 in a5, advancing by 32 bytes per entry.
- `render_entity_with_depth_scaling`: Computes a depth index from the entity's horizontal coordinate minus a global scroll value, looks up a base size from a table, then selects one of thirteen animation frame tables by comparing a loaded type code against descending constants.
- `initialize_entity_random_position`: Calls a random number routine twice, masks the first result to six bits, adds 60 and a global scroll value from offset 2584 to produce a horizontal coordinate stored at offset 0 of the entity in a6.
- `clear_first_empty_unit_table`: If a global word at offset 2572 in the a5-based data structure is less than 16, scans up to 16 entries of a table starting at offset 3164 with a stride of 60 bytes; when it finds an entry whose first word is zero, it zeroes all 30 words (60 bytes) of that entry and returns.
- `frag_lea_bsr_2`: Short code fragment that loads the address of the memory at an offset from a5 into a4, then calls another routine, then loads the address of the memory at an offset from a5 into a4.
- `check_collision_and_spawn_effect`: Tests whether the object in a4 is active and has a type at offset 4 that is neither 8 nor 9, then verifies horizontal proximity between the object and the structure in a6 within a range of 6 units.
- `frag_lea_bsr_move`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then calls another routine, then copies d7 to d6, then loads the address of the memory at an offset from a5 into a0.
- `frag_move_tst_beq_sub_rts`: Short code fragment that copies 32768 to d7, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a6 to d7, then subtracts the memory at a0 from d7, then returns.
- `append_entry_to_output_buffer`: Reads a global value at offset 1146 in a5; if it is nonzero, adds 259 to it and subtracts d1, then checks whether the result is non-negative.
- `render_background_scroll_layers`: Clears a word counter at offset 2194 of the a5-based data structure, then calls another routine twice with pointers to two different structures at offsets 2360 and 2462, incrementing the counter between calls.
- `blit_sprite_rows_to_bitmaps`: Looks up a row count and source offset from a table indexed by a scaled value in d4, then adjusts the destination pointer in a0 based on the row count.
- `compute_scroll_tile_offset`: Computes a scroll offset from fields at offsets 94 and 16 of the structure in a6, stores it at global offset 1296, selects one of two tile lookup tables based on whether the field at offset 52 equals 3, and derives a destination pointer into a bitmap buffer by combining row and column offsets scaled by 48 bytes per row.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `run_frame_update_cycle`: Main per-frame update loop that repeatedly calls sprite position updates, map entry initialization, background scroll rendering, entity batch processing, scroll position management, sprite layer sorting, and background color cycling.
- `update_scroll_position_bounds`: Selects minimum and maximum scroll bounds by testing two global flags, then computes the midpoint of two coordinate values minus a camera offset.
- `read_signed_byte_from_stream`: Reads a byte from the buffer pointed to by a0, optionally re-reading without advancing if a global flag at offset 2162 is set.
- `convert_scroll_to_tile_offset`: Computes a tile offset by multiplying the high byte of a scroll position at offset 2584 by 10000 and adding the low byte.
- `reset_state_and_load_colors_2`: Clears four 16-bit fields at offsets 896, 1208, 8416, and 8418 from the structure in a5, then calls three subroutines.
- `frag_subq_bpl_clr_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then returns.
- `initialize_sprite_entry_table`: Clears a word at offset 898 and sets a word at offset 900 to 2 in the global structure, then loops 24 times over a table of 10-byte entries starting at offset 904.
- `update_sprite_timers_and_positions`: First zeroes the word at offset 6 of each of 24 ten-byte table entries starting at offset 904, then adds 6000 to a global timer word at offset 900.
- `conditionally_spawn_object_from_map`: Reads a global scroll position word at offset 2584, adds 188 to it, shifts right by 7, and compares the result against 33; if the value is greater than 33 or equals another global word at offset 2354, it returns immediately.
- `spawn_object_from_map_data`: Checks an occupancy byte derived from the scroll position at offset 2584, then walks a nested pointer table to locate map data.
- `iterate_entity_update_loop`: Calls a setup subroutine, stores 32 into a word at offset 2204 of the global structure, then loops that many times: each iteration checks a word at the current entity pointer in a6, calls a processing routine if nonzero, advances a6 by 16 bytes, and decrements the counter until it reaches zero.
- `dispatch_entity_type_action`: Reads a 16-bit type field at offset 8 of the entity structure pointed to by a4 and dispatches through a large switch, calling various helper routines for each type value.
- `process_unit_event_commands`: Dispatches on the command type at offset 8 of the event structure in a6, handling command 31 by stepping through animation frames from a byte stream stored at offset 22, selecting sprite tables based on unit type and computing parallax offsets, and spawning new units via an allocation call; handles command 32 by removing a nearby unit and decrementing a global count.
- `frag_exg_bsr_rts_3`: Short code fragment that exchanges a6 and a4, then calls another routine, then exchanges a6 and a4, then returns.
- `process_command_from_event`: Processes an event by dispatching on a command type: for command 1 it allocates a unit of type 34 from a table of up to 16 entries, sets its position and velocity fields, and increments the unit count; for command 67 it allocates a projectile of type 94, computes its offset coordinates via a helper routine, sets its velocity and direction flags, and increments a separate counter.
- `decode_packed_coordinate_pair`: Calls another routine to read a global value, rotates it right by 3 bits, and extracts two 2-bit fields from the result.
- `process_object_removal_event`: Reads a word from the structure in a6, subtracts two other values to compute an index, and if that index is negative but greater than or equal to -50, clears the word at a6 and decrements a counter at offset 2570 of the structure in a5.
- `load_object_type_parameters`: Reads a byte from a lookup table indexed by d5, adds 128, and stores the result at offset 4 of the structure in a6.
- `validate_object_type_and_compute`: Looks up an object type word from a table indexed by fields of the structure in a6, then compares it against thirteen specific constants.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies 240 to d2, then jumps to another point in the code.
- `frag_movem_move_bra_2`: Short code fragment that saves registers on the stack, then copies 15 to d2, then jumps to another point in the code.
- `frag_movem_move_bra_3`: Short code fragment that saves registers on the stack, then copies 3855 to d2, then jumps to another point in the code.
- `frag_move_and_dbra_subq_bpl_movem_rts`: Short code fragment that copies the memory at an offset from a5 to d3, then copies 10000 to d0, then copies d0 to d1, then masks d1 with d2, then copies d1 to a fixed memory address, then loops back while counting down d0, then subtracts 1 from d3, then branches if the last result was not negative, then restores saved registers from the stack, then returns.
- `frag_move_tst_beq_bsr_rts`: Short code fragment that copies the status register to the stack, then copies 9984 to the status register, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then copies the top of the stack to the status register, then returns.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_bne_movem_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_cmpa_bcs_rts`: Short code fragment that clears the memory at a0 (advancing a0), then compares a0 with a1, then branches if the carry flag is set, then returns.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `frag_bsr_subq_bne_rts`: Short code fragment that calls another routine, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `wait_for_input_flags_clear`: Loops up to d7 times, checking two global flag bytes at offsets 8382 and 8388 each iteration.
- `frag_lea_moveq_move_clr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then loads 22 into d0, then copies 200 to d1, then loads 0 into d2, then loads 4 into d3, then copies 9600 to d4, then copies d4 to d5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `copy_block_to_chip_memory`: Copies 4000 iterations of 32 bytes each (an address bytes total) from a source at chip address a fixed address to a destination at chip address a fixed address using eight longword moves per iteration controlled by a dbra loop.
- `frag_lea_moveq_move_lsl_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 7 into d7, then copies the memory at a1 (advancing a1) to d0, then shifts d0 left by 1, then adds an address to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `write_copper_color_registers`: Copies 16 longwords from the buffer in a1 into the Amiga custom chipset COLOR registers starting at a fixed address, advancing both pointers each iteration via a dbra loop.
- `toggle_bit_in_global_word`: Reads a 32-bit global variable at offset 2088, shifts it left by one, and tests bit 23 of the result.
- `clears_memory_regions_to_zero`: Stores a value into a global variable at offset 2226 from a5, calls another routine with a pointer loaded from a PC-relative address, then zeroes four longwords at chip memory address a fixed address and four longwords at address a fixed address.
- `frag_move_lea_bsr_moveq_bra`: Short code fragment that copies an address to the memory at an offset from a5, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 2399 to d1, then jumps to another point in the code.
- `frag_moveq_move_beq_bsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `process_text_command_byte`: Processes a command byte in d0 for text rendering: if bit 7 is set, it selects a font entry from a table; if the byte is 13 or 14, it resets a column counter and advances a row offset by 360 or 480 pixels; otherwise it renders a character glyph into a bitmap buffer across four planes spaced 8000 bytes apart, using a mask byte to control which planes receive the glyph data, then increments the column counter.
- `run_main_game_frame`: Increments a frame counter at offset 2244 of the structure in a5, sets a flag byte at offset 8370, decrements a countdown word at offset 8372 and sets bit 0 of a byte at offset 8373 when it reaches negative.
- `process_key_toggle_events`: Calls another routine to get a key code, then dispatches on it: for certain key codes (B, C, Y, T, U, V) it toggles boolean flags at offsets 8376, 2234, and 2164 of the structure in a5 using bitwise NOT. For one specific key code it branches to a separate handler, and for another it checks a word flag at offset 2212 before branching further.
- `updates_stack_pointer_and_resets_state`: Compares the current stack pointer in a7 against a saved value at offset 1292 from a5 and stores it if higher.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `converts_number_to_decimal_string`: Initializes nine bytes starting at offset 2248 from a5 to ASCII zero characters, then repeatedly subtracts powers of ten (from an address down to 10) from the value in d0, incrementing the corresponding digit byte for each subtraction until the remainder fits below 10.
- `frag_beq_addq_subq_bne_rts`: Short code fragment that branches if the last result was zero, then adds 1 to the memory at an offset from a5, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `frag_clr_bsr_lea_moveq_move_bne_rts_sub`: Short code fragment that clears the memory at an offset from a5, then calls another routine, then loads the address of the memory at an offset from a5 into a0, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then returns, then subtracts 48 from d0, then calls another routine, then jumps to another point in the code.
- `blit_tile_row_to_buffers`: Multiplies an input index by 20 to select a source tile pattern, then copies each of its bytes into two destination bitplane buffers at chip-RAM offsets spaced by multiples of 9600 and 48 bytes, writing the same data into both planes.
- `unpack_bit_pairs_to_table`: Loops from index 255 down to 0, extracting pairs of bits from a byte at offset 1710 in the structure pointed to by a5 and storing each extracted pair as a byte into a table starting at that same offset.
- `frag_move_subq`: Short code fragment that copies the top of the stack to d2, then copies the memory at a2 to d2, then copies d0 to the memory just below a1 (moving a1 down), then subtracts 7 from d0.
- `frag_clr_bsr_lea_bra`: Short code fragment that clears the memory at an offset from a5 (4 times in a row), then calls another routine (3 times in a row), then loads the address of a location in the code into a1, then jumps to another point in the code.
- `reset_state_and_load_colors`: Clears four 16-bit fields at offsets 896, 1208, 8416, and 8418 from the structure in a5, then calls three subroutines.
- `select_display_configuration`: Loads a pointer from offset 2226 of the structure in a5 and compares it to a constant; if equal it uses one pair of addresses, otherwise it uses another pair and stores the alternate address back.
- `initialize_hardware_and_interrupts`: Raises the processor interrupt level to 7, disables DMA by writing to DMACON, then populates an array of ten handler addresses at memory location 8 through 44 and stores additional vector addresses at offsets 104, 108, 112, and 120.
- `frag_move_bra_2`: Short code fragment that copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 3 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 4 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 6 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 8 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 9 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 10 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 11 to a fixed memory address, then jumps to another point in the code.
- `load_sprite_data_and_init_display`: Saves all registers to a buffer at address a fixed address, copies stack arguments into that buffer padding with sentinel values if fewer than 71 words are present, then sets up sprite display parameters by writing position and size fields at offsets 2260 through 2264 of the structure in a5.
- `emit_hexadecimal_digit_characters`: Loops 8 times, each iteration rotating d0 left by 4 bits, masking the low nibble, converting it to an ASCII hex character (adding 48, then 7 more if above 57), and calling a text command subroutine.
- `handle_cia_keyboard_interrupt`: CIA-A interrupt handler that saves all registers, reads the interrupt control register at a fixed address, and if bit 3 (keyboard interrupt) is set, reads the keyboard serial data register at a fixed address, inverts it, shifts right by one, conditionally sets bit 7 for parity, and stores the result to a global byte at offset 8391.
- `frag_move_bset_moveq_dbra_bclr_rts`: Short code fragment that copies a fixed memory address to d0, then sets bit 6 of a fixed memory address, then loads 100 into d0, then loops back while counting down d0, then clears bit 6 of a fixed memory address, then copies 8 to a fixed memory address, then returns.
- `poll_joystick_input_state`: Reads JOY0DAT and JOY1DAT from the custom chips, extracting direction bits and fire-button states via bit masking and XOR, then stores the results as bytes at offsets 8378 through 8388 of the structure in a5.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `initialize_display_and_coprocessor`: Configures Amiga custom chip display registers including BPLCON0, BPLCON1, BPLCON2, DDFSTRT, DDFSTOP, DIWSTRT, and DIWSTOP to set up the video mode.
- `frag_move_lea_movea_rts`: Short code fragment that copies a1 to a fixed memory address, then copies a1 to the stack, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address, then copies the top of the stack to a1, then returns.
- `frag_move_btst_bne_beq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 6 of d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 6 of d0, then branches if the last result was zero, then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `load_and_verify_disk_track`: Clears a 2100-byte chip RAM buffer, programs the floppy disk controller registers (track pointer, sync word, DMA controls, disk length) and calls subroutines to read the track.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_subq_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then copies d0 to the memory at an offset from a5, then subtracts 1 from the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `poll_joystick_and_delay`: Loops reading CIAB port B while toggling bits 0 and 1 of the same port to strobe a joystick.
- `wait_intreq_bit_then_clear`: Polls the interrupt request register until bit 1 is set, then writes the value 2 to the interrupt request clear register and returns.
- `frag_move_btst_bne_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then returns.
- `pack_bit_pairs_from_word`: Reads a 16-bit word from offset 340 of the structure in a5 and packs pairs of bits into bytes, storing results sequentially starting at offset 596.
- `frag_move_addq_bne_rts`: Short code fragment that copies d2 to the memory at a0 (advancing a0), then adds 1 to d0, then branches if the last result was not zero, then returns.
- `run_frame_update_and_check_input`: Calls another routine, then checks a word at offset 8372 of the structure in a5; if non-negative it copies offset 8374 into 8372 and calls yet another routine.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lsl_add_rts`: Short code fragment that copies 40 to a fixed memory address, then copies 38 to a fixed memory address, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then copies 33856 to a fixed memory address, then copies d1 to d7, then shifts d7 left by 6, then adds d0 to d7, then returns.
- `blit_four_bitmaps_with_blt`: Loops 12 times, setting BLTAPTH and BLTDPTH registers four times per iteration to copy from chip memory addresses in a1 to destination addresses in a0, calling the blit hardware each time.
- `setup_blt_control_registers`: Reads a word from offset 852 in the structure pointed to by a5, rotates it right by 4 bits, adds 2544, and writes the result to BLTCON0.
- `invoke_blit_helper_thrice`: Calls a setup routine, then a blit helper three times in sequence, adjusting both the source pointer in a0 and the destination pointer in a1 by offsets from d5 and d4 before each call.
- `frag_move_jsr_rts`: Short code fragment that copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `find_free_sprite_slot_and_fill`: Checks whether coordinates in d0, d1, d2, d5 fall within bounds stored at offsets 1312 through 1316 of the structure in a5.
- `sort_and_render_sprite_layer`: Clears a word at offset 1504, then loops 81 times reading a word at offset 2 of each 16-byte entity structure starting at offset 6844 and storing the value (or -1 if zero) into a priority array at offset 1338.
- `render_sprite_from_event`: Reads an event structure in a6, selects a blit function table entry based on a sprite type field, copies pixel data from source into four chip-memory buffers at a fixed address, a fixed address, a fixed address, and a fixed address using either 32-bit or 16-bit word transfers in a loop controlled by a row counter stored at offset 2210 of the state in a5.
- `load_copper_list_and_set_palette`: Clears a flag at offset 8418 in the structure pointed to by a5, selects one of four copper lists based on a selector value at offset 2358, copies 35 words from the selected list into a buffer at offset 2146, then reads two words from a table indexed by the selector and stores them doubled plus 273 into two global variables.
- `frag_move_bra_12`: Short code fragment that copies 112 to d0, then copies 464 to d1, then copies 328 to d2, then copies 178 to d3, then jumps to another point in the code.
- `initialize_scroll_boundary_table`: Stores eight 16-bit boundary values into consecutive word locations starting at offset 1312 in the structure pointed to by a5.
- `cycle_background_color_phases`: Tests a byte flag at offset 8376 of the global structure three times, writing color register values of 153, 3808, and 0 to COLOR00 between calls to two subroutines, each write guarded by the same flag being nonzero.
- `setup_blit_source_and_clear_bitmaps`: Computes a source bitmap address from a global base pointer, a scroll offset divided by ten, and a lookup table indexed by a value at offset 2584 in the game structure, then stores the resulting row count at offsets 2210 and 1146.
- `configure_blit_and_transfer_blocks`: Copies a2 to a1, loads a word from offset 2202 in the global structure into d1, sets up d0 as 22, d2 as 0, and d3 as 4, then clears the word at offset 852.
- `clear_bitplane_buffers_and_copy_tiles`: Clears four chip-memory bitplanes via Blitter (BLTCON0 set for clear, BLTCache off, DMA enabled) by writing the same address to both source and destination pointers in a loop of four iterations calling another routine between each plane.
- `deinterleave_sprite_tile_data`: Selects one of four source tile-data tables based on a global index at offset 2358, then deinterleaves groups of twelve 16-bit words into a planar bitmap layout in the destination buffer pointed to by a0, writing each word to positions spaced 9600 bytes apart across four planes.
- `frag_lea_bsr_tst_beq`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then tests the memory at an offset from a5, then branches if the last result was zero.
- `copy_words_to_interleaved_planes`: Loops over a caller-supplied count, copying groups of eight 16-bit words from a source table into four destination buffers separated by offsets of 9598, 19198, and 28798 bytes.
- `initialize_scene_and_copy_data`: Calls eight subroutines in sequence for scene setup: four general initialization routines, then loads a pointer to offset 2393 into a6 and calls another routine, then loads a pointer to offset 2462 into a6 and calls the same routine again, and finally calls one more routine before returning.
- `initialize_structure_and_copy_sprite_data`: Clears two byte fields in a global structure via a5, stores pointers from lookup tables indexed by a value at offset 2358, computes seven scaled values into the structure, then copies word data from a source table into four interleaved destination buffers using an outer loop controlled by a counter at offset 2210.
- `frag_clr_moveq_move_bra`: Short code fragment that clears the memory at an offset from a5, then loads 1 into d0, then loads 50 into d1, then loads 0 into d2, then loads 46 into d3, then loads 100 into d4, then copies 9600 to d5, then jumps to another point in the code.
- `frag_lea_tst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `conditionally_duplicate_sprite_data_to`: Checks a word flag at offset 2494 in the global structure and returns immediately if zero.
- `frag_move_cmp_beq_bsr_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `update_scroll_and_blit_planes`: Compares a scroll counter at offset 2366 in the global structure against a threshold at offset 2434, calls another routine if the counter has reached or exceeded it, then clamps the counter to zero if negative and stores it back.
- `fill_or_mask_interleaved_word_rows`: Takes a count in d1 and a value in d0, then loops writing that value into sixteen positions across four planes spaced 9600 bytes apart at offsets 0, 48, 96, and 144 within each plane.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (addi.w, addi.w) and then falls through into the code that follows, with no return of its own.
- `initialize_and_copy_bitplane_data`: Loops six times writing zero bytes and words into two sets of four interleaved bitplane buffers spaced 9600 bytes apart, advancing each pointer by 48 bytes per iteration.
- `copy_interleaved_blocks_in_loop`: Copies four longwords from source a1 to destination a0 (offset by a fixed base), advancing both pointers by 48 bytes each iteration, looping six times via dbra on d7.
- `dispatch_blit_by_mode_value`: Reads a word from offset 32 of the structure in a6 into d0; if zero it branches away, if less than or equal to 4 it branches forward, otherwise sets d0 to 2 and calls a helper.
- `copy_bytes_to_interleaved_bitmaps_from`: Reads a pointer from offset 874 in the global structure, increments it by one, and stores it back.
- `copy_indexed_byte_rows_to_bitmaps`: Computes an index from d0 by subtracting one, negating, and doubling it to offset into a word table pointed to by a4.
- `update_scroll_positions_on_change`: Compares two pairs of long values in the global structure at offsets 2402/2436 and 2504/2538.
- `process_pending_input_event`: Checks a pending-event flag at offset 84 in the structure pointed to by a6 and returns immediately if zero, otherwise selects a chip graphic table based on a mode flag at offset 2194 in the structure pointed to by a5.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_tst_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then tests the memory at an offset from a6, then branches if the last result was not zero, then copies 8 to the memory at an offset from a6, then copies 9 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `select_record_table_and_copy`: Loads an absolute address into a0 and the address at offset 2360 of the global structure into a1, then compares a1 with a6.
- `copy_interleaved_word_records`: Toggles bit 0 of d7, multiplies it by 272 to index into a table at an absolute address, then loops 16 times copying groups of eight words from that table into the buffer in a0 at offsets 0, 2198, 4398, and 6598 bytes apart, advancing the destination pointer by 40 bytes each iteration.
- `copy_sprite_data_to_buffers`: If a 16-bit index at offset 2316 of the structure in a5 differs from the stored value at offset 2314, it updates the stored value and loops 28 times copying 16 words from a source table into two destination buffers at fixed addresses, advancing each by 24 bytes per iteration while decrementing a counter at offset 2210.
- `update_copper_list_pointers`: Checks whether a byte flag at offset 2304 of the structure in a5 is zero; if so it checks another flag at offset 320, sets a pointer at offset 2288 to a fixed address, calls three subroutines, and stores 255 into the byte at offset 2304.
- `frag_bsr_lea_rts_2`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a1, then calls another routine, then copies 880 to the memory at an offset from a5, then copies 6 to the memory at an offset from a5 (2 times in a row), then loads the address of a location in the code into a0, then calls another routine, then returns.
- `unpack_bit_buffer_block`: Decodes a block of packed data into a destination buffer by reading control bits from a bit stream via the depacker refill routine, supporting literal bytes (8-bit copies), short matches (2-bit length plus 3- or 8-bit offset read back from the output buffer), and extended matches with a 9-bit-plus-offset copy.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bits_with_carry_loop`: Decrements d1 as a loop counter, then repeatedly shifts d0 right through carry for each bit count; when d0 reaches zero it reloads from the memory pointed to by a0 (decrementing a0) with the high bit set via eor and roxr, accumulating shifted-out bits into d2.
- `copy_data_to_chip_memory`: Clears a word at offset 1208 of the structure in a5, then tests a word at offset 880 and branches away if zero.
- `initialize_dispatch_table_and_jump`: Writes ten longwords of constants and routine addresses starting at offset 2092 of the structure in a5, sets several word fields at offsets 2278 through 2294 to initial values including clearing two words and storing 79 and 1, then jumps unconditionally to an absolute address.
- `scan_and_copy_config_block`: Scans up to 160 bytes at an absolute address looking for a byte greater than 110; if found, copies words from that location into a local buffer until the buffer end is reached, then stores eight longwords from the source into offsets 2092 through 2120 of the structure in a5 and clears two words at offsets 2278 and 2280.
- `search_disk_buffer_for_marker`: Configures Amiga custom chip registers (INTREQ, DSKPTH, ADKCON, DMACON, DSKLEN) to set up a disk read, then scans a buffer in fast RAM by shifting each longword left 16 times across 15 bit positions looking for the word value 17492 in the upper half.
- `search_bit_pattern_in_words`: Clears d5, then loops over rows controlled by d3, reading each longword from the buffer in a0 and shifting it left 16 times while checking whether the upper word equals 17492; if that value is found it branches to another routine, otherwise after all rows it sets byte at offset 336 of the structure in a5 to 255.
- `frag_subi_move_rts`: Short code fragment that subtracts 6700 from d5, then copies d5 to the memory at an offset from a5, then returns.
- `initialize_level_and_render_prompt_2`: Clears several global state fields, loads a pointer from a table, resets a counter, then conditionally writes a value to chip memory based on two indexed lookups.
- `initialize_level_and_render_prompt`: Reads a word at offset 2194, multiplies by 102 to index into a table at offset 2360, stores the result at offset 1200, then calls several subroutines.
- `render_highscore_table_screen`: Clears several global state fields at offsets 1208, 8416, and 8418 from a5, then initializes text rendering subsystems.
- `shift_and_pad_display_buffer`: Computes an index from a word at offset 2276 of the structure in a5, shifts longwords downward within a range starting at offset 2092, stores a value from offset 1200 into the target slot, then multiplies the index by 22 to address a line in a local buffer and fills five consecutive longwords with spaces (32) as padding.
- `initialize_level_state_and_copy_data`: Stores initial values of 1200, 2, and 2 into words at offsets 2260, 2262, and 2264 in the global structure, computes a count from offset 2276 plus three and stores it at offset 2266.
- `find_slot_by_threshold_compare`: Clears d0, loads a value from offset 1200 of the structure in a5 into d1, then sequentially compares it against eight longwords starting at offset 2092; each time d1 is greater than or equal to a threshold it increments d0, and finally stores the resulting index as a word at offset 2276.
- `process_pending_input_key`: Checks whether a pending input key code at offset 8391 of the structure in a5 is nonzero, then dispatches it by calling one of three sub-handlers depending on whether the value equals 13 (carriage return), 255, or another value, clearing the pending key afterward.
- `frag_subi_bpl_addi_lea_move_bra`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then adds 1 to the memory at an offset from a5, then loads the address of a location in the code into a0, then copies the memory at an offset from a5 to d1, then copies 32 to an indexed entry from a0 (2 times in a row), then jumps to another point in the code.
- `append_byte_to_ring_buffer`: Stores the low byte of d0 into a local buffer indexed by the word at offset 2242 of the structure in a5, increments that index, and wraps it back by subtracting 1 when it reaches 20; then copies the word at offset 2264 to offset 2262, loads the buffer address into a0, calls another routine, and clears byte at offset 8391.
- `frag_clr_lea_move_bra`: Short code fragment that clears the memory at an offset from a5 (2 times in a row), then loads the address of a location in the code into a0, then copies an address to the memory at a0 (advancing a0) (5 times in a row), then jumps to another point in the code.
- `frag_lea_andi_cmp_bhi_move_rts`: Short code fragment that loads the address of a location in the code into a0, then masks d0 with 127, then compares d0 with 70, then branches if the comparison was higher (unsigned), then copies an indexed entry from a0 to d0, then returns.
- `cycle_audio_volume_color_register`: Checks whether a word flag at offset 1208 of the structure in a5 is nonzero; if so it increments a counter at offset 1216, and when that counter reaches 2 it resets it to zero, walks through a table pointed to by offset 1220 looking for a non-negative entry, advances the pointer, and writes the found value into the Amiga COLOR00 register at an index derived from a word at offset 1212 shifted left by 1.
- `decompress_bitplane_level_data`: Copies 240 bytes of indexed tile data from a source table into a scratch buffer at a fixed address, then iterates over ten levels (counter at offset 1966 in a5), clearing four bitplane memory regions (a fixed address through a fixed address) and decoding compressed bitmap data from lookup tables at 64032 and 64102 into three bitplanes at a fixed address, a fixed address, and a fixed address.
- `translate_and_copy_indexed_bytes`: Loops 68 times, each iteration processing 10 pairs of bytes: copies a word from the source in a1 to the destination in a0, reads two index bytes from the source, and pushes the corresponding bytes looked up from a table in a2 onto the stack via a6; advances both pointers by fixed strides after each inner loop.
- `initialize_game_state_and_timers`: Copies three words from the source pointer in a1 into offsets 2280, 2282, and 2286 of the structure in a5, then calls another routine.
- `display_score_and_wait`: Clears input flags, sets text cursor position, renders label strings and optional values from structure fields at offsets 2402 and 2504, then computes a two-digit decimal number from fields at offsets 2306 and 2358 and renders it as ASCII characters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_empty_routine`: The routine contains no executable instructions and performs no operations before returning.
- `invert_and_rotate_code_block`: Writes a return instruction opcode into a fixed code cell, inverts a range of words, then rotates a block of longwords right by one bit as a setup step for copied code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `multiply_and_return`: Multiplies a word in a2 by the contents of d1 and returns.
- `invert_and_rotate_relocated_block`: Repeats the invert-and-rotate sequence of its neighbour on a different block, writing a return instruction opcode through its input pointer first.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_low_ram_init_handlers`: Clears a large block of low-memory longwords, sets several state cells, and makes a series of unnamed calls, each preceded by a value stored in a base cell.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `inspect_unrecovered_short_body`: The decompiler timed out, so only the facts are known: four instructions reached by an executed run.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `inspect_unrecovered_single_instruction`: The decompiler timed out on a single-instruction routine reached in the reference run, so its contents are not recovered.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_copper_pointer_and_address`: Stores the A1 register value into the first copper location register and a fixed constant address into the second, then returns.
- `wait_for_button_state`: Polls bit 6 of the CIAA Port A Data Register until it is cleared, then polls until it is set before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `inspect_unrecovered_medium_body`: The decompiler timed out on a twelve-instruction routine reached in the reference run, so the body is not recovered.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `do_nothing`: The routine is empty and performs no actions.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `perform_no_op`: the routine is empty and performs no operations before returning.
- `return_without_effect`: The routine is empty and performs no operations before returning.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `perform_no_operation`: the routine is empty and performs no action.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `do_nothing_2`: This routine is empty and performs no operations before returning.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Disk.0 bytes 16384-16640 (code never loaded by a reference run)

- `update_dma_parameters`: Checks conditions based on values in a global structure and updates a counter variable when certain criteria are met.
- `setup_blitter_dma`: Configures multiple blitter hardware registers including address modifiers, control settings, and size parameters for DMA operations.

### Disk.0 bytes 18944-19200 (code never loaded by a reference run)

- `increment_table_value`: Increments a word stored at a specific offset within a table.

### Disk.0 bytes 36352-36608 (code never loaded by a reference run)

- `setup_display_registers_and_wait_2`: Writes a block of display registers for data fetch, display window and modulo values, sets a copper list address, then waits for a status bit to set before returning.
- `store_copper_pointer_and_address_2`: Stores the A1 register value into the first copper location register and a fixed constant address into the second, reached through a jump-table stub.

### Disk.0 bytes 36864-37376 (code never loaded by a reference run)

- `frag_move_btst_bne_beq_rts_3`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lsr_move_dbra_rts`: Short code fragment that shifts d7 right by 4, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d7, then returns.
