# Game 4159 (king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04159). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922336 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 88 of 88 named (0 author symbols), 88 of 88 described (20 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1627 of 1628 (99.94%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3066 of 3066 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7706 |
| code | 13216 |
| data | 163471 |
| padding | 1175 |
| unused | 736768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB | 2 | 177 | 6 |
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2780 | 71 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 92 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- runtime segment an address (play-lgpc01): 1394 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `clear_chip_memory_set_interrupts`: Sets a global flag to one, clears 1024 longwords starting at chip address 61440, sets another global word to one, stores a routine address into an exception vector, writes two values to the custom interrupts register, calls a subroutine, then clears memory from a fixed address to a fixed address in a loop.
- `process_vbi_interrupt_and_copy_chip`: Increments a global frame counter, checks for vertical blank interrupt via the custom chip interrupt request register, decrements three countdown timers setting blitter channel enable values in DMACON as each reaches zero, conditionally calls two subroutines when a state flag is clear, then copies 1024 longwords from chip memory at address 61440 to a destination buffer and clears the copy-pending flag.
- `copy_block_and_clear_interrupts`: Copies 1024 longwords from the source buffer in a0 to the destination in a1 using a dbra loop, then clears a global word at offset 740f2 and tests another global word at offset 75032.
- `initialize_level_state_2`: Sets up the stack pointer, enables DMA via DMACON, clears two chip memory regions (one of 12800 longwords starting at 48640 and another of 3200 longwords starting at 61440), then enters a loop incrementing a counter until it reaches an address while calling subroutines and checking a global flag.
- `initialize_level_state`: Clears numerous global state variables including scroll offsets, timers, and object counters, then selects one of four data table pointers based on a level index stored in a global variable.
- `copy_sprite_data_to_display`: Copies 16-byte sprite entries from a source table at address 383e0 into a display buffer at c124, spreading words across offsets 0, 2560, 5120, 7680, and 10240 in a nested loop of 3 rows by 10 columns.
- `copy_seven_sprite_blocks`: Saves all registers, then loops 7 times calling another routine that copies sprite data from a source table at 38840 or 388e0 into the display buffer at c1e0.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `check_object_collision_states`: Computes a reference coordinate pair from global variables, then iterates over two object tables (13 entries at one address with 32-byte stride, up to 128 entries at another with 64-byte stride), performing axis-aligned bounding-box overlap tests between each active object's position and the computed coordinates.
- `process_menu_input_state_machine`: Reads joystick input bits into d7, decrements a frame delay counter, and dispatches through a state variable using a switch on values 0 through 6 plus 16 and 18.
- `search_table_and_advance_index`: Searches a null-terminated word table starting at a global address for a match with a global value; on match it clears one global word, sets another to 4, increments a third global by 4 masked to the range 0-4080, and returns.
- `search_table_for_match_value`: Searches a null-terminated word table starting at address 72498 for a match with a global value; returns 0 on match or -1 if the end-of-table sentinel is reached without finding it.
- `increment_counter_with_limit_check`: Checks two global flags and returns early if either is nonzero.
- `decrement_counter_with_floor_check`: Checks two global flags and returns early if either is nonzero.
- `process_menu_item_selection`: Scans a table at fixed memory starting with entries of 16 words each, skipping entries whose first word or word at offset 14 equals -1, and dispatches on the type field at offset 8 (types 1, 4, and 6 jump to one handler; type 2 jumps to another that additionally requires a value at offset 10 between 2 and 6).
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_object_animation_frames`: Iterates over up to 128 object slots of 64 bytes each starting at a fixed memory location, skipping empty or inactive entries.
- `initialize_tile_entry_slots`: Sets the header word of the entry pointed to by a0 to -1, then loops up to 5 sub-entries starting at offset 16.
- `spawn_object_in_free_slot`: Decrements a global countdown; if still positive it returns.
- `spawn_object_on_timer_expiry`: Decrements a global timer; if still positive it returns.
- `update_projectile_state_machine`: Updates a projectile state machine by decrementing timers at offsets 6, 12, 20, and 22, cycling animation frames via offset 12, and calling a routine to select a new direction when the timer expires.
- `frag_move_and_asl_add_movea_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then copies the top of the stack to d0, then returns.
- `initialize_tile_render_buffer`: Clears a 16384-byte region starting at a fixed address, then iterates over 12 groups of 20 entries, copying five words from source data into a render buffer at offsets 0, 32768, 49152, 65536, and 16384 within each entry.
- `increment_string_digits_with_carry`: Iterates a count from d0 times, processing each byte in a global string buffer: if the byte is a space it is replaced with '0', then 1 is added to the value.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_bitmapped_rows_to_buffer`: Reads a byte from the source in a0, substitutes space with colon if needed, then computes a source offset by shifting right 2 and multiplying by 160, adjusting by bit tests on bits 1 and 0 of the same byte.
- `manage_character_selection_cursor`: Initializes an 8-byte selection buffer by copying from a source table (replacing space characters with semicolons), then compares it against a grid of character entries to find a match or determine insertion order.
- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_and_copy_tile_entries`: Loops reading bytes from the buffer in a0 until it encounters a byte equal to 255.
- `copy_mapped_bitplane_rows`: Reads a byte from the buffer in a0, masks with 63, shifts right by 2, multiplies by 160, and adjusts by bit tests on bits 1 and 0 to compute an offset into the source table at a fixed address.
- `frag_move_dbra_rts`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `traverse_linked_list_entries`: Computes a target value from two global variables by shifting one right by 4 and adding the other.
- `copy_word_tile_data_grid`: Copies 16-bit tile data from a source table indexed by entries in a global word array into a destination buffer at offset 48640.
- `unpack_and_blend_sprite_planes`: Calls another routine, then iterates over 16 entries of a descriptor table at an absolute address (stride 32 bytes) paired with a work buffer (stride 704 bytes).
- `copy_longword_block_data`: Iterates 16 entries from a descriptor table at absolute address and a source buffer.
- `update_sprite_block_visibility`: Iterates up to 16 sprite entries at a fixed source address, computing each entry's screen position from global camera offsets and marking it as off-screen (sentinel value) or on-screen based on distance bounds.
- `calculate_direction_and_lookup_table`: Computes a direction value by comparing two coordinate pairs in d0/d2 and d1/d3 against each other, setting bits based on which is greater and subtracting to get absolute differences.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compare_coordinates_and_index_table`: Subtracts one coordinate from another to get a difference, then applies a mask derived from the magnitude of that difference (65532, 65520, or 65472 depending on whether the difference exceeds 4, 8, or 16 in the upper bits) to both values and checks if they match at that granularity.
- `refine_index_and_read_table_word`: Takes a base index in d4 and two values in d0 and d1, performing three successive shift-and-compare tests: shifts d1 right by 1 and adds 2 to d4 if less than d0, then shifts d1 left by 1 and adds 2 more if still less, then shifts d0 right by 1 and adds 2 if greater than the doubled value.
- `iterate_and_reset_flag_entries`: Loops up to 64 times over a fixed array starting at an absolute address, advancing by 16 bytes per entry.
- `update_sprite_positions_2`: Iterates over a table of 64 sprite entries, computing each entry's screen row relative to a global scroll value stored at a global variable; entries whose row is off-screen or beyond a distance threshold are deactivated by writing -1 into the entry and clearing a linked reference.
- `merge_overlapping_sprite_entries`: Iterates over a list of 128 sprite descriptors at chip RAM address a fixed address, computing a scroll offset and checking each sprite's vertical position against it.
- `shift_and_blend_tile_rows`: Shifts a block of thirty-nine longwords in the structure pointed to by a6 upward by one slot, then iterates eight times over source data at a chip-RAM address computed from d0 multiplied by 192 plus an offset, performing AND and OR blending operations between source and destination longword pairs.
- `read_sprite_data_to_globals`: Computes a chip-RAM address from two input coordinates in d0 and d1 by shifting each right four bits, scaling one by 320 and doubling the other, then reads nine words at fixed offsets of 0, 320, and 640 bytes across three rows and stores them into consecutive global word variables starting at an absolute address.
- `fill_memory_regions_with_ones`: Fills a block of 64 entries of four longwords each at an absolute address with the value -1, then fills 2047 consecutive longwords at another absolute address with -1, and finally writes pairs of longwords at offsets 0 and 24 across sixteen 32-byte-strided slots at a third absolute address, all set to -1.
- `copy_terminated_word_list_entries`: Uses d0 as an index into a table of pointers, follows the pointer to a source word list, and copies groups of six words followed by a sentinel value of -1 into consecutive 64-byte blocks at a fixed destination address, looping until it encounters a -1 terminator in the source.
- `frag_addq_ori`: Short code fragment that adds 2 to the memory just below a4 (moving a4 down), then merges 252 into d7, then merges 4 into d7 (2 times in a row).
- `update_display_buffer_coordinates`: Clears a global flag, calls a tile-copy routine three times with computed source and destination addresses derived from global coordinates, then calls a coordinate-combining routine twice to compute display positions and stores the resulting word values into fixed offsets of a chip-RAM buffer at 61440, setting bit 7 on alternate entries.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers`: Computes two source addresses by multiplying d0 by 192 and adding fixed base offsets, then copies 16 rows of 4 words each from both sources into the buffers pointed to by a4 and a5.
- `adjust_coordinate_value`: Reads a value from a global memory location, modifies it by adding 2 and masking with 4094, then uses this adjusted value as an address to read another value.
- `update_sprite_positions`: Updates sprite positions by adding input values to coordinates, storing results in global variables and calling another routine to process the data.
- `deactivate_sprites_by_clearing`: Loops up to six times reading entries from a source list in a0, copying a word from a1 into each entry, then if the type field at offset 6 is not -1 it writes -1 into that field and also writes -1 into the first word of the corresponding structure in a table indexed by multiplying the type field by 16 and adding a base address.
- `copy_pattern_data_to_display`: Uses d0 masked to four bits as an index into a pointer table, then copies words from the source pattern data into a destination buffer using three nested loops with counters of 20, 12, and 8 iterations respectively, advancing the destination by fixed byte offsets between inner loop passes.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `load_background_data`: Loads background data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `increment_and_reset_counters`: Increments a counter and checks if it reaches zero after masking with 15; if so, increments another counter and continues with a sequence of operations including resets and calls to other routines.
- `load_sprite_data`: Loads sprite data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `poll_joystick_and_advance_frame`: If a global flag is zero, reads the joystick port data register and the CIAA peripheral response register, combines direction and fire-button bits into a stored word, and returns.
- `read_joystick_input`: Reads the joystick port data register at a fixed address and the CIAA peripheral response register at a fixed address, tests individual bits for directional and fire-button states using bitwise operations including a shift-and-XOR edge detection technique, then stores the combined result as a word into a global variable.
- `compute_bitmasks_copy_word_table`: Reads a global word value, shifts it right by 3 and masks off the low bits to form an offset added to five base addresses starting at a fixed address in steps of 16384, stores each result as a full 32-bit word into a table at offsets 10 through 42 of a structure, then copies 31 words from a global source array to the hardware color register area at a fixed address.
- `init_display_hardware`: Waits for bit 5 of the interrupt request register, clears it after a delay loop, then sets display mode registers including BPLCON0, BPLCON1, BPL1MOD, BPL2MOD, DDFSTRT, DDFSTOP, DIWSTRT, and DIWSTOP, zeroes eight chip memory regions, copies thirty-two color words and a COP-length block from tables, stores the coplist address at offset 128 of the custom registers, and writes DMACON to enable DMA channels.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address.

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
