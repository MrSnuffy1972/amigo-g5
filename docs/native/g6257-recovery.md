# Game 6257 (grey slayer (1990)(amiga computing)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06257). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901280 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 30 raw-word lines |
| Functions named and described | pass, 137 of 137 named (0 author symbols), 137 of 137 described (19 by rule, 97 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 421 of 421 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 32001 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10722 of 10726 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 338005 |
| code | 29490 |
| data | 507766 |
| padding | 2467 |
| unused | 23552 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Grey Slayer (1990)(Amiga Computing).adf:gslayer2 | 3 | 292 | 5 |
| Grey Slayer (1990)(Amiga Computing).adf:gslayer | 1 | 4989 | 51 |
| Grey Slayer (1990)(Amiga Computing).adf:assign | 2 | 435 | 7 |
| Grey Slayer (1990)(Amiga Computing).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| Grey Slayer (1990)(Amiga Computing).adf:gslayer2#unpacked | 1 | 4989 | 71 |
| Grey Slayer (1990)(Amiga Computing).adf:titlep.bin (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- grey slayer (1990)(amiga computing)/Grey Slayer (1990)(Amiga Computing).adf:gs.lzh: high-entropy data file (7.94 bits/byte), classified as packed data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- grey slayer (1990)(amiga computing)/Grey Slayer (1990)(Amiga Computing).adf:gslayer2: crunched executable decrunched by XFDMaster (Master Cruncher 3.0 (xfd), 131764 -> 348924 bytes), 83 of 101 windows confirmed in reference RAM: recovered as a hunk executable
- grey slayer (1990)(amiga computing)/Grey Slayer (1990)(Amiga Computing).adf:titlep.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 9 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 jump target, 2 immediate, 2 operand, 2 immediate+address
- grey slayer (1990)(amiga computing)/Grey Slayer (1990)(Amiga Computing).adf:gslayer2: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 32001 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Grey Slayer (1990)(Amiga Computing).adf:gslayer2

- `process_hunk_relocation_table`: Reads the hunk header table from the executable, allocates chip memory for each hunk's data using AllocMem with fast RAM preference, initializes per-hunk word entries from a stride value in the header, then iterates over relocation records dispatching on Amiga hunk type codes (1001, 1002, 1003, 1004) to copy or adjust data between allocated buffers via CopyMem.
- `copy_data_between_indexed_structures`: Tests a global flag in d5 and, if set, increments a counter in d6, sets the flag to one, and returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `store_values_and_call_vector`: Stores a computed value and a fixed constant into two memory locations, calls another routine, and then calls through a fixed low-memory vector.
- `decompress_bit_stream_backwards`: Decodes a bit-packed stream read from the end of a buffer, using lookup tables to drive back-reference copies that write output backwards.

### Grey Slayer (1990)(Amiga Computing).adf:gslayer

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_library_pointers`: Opens a library via exec.OldOpenLibrary using a name string from a global variable, then calls offset -198 twice on the opened library handle to retrieve two structures.
- `swap_active_screen_and_reset_dma`: Compares a global pointer against a stored active pointer; if they match, copies an alternate set of four pointers and a size value into the active slots, otherwise copies the primary set.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then copies 25600 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns.
- `initialize_audio_channels`: Searches a byte table for the smallest entry, computes values based on this minimum, fills an integer table with these computed values, clears multiple memory blocks, and sets audio volume registers to zero.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_amiga_audio_channels`: Increments a global tick counter that cycles through six phases; on wrap it advances a pattern row pointer, triggers DMA-driven audio playback by writing AUD0LCH through AUD3LCH and their length registers for each active channel, then advances the pattern position with row wrapping.
- `process_packed_axis_command`: Reads a command nibble and data byte from a packed input packet, then updates stored axis values with clamping so they stay within fixed limits.
- `decode_input_packet`: Reads a packed input packet from a buffer, decoding the axis bytes and applying them to stored values while advancing a running total when the packet carries a delta.
- `open_input_device_and_port`: Calls another routine, then opens the input.device via the system library base and stores the returned unit number at offset 15 of a local structure.
- `initialize_game_state_and_load_resources`: Calls another routine, opens the DOS library via the system library base, reads CIAA_PRA into two globals, allocates a 1005-byte memory block through DOS, and loads a file from that handle.
- `dispatch_room_interaction_logic`: A large routine that first checks several flag bytes to decide whether to call another routine with two coordinate globals as arguments, storing the result into a byte.
- `update_room_camera_position`: Updates the camera position by adjusting a coordinate in a global variable within bounds defined by two global words, then computes and stores a new pointer to the current room data by combining an offset from a table with a base address.
- `check_coordinate_against_boundaries`: Clears a global flag byte, loads a coordinate pair from two fields of a global structure, and compares one component against a lower and upper boundary word; if within range it checks whether the other component plus two matches or equals a target value, setting the flag to one on match.
- `check_coordinate_range_and_set_flag`: Compares d1 against two boundary words at offsets 694 and 702 of the global structure, branching out if outside.
- `check_scroll_boundary_and_set_flag`: Compares a value in d1 against two boundary words at offsets 706 and 710 of a global structure, then checks if adding 2 to another value matches a third word at offset 714; if so, it sets a byte flag at offset 498 to 1.
- `dispatch_room_state_machine`: Checks whether a value falls within two boundary words at offsets 718 and 722 of a global structure, optionally setting a flag byte at offset 498, then dispatches through a jump table on a word at offset 802 to one of many room-specific sub-handlers.
- `copy_and_mask_tile_bitmaps`: Copies word-wide tile data from two source buffers into destination bitmaps using nested loops with 16-word rows and 8-byte row padding, then selects a mask table based on a divided global value and applies a bitwise AND of each copied word against the corresponding mask entry before writing to the final destination.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `dispatch_input_and_scroll_view`: Checks a global flag and returns if zero, otherwise sets a status byte to 1.
- `update_game_state_and_render`: A large routine that first checks whether a global coordinate pair is within range of another coordinate to set a flag byte.
- `generate_and_apply_bitmask_patterns`: Initializes a 630-word table at a global buffer to zero, then populates it by reading 50 groups of 8 words from a source pointer and performing bitwise rotations on each word using a shift amount derived from a global value modulo 16.
- `generate_and_apply_bitmask_patterns_2`: Clears a table of 420 words, then populates it by performing bitwise rotations on data from a source table.
- `build_bitmask_overlay_tiles`: Clears a 136-word temporary table, then reads 17 longwords from a pointer at offset 12 of a global structure, rotates each by a sub-tile shift derived from a global coordinate divided by 16, and packs the results as four words per entry into the table.
- `update_scroll_camera_position`: Updates the scroll camera position by adding or subtracting 8 from a coordinate, clamping it between 330 and 600, and resetting direction flags at boundaries.
- `check_scroll_trigger_bounds`: Tests a global state byte against values 2 and 1 to select between two boundary-check paths; in each path it compares coordinate globals within a range of plus or minus 16 or 32 pixels and checks a vertical bound.
- `manage_scroll_and_entity_state`: Resets a word counter to zero, increments a global by 4, saves two coordinate globals, clears several flags and sets a timer to 1600.
- `update_scroll_and_entity_state`: Checks a global value against 500 and a byte flag, decrements a counter, and when it reaches zero resets a word to zero, increments another global by 7, calls another routine, and stores position values.
- `iterate_and_clear_structure`: Increments a byte in a global variable in a loop until it reaches 14, comparing values at an offset of a pointer in a0 against two global words, and clears either offset 4 or offset 6 of that pointer based on the value of d3.
- `initialize_data_tables`: Clears three tables by writing zeros in a loop of 8000 iterations across three pointers.
- `delay_and_load_map_data`: Burns a short delay loop of 256 iterations, then opens the file named in a global string pointer through the DOS library and reads its contents into a chip-memory buffer.
- `display_victory_message`: Displays the victory completion message using graphics library text rendering after resetting game state variables, clearing screen buffers, and initializing display parameters.
- `reset_game_state_and_run_frame`: Clears two parallel word arrays of 15988 entries each to zero, sets three global state variables to 1, 1, and 5 respectively, calls a graphics initialization routine, then checks a game-mode flag; if the flag is not 1 it sequentially calls four sub-routines for camera/sprite processing, input handling, and screen refresh before branching to the main loop exit.
- `initialize_graphics_buffer`: Calls a library routine to open a library, calls two more routines via the library, and then enters a loop that clears 4000 words at specific offsets within a memory block.
- `initialize_pattern_table`: Copies 400 words from a source table to a destination buffer pointed to by a global pointer, clearing three word offsets within each copied block.
- `iterate_data_structures`: Initializes a global word to 352 and increments a byte counter in a loop up to 15.
- `process_camera_and_sprite_interaction`: Reads an input code, adjusts two camera scroll indices with wrapping between 1 and 5, computes sprite offsets by multiplying each index by 32 plus 32, calls a rendering routine for each of two sprites, then dispatches on the active sprite's facing direction to iterate over a table of 16 ten-byte entries checking type, position, and tile data to trigger interactions such as door messages or item pickup.
- `frag_lea_move_bsr_rts_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies 6090 to a fixed memory address, then calls another routine (2 times in a row), then returns, then loads the address of a fixed memory address into a2, then copies 6090 to a fixed memory address, then calls another routine (2 times in a row), then jumps to another point in the code.
- `process_input_and_refresh_screen`: Dispatches on an input code: advances a scroll offset by 12 (clamped at 88) for one code, sets a selected-item index to 10 and conditionally grants 1024 units to one of four resource counters based on a room identifier while iterating a 16-entry table of 10-byte records, or triggers item-pickup logic that scans the same table for matching type-2 entries and displays a description string.
- `update_structure_flag`: Increments a byte in a global variable in a loop until it reaches 15, then checks if a word at offset 4 of a pointer in a0 matches d6, and if so, sets a word at offset 6 of that pointer to 1.
- `frag_bsr_move_dbra_rts`: Short code fragment that calls another routine, then copies 240 to d0, then copies 4095 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `update_audio_parameters`: Calls another routine, then if a global byte is non-zero, loads two words from a global table into parameter globals.
- `check_coordinate_ranges`: Compares d0 and d1 against several pairs of global words and sets a global variable to 1 if d1 falls within specific ranges or if d0 matches specific values or offsets.
- `copy_glyph_rows_to_screen`: Computes a screen buffer offset from a global coordinate using division by 4 and multiplication.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then copies the memory at an offset from a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `execute_traps_and_store_pointer`: Executes a trap, stores a value from a global variable into a location at offset 24 from the value in d0, and then executes two more traps.
- `process_joystick_input`: Checks the status of CIAA_PRA and JOY1DAT, then sets a global variable to 0, 1, 2, 3, or 4 based on specific bit patterns found in those registers.
- `toggle_bit_flags_check_global`: Performs a series of bitwise XOR and AND operations on bytes pointed to by multiple registers (a0, a1, a2, a4, a5, a6) using bit shifts derived from d3 and d1, then reads a 32-bit value from offsets in the structure pointed to by a0.
- `check_structure_set_flag_or_convert`: Clears a byte at offset 108 of a global structure, then checks whether two 16-bit words at offsets 100 and 104 match one of four expected pairs (164/2, 48/0, 88/1, 140/2) each paired with a corresponding zero byte at offsets 306, 310, 314, or 318; if any pair matches it sets the byte at offset 108 to 1 and returns.
- `copy_matching_table_entry`: Calls another routine, then clears several global bytes and longwords to zero.
- `find_matching_entry`: Clears several global memory locations to zero, then loops through a table of 8-byte structures starting at a fixed address, comparing two 16-bit values in each entry against two 16-bit globals at offsets 100 and 104, and if a match is found copies two 16-bit words from that entry into globals at offsets 330 and 334.

### Grey Slayer (1990)(Amiga Computing).adf:assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_sound_entry_fields`: Initializes fields of a sound entry structure pointed to by a1, storing derived pointers at offsets 208 and 244, clearing counters at offsets 472 and 476, calling an allocation routine via a function pointer in a5 with size 492 from a table at offset 156 of a2, then attempting to allocate additional resources through further calls.
- `assign_audio_channel_slots`: Reads indices from a table indexed by a sound entry number in a1, then calls an allocation routine through a function pointer to assign channel slots, storing results into fields at offsets 472, 476, 484, 488, and 492 of the structure.
- `allocate_object_from_pool`: Looks up an entry by index from a table pointed to by a0, loads a pointer from offset 492 of the structure in a1 scaled by four into offset 496, then calls a dispatch routine via a5 with function code 512 and a parameter from offset 208.
- `reassign_audio_channels_2`: Swaps longword pointers between two indexed tables using indices from a structure, then calls an audio allocation routine three times with different parameters.
- `reassign_audio_channels`: Swaps longword pointers between two indexed tables using indices from a structure, then calls an audio allocation routine three times with different channel parameters (types 2, 1, and 0) targeting offsets within the AudioCTL structure, clearing a flag on success each time, and finally frees or reassigns additional channels before jumping to another routine.

### Grey Slayer (1990)(Amiga Computing).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.

### Grey Slayer (1990)(Amiga Computing).adf:gslayer2#unpacked

- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `initialize_library_pointers_2`: Opens a library using exec.OldOpenLibrary with a name string from a global variable, then calls a function at offset 2 of the resulting library handle twice, storing pointers from offsets 192 through 204 of each returned structure into two sets of four global variables for later use.
- `switch_screen_and_clear_dma`: Compares a global pointer against another global; if they match, copies one set of four globals (at offsets 878-890) into the working slots (offsets 910-922), otherwise copies a different set (at offsets 894-906).
- `frag_movem_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then copies 25600 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns.
- `initialize_audio_channels_2`: Searches a byte table for the smallest entry, computes values based on this minimum, fills an integer table with these computed values, clears multiple memory blocks, and sets audio volume registers to zero.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_addq_cmpi_bne_clr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `update_audio_channel_parameters`: Checks an enable byte at offset 3 of each of four channel descriptor structures in sequence, skipping to the next if the byte is zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_audio_command_nibble`: Reads the low nibble of the byte at offset 2 in the structure pointed to by a6 and branches based on its value: zero returns immediately, one branches to pitch-decrement handling, two branches to pitch-increment handling, and ten branches to volume-change handling.
- `subtract_byte_clamp_copy`: Subtracts the byte at offset 3 of the structure in a6 from the word at offset 22 of that structure, forces the result to a minimum of 113 if it falls below, and copies it to offset 6 of the structure in a5.
- `slide_channel_value_up`: Adds a parameter byte to a running value in a structure, clamps the result to an upper limit of one thousand three hundred and thirty-six, and copies the result to an output field.
- `process_axis_nibble_add`: Reads a byte at offset 3 of the structure in a6, extracts its high nibble by shifting right 4 bits, and if nonzero adds that value as a word to a word at offset 18 of the same structure, clamping the result to a maximum of 64 before storing it into a word at offset 8 of the structure in a5.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_on_mode_word`: Reads a 16-bit word from a global variable and compares it against values 1 through 5, branching to different code paths depending on which value matches; if none match it returns immediately without doing anything.
- `frag_moveq_move_lsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_add_moveq_move_lea_cmp_beq_addq_br`: Short code fragment that adds d0 to d0, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_audio_channel_playback`: Computes a sample pointer from a pattern index and offset, then calls a helper routine four times to copy audio data into the DMA buffers at addresses for channels zero through three.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `process_audio_channel_command`: Reads a four-byte command packet from a stream indexed by a register, extracts a sixteen-bit identifier from the upper nibbles of the first two bytes, and uses it to copy sample data fields into the output structure.
- `dispatch_input_packet_subtype`: Copies fields from the input packet structure in a6 into the state structure at a5, writes a word to DMACON, then dispatches on the low nibble of byte 2 of the packet: subtypes 11 and 13 invert a global word, subtype 12 stores a byte, subtype 14 toggles CIAA PRA bit 1, and subtype 15 resets a counter if its nibble is nonzero.
- `invert_state_store_decremented_byte`: Bitwise-inverts a 16-bit state word in a global variable, then stores the byte at offset 3 of the structure in a6 minus one into a longword global variable.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_moveq_move_andi_rol_or_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 1, then rotates d0 left by 1, then masks a fixed memory address with 253, then merges d0 into a fixed memory address, then returns.
- `reset_counter_if_nonzero`: If the low nibble of a parameter byte is not zero, it clears a global word and stores that nibble into another global variable.
- `open_input_device_port`: Calls another routine, opens the input.device, allocates a signal, creates an IORequest structure with type 4 and unit -1, stores the returned message port handle at offset 16 of the structure, then adds the port.
- `initialize_game_state_and_load_2`: Calls another routine to swap display resources, opens a file named in a global string pointer via the DOS library (offset negative 30), reads its contents into a buffer at offset 142 of a structure using the read function at offset negative 42 with length 32000.
- `process_room_state_machine`: A large state machine that first checks several global flag bytes and, if all are zero, reads two coordinate globals, calls a helper routine, and either increments one coordinate by 2 or copies a direction byte depending on whether another global equals 1.
- `update_room_camera_and_transitions`: First checks whether the current room pointer matches a target and returns if so.
- `check_exit_triggers_and_advance`: Clears a global flag byte at offset 506, then reads two coordinate words from offsets 40 and 44 of a global structure and compares them against multiple pairs of boundary values stored at offsets 682 through 726 to determine whether the player is standing on an exit trigger.
- `check_coordinate_range_and_set_flag_2`: Compares d1 against two boundary words at offsets 694 and 702 of the global structure, branching out if outside.
- `check_scroll_boundary_and_set_flag_2`: Compares a value in d1 against two boundary words at offsets 706 and 710 of a global structure, then checks if adding 2 to another value matches a third word at offset 714; if so, it sets a byte flag at offset 498 to 1.
- `dispatch_room_state_machine_2`: Checks whether a word argument falls within two global boundary values and sets a flag if it matches a third, then dispatches on a state variable at offset 802 through a jump table of eleven cases.
- `copy_and_mask_tile_planes`: Copies word data from a source tile plane into two destination buffers using nested loops, then derives a row index from a global variable to select one of several mask tables and applies it via bitwise AND operations while copying words into a third destination buffer.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `dispatch_input_and_scroll_view_2`: Identical logic to the routine in the first binary: checks a global flag, selects one of four data values based on a key-code comparison against constants 48, 79, 140, and 176, computes a screen-buffer address from globals and the selected value, swaps a tile pointer, calls a rendering sub-routine three times with vertical offsets, and restores the pointer.
- `update_room_state_and_render`: A large routine that first checks whether a global coordinate pair is within range of another stored coordinate to set a flag byte.
- `generate_and_apply_bitmask_patterns_3`: Initializes a 628-word table at offset 27754 to zero, then populates it by reading 50 source words from a global pointer and rotating each word's bits by a shift amount derived from another global variable, storing the rotated halves into consecutive table entries.
- `generate_and_apply_bitmask_patterns_4`: Clears a table of 420 words, then populates it by performing bitwise rotations on data from a source table.
- `unpack_bitmask_overlay_tiles`: Clears a 136-word temporary buffer, then unpacks 17 rows of four 32-bit words from a source table into it, rotating each word by a sub-tile column offset derived from a global coordinate.
- `update_scroll_camera_position_2`: Adjusts a horizontal coordinate global by plus or minus 8 based on a direction byte, clamping it between 330 and 600 and resetting the direction when out of range.
- `check_scroll_trigger_bounds_2`: Tests a global state byte against values 2 and 1 to select between two boundary-check paths; in each path it compares coordinate globals with offsets of 16 or 32 from a reference position and a vertical offset of 12, then resets a word counter to zero, increments a global by 4, saves two coordinate globals, clears several flags, and sets a timer to 1600.
- `reset_scroll_transition_state`: Resets the horizontal scroll offset word to zero, increments a global longword by 4, copies two coordinate globals into saved positions, clears several flag bytes and a timer longword to 1600, then branches to shared exit code.
- `manage_entity_animation_state`: Checks whether a global coordinate equals 500 and a flag is set, then decrements a countdown byte; when it reaches zero it resets a scroll word, increments another global by 7, calls another routine, saves coordinates and sets a timer to 1600.
- `iterate_and_clear_structure_2`: Increments a byte in a global variable in a loop until it reaches 14, comparing values at an offset of a pointer in a0 against two global words, and clears either offset 4 or offset 6 of that pointer based on the value of d3.
- `initialize_data_tables_2`: Clears three tables using a loop of 7968 iterations, copies 143 words from one global table to another, then performs a nested loop (9 outer by 16 inner) to distribute four words from a source entry into a destination structure at calculated offsets with strides of 8000 bytes.
- `load_map_data_and_clear_buffer`: Begins with a delay loop that decrements a longword from negative one through 65535 iterations of nops before returning.
- `initialize_game_state_and_load_3`: Opens the graphics library, waits in a counted loop of one million iterations, then enters a main game loop that reads the joystick port register via a hardware call, clears two arrays of 8000 entries each to zero, resets numerous global pointers and counters to initial values, writes default configuration bytes into a table, and calls subroutines for screen swapping and glyph rendering.
- `reset_game_state_and_run_frame_2`: Clears two parallel word arrays of 15986 entries each to zero, sets three global variables to one, five, and one respectively, then calls a library routine.
- `initialize_graphics_buffer_2`: Sets two global flag bytes to one, opens graphics.library using a filename from a global buffer, then calls a library function twice with each of two structures (offset by 44 bytes) and a name string of length sixteen.
- `initialize_pattern_table_2`: Copies 400 words from a source table to a destination table, clearing three word offsets within each entry at byte offsets 8000, 16000, and 24000.
- `iterate_data_structures_2`: Increments a byte in a global variable in a loop until it reaches 15, stepping through a table of 10-byte entries.
- `update_scroll_indices_and_refresh`: Reads an input code from a global variable and adjusts two horizontal scroll indices (stored as longwords) by incrementing or decrementing them, wrapping values above 5 to 1 and below 0 to 5.
- `display_prisoner_release_message`: Loads one of two message tables into address register a2, sets a global variable to 6074, calls a display routine and then a text-rendering routine.
- `process_interaction_event`: Handles interaction events by checking global codes, updating sprite properties within a table, triggering text displays, or clearing data arrays and reinitializing graphics resources.
- `increment_counter_check_entry`: Loads a pointer to a table of 10-byte entries, zeroes a global byte counter, then increments it and compares against 15; if equal, branches away.
- `frag_bsr_move_dbra_rts_2`: Short code fragment that calls another routine, then copies 240 to d0, then copies 4095 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `update_audio_parameters_2`: Calls another routine, then if a global byte is non-zero, loads two words from a table into parameter globals, saves a global pointer, replaces it with a fixed address, and calls another routine twice with offsets adjusted by minus 512 and minus 32 on the first call and plus 512 and plus 32 on the second.
- `check_coordinate_ranges_2`: Compares d0 and d1 against several pairs of global words and sets a global variable to 1 if d1 falls within specific ranges or if d0 matches specific values or offsets.
- `copy_digit_glyphs_to_screen`: Computes a screen offset from a global index by dividing by 4, taking the remainder times 8000, and adding row offsets.
- `frag_movem_lea_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then copies the memory at an offset from a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `execute_traps`: Executes a trap, stores a value from a global variable into a location at offset 24 from the value in d0, and then executes two more traps.
- `process_joystick_input_2`: Checks the status of CIAA_PRA and JOY1DAT, then sets a global variable to 0, 1, 2, 3, or 4 based on specific bit patterns found in those registers.
- `toggle_bits_check_global_flag`: Toggles individual bits in multiple byte and word locations pointed to by registers a0, a1, a2, a3, a4, a5, and a6 using shift-and-xor operations derived from d3 and d1 bit fields.
- `update_status_byte`: Checks a structure for specific combinations of two 16-bit words at offsets 100 and 104 paired with a byte flag, then either sets a byte at offset 108 to 1 or converts a longword value at offset 88 into four ASCII digit bytes stored consecutively at offsets 633 through 636 using repeated division by 1000, 100, 10, and 1.
- `copy_matching_table_entry_2`: Calls another routine, clears several global bytes and longwords to zero, then searches a table of entries for one whose first two words match two global comparison values.
- `find_matching_entry_2`: Clears several global memory locations to zero, then loops up to 14 times through a table of 8-byte entries, comparing the first two 16-bit words of each entry against two 16-bit values in a global structure; if a match is found it copies the next two 16-bit words from that entry into separate globals and returns, otherwise it resets those locations to zero after exhausting all iterations.
