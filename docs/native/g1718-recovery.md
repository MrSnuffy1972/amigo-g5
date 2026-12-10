# Game 1718 (venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01718). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (933552 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 145 raw-word lines |
| Functions named and described | pass, 168 of 168 named (0 author symbols), 168 of 168 described (21 by rule, 111 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4804 of 4804 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2560 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6915 of 6915 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 31794 |
| data | 900220 |
| padding | 2 |
| unused | 1536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf:bootblock | 1 | 265 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3930 | 67 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2196 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 189 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 177 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 158 | 4 |
| Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf bytes 1024-3584 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]/Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf: custom-format (non-DOS) disk, 1755 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 2908 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1434 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 182 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]/Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf: bytes 1024-3584 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address+address
- venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]/Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf: 1 logged loads cover 2560 bytes of the image
- venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]/Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf: blocks 8-26 (bytes 4096-13824) outside the filesystem hold data, not code (opcode density 0.027, entropy 6.40)
- venus the flytrap (1990)(gremlin)[cr qtx][t +6 inner-city]/Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf: blocks 28-28 (bytes 14336-14848) outside the filesystem hold data, not code (opcode density 0.016, entropy 1.53)
- 1 never-loaded region(s), 2560 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 885760 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `update_dma_and_registers` (runtime segment an address): Updates several memory locations and hardware registers, including a DMA controller, and enters a loop that toggles a bit in a memory location while checking a condition. Kind: disk hardware/timing check. Pass path: the loop completes normally without triggering a sabotage/error state.

## Functions


### Venus the Flytrap (1990)(Gremlin)[cr QTX][t +6 Inner-City].adf:bootblock

- `boot_entry_enable_dma_interrupts`: Boot block entry that writes to the DMA control and interrupt enable registers and makes one call to a subroutine.
- `address_taken_routine_undecoded`: The decompiled body was unavailable; the record shows 15 instructions and a single call to another routine, and another routine takes its address.
- `store_handler_and_trap_zero`: Stores the address of a routine in a shared variable and then raises trap zero before returning.
- `split_position_by_twenty_two`: Splits a position into a quotient and remainder by 22, folding the remainder into the range zero to ten.
- `toggle_bit_two_and_store`: Steps a counter by an offset until it passes a limit held in a structure.
- `poll_status_until_zero`: Clears bit two of a flag byte, then repeatedly stores a word and calls a subroutine until a check returns zero.
- `forward_call_return_value`: Calls one subroutine and returns the value already on the stack.
- `sync_table_entry_with_target`: Sets bit two of a flag byte and clears it again when a field is zero.
- `step_until_values_match`: Calls a subroutine and then steps a stored value toward a second value, calling a subroutine on each comparison, until the two are equal.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `wait_port_bit_then_clear`: Calls a subroutine while bit four of a hardware status byte is set, then zeroes a word through a pointer.
- `wait_port_bit_clear`: Spins in a loop until bit four of a hardware status byte becomes clear, then writes zero to a word through a pointer.
- `count_word_to_limit`: Calls a subroutine and increments a counter word until it reaches 79.
- `increment_word_to_limit`: Increments a counter word until it reaches seventy-nine, looping while it stays below that limit.
- `clear_flag_bit_and_count`: Clears bit one of a flag byte, calls a subroutine, then increments a counter word.
- `set_flag_bit_and_decrement`: Sets bit one of a flag byte, calls a subroutine, then decrements a counter word.
- `pulse_low_flag_bit`: Clears and then sets bit zero of a flag byte, then calls a subroutine.
- `delay_long_count`: Counts a word down from 12288 to zero as a busy-wait delay before returning.
- `wait_port_bit_five_clear`: Spins while bit five of a hardware status byte stays set, then returns.
- `read_track_via_disk_dma`: Programs the disk sync word, length and pointer registers and starts a read, then waits on a flag bit before finishing the transfer.
- `write_disk_control_idle`: Writes a fixed disk control value to a register and returns.
- `scan_sync_and_decode_sector`: Scans track data for the sync word and decodes the sector that follows through subroutines.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `increment_global_counter`: It loads a value from a global variable into a register, adds one to it, and stores the incremented result back to the same global variable.
- `xor_fold_longword_table_masked`: XORs consecutive longwords from a pointer into an accumulator, with the count taken from a register shifted right by two.
- `copy_word_to_colour_register`: Copies a word into a colour register and repeats while a flag bit is set, then clears the flag and calls two subroutines.
- `clear_bits_seven_and_three`: Sets all bits of a byte, clears bit seven, calls a subroutine, clears bit three, then calls a subroutine again.
- `toggle_bit_three_around_call`: Sets bit seven and bit three of a byte, calls a subroutine, clears bit three, calls another subroutine, then sets bit three again.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_update_phases`: Decrements a global frame counter by four each invocation and, based on its value modulo eight and other global flags, calls a sequence of sub-routines to update sprite positions via blitter writes, process command streams for animated sequences, dispatch boss phase state machines, play queued audio samples, allocate free table entries, and configure blitter control registers for single or multi-plane bitplane modes.
- `update_scroll_and_copy_sprites`: Checks a global flag and, if set, increments a counter until it reaches 3, then advances a scroll offset by 2 and wraps it at 32 while decrementing a level index.
- `frag_lea_bsr_adda_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then adds 32 to a0, then compares a0 with 49732, then branches if the last result was not zero, then returns.
- `process_object_type_event`: Dispatches on the object type at offset 0 of the structure in a0, handling types including 172, 1234, 54, and 99 with distinct state updates such as incrementing counters, resetting fields, or traversing animation frame tables.
- `check_two_flags_set_state`: Clears a byte at a global address, then compares another global byte to 1 and branches if equal.
- `initialize_structure_from_registers`: Writes a constant 15 as a word at offset 0 of the structure pointed to by a0, stores values from d5 and d6 into fields at offsets 2 and 4 with additive adjustments of 5 and 27 respectively, then clears several byte fields within the structure.
- `advance_index_and_check_table`: Increments a long value at offset 20 of the structure in a0, then uses it as an index into a global table to check for values 254 and 255.
- `check_flag_and_set_timers`: Compares a global byte at an absolute address against 1; if not equal it returns immediately.
- `run_delayed_loop_with_call`: Checks two global bytes for conditions involving values 0 and 1, then if both pass, sets a global to 18 and enters a loop that repeatedly calls another routine until a counter condition is met.
- `update_animation_state`: Based on a state byte at offset 12 of the structure in a0, updates an animation frame counter at offset 11 with wrapping, sets a word timer at offset 4 to constants between 29 and 34 depending on state and a comparison value at offset 6, and reads a byte from a table when state is 3.
- `update_entity_state_machine`: Dispatches on a state byte at offset 12 of the structure in a0, updating horizontal velocity at offset 2, vertical position at offset 0, and direction or animation fields at offsets 6, 7, 11, and 15 according to the current state.
- `reset_entity_state_if_out_of_range`: Checks whether the 16-bit value at offset 0 of the structure in a0 falls outside the range from 416 to 672 decimal; if it does, stores zero at offset 6, two at offset 2, and 255 at offset 12, then returns.
- `spawn_entity_with_three_phases`: After verifying several global variables are zero and a signed byte is not below negative three, sets a global variable to three and clears another, then calls an initialization routine three times with global values of zero, sixteen, and thirty-two decimal, writing phase values one and two at offset fourteen of the returned entity structure before and after the second and third calls.
- `spawn_entity_with_four_phases`: After verifying several global variables are zero and a signed byte is not below negative four, sets a global variable to four and clears another, then calls an initialization routine four times with global values of zero, sixteen, thirty-two, and forty-eight decimal, writing phase values zero through three at offset fourteen of the returned entity structure after each call.
- `initialize_entity_position_fields`: Checks several global variables for zero conditions, then if all pass, sets a global flag, clears a byte at an offset from a base address, computes and stores position values into word fields at offsets 2 and 6 of a structure using a base pointer adjusted by the global value.
- `iterate_entity_list_update`: Iterates through a linked list of entities using a global pointer, calling a subroutine for each entity while checking termination conditions on offset values.
- `blit_bitplane_rows_to_screen`: Selects a source pointer from the structure in a6 based on a global flag, then loops 4 times writing to Amiga blitter registers: sets BLTAPTH and BLTDPTH with computed addresses using stride 32 for source and 13824 for destination, configures BLTCON0 to 2544 with no masking, sets word masks to all-ones, and triggers a blit of 512 words.
- `configure_blt_single_plane_mode`: Calls another routine, then checks if a global word is zero; if so it clears two long words pointed to by a4 and returns.
- `configure_blt_multi_plane_mode`: Calls another routine, then checks if a global word is nonzero; if zero it returns.
- `compute_sprite_tile_offset_2`: Reads a byte from a global table, adds an offset from the structure in a5, and branches on the result to compute and store tile offsets into a global variable.
- `compute_sprite_tile_offset`: Reads a byte from a table, adds an offset from the structure in a5, then branches on the result to compute and store tile offsets into global variables at 46852, 46856, 46860, and 46862 using shifts, masks, and multiplications by 52.
- `blit_sprite_tiles_to_bitmaps`: Selects between two source pointers at offsets 8 or 16 of the structure in a6 based on a global variable, then loops four times to blit sprite tiles from chip memory into bitplane memory using the Amiga blitter with BLTCON0 set for copy mode and destination modulo matching the tile width.
- `setup_blt_sprite_planes`: Checks a type byte at offset 0 of the structure in a5, optionally loads a byte from a table into offset 6, then computes two word values stored via a pointer in a4 based on a global count (using tripled value plus 2 or 4 depending on whether the count is below 13).
- `render_sprite_with_blt`: Checks a sprite type field at offset 0 of the structure in a5, computes chip memory source addresses from lookup tables indexed by a tile identifier at offset 6, and programs the Amiga blitter to copy sprite graphics into destination buffers pointed to by a4.
- `compute_blt_size_and_offset`: Clears global variables, reads a base address from a6 and optionally adjusts it using a global multiplier of 768.
- `frag_tst_beq_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra_bsr_rts`: Short code fragment that jumps to another point in the code, then calls another routine, then returns.
- `run_main_game_loop`: Runs an infinite outer loop that reads joystick fire button state from CIAA_PRA (bit 7), polls for input, updates a global index with wrap-around at 0 and 7, adjusts characters in a table at offset 4386 by decrementing or incrementing with ASCII range clamping, then scans through multiple rows of the table comparing bytes against a reference pattern.
- `reset_state_and_run_nested_loop`: Sets a global byte to 255 then to 0, calls another routine twice, then executes a nested loop of 16 outer iterations each containing an inner loop that decrements a value until it reaches negative one.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_bitfield_tables_in_loop`: Sets a counter to 31 and enters a loop that calls another routine four times per iteration, then initializes three tables of bitfield entries by setting a flag to 1 and calling a table-processing routine for 15, 15, and 6 entries respectively.
- `decrement_table_bitfields`: Iterates through a table of words pointed to by a1, decrementing three nibble-sized fields within each word (bits 0-3, 4-7, and 8-15) when they are nonzero, then repacks and stores the result back.
- `configure_blt_for_sprite_strip`: Computes a source address by multiplying d0 by 160 and adding it to a global pointer offset by d1, then sets up five Blitter channel registers (BLTAPTH, BLTDPTH, BLTCON0, BLTCON1, BLTSIZE) in a loop of 4 iterations, incrementing the destination pointer by 32 bytes and the source pointer by 8000 decimal each pass.
- `allocate_entry_from_input_buffer`: Checks a global variable and compares a word at a0 against several constant values; if conditions are met, it scans a table starting at a fixed address for an unused entry, then populates that entry with coordinates derived from the input buffer and a global position value, computing distances to set up movement parameters.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `parse_bitfield_and_advance_pointer`: Clears four global bytes, then reads a byte through a pointer stored in a global variable and tests bits 0 through 4 individually, setting corresponding global flags to one for each bit that is set.
- `copy_sprite_data_with_wraparound`: Calls a joystick-reading routine, adjusts a global counter with bounds checks, then loops eight times copying sprite data from a source structure into a destination buffer.
- `allocate_entries_with_type_codes`: Checks a global variable for zero; if nonzero, clears it twice, then calls another routine to find a free table entry.
- `find_free_entry_and_initialize`: Scans a table of entries starting at a fixed address for one whose first word is zero.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `start_dma_audio_channel`: Checks two global flags; if the first is clear it writes eight to the DMACON register to enable DMA for audio channel three and stores a value from d0 into a global variable, otherwise it writes four to DMACON for audio channel two.
- `play_queued_audio_sample`: Tests two pending flags; if the first is set it reads an index from a global variable, looks up sample length, period, volume, and data pointer from parallel tables, writes them to the Paula audio chip registers for channel three, sets the length register to 5000, enables DMA via DMACON, and clears the flag.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `start_audio_from_parameter`: Checks two global flags; if both are clear it uses the index in d0 to look up sample data, length, period, and volume from tables, then writes them directly to the Paula audio chip registers for either channel three or channel two depending on which flag is set.
- `decrement_and_update_dma_control`: Decrements two consecutive global bytes; if the first byte reaches zero, it writes eight to the DMA control register, and if the second byte reaches zero, it writes four to the DMA control register, otherwise it returns.
- `dispatch_boss_phase_machine`: Reads a global phase-state byte and dispatches through a series of conditional branches: increments or resets the phase counter (wrapping at 6 back to 5), checks secondary global flags and a table entry indexed by another global variable, then calls different subroutines depending on whether the current boss-phase value is 2, 3, 4, or 5.
- `decrement_multi_byte_counter`: Reads a multi-byte global counter and decrements it, handling borrow propagation across byte boundaries.
- `populate_table_entries_from_template`: If a global variable is nonzero it returns immediately; otherwise it calls another routine to find a free entry, writes type 4 and value 2 at offset 10, then calls again to find a second free entry and writes type 3 with several fields.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `initialize_table_entry_from_pointer`: Searches a table for an entry whose first word is zero, then populates it with type one, two data pointers from global tables, coordinate values copied from the structure in a0 at offsets 2 and 4, and various flags cleared or set.
- `update_sprite_positions`: Adjusts a global vertical offset by seven units based on a direction flag, then computes Amiga sprite positions for up to four sprites using two coordinate globals.
- `update_sprite_position_words`: Computes sprite position words from values in d3 and d6, stores them at offsets 120/122 and 240/242 of the structure pointed to by a0 (setting bit 7 on the second control word), then writes the high words to SPR6PTH and SPR7PTH.
- `read_joystick_fire_state`: Clears four shared state bytes, reads the joystick port and fire-button status and records them in shared variables.
- `process_joystick_input`: Reads joystick status bits from a memory location, performs bitwise operations to extract direction and button flags, and stores the results in global variables.
- `update_mouse_position_counters`: Reads the JOY0DAT register at custom chip offset 0, splits it into two bytes stored in global variables for horizontal and vertical movement deltas.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_display_table_entries`: Computes a memory offset from a global variable by halving it, multiplying by 24, and adding a base address.
- `dispatch_disk_state_machine`: Reads a global state variable and branches on its value: for states below 19 it loops over eight 32-byte entries in a table at 49444, writing a computed byte into offset 16 of active entries (type equals 14) and clearing their fields; for state 22 it sets the type field to 1229 and clears other fields; for state 24 it zeroes the type field.
- `initialize_first_empty_object_slot`: Loops through a table of 32-byte structures starting at a fixed address, advancing both a structure pointer and a parallel buffer pointer by 32 bytes each iteration until it finds an entry whose first word is zero or reaches the end address.
- `find_and_init_alternate_object_entry`: Loops through the same table of 32-byte structures as a sibling routine, advancing pointers by 32 bytes per iteration until an entry with a zero first word is found or the end address is reached.
- `frag_cmpi_bne_clr_move_rts`: Short code fragment that compares the memory at a0 with 54, then branches if the last result was not zero, then clears a fixed memory address, then copies 1234 to the memory at a0, then copies 44116 to the memory at an offset from a0, then clears the memory at an offset from a0 (3 times in a row), then returns.
- `process_sprite_command_stream`: Reads 16-bit command words from a data stream, dispatching on opcodes including zero (terminate), a large negative value that fills a sprite table at offset 49572 with default properties via a loop, another negative value that sets a global flag and returns, and a third that computes a source pointer using an index scaled by 32.
- `advance_strip_index_loop`: Reads a global byte counter and exits immediately if it is zero.
- `blit_four_screen_strips`: Computes a source chip-memory address from a word parameter pointed to by a6 (masked to 15 bits, multiplied by 128, offset by a global base plus 32), then performs four Blitter copy passes of 1024 pixels each (width 32 words, height 32 lines) with destination modulo set to 50 and source modulo 0 or -4 depending on bit 15 of the parameter.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `compute_address_table_entries`: Computes five memory addresses by summing a global base variable with another global offset (multiplied by three plus six) and adding per-entry constants of 6, 13830, a routine address, and 41478 decimal, storing the lower and upper 16-bit halves of each result as word pairs at offsets 2 through 38 in a table starting at an absolute address.
- `process_game_state_machine`: Reads a global state variable, branches on its value through multiple comparison chains using constants 1, 3, 4, 5, and 10, updates the same global variable with new state values, reads bytes from two table offsets (one at offset minus 16463 and one at offset minus 16783) when a certain condition is met, and calls another routine in some branches.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_table_values`: Clears a global variable, then iterates through a table at offset 49446 subtracting 16 from each word entry over a range of 224 bytes in steps of 32.
- `traverse_and_update_table`: Iterates through a table or list, checking for specific sentinel or termination values, and copies or updates data in a secondary table or buffer.
- `check_object_collision_flag`: Checks byte at offset 11 of the structure in a0; if it equals 1, computes a tile-map address from words at offsets 2 and 4 using a scroll offset from a global table, then reads two word entries masked with 32767 to test against a threshold in a global variable.
- `process_entity_state_transitions_2`: Processes an entity structure passed in a0 by reading its type word at offset 0, checking a global flag, and dispatching on the type to set state bytes at offsets 6, 11, and 17 within the structure.
- `update_entity_state_and_bounds`: Iterates through a table of 16-byte structures starting at a fixed address, checking each structure's type field at offset 6 for values 1 or 3 and calling a bounds-checking routine.
- `process_entity_state_transitions`: Dispatches on a state byte at offset 13 of an entity structure passed in a0, iterating through a table of 16-byte entries starting at a fixed address to update type fields, animation frames, and state flags based on the current entity's type (checking for values such as 14, 71, 3, and 1).
- `dispatch_entity_action_by_type`: Reads a type byte at offset 19 of an entity structure and dispatches behavior via a large switch: for certain types it resets animation fields, stores a state value of 1245 into the entity, sets a global variable to a type-dependent value (such as 10, 272, or 50), calls another routine, and in some cases writes an animation frame byte (values from 20 to 29) at offset 12 of the entity.
- `reset_entity_state_fields`: Copies the 16-bit word at offset 4 of the structure in a0 into offset 2, stores the byte value 97 (97) at offset 0, clears a global variable to zero, and returns.
- `check_bounds_and_set_flag`: Tests whether a rectangular region defined by words at offsets 2 and 4 of the structure in a0 overlaps with coordinates from the structure in a3, using a per-object size byte from one of two tables selected by bit 7 of offset 12.
- `check_entity_screen_overlap`: Computes screen coordinates from global position variables, adjusts them based on entity type at offset 19 and a mode flag, then tests whether the resulting rectangle overlaps the bounding box stored at offsets 2 and 4 of the structure in a0.
- `find_free_slot_in_table`: Returns immediately if a global variable is nonzero.
- `call_helper_and_add_offset`: Calls another routine, then adds a value of 16 to the 16-bit word at offset 2 from the address returned in a1 by that routine.
- `process_cutscene_event_state`: Manages a cutscene or event state machine by decrementing a delay counter, iterating through two separate event tables of up to 38 and 40 entries respectively to check for completion conditions via collision checks, and cycling through a repeating sequence of 24 action codes upon successful table traversal.
- `check_flags_decrement_counter`: Tests four global flag bytes and branches out early if any are non-zero; otherwise calls another routine, checks a direction byte against 1, and if a vertical coordinate global is below 144 decrements it by 1 and sets a status byte to 1.
- `frag_bsr_cmpi_beq_subq_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 144, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `update_horizontal_scroll_position`: Checks several global flag bytes for early exit, calls another routine, then tests whether a global coordinate is below 7072 decimal and at least 272; if so it sets a flag byte to 1 and either increments the horizontal scroll variable by 1 and stores 2 into a state byte, or stores 2 into that state byte depending on another condition.
- `increment_counter_with_guard`: Calls another routine, then checks if a global variable equals 1; if so it returns immediately.
- `update_vertical_scroll_position`: Clears a collision flag global, calls another routine, then checks whether a global vertical coordinate equals negative 12; if so it sets a boundary flag to 1 and returns, otherwise it toggles a direction byte with XOR 1, decrements the vertical coordinate by 1 when it is at or above 160 (160) along with another counter, or decrements a long-word timer and multiplies it by 52 (52) to store into a related global.
- `update_scroll_and_timer_state`: Checks a global state byte against 1 and branches accordingly, clearing a collision flag and calling another routine.
- `update_global_with_table_lookup`: Clears a collision flag, clamps a global scroll value between 49 and 242, computes a tile-map address from another global coordinate using a scroll offset table, then reads two word entries masked with 32767.
- `clamp_scroll_compute_tile_address`: Clears a collision flag, clamps a vertical scroll value between 49 and 242, combines it with a horizontal coordinate and a base offset to compute a tile-map memory address by shifting and scaling, then loads two words from that address to check for non-zero entries.
- `test_pairs_update_byte_offsets`: Checks a global state against 1 to select one of two branches; in each branch it clears a collision flag, calls a collision-check routine twice with different direction constants (75 then 83, or 80 then 88), and if the result is non-zero adds 4 or 64 to a byte at offset -554 from a base pointer.
- `check_directional_collision_flag`: Clears a secondary flag byte, checks several conditions on a global direction value including bit 7 and range bounds of 28 and 230, then computes a tile-map address from two global coordinates with a scroll offset.
- `test_pairs_update_alternate_offsets`: Identical logic to R4 but operates on a different byte at offset -553 from the base pointer; checks a global state against 1, clears a collision flag, calls a collision-check routine twice with direction constants 75 and 83 (or 80 and 88), adding 4 or 64 to the alternate byte when results are non-zero.
- `check_alternate_direction_collision`: Clears a secondary flag byte, checks that a global direction value is between 58 and 239, computes a tile-map address from two global coordinates with a scroll offset, then reads a word entry masked with 32767.
- `compare_tile_and_set_state`: Computes a tile-map address from two global coordinates using a scroll offset table with different subtrahends depending on whether each coordinate equals 3 or 1.
- `iterate_display_buffer_rows`: Clears two global counters, then loops over a display buffer computing addresses by multiplying one counter by 832 and adding the other.
- `check_vertical_range_collision`: Checks that a word at offset 2 of the structure in a0 is between 256 and 499, then computes a tile-map address from the word at offset 0 using a scroll offset table with different subtrahends depending on whether offset 6 equals 1.
- `frag_lea_moveq_move_adda_addq_cmp_bne_r`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 69 to the memory at an offset from a0, then copies 223 to the memory at an offset from a0, then adds 24 to a0, then adds 1 to d0, then compares d0 with 250, then branches if the last result was not zero, then returns.
- `copy_sprite_data_blocks`: When a state global equals 4 and a pending flag is set, copies three 16-bit words from a source region at offset 800 to a destination region at offset 496 in a structure pointed to by a base pointer, using nested loops of 4 iterations each with a stride of 40 bytes, then clears the pending flag.
- `advance_state_call_copy_routine`: When a state global equals 4 and a pending flag is set, clears the flag, calls a memory-copy routine, increments the state by 1 if it is not already 4, and calls the copy routine again.
- `copy_memory_blocks`: Computes a destination pointer from a base address plus an offset of 494 doubled by a global index, and a source pointer from the same base plus 800.
- `write_bytes_to_table_entries`: Loads 1120 into d2, then checks a global flag; if zero, it writes individual bytes from several global variables into consecutive offsets of a structure pointed to by another global pointer, calling a helper routine for each byte.
- `copy_rows_with_byte_swap`: Reads a global byte, inverts bit 0 to produce a 0-or-2 offset, then tail-calls a copy routine twice: first with source at base plus 833 and destination at base plus 336, then with source at base plus 834 and destination at base plus 337, each copying three words across seven rows with byte order determined by the flag.
- `initialize_table_word_values`: Loops 71 times writing the 16-bit value 1093 at offset 6 of each 16-byte entry in a table starting at an absolute address.
- `write_alternating_values`: Iterates through a memory range starting at an absolute address, writing different pairs of 16-bit values to offsets 10 and 14 of each entry based on whether a byte in a parallel source array is zero or nonzero.
- `copy_and_convert_text_data`: Tests a global flag; if zero it computes a source address by multiplying a global index by 21, adds an offset, and calls a copy routine via a library jump.
- `frag_movea_tst_beq_move_bsr_addq_bra`: Short code fragment that copies 44978 to a3, then copies an address to a0, then tests the memory at a3, then branches if the last result was zero, then copies the memory at a3 to d0, then calls another routine, then adds 1 to a3, then adds 1 to a0, then jumps to another point in the code.
- `frag_movea_tst_beq_move_bsr_addq_bra_2`: Short code fragment that copies 44982 to a3, then copies an address to a0, then tests the memory at a3, then branches if the last result was zero, then copies the memory at a3 to d0, then calls another routine, then adds 1 to a3, then adds 1 to a0, then jumps to another point in the code.
- `frag_movea_tst_beq_move_bsr_addq_bra_3`: Short code fragment that copies 44997 to a3, then copies an address to a0, then tests the memory at a3, then branches if the last result was zero, then copies the memory at a3 to d0, then calls another routine, then adds 1 to a3, then adds 1 to a0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then jumps to another point in the code.
- `translate_key_copy_sprite_row`: Checks a global sentinel value and a keyboard flag; if the input in d0 is the bracket character it remaps it to caret, then if the result is space it zeroes seven rows of three words at the pointer in a0, otherwise converts the character to a numeric index (subtracting 48 or 55) and copies seven rows of three words from a source table with byte order selected by a global flag.
- `frag_moveq_move_add_movea`: Short code fragment that loads 0 into d1, then copies d0 to d1, then adds a fixed memory address to d1, then copies a0 to a1, then copies d1 to a2.
- `perform_swapped_data_copy_variant`: Loops 7 times copying three bytes from a source pointer in a2 to a destination pointer in a1, with the byte order selected by a global flag: when zero it copies from offsets 0, 1120, and 2240 of the source, otherwise from offsets 1120, 2240, and 0.
- `decrement_timers_and_counters`: Manages multiple countdown timers and state variables: if a global timer at one address is nonzero it decrements it and clears two related globals, then based on another global flag it increments or resets several byte counters up to thresholds of 9, 12, 30, or 120.
- `copy_displaced_data_blocks`: Copies bytes from a source pointer computed by adding an offset in d0 and a constant to a global base address, to a destination pointer in d1.
- `copy_structured_data_loop`: Copies three bytes from a source pointer computed by adding an offset in d0 and a constant to a global base address, to a destination pointer in d1.
- `frag_cmpi_beq_addq_rts_clr`: Short code fragment that compares a fixed memory address with 9, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns, then clears a fixed memory address.
- `frag_cmpi_beq_addq_rts_clr_2`: Short code fragment that compares a fixed memory address with 9, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns, then clears a fixed memory address.
- `frag_cmpi_beq_addq_rts_clr_3`: Short code fragment that compares a fixed memory address with 9, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns, then clears a fixed memory address.
- `delay_and_toggle_port_bit`: Increments a global counter until it reaches 9, then stores parameters into a set of global variables including a target end address and a value divided by 22 to produce quotient and remainder for a timing calculation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_dma_and_registers`: Updates several memory locations and hardware registers, including a DMA controller, and enters a loop that toggles a bit in a memory location while checking a condition.
- `update_status_and_wait`: Sets a bit in a byte, conditionally clears it, and then enters a loop that waits until a value in a structure matches another value in that same structure.
- `poll_and_clear_word`: Polls a bit in a memory location within a loop and clears a word in a destination buffer once the bit is no longer set.
- `clear_bit_and_increment`: Clears the second bit of a byte through a pointer and then increments a sixteen-bit value through another pointer.
- `set_bit_and_decrement`: Sets the second bit of a byte through a pointer and then decrements a sixteen-bit value through another pointer.
- `set_bit_low`: Clears the lowest bit and then sets the lowest bit of a byte through a pointer.
- `decrement_register_to_zero`: Decrements a register or variable from a fixed value down to zero using a loop.
- `wait_for_bit_clear`: Polls a specific bit in a memory location until it is cleared.
- `wait_for_hardware_bit`: Writes values to hardware registers, waits for a bit in a global variable to be set, and then waits for a bit in a memory location to be cleared.
- `process_data_stream`: Searches for a specific word in a memory range and performs bitwise transformations and data copying based on values in a table.
- `return_from_subroutine`: This routine is empty and performs no operations before returning.
- `modify_byte_bits`: Clears the highest bit and then clears the third bit of a byte through a pointer.
- `toggle_byte_bits`: Sets the highest and third bits, clears the third bit, and then sets the third bit again of a byte through a pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_state_block_and_scan`: Writes default values to a block of ten fields, sets a flag bit, and runs a scan over a table that keeps the largest value found.
- `update_channel_tick_registers`: On each tick while a flag is set, writes combined control values and decrements a countdown.
- `initialize_audio_channels_and_scan`: Writes default values to a state block, scans a table for its maximum, then programs audio channel pointers and volumes, DMA enables and interrupt registers.
- `process_event_record_list`: Copies one record from a source address into a buffer and returns early when its marker word is the end code.
- `mask_status_field_seven_bits`: Masks a shared status byte with a fixed field mask, shifts the result right by seven and returns the argument unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `manage_audio_dma`: Configures audio DMA channels and interrupt settings, processes sprite data updates from a lookup table, manages audio volume levels for two channels by tracking minimum values, and handles state transitions based on timing counters.
- `update_sprite_data`: Loads sprite coordinates and attributes from a table based on a lookup index derived from the upper nibble of a byte at offset 4 of the structure in a6.
- `frag_move_and_andi_lsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 1920, then copies d0 to a fixed memory address (2 times in a row), then shifts d0 right by 7, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
