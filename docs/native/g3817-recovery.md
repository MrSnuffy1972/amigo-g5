# Game 3817 (gnome (1991)(real arcade)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03817). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (947104 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 125 of 125 named (0 author symbols), 125 of 125 described (21 by rule, 99 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4198 of 4198 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 27648 bytes, 8 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7439 of 7439 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 27105 |
| code | 31724 |
| data | 881104 |
| padding | 3 |
| unused | 7168 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gnome (1991)(Real Arcade)[cr].adf:bootblock | 1 | 116 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6706 | 114 |
| Gnome (1991)(Real Arcade)[cr].adf bytes 1024-19456 (code never loaded by a reference run) | 1 | 550 | 3 |
| Gnome (1991)(Real Arcade)[cr].adf bytes 19968-29184 (code never loaded by a reference run) | 1 | 67 | 5 |

## Cases handled

- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: custom-format (non-DOS) disk, 1744 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 4187 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: bytes 1024-19456 look like code no run loaded: recovered position-independently (load address unknown)
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: bytes 19968-29184 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate, 1 operand, 1 address
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: 2 logged loads cover 27648 bytes of the image
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: 25 track-loaded blocks found in recovered runtime segments and classified through them
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: blocks 58-58 (bytes 29696-30208) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.22)
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: blocks 70-78 (bytes 35840-40448) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.26)
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: blocks 91-372 (bytes 46592-190976) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.40)
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: blocks 386-569 (bytes 197632-291840) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.99)
- gnome (1991)(real arcade)[cr]/Gnome (1991)(Real Arcade)[cr].adf: blocks 571-1759 (bytes 292352-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.78)
- 1 never-loaded region(s), 9216 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gnome (1991)(Real Arcade)[cr].adf:bootblock

- `process_hunk_headers`: Reads and processes AmigaDOS hunk type codes from a data stream, performing different actions based on the code values, including memory allocation and data structure initialization.
- `store_shifted_value`: Reads a longword from the input pointer, shifts it right by two bits, and stores the result at the address in a2.
- `initialize_and_clear`: Sets up a structure with values from a table indexed by a register, then performs two library calls to initialize and clear specific fields in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_variables`: Clears numerous global word variables to zero or default values, sets CIA timer registers, zeroes all four audio channel volumes, initializes copper list pointers and blitter data, clears sprite and object slot tables in loops, then loads initial level parameters and calls display and shop initialization routines.
- `process_game_state_machine`: Manages game state transitions by checking global state variables and joystick input, updating cursor position with boundary clamping, handling screen changes between different states, and dispatching to various sub-routines for animation, collision detection, sprite processing, and object spawning based on the current state.
- `advance_animation_frame_index`: Increments a global frame counter, resetting it to zero when it reaches five (or two for certain object types identified by a pointer comparison).
- `check_tile_collision_at_position`: Reads a byte from an object data table using a global offset, looks up a value at offset six in a structure indexed through a jump table at address fa58, then computes screen coordinates by dividing horizontal and vertical positions by 19 and 17 respectively.
- `advance_cursor_check_collisions`: Advances a cursor position stored in two global word variables by adding speed values, clamps the coordinates to screen boundaries (horizontal range 17 to 303, vertical range 9 to 223), then converts them to tile-grid coordinates and checks a collision map at offset 6FF0.
- `process_sprite_slot_table`: Iterates over 11 entries of parallel word tables starting at three fixed addresses, incrementing sub-index and layer counters per slot, looking up a tile index from two byte-offset tables indexed by the layer counter, then calling a blit routine with computed coordinates and a tile number.
- `update_egg_spawner_slots`: Loops over 11 spawner slots of 2-byte entries, scanning for an active slot whose type field is zero.
- `render_digit_string_to_blitter`: Reads a byte from a global variable and calls a formatting routine to produce a decimal string, then loops over each character of the resulting string starting at column 11.
- `render_four_digit_string`: Reads a long word from a global variable and calls a formatting routine to produce a decimal string, then loops over each character starting at column 4.
- `render_digit_string_no_input`: Calls a formatting routine without first loading an explicit value into d0, then loops over each character of the resulting string starting at column 4.
- `handle_gnome_tile_selection`: Sets COLOR00 to white, then if a global word counter is zero it computes grid coordinates from hardware registers and offset globals using masks of 15 and multipliers of 19 and 17, searches an array of tile entries for a match, and on success stores selected tile data into globals and calls another routine.
- `add_bonus_and_check_flag`: Stores the value 2 into a global word, adds 100 to a global long, calls another routine, then multiplies a global word by 20 and adds the result to a global accumulator.
- `process_digit_string_and_advance_state`: If a global word counter is nonzero, it decrements that counter, adds 250 to a global long value, calls another routine with argument 4, increments a second global word, then calls a routine to obtain a pointer and count from a formatted buffer.
- `compute_tile_grid_position`: Computes a horizontal grid index by combining hardware registers (VHPOSR, CIAA_TALO) with global offset variables, masking to 8 bits then multiplying by 19 and storing at a global variable; computes a vertical grid index similarly masked to 4 bits, clamped to 11, multiplied by 17 and stored.
- `frag_cmp_bgt_move_bra`: Short code fragment that compares d2 with 65533, then branches if the comparison was greater, then copies 0 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `check_tile_proximity_in_grid_loop`: Loops up to 11 times over two parallel tables of words starting at two global addresses, dividing each entry from both tables by 17 and comparing the results against two global coordinate values.
- `frag_cmp_bgt_move_bra_2`: Short code fragment that compares d2 with 65534, then branches if the comparison was greater, then copies 0 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `update_scroll_position_and_check_tile`: Stores 400 into a global word, then computes a tile index by summing several global offsets with hardware registers for vertical beam position, CIA timer A low, and disk data rate, masking the result to three bits.
- `update_scroll_offset_and_blit_tile`: Looks up a table entry indexed by d7, subtracts the word at offset 6 of that entry from a global vertical scroll variable, and stores d7 into another global word.
- `advance_animation_frames_and_blit_sprites`: Returns immediately if a global word is zero; otherwise increments two sub-frame counters, wrapping each at 5 and advancing a corresponding row index into a byte table, resetting that index to zero when the byte equals 255.
- `spawn_object_in_free_slot`: Scans up to 8 thirty-two-byte slots for an empty one, computes a screen position from the vertical beam counter and CIA timer, reads a type byte from a lookup table indexed by a global word, and initializes the slot with that type, a flag set to one or negative-one depending on bit zero of the type, several zeroed fields, a pointer copied from a four-byte-per-entry table, and a timer value of ten.
- `process_sprite_entity_update`: Iterates over an array of eight 32-byte sprite entity slots, skipping inactive entries, then dispatches per-entity update logic based on the type field at offset 10 by calling collision checks, animation advancement, and direction or state handlers.
- `advance_sprite_frame_index`: Increments a frame counter at offset 14 of the structure in a0 and compares it to a limit at offset 18, resetting the counter to zero when the limit is reached.
- `reset_entity_animation_on_timer`: Checks whether a word at offset 8 of the structure in a0 equals negative two, and if so decrements a countdown word at offset 26.
- `check_sprite_tile_collision`: Reads a type byte from a table indexed by a field at offset 16 of the structure in a0, selects between two tile data tables based on whether the pointer at offset 20 matches a global variable, and computes a screen position using fields at offsets 0, 2, 4 and dimensions from the selected tile entry.
- `update_sprite_direction_state`: Updates an entity's direction state by reading vertical blank and joystick registers to check screen boundaries.
- `update_sprite_position_bounds`: Adds velocity components at offsets 4 and 8 to position fields at offsets 0 and 2 of the structure in a0, clamps the horizontal position between 9 and a boundary derived from a tile table entry, and clamps the vertical position similarly.
- `update_sprite_bounce_physics`: Updates a sprite's position by adding velocity components stored at offsets 0 and 4 of the structure in a0, then bounces it off screen boundaries derived from a lookup table indexed via offset 20.
- `update_sprite_animation_state`: Computes a frame index from hardware registers (CIAA timer, vertical position) and global counters masked to 5 bits, then iterates downward through a table of up to 12 entries checking each entry's type at offset 10 and active flag.
- `compute_blit_source_coordinates`: Reads the object type at offset 10 of the structure in a0 to select one of several lookup tables, indexes into that table using the frame counter at offset 16 to obtain a byte offset, adds it to the y-coordinate from offset 2 to form the final vertical source coordinate, then calls another routine with the x-coordinate from offset 0 and computed coordinates.
- `update_sprite_position_and_state`: Updates sprite coordinates by reading position data from a table indexed via a structure pointer, performs boundary checks against global screen dimensions, and decrements countdown timers if specific conditions are met.
- `toggle_bitfield_entries`: Loops 72 times over a table of 34-byte entries starting at a fixed address, reading x and y coordinates from offsets 8 and 12 of each entry.
- `move_and_erase_sprite_entries`: Iterates over 72 entries starting at a fixed memory address, each 34 bytes apart.
- `initialize_sprite_entry_fields`: Stores two input words from d0 and d1 into global variables, then iterates over 8 entries of a sprite table starting at a fixed address.
- `iterate_grid_cells_for_blitter`: Returns immediately if a global counter is zero; otherwise loads a pointer into a table at a fixed address and runs nested loops (12 iterations outer, 16 inner) over a 2D grid of bytes.
- `skip_table_entries_by_count`: Reads a count from offset 4 of a structure at a fixed address, reads a stride value from offset 12, shifts the stride right by one, then advances a pointer past that many entries each separated by twice the stride.
- `blit_tiles_from_null_terminated_list`: Stores d0 and d1 into two global variables, then loops reading bytes from a null-terminated list pointed to by a1.
- `initialize_shop_screen_display`: Initializes the shop display by resetting audio volumes, loading copper list pointers, and setting up sprite positions via blitter setup routines.
- `dispatch_game_state_handler`: Calls another routine, loads a pointer from a global variable, dereferences it, advances by 12 bytes, reads two word values from globals into d0 and d1, sets d2 to 9, loads an address into a4, and calls another routine.
- `process_score_events_and_load_level`: A chain of threshold checks on a global score variable: when the score exceeds each threshold (600, 500, 80, 300, 752, etc.), it subtracts that amount, calls a sound-effect routine with type 7, and sets various game-state flags or counters.
- `read_joystick_direction_bits`: Reads the joystick data register at custom chip offset 12 and tests individual direction bits.
- `copy_word_arrays_to_destinations`: Copies 32 consecutive 16-bit words from the pointer in a0 into a destination starting at a fixed address, writing each word at offset 2 of every 4-byte slot.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies 95 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_sprite_coordinates_to_globals`: Copies five pairs of 32-bit coordinate values from consecutive global locations into a block of ten word-sized globals starting at offset 45938, then computes a base pointer by indexing through a table and adding offset 12, stores that pointer in a global variable, and writes it plus offsets 0, 40, 80, 120, and 160 into five consecutive word pairs starting at address 63886.
- `store_sprite_offsets_to_globals`: Computes a pointer by indexing into a table at a fixed address with index zero, adds offset 12 to get a base address stored in a global variable.
- `store_sprite_pointers_from_table`: Loads a pointer from a global table at chip memory address, adds offset 12 to get a base address stored in a global variable, then writes five sets of high and low word pairs (at offsets 40 apart) into consecutive global variables starting at another address, each pair representing the upper and lower 16 bits of successive addresses.
- `store_sprite_pointers_from_second_table`: Identical in structure to the first routine but loads its base pointer from a different global table at chip memory address, adds offset 12, and writes five sets of high and low word pairs into the same global destination variables.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_addi_tst_beq_jsr_rte`: Short code fragment that copies 1 to a fixed memory address, then adds 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies 16 to a fixed memory address, then returns from the exception.
- `frag_lea_move_cmpa_ble_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 0 to the memory at a0 (advancing a0), then copies 0 to the memory at a1 (advancing a1), then compares a1 with an address, then branches if the comparison was less or equal, then returns.
- `decompress_sprite_pixel_data_rows`: Reads a global index, scales it by four, and loads a pointer from a table to obtain source header fields (two words and one byte) which are copied into globals.
- `format_number_as_decimal_string`: If the input in d0 is zero it loads a pointer to a global buffer and sets d3 to two then returns.
- `increment_digit_counter_with_carry`: Tests a flag byte in d1; if zero it compares d0 against a limit in d2, incrementing a byte at the pointer in a0 repeatedly while d0 exceeds the limit (subtracting the limit each time), then stores an ASCII zero character at the next byte position and increments a counter in d3.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_blitter_copy_from_global_table`: Computes a source address by indexing into a global table using a byte from another global variable shifted left by 5, adjusts it by multiplying d1 by 200 and adding an offset derived from d0, then calls the blitter wait routine and programs the Custom blitter registers for a copy with BLTCON0 set to fill mode with mask 4082, writing source, destination, and modulo values.
- `setup_blitter_copy_from_second_table`: Similar to the previous routine but computes its source address by indexing into a different global table at chip memory address rather than using the indexed global table, then calls the blitter wait routine and programs the same set of Custom blitter registers with identical control values.
- `setup_blitter_copy_preserving_registers`: Performs the same blitter register setup as the previous routines (fill mode with mask 4082, source from a global table entry adjusted by d1 times 200) but wraps the entire operation in a movem save and restore of all data and address registers to preserve caller state.
- `setup_blitter_copy_from_third_table`: Computes its source address directly from a global table at chip memory address without an additional index lookup, then calls the blitter wait routine and programs Custom blitter registers with fill mode mask 4082, setting destination path, source path, and modulo values for the transfer.
- `configure_blit_display_entries`: Validates an index, computes source and destination addresses from lookup tables, stores a blit descriptor into a linked list, then calls a setup routine twice to program the custom chip blitter registers for two display operations.
- `setup_blitter_copy_with_mask_fca`: Computes a source address from the object table indexed by d2, adjusts it by d1 times 200 plus an offset from d0, calls the blitter wait routine, then programs Custom blitter registers with BLTCON0 set to fill mode with mask 4042, modulo values of negative two for A and B channels, and a size incremented by one from the value at offset 10 of the object.
- `setup_dual_blit_without_bounds_check`: Performs the same two-pass blitter operation as the bounds-checked variant but without validating d2; it builds a descriptor in a linked list structure, executes a first blit with BLTCON0 equal to 2544, then after restoring registers executes a second blit with mask 4042 and negative-two modulo values for both A and B channels.
- `queue_blit_operation`: Reads an index from a global byte, selects a 12-byte entry from a table, and if its height word is nonzero, resets the entry's counters to sentinel values and calls a blitter-setup routine with source/destination pointers, width, and height.
- `queue_blit_and_copy_from_tile`: Reads a global byte index, stores it to another global word, looks up a base address from a table scaled by thirty-two, and computes a source address using d1 multiplied by two hundred plus a sub-offset derived from the low nibble of d0.
- `execute_queued_blit_entry`: Reads a global byte index scaled by four to locate a pointer in a table, then indexes into a twelve-byte record using d6 multiplied by twelve.
- `queue_blit_and_copy_second_pool`: Identical in structure to the routine at R2 but uses different destination tables: it indexes into tables at offsets sixty-five thousand five hundred twenty-eight and sixty-five thousand five hundred thirty-six with a stride of three hundred instead of nine hundred sixty.
- `execute_queued_blit_second_pool`: Reads a global byte index scaled by four to locate a pointer in a table at offset sixty-five thousand five hundred twenty-eight, then indexes into a twelve-byte record using d6 multiplied by twelve.
- `blit_tile_to_screen_directly`: Looks up a base address from a table indexed by d3 scaled by thirty-two, resolves an input structure via a pointer table indexed by d2, and computes a source address using d1 multiplied by two hundred plus a sub-offset from the low nibble of d0.
- `copy_tile_bytes_to_buffer`: Looks up a destination address from a table indexed by d3 scaled by thirty-two and resolves a source structure via a pointer table indexed by d2.
- `read_joystick_directions_and_fire`: Reads the JOY1DAT register at custom chip address sixty-five thousand five hundred thirty-two into d3.
- `copy_tile_dimensions_to_table`: Reads a global byte index, computes two offsets into a table by scaling it by thirty-two and toggling bit zero for the alternate half.
- `set_or_clear_tile_pixels`: Looks up a base address from a table indexed by a global byte scaled by thirty-two, then computes a pointer using d1 multiplied by two hundred plus an offset derived from d0 shifted right by three.
- `toggle_bitfield_entries_2`: Validates two coordinate values (must be non-negative, less than 320 and 224 respectively), then computes a pointer into a table of pointers indexed by a global byte shifted left by 5.
- `calculate_combined_values`: Calculates a 32-bit value using d4, d5, and d6 and returns it in d0.
- `flash_background_color_gradient`: Writes a descending gradient of values from 4095 down to 0 into the COLOR00 register, repeating this sweep 16 times in nested loops.
- `flash_background_alternating_colors`: Alternately writes 0 and 3855 (magenta-ish) to the COLOR00 register in a nested loop of 16 outer by 256 inner iterations, then writes black to COLOR00 for 16 more iterations.
- `flash_background_red_alternating`: Alternately writes 0 and 3840 (red) to the COLOR00 register in a nested loop of 16 outer by 4096 inner iterations, then writes black to COLOR00 for an additional 4096 iterations.
- `disable_interrupts_save_state`: Calls exec Disable to stop task switching, saves the current INTENAR and DMACONR values into global variables, then writes 32767 to both INTENA and DMACON registers to enable all interrupts and DMA channels.
- `restore_interrupts_enable_tasks`: Restores three saved global values back to their original locations, then ORs the saved INTENA value with 49152 and writes it to INTENA, and ORs the saved DMACON value with 33024 and writes it to DMACON, re-enabling interrupts and DMA. It then calls exec Enable to resume task switching and calls another routine via a library offset before returning zero.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (movea.w, movea.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_level_display_hardware`: Calls another routine, then repeatedly divides a global word by 5, shifts the result left by 2 bits, adds an incrementing offset (17 through 20), loads one of several chip memory addresses into a0, and calls a function pointer from a global variable five times.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 1 into d0, then returns.
- `iterate_tile_map_drawing_blits`: Stores d0 and d1 into globals, then loops reading bytes from a pointer in a1 until a zero terminator.
- `process_tile_placement_list`: Saves registers d0 through d7 on the stack, stores two input words into globals, then reads bytes sequentially from a pointer in a1.
- `frag_cmp_bne_addi_bra`: Short code fragment that compares d3 with 39, then branches if the last result was not zero, then adds 5 to a fixed memory address, then jumps to another point in the code.
- `draw_tile_with_type_thirty_six`: Checks whether d3 equals 36; if so it adds two to a global x-offset, loads the adjusted x and y offsets and the tile type into d0, d1, and d2, computes a source pointer by indexing through a linked table at a fixed address and adding offset 12, then calls another routine to perform a blitter copy.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_game_level_setup`: Clears a global word to zero, loads five chip-memory source pointers with indices one through five into registers and dispatches each through a function pointer table entry, then calls two sub-routines.
- `increment_triple_counter_wrapped`: Increments three counters (d0 starting at 1, d1 starting at 6, d2 starting at 9) with carry propagation: when d0 reaches 16 it jumps to a reset path that writes 4095 to a hardware register; otherwise d1 increments and wraps at 16, then d2 increments and wraps at 16.
- `decrement_triple_counter_fade_audio`: Decrements three counters (d0 from 15, d1 from 15, d2 from 15) with carry: when d0 reaches 1 it branches to a second section that clears a global flag, loads 60 into d0, and loops decrementing it while writing the value to all four AUD0VOL through AUD3VOL registers for a fade-out effect.
- `initialize_display_with_copper_lists`: Calls another routine, then loads two copper list addresses (a fixed address and a fixed address) with indices seven and eight respectively, invoking a function pointer from a global table twice.
- `initialize_display_conditional_copper`: Calls another routine, then tests a global flag; if zero it uses index nine, otherwise it switches to index ten.
- `initialize_display_with_five_copper_lists`: Calls another routine, then loads five copper list addresses (a fixed address, a fixed address, a fixed address, a fixed address, a fixed address) with indices eleven through fifteen, invoking a function pointer from a global table for each.
- `frag_bsr_move_dbra_rts`: Short code fragment that calls another routine, then copies 100 to d0, then calls another routine, then loops back while counting down d0, then returns.
- `find_max_byte_build_linked_list`: Scans 128 bytes starting at offset 952 within a structure at address 36200, finding the maximum byte value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_two_channel_audio_display`: Increments a global frame counter and compares it against a limit; when the limit is reached it resets the counter, waits for vertical blank by polling VPOSR, programs DMA via DMACON, delays 300 iterations, then writes audio length pointers to AUD0LCH and AUD1LCH from chip-memory addresses.
- `process_display_command_entry`: Processes display commands by extracting sprite or object data from structures, writing position and dimension values to hardware registers at specific offsets, and dispatching special command types through a handler routine.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `process_input_command_dispatch`: Reads a command type from the low nibble of a word at offset 2 of the structure in a6 and dispatches accordingly: type 0 selects a value from a table, types 1 and 2 adjust a 12-bit position field at offset 16 with wrapping at bounds 113 and 856, type 3 applies directional movement with acceleration toward a target, and type 4 performs a scaled lookup.
- `frag_or_ori_subi`: Short code fragment that merges 41 into d5, then merges 76 into d3, then subtracts an address from the memory just below a1 (moving a1 down), then merges 0 into d2, then merges 0 into d0.
- `frag_bsr_move_dbra_rts_2`: Short code fragment that calls another routine, then copies 100 to d0, then calls another routine, then loops back while counting down d0, then returns.
- `find_max_byte_build_list_mute_audio`: Performs the same scan of 128 bytes from offset 952 in a structure at address 36200 to find the maximum byte value, then builds a linked list of 30 entries using offsets computed from that value and word values at offset 42 of 30-byte records.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_four_channel_audio_display`: Increments a global frame counter and compares it against a limit; when the limit is reached it resets the counter, waits for vertical blank by polling VPOSR, programs DMA via DMACON, delays 300 iterations, then writes audio length pointers to all four channels AUD0LCH through AUD3LCH from chip-memory addresses.
- `process_display_command_entry_2`: Processes a display command structure: extracts a high-nibble object index from the command word, looks up sprite or graphic data from a table indexed by that value, computes screen coordinates and stores them into the structure fields at offsets 8, 10, 14 and 18.
- `mask_and_compare_word_2`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `process_input_command_dispatcher`: Dispatches on the low nibble of the command word at offset 2 of the structure in a6, routing to sub-handlers for cursor movement (offsets 16 and 18 with clamping), joystick fire via CIAA_PRA bit 1, and other input actions.
- `frag_move_bsr_rts`: Short code fragment that copies 512 to a fixed memory address, then copies 63376 to a fixed memory address, then copies 49664 to a fixed memory address, then calls another routine, then copies 0 to a fixed memory address, then returns.
- `frag_cmp_bcs_move_rts`: Short code fragment that compares d0 with a fixed memory address, then branches if the carry flag is set, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `start_audio_dma_channels`: Starts Paula audio DMA playback on channels 2 and 3 by loading sample pointer, length, period, and volume from global state variables, then enables DMA and interrupts via DMACON and INTENA. If a stop flag is set, it instead disables DMA and interrupts and mutes both channels.
- `frag_subi_bne_bsr_move_rte`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then copies 1 to a fixed memory address, then copies 512 to a fixed memory address, then returns from the exception.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address, then copies 512 to a fixed memory address, then copies 15 to a fixed memory address, then copies 512 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.

### Gnome (1991)(Real Arcade)[cr].adf bytes 1024-19456 (code never loaded by a reference run)

- `update_sprite_animation_state_2`: Updates a sprite structure pointed to by a0, reading velocity from offsets 0 and 2, comparing against boundary values derived from a lookup table indexed via a global pointer at offset 8936, toggling bit 0 of the word at offset 10 to select alternate animation frames, decrementing a countdown timer at offset 26, and writing new position and frame data back into the structure.
- `select_next_active_sound_slot`: Uses d7 as an index into parallel tables at global addresses 6dfc, 6e14, 6e2c, and 6e44; if the active flag at the indexed entry is nonzero and a counter at offset 6e44 does not exceed 7, it copies a value from a global variable at 6e5e into the table at 6e2c, sets the counter to 8, then branches into another routine.
- `update_audio_channel_volumes`: Iterates over entries in a table indexed by d7, reading position and velocity from the structure at a0, validating coordinates against bounds (320 horizontal, 224 vertical), computing an audio channel index, and toggling bits in volume registers for channels 0 through 3; also zeroes all four AUD0VOL through AUD3VOL registers when no valid entry is found.

### Gnome (1991)(Real Arcade)[cr].adf bytes 19968-29184 (code never loaded by a reference run)

- `read_joystick_diagonal_axes`: Reads the joystick data register at Amiga hardware offset twelve, then checks pairs of direction bits (bits zero and one for the horizontal axis, bits eight and nine for the vertical axis) using a mask-shift-XOR pattern to detect opposing simultaneous presses.
- `frag_move_dbra_rts`: Short code fragment that copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `delay_writing_white_to_color`: Writes the value 4095 (white) to the Amiga color register fifteen times with a delay loop between each write, then writes zero to the same color register another 4095 times with a delay loop between each write.
- `clear_color_registers`: Saves registers d0 and d1 on the stack, then writes value 0 to the color register at offset 256 of the custom chip memory fifteen times in a nested loop (outer loop of 15 iterations, inner loop of 255 iterations each).
- `flash_background_color`: Writes white (value 4095) to the background color register in a nested loop of 16 iterations by 4096 iterations, then writes black (value 0) to the same register in a single loop of 4096 iterations, producing a brief flash effect.
