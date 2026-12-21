# Game 4159 (king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04159). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922528 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 90 of 90 named (0 author symbols), 90 of 90 described (19 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1649 of 1650 (99.94%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3088 of 3088 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7706 |
| code | 13362 |
| data | 163517 |
| padding | 1175 |
| unused | 736768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB | 2 | 177 | 6 |
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2802 | 73 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 92 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- runtime segment an address (play-lgpc01): 1416 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 54 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]/King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB: emu (own depacker stub) stream found by ancient scan (148944 -> 19984 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 address
- king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]/King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB

- `decode_compressed_data`: Decompresses bitstream data using a recursive decoding process, writing output bytes through a pointer while managing internal state and checksums.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `decode_bitstream`: Processes compressed bit data using recursive manipulation and decoding routines, writing output bytes through a pointer while managing internal state and control flow based on bit values.
- `bit_manipulate_recursive`: Performs bit manipulation operations on input data using right shifts and rotates, recursively calling another routine based on certain conditions.
- `decode_bits_recursive`: Performs bit manipulation on input data using right shifts and rotates, recursively calling another routine when certain conditions are met, with a loop controlling the number of iterations.

### King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_and_clear_buffers`: Sets up the stack pointer, clears chip memory regions at specific addresses, configures interrupt masks, initializes global game state variables including timers and pointers, and jumps to another routine after resetting display hardware parameters.
- `handle_vbi_timing_and_dma`: Increments a global frame counter, checks for a vertical blank interrupt via bit 4 of INTREQR, then decrements three countdown timers; when each reaches zero it writes a specific value to DMACON (1, 2, or 4) to toggle DMA channels.
- `copy_block_and_clear_interrupts`: Copies 1024 longwords from the source in a0 to the destination in a1 using a dbra loop, then clears a global word at offset 740f2.
- `reset_scene_and_clear_buffers`: Sets up the stack pointer, enables DMA channels via the DMACON register, clears two chip-memory regions (one from 48640 to 61440 and another of 3200 longwords starting at 61440), then enters a loop that calls a sub-routine until a global flag becomes nonzero or a counter reaches an address.
- `initialize_level_scene_state`: Clears numerous global word variables (scroll offsets, entity counters, animation state), copies four words from one table to another, selects a pointer from one of four addresses based on a level index stored in a global variable, then calls a sequence of subroutines to load tile data, set up camera position, and initialize entity and sprite systems.
- `copy_sprite_data_to_display_buffer`: Copies 16-bit words from two source tables into a display buffer at fixed address c124, spreading each group of five source words across offsets spaced 2560 bytes apart in an inner loop of 10 or 11 iterations over 3 rows.
- `copy_seven_fragments_to_buffer`: Saves all registers, loads a global word and subtracts 1; if the result is negative it calls another routine seven times in a loop, passing alternating source and destination pointers into a buffer at c1e0.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `check_camera_collision_triggers`: Computes camera center coordinates from global scroll variables into two position globals, then scans two entity tables (13 entries of 32 bytes at one address and up to 128 entries of 64 bytes at another) for entities whose bounding box overlaps the camera viewport.
- `process_player_animation_state`: Computes a sprite position from a global index scaled by sixteen, stores it along with a vertical offset, then decrements a frame counter and returns if still positive.
- `search_table_and_advance_index`: Scans a word table starting at a fixed address, comparing each entry against a global value until a match is found or a -1 sentinel is encountered.
- `validate_entry_against_global`: Iterates through a word table starting at a fixed address, comparing each entry against a global value until it finds a match or encounters a -1 sentinel.
- `increment_counter_with_limit_check`: Reads a global word and exits early if it is nonzero with its lower nibble clear.
- `decrement_counter_with_floor_check`: Reads a global word and exits early if it is nonzero with its lower nibble clear.
- `check_entity_screen_bounds`: Iterates through an entity table at a fixed address checking for valid entries and specific type/state flags, then verifies if the entity's coordinates fall within a bounding box relative to global screen variables before setting a global flag and calling another routine.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_entity_animation_frames`: Iterates through a block of 128 entity structures spaced 64 bytes apart, decrementing a countdown timer at offset 12 for each active entity.
- `initialize_tile_entry_slots`: Sets the header word at a0 to -1, then loops up to 5 times over entries spaced 8 bytes apart starting at offset 16 from a0.
- `spawn_entity_into_free_slot`: Decrements a global countdown word; if still positive it stores the decremented value and returns.
- `spawn_object_with_randomized_position`: Decrements a global countdown word; if still positive it returns.
- `update_entity_state_machine`: Processes a 32-byte entity structure pointed to by a0, decrementing frame counters at offsets 6 and 12 and advancing animation state based on values like 152 and 300.
- `frag_move_and_asl_add_movea_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then copies the top of the stack to d0, then returns.
- `initialize_render_buffer`: Clears a block of memory at a fixed address, then iterates over 20 columns and 12 rows, copying five words from source data at a computed offset into a render buffer using fixed byte offsets (0, 32768, 49152, 65536) within each tile slot.
- `increment_string_digits_with_carry`: Loops a count from d0 times, processing each byte of a global string in place: if the byte is a space it is replaced with '0', then 1 is added to the byte; if the result equals ':' (58) the byte is reset to '0' and the pointer moves back one position to propagate the carry.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_tile_rows_to_bitplane`: Reads a byte from the buffer in a0, computes a source offset by shifting right by 2, multiplying by 160, and adding 1 or 16 based on bits 1 and 0 of the byte (treating space as colon), then adds a base address to form a source pointer.
- `update_character_sprite_frame`: Reads 8 bytes from a source table (replacing space characters with semicolons), compares them against an existing sprite row using boundary sentinels to determine if a change occurred, and updates the display buffer accordingly.
- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_tiles_until_terminator`: Loops reading bytes from the buffer in a0: for each byte it computes a source address by multiplying d1 by 640, adding to d0, and adding a base offset, then calls another routine with that address.
- `copy_mapped_bitplane_rows`: Reads a byte from the buffer in a0, masks with 63, shifts right by 2, multiplies by 160, and adjusts by bit tests on bits 1 and 0 to compute an offset into the source table at a fixed address.
- `frag_move_dbra_rts_4`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `walk_linked_list_copy_values`: Computes a target value by reading a global word, shifting right by 4, and adding another global word.
- `copy_word_tile_data_to_planes`: Reads word entries from a table at a global address and uses each entry multiplied by 160 plus a base offset to form a source pointer.
- `copy_and_blend_bitplane_data`: Calls another routine, then iterates over 16 entries of a descriptor table at a fixed address, each entry 32 bytes apart.
- `copy_block_data_to_bitplanes`: Iterates 16 entries starting from a fixed address, checking each entry's first word and word at offset 28.
- `decompress_sprite_tile_row`: Iterates over an entity slot table at a fixed address, computing a chip-memory source address from position fields and a tile index, then copies 16 rows of sprite data into a work buffer at a fixed address.
- `calculate_direction_and_lookup_table`: Compares d1 against the threshold in d3 and d0 against the threshold in d2, building a direction flag (bit 1 or bit 0) and clamping each value to the absolute difference.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compare_masked_coordinate_values`: Computes the difference between two input coordinates, builds a bitmask by shifting right four bits and conditionally doubling twice to select either mask 65532, 65528, or 65472, then masks both coordinates with that value and compares them; stores eight in a register if they match, otherwise calls another routine for further comparison.
- `adjust_index_via_shifted_comparisons`: Compares d1 shifted right by 1 against d0, adding 2 to d4 when less; then compares d1 doubled against d0, adding another 2 if still less; finally compares d0 shifted right by 1 against d1, adding a last 2 if the condition holds.
- `iterate_and_set_entry_flags`: Loops up to 64 times over a fixed array starting at an absolute address, advancing by 16 bytes per entry.
- `update_sprite_visibility_and_tiles`: Iterates over up to 64 sixteen-byte sprite entries starting at a fixed table, computing each entry's screen row relative to a global scroll value stored in another global variable.
- `spawn_projectiles_from_active_units`: Iterates 128 unit slots at a fixed address, checks each for on-screen visibility within a row range, then scans up to six sub-entries per unit for an available slot in a global pool at a fixed address.
- `shift_and_blend_tile_rows`: Shifts a block of thirty-nine longwords in the structure pointed to by a6 upward by one slot, then iterates eight times over source data at a chip-RAM address computed from d0 multiplied by 192 plus an offset, combining each group of five longwords with AND and OR operations into the destination structure.
- `read_sprite_data_to_globals`: Computes a chip-RAM address from two input coordinates in d0 and d1 by shifting each right four bits, scaling one by 320 and doubling the other, then reads nine words at fixed offsets of 0, 320, and 640 bytes across three rows and stores them into consecutive global word variables starting at an absolute address.
- `fill_memory_regions_with_ones`: Fills a block of 64 entries of four longwords each at an absolute address with the value -1, then fills 2047 consecutive longwords at another absolute address with -1, and finally writes pairs of longwords at offsets 0 and 24 across sixteen 32-byte-strided slots at a third absolute address, all set to -1.
- `copy_word_list_to_bitplane_buffer`: Uses an index in d0 to look up a pointer from a table, then copies sequences of words from the source into a buffer at an absolute address, writing groups of six words followed by a -1 terminator and repeating until a -1 sentinel is found, advancing the destination by 64 bytes per outer iteration.
- `frag_addq_ori`: Short code fragment that adds 2 to the memory just below a4 (moving a4 down), then merges 252 into d7, then merges 4 into d7 (2 times in a row).
- `prepare_display_bitplane_data`: Clears a global flag, then calls two subroutines to copy tile rows into buffers at fixed chip-RAM addresses using coordinates from global variables, calls another subroutine to shift and combine coordinate values, stores the resulting words with bit 7 set into four pairs of offsets in a display buffer, sets the flag to one, and performs a final coordinate-adjusted copy based on a direction flag.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers`: Computes two source addresses by multiplying d0 by 192 and adding fixed base offsets, then copies 16 rows of 4 words each from both sources into the buffers pointed to by a4 and a5.
- `adjust_coordinate_value`: Reads a value from a global memory location, modifies it by adding 2 and masking with 4094, then uses this adjusted value as an address to read another value.
- `update_sprite_positions`: Updates sprite positions by adding input values to coordinates, storing results in global variables and calling another routine to process the data.
- `deactivate_sprites_by_clearing`: Loops up to six times reading entries from a source list in a0, copying a word from a1 into each entry, then if the type field at offset 6 is not -1 it writes -1 into that field and also writes -1 into the first word of the corresponding structure in a table indexed by multiplying the type field by 16 and adding a base address.
- `copy_pattern_data_to_display`: Uses an index masked to four bits to look up a source pointer from a table, then copies words into a destination buffer using three nested loops with counters of 19, 11, and 7, advancing the destination by 280 bytes between inner rows and 40 bytes between outer groups.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `load_background_data`: Loads background data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `increment_and_reset_counters`: Increments a counter and checks if it reaches zero after masking with 15; if so, increments another counter and continues with a sequence of operations including resets and calls to other routines.
- `load_sprite_data`: Loads sprite data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `poll_joystick_or_advance_frame`: If a global flag at offset 13386 is zero, reads the joystick port data register and CIAA PRA to compute directional states with edge detection via shift-and-XOR, stores the result in a global word at offset 18284, and returns.
- `read_joystick_input`: Reads the joystick port data register and extracts directional states using bitwise operations, including edge detection via shift-and-XOR on two direction bits.
- `compute_bitmask_offset_table`: Reads a global word value, shifts it right by three and masks off the low bits to form an offset added to five base addresses starting at thirty-two thousand in steps of four thousand, storing each result as a full 32-bit word into a structure at offsets ten through forty-two.
- `init_display_hardware`: Waits for bit 5 of INTREQR, clears it after a delay loop, then sets BPLCON0, BPLCON1, BPL1MOD, BPL2MOD, DDFSTRT, DDFSTOP, DIWSTRT and DIWSTOP.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_input_state`: Updates input state variables including joystick and mouse button statuses, increments a counter in a global structure, and manages interrupt enable flags before returning.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address.
- `update_counters`: Increments two global counters and processes data from a buffer until it encounters a zero byte, then calls another routine.
- `initialize_blitter`: Configures multiple blitter registers including address pointers, control words, and size parameters while waiting for a specific bit in a hardware status register to clear.
- `blitter_init_loop`: Increments a global counter and checks if it reaches a specific value, clearing the counter and setting up blitter registers when the condition is met.
- `frag_addq_bsr_bra`: Short code fragment that adds 1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_data_block`: Processes data through multiple shift and rotate operations, writing transformed values to an output buffer while iterating through nested loops with decrementing counters.
- `frag_movea_cmpa_bne_move_bra`: Short code fragment that copies a fixed memory address to a2, then compares a2 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_addq_lea_movea_moveq_move`: Short code fragment that adds 8 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a3, then loads the address of a fixed memory address into a5, then loads 24 into d3, then copies 256 to the memory at an offset from a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_tst_beq_jmp`: Short code fragment that copies 288 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then copies 24580 to a fixed memory address, then copies 33056 to a fixed memory address, then jumps to another point in the code.
