# Game 6045 (axel's magic hammer (1991)(gremlin)[cr vf]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06045). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 18 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 59 raw-word lines |
| Functions named and described | pass, 94 of 94 named (0 author symbols), 94 of 94 described (7 by rule, 65 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 81 of 81 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 181072 bytes, 85 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4478 of 4533 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 344416 |
| code | 556 |
| data | 161501 |
| padding | 5095 |
| unused | 389632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel | 2 | 83 | 3 |
| Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:vf.obj | 2 | 83 | 3 |
| Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel#unpacked | 1 | 4343 | 85 |

## Cases handled

- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 38)
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- axel's magic hammer (1991)(gremlin)[cr vf]/Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 117260 -> 181072 bytes), 79 of 79 windows confirmed in reference RAM, loaded at an address: recovered as u4
- axel's magic hammer (1991)(gremlin)[cr vf]/Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:vf.obj: ByteKiller 1.3 (xfd) stream found by ancient scan (7064 -> 13393 bytes) but only 0 of 6 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- axel's magic hammer (1991)(gremlin)[cr vf]/Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:vf.obj

- `intro_bytekiller_depack_2`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_value_then_trap`: Reads a 16-bit word from a global variable and compares it to the constant 4660.
- `frag_move_lea_cmpa`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a1 with a0.

### Axel's Magic Hammer (1991)(Gremlin)[cr VF].adf:Axel#unpacked

- `run_game_initialization_sequence`: Calls two hardware setup routines, loads value 158 into d0 for another initialization call, writes 3840 to the custom chip color register at offset an address, then executes a long linear sequence of calls and branches to set up disk subsystems, load chip memory regions at addresses an address and an address, configure palette registers, initialize object tables, and dispatch through game state handlers.
- `initialize_disk_and_dispatch`: Contains four sequential code paths, each calling an initialization routine, then another setup routine, then passing a constant value (0, 1, 11, or a byte read from address 64253 plus 2) to a dispatch routine, and finally calling a completion routine before returning.
- `init_disk_and_call`: Programs a set of custom and DMA registers, stores constants into global variables, and calls three disk-related routines in sequence.
- `read_disk_track_sector_data`: Configures the floppy disk controller via hardware registers at custom chip base, then retries up to six times to read sector data from a track.
- `configure_floppy_disk_controller`: Writes values to Amiga custom chip registers through a6: sets DSKLEN to 2, DSKPTH to 28672, DSKSYNC to two different constants in sequence (first 17545 then 16676), BPLCON0 to 16384, and AUDnCTL twice with the same value (first 38844 then 39768).
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `initialize_audio_buffers`: Calls a decoding routine three times in sequence, each time passing a source address (28708, 32748, or 36788) and the constant 999 to produce a 16-bit result in d1.
- `frag_btst_beq_bclr_rts`: Short code fragment that tests bit 0 of the memory at an offset from a4, then branches if the last result was zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `poll_fire_button_and_init_disk`: Reads the CIAA_PRA register and tests bit 3; if clear it returns minus one immediately.
- `init_disk_controller_registers`: Checks CIAA_PRA bit 3 and returns zero if clear, otherwise disables interrupts, calls a wait routine, then writes values to ADKCON (offsets 156, 158), DSKPTH (offset 32) and DSKLEN (offset 36) to configure the disk controller, calls another wait routine, restores DSKLEN, re-enables interrupts, and returns minus one.
- `frag_lea_move_andi_beq_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to d0, then masks d0 with 2, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then returns.
- `step_disk_head_to_track`: Compares a requested track number, which must be below 160, with the last track stored, then pulses the drive step and direction control bits once per track of difference, with a delay for each step.
- `step_head_to_next_track`: Increments the stored current track number, stopping at the last track, and sends one head step pulse through the drive control bits with a delay.
- `recalibrate_disk_head`: Sets a drive control bit, waits with delays while a drive status line stays active, then resets the stored track position to zero and clears a related control bit.
- `pulse_ciab_pin_sequence`: Loads the address of the CIA B port into a4, reads a bit number from a global variable at offset 47676, then sets that bit in the CIAB_PRA register.
- `frag_lea_move_bset_bclr_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies a fixed memory address to d0, then sets bit d0 of the memory at an offset from a4, then clears bit 7 of the memory at an offset from a4, then clears bit d0 of the memory at an offset from a4, then calls another routine, then returns.
- `frag_move_dbra_lea_btst_bne_rts`: Short code fragment that copies 3000 to d0, then loops back while counting down d0, then loads the address of a fixed memory address into a4, then tests bit 5 of the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `wait_for_status_bit_edge`: Waits while a status bit is set and then waits until it is set again, so it returns on the next rising edge of that status line.
- `decode_mfm_words_to_bytes`: Loops over a count of source words, shifting each word through a 32-bit register to pick out its data bits and writes one assembled byte per source word to the destination buffer.
- `frag_moveq_lsl_dbra_swap_andi_rts`: Short code fragment that loads 7 into d2, then shifts d0 left by 1 (2 times in a row), then loops back while counting down d2, then swaps the halves of d0, then masks d0 with 255, then returns.
- `encode_bytes_to_mfm_words`: Takes each source byte, shifts its eight bits out one at a time and inserts clock bits between data bits where neighbours are zero, writing one encoded word per byte to the destination.
- `encode_bytes_with_bit_serialization`: Processes two bytes from d0 by shifting them through a carry-based serial loop eight times each, combining bits with a running value loaded from offset minus 4 of the structure in a4.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 3999 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `initialize_memory_block`: Fills a block of 1750 longwords starting at address 20480 with zeros using a dbra loop.
- `encode_bytes_and_write_pattern_values`: Calls a subroutine that encodes source bytes into MFM word format using source address 20480 and destination address 28672 with control value 6249.
- `frag_move_jsr_rts`: Short code fragment that copies a location in the code to a fixed memory address, then calls another routine (3 times in a row), then copies a location in the code to d0, then calls another routine, then returns.
- `frag_move_moveq_eor_dbra_rts`: Short code fragment that copies d2 to the stack, then loads 0 into d1, then copies d1 to d2, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d1, then loops back while counting down d0, then copies the top of the stack to d2, then returns.
- `copy_block_and_dispatch_via_trap`: Copies 16 bytes from a table indexed by d0 multiplied by 10 into a local buffer pointed to by a3, then loads a value from offset 4 of that buffer and jumps through trap vector at address 256.
- `frag_ori`: Short code fragment that merges 0 into d0 (4 times in a row).
- `update_sprite_animation_frames`: Iterates over 29 sprite entries of 52 bytes each starting at a global table, advancing animation frame counters by adding per-frame velocity values from a secondary data table indexed by a word offset, resetting the offset when the current frame value is negative.
- `update_object_table_entries`: Loops over 30 entries of 104 bytes each starting at a fixed table address, decrementing a countdown byte at offset 96 if the entry's parent index (offset 26) is -1 and the countdown is nonzero.
- `propagate_offsets_across_object_table`: Iterates over 30 entries of 104 bytes each starting at a fixed address.
- `check_collision_pairs`: Compares horizontal and vertical coordinates plus dimensions of two structures pointed to by a0 and a1 to detect overlap, then cross-links them via pointers at offset 32 and copies velocity and direction fields from offsets 14-19 into offsets 36-41 of each structure.
- `calculate_movement_values`: Computes horizontal and vertical movement amounts for the structure in a0 based on position differences with the structure in a1, accounting for sub-pixel offsets at bytes 10 and 11.
- `execute_subroutine_table`: Loops 29 times over a table starting at a fixed address, stepping by 52 bytes per entry.
- `dispatch_state_handlers`: Loops 16 times over a table of structures spaced 52 bytes apart starting at a fixed address.
- `frag_lea_moveq_move_cmpi_bne_jsr_dbra_r`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d0, then copies d0 to the stack, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then calls another routine, then copies the top of the stack to d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `validate_coordinates_bounds`: Subtracts 8 from the x-coordinate at offset 2 and y-coordinate at offset 4 of the structure in a0, checks that both results are non-negative and within bounds (x less than 128, y less than 184), then computes an index into a tile or map table at a fixed address.
- `map_input_to_action_values`: Takes a value in d0 and uses a cascade of comparisons against decimal thresholds to assign specific byte values to d7 (action code) and optionally d6 (direction or sub-action).
- `transform_global_seed_value`: Reads a 16-bit global variable into d7, then performs eight rounds of mixing: four rounds add values from four consecutive global words with carry and rotate right, followed by four rounds that XOR the same global words and rotate right.
- `reload_tile_data_table`: Checks two global flags; if both are clear it toggles a bit in one flag, then loops 197 times over a word array starting at a fixed address.
- `sample_tilemap_around_coordinates`: Loads x and y coordinates from global variables into a structure at a fixed address, then repeatedly adjusts those coordinates by small offsets (subtracting 8 or 10, adding 20, 6, 8, or 16) and calls a bounds-checking subroutine.
- `initialize_structure_data`: Writes constant values to a global structure starting at a fixed address: sets word fields at offsets 0, 8, 24, and 26, byte fields at offsets 10, 11, 12, 18, and 62, and a long value at offset 20.
- `process_game_state_machine`: Reads a global state variable and dispatches through a jump table at offset 52226, handling transitions between game states.
- `update_game_state`: Checks three global flags for zero and validates a structure's coordinate fields against range boundaries, then selects a zone index via comparison.
- `place_objects_in_grid_pattern`: Checks a global flag and returns if set, otherwise computes grid positions by multiplying an index by 8 plus 16 for the x coordinate and dividing by 36 then multiplying by 16 plus 16 for the y.
- `update_sprite_animation_frames_2`: Checks a global flag and, if clear, loops over eight entries in a structure array at offset 0, skipping inactive or out-of-range entries.
- `dispatch_state_machine_step`: Reads a global state variable and branches on its value across a range of about twenty distinct states; for each state it resets or modifies other global variables (including clamping one to a maximum of 80, setting another to 50, or adding fixed increments), calls an external routine, and in some cases reads two bytes from a lookup table at offset 58506 to conditionally increment a counter.
- `initialize_hammer_state`: Checks multiple global flags and exits early if any are set; otherwise clears three global variables, initializes a structure at offset 7 with position copied from a template table (with offsets added), sets animation frame data and a pointer to a graphics table, then branches on difficulty or direction to compute initial animation values and calls a sound effect routine before setting the final animation state.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `validate_and_process_object_state`: Checks that the x-coordinate at offset 2 of the structure in a0 is between 0 and 304 inclusive, clearing the active flag at offset 0 if out of bounds.
- `initialize_game_object_state`: Checks several global condition flags and, when all are clear and a mode variable equals 3, initializes a structure at a fixed address by setting its type to 2, clearing timers, storing a pointer, and writing default values.
- `process_input_and_update_entities`: Checks a global byte flag and branches based on a byte at offset 18 of a structure in a0, then maps 16-bit values from global variables through the input-mapping routine to select entity pointers.
- `initialize_display_buffers`: Calls a blitter function with parameters 23 and 0, clears several global bytes and words, then loops 10 times zeroing word fields in a table at chip memory offset 72608 with stride 104.
- `validate_objects_and_initialize_level`: Checks five 104-byte object entries against screen boundary conditions (x must be 0–303, y must be 0–191), clearing out-of-bounds objects; if no valid objects remain it calls a routine and returns.
- `advance_level_and_reset_state`: Checks a global flag and maps an input value to action code 5; when matched, increments a level counter, clears the adjacent byte, zeroes 30 words in a structure at fixed stride, then calls multiple routines to reinitialize sprites, buffers, and display state.
- `adjust_movement_value`: Checks that a global byte is at most 2, then maps a 16-bit global value through the input-mapping routine and requires action code 7.
- `handle_game_state_transitions`: Checks a global state byte; if zero and game mode equals 2, it maps input via a subroutine and on action value 2 initializes level data by copying seven object entries from one table to another, clears an 18-entry table, sets camera coordinates to 144, and transitions to mode 4.
- `animate_paired_sprite_positions`: Checks a global counter and, if nonzero, initializes two structures at consecutive addresses (104 bytes apart) when their type fields are zero.
- `increment_wrapping_global_counter`: If a global byte variable is nonzero, calls another routine, then increments the variable by one.
- `advance_animation_frame_counter`: Checks several global variables for zero, and if conditions are met increments a global counter; when that counter reaches 5 it resets it to 1 (masked with 3), calls a display initialization routine, decrements the counter, and conditionally calls another routine.
- `setup_render_structure`: Checks two global bytes for specific conditions (one zero and one equal to 2, or another equal to 10), then populates a structure at chip memory offset 72504 by copying words from offsets 2 and 4 of a source object pointed to by a global pointer.
- `update_hammer_position_and_state`: Updates the hammer's vertical position by adding speed values from a lookup table indexed by a counter at offset 74 of the structure, then performs collision checks via two sub-calls that validate coordinates and detect overlaps; if no blocking collision is found (result below 6), it aligns the position to a 16-pixel boundary and sets a landing flag at offset 70.
- `reset_game_state_variables`: Sets a series of global bytes and words in the range from offset 64238 to 64260 to their initial values: most are cleared to zero, one is set to 1, another to 3, and a byte at a separate address is also set to 1.
- `load_graphics_data_pairs`: Calls a graphics loading routine four times in two pairs.
- `update_frame_counter_and_copy_bitmaps`: Reads a global long into d0 with parameter 7 and calls a hardware routine, then copies two bitmaps from chip memory offsets an address and an address to offsets an address and an address respectively using a blitter call.
- `render_layer_with_index_lookup`: Saves registers, reads a byte from a global variable into d0, calls another routine with that value and 2 as parameters, then loads chip memory a fixed address into a2 and calls a graphics loading routine twice with type 13 for both bitplane DMA addresses.
- `render_second_layer_variant`: Saves registers, reads a byte from a different global variable than the previous render routine, calls another routine with that value and 2, then loads chip memory a fixed address into a2 and calls a graphics loading routine twice with type 17 for both bitplane DMA addresses.
- `render_third_layer_variant`: Saves registers, reads a byte from yet another global variable, calls another routine with that value and 2, then loads chip memory a fixed address into a2 and calls a graphics loading routine twice with type 15 for both bitplane DMA addresses.
- `initialize_display_and_sprite_buffers`: Saves registers, reads a byte from a global variable into d0, calls an external routine with that value and the constant 1, then loads the address of chip RAM at 70000 into a1 with d0 set to 25 and d1 to 1 and calls another external routine twice in succession, once for chip RAM at 70000 and once for chip RAM at 78000.
- `process_sprite_data_buffer`: Saves registers, divides a global byte by 8 to get a quotient and remainder, then loops up to 10 times writing bytes into a buffer at 64602.
- `fill_buffer_with_computed_bytes`: Reads a byte from a global variable, divides it by 8, and compares the quotient with zero to select between writing constant bytes 9 or 17 into a buffer at a fixed address.
- `process_object_activation`: Reads a global state variable and branches on its value: when zero it returns immediately, when four it iterates through eight object entries checking type and sub-type conditions and invokes a function pointer from a dispatch table for matching entries before clearing the state variable.
- `allocate_and_initialize_object_slot`: Searches a table of eight 104-byte slots starting at a fixed address for one whose first word is zero, then initializes it by writing type 2, two coordinate words from registers d0 and d1, several default values including three bytes set to 16, a long constant, and copies pointers and data from the structure in a1 into offsets 78 through 90 of the slot.
- `initialize_joystick_and_wait_release`: Saves the argument register into a global field at offset 906 of the structure in a6, clears several global state fields, configures CIA port B to all outputs with motor and disk activity LEDs off, then polls CIA port A bit 4 waiting for the joystick fire button to be released.
- `check_object_and_dispatch_validation`: Calls another routine, then calls a second routine with value 880 in d0 and exits if the result flag d7 is nonzero.
- `validate_and_copy_object_bytes`: Compares a byte sequence from the buffer in a2 against a table at offset 898 of the structure in a6, converting bytes above 'Z' by subtracting 32 for case-insensitive matching.
- `frag_move_movem_rts`: Short code fragment that copies 255 to the memory at a5, then copies 135 to the memory at a5, then copies 255 to the memory at a5, then restores saved registers from the stack, then returns.
- `process_tile_and_update_display`: Computes row and column indices by dividing a value by 11, stores them in a structure at offsets 892 and 894 from a6, then conditionally sets or clears bit 2 of a hardware register via a5 and calls a subroutine.
- `scan_compressed_data_for_marker`: Tests bit 1 of a byte at offset 31 from a4 and branches away if clear, otherwise stores the constant 16384 as a word at offset 36 from a4, sets d5 to 10, copies the source pointer from a3 into a2 and a1, then loops up to 1024 times comparing each successive word at a3 against the marker value 17545.
- `decompress_and_sort_rows`: Scans through a compressed data stream pointed to by a3 looking for the marker value 17545, then decodes pixel or tile data using a mask in d6 and writes 16-bit words to a destination buffer via a2.
- `update_timer_with_direction_flag`: Stores a word from d0 into offset 888 of the structure in a6, then tests bit 4 of a hardware register at offset 3072 relative to a5.
- `frag_move_movea_moveq_tst_beq_addq_bra`: Short code fragment that copies a0 to the memory at an offset from a6, then copies a0 to a1, then loads 0 into d0, then tests the memory at a1 (advancing a1), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `hash_byte_sequence_to_index`: Loops over a byte sequence pointed to by a0 for a number of iterations given in d0, multiplying an accumulator by 13 each step, reading each byte, subtracting 32 if it exceeds 90, writing the adjusted byte back, adding it to the accumulator masked to 11 bits.
- `convert_word_to_hex_string`: Rotates the long value in d0 left by 4 bits each iteration, extracts the low nibble, adds 7 if it exceeds 9 to produce an uppercase hex character, then adds 48 for ASCII and stores the byte sequentially into a local buffer for 8 iterations.
