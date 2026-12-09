# Game 6178 (dragon tiles v2.5 (1992)(s. smith)(sw)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06178). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911120 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 208 of 208 named (0 author symbols), 208 of 208 described (49 by rule, 123 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1646 of 1646 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5301 of 5301 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2322 |
| code | 11634 |
| data | 78212 |
| padding | 1800 |
| unused | 817152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:Type | 2 | 363 | 12 |
| Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:DRAGONTILES | 8 | 250 | 5 |
| Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1532 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 800 | 12 |
| Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:DRAGONTILES#unpacked | 4 | 2338 | 123 |

## Cases handled

- runtime segment an address: 1078 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 320 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- dragon tiles v2.5 (1992)(s. smith)(sw)/Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:DRAGONTILES: crunched executable decrunched by XFDMaster (Imploder (xfd), 67504 -> 277280 bytes), 52 of 57 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address+address

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_level_resources`: Initializes level resources by loading tile graphics into multiple texture buffers via repeated allocation calls, setting up sprite or tile data from a table indexed by the current level number stored in the structure at a1.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_tile_lookup_offset`: Reads a long from offset 220 of the structure in a1, shifts it left by 2 to multiply by 4, adds the value at offset 224, and uses the result as an index into a byte table pointed to by a0.
- `dispatch_tile_event_code`: Computes a byte index from two fields at offsets 220 and 224 of the structure in a1, reads a byte from a table in a0 at that computed offset, loads function code 240 into d0 and a pointer from offset 300 of a2 into a4, then calls through a5.
- `advance_level_and_initialize`: Increments a counter at offset 224 of the structure in a1, compares it against a byte from a table indexed by offset 220, and if not exceeded branches away.
- `initialize_game_state_fields`: Stores the value one into a global variable at offset 616 of the structure in a2 and calls the routine pointed to by a5 several times with d0 set to 232 and various pointers from offsets within the structure in a2.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:DRAGONTILES

- `free_memory_blocks_on_startup`: Saves all registers, builds data on the stack via a helper subroutine, calls a function through a pointer, then frees two allocated memory blocks by calling exec.FreeMem while decrementing a counter in d6.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `decompress_and_clear_cache`: Loops up to four times, calling through a4 to read bytes and decompress LZ-style data from a source buffer in a0 into a destination buffer in a1.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_lz_source_to_buffer`: Decompresses data from a source buffer pointed to by a0 into a destination buffer pointed to by a1, using an LZ-style scheme with literal bytes and back-reference matches.

### Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_message_port_and_reply`: Clears a global message pointer, finds the current task via exec.FindTask, and if the task has a message waiting (offset 172 nonzero), waits on its port with exec.WaitPort and retrieves the message with exec.GetMsg into the global.
- `wait_input_and_check_game_state`: Calls several initialization routines, clears a global word at offset 5c42, then enters a loop that waits for bit 6 of CIAA_PRA (fire button) to be set.
- `initialize_blitter_display_regions`: Sets a global flag to one, loads a chip memory address into a0, calls a helper routine, then fills a blitter control block at a fixed global address with four sets of register values (source/destination pointers, dimensions, and control words) and calls a blitter execution routine after each set.
- `initialize_display_and_run_loop`: Calls an initialization routine, clears a global flag, loads tile data from a buffer at address 24296 into a structure starting at offset a fixed address via two sub-calls that write word parameters, then sets up counters for a 200-iteration outer loop and a 13-iteration inner loop.
- `process_turn_with_boundary_check`: Saves all registers, sets a global mode flag to 1, loads tile data from a buffer at address 24296, calls a setup routine, then copies tile data for a 20-row by 128-column region.
- `initialize_display_tile_layout`: Saves all registers, loads a data address into a0 and calls another routine, then sets up coordinates in d0/d1 and dimensions in d6/d7 (5 by 4) and calls a blit-tile-grid routine.
- `blit_tile_grid_from_table`: Saves all registers, performs an initial blitter setup using d0 and d1 as coordinates, then enters a nested loop of 7 rows by 13 columns.
- `unpack_nibble_pairs_to_bytes`: Loads two global buffer addresses into a0 and a1, then loops 6 times: reads one byte from the source in a0, extracts its high nibble by masking with 240 and shifting right by 4, stores it at a1; reads the next byte, masks with 15 to extract the low nibble, and stores it after the previous byte.
- `blit_vertical_strip_from_table`: Saves all registers, then loops 13 times reading a byte from a local table pointed to by a0, shifting it left by 4 bits to form a source address.
- `process_tile_match_round`: Initializes game state by clearing global counters and calling setup routines, then repeatedly checks tile match conditions using coordinate parameters; on a successful match it updates screen region data with hardcoded layout values and resets selection state, otherwise loops back to re-evaluate matches.
- `frag_bra_rts`: Short code fragment that jumps to another point in the code (2 times in a row), then returns.
- `wait_for_fire_button_press`: Checks CIAA_PRA bit 6 and POTGOR bit 2 to determine which fire button to wait for, copies two global word values into adjacent memory locations, then runs a delay loop of 12288 iterations before waiting until the selected fire button is pressed, storing a flag value at a global variable.
- `initialize_game_data_buffers`: Clears four consecutive long-word globals to zero, copies 112 bytes from one source table to a destination buffer and 447 bytes from another source table to a second destination buffer using byte-by-byte loops, then sets three global word values to 120, 0, and 0.
- `configure_blitter_registers_via_a6`: Writes coprocessor blitter register values through the structure pointer in a6: sets offset 160 to a long constant, offsets 164, 166, and 168 to word constants, and offset 150 to a control word, then runs a 512-iteration delay loop before writing two more register values at offsets 160 and 164.
- `process_tile_pair_and_advance`: Clears four global variables, then if a pending flag is nonzero processes two tile pairs from a table at offset 3B22A through subroutines for rendering and grid placement, zeroes the eight-word source table, clears the flag, and increments a pair counter by two.
- `process_tile_match_selection`: Reads four global parameters (two coordinates, a value, and a type), decrements one coordinate by 1 and calls a lookup routine; if that returns zero, increments the same coordinate by 1 and calls it again.
- `copy_bitplane_data_and_init_structure`: Calls another routine with source and destination pointers for bitplane data, stores the resulting pointers into a structure at offsets 84 and 80 via a6, initializes several word fields in that structure to constants including 65535, 2544, and 12820, then advances both pointers by 10240 bytes each in a loop of 4 iterations.
- `commit_pair_of_grid_positions`: Saves all registers, then processes two stored grid positions (at offsets 3AD6E-3AD72 and 3AD76-3AD7A) by calling a lookup routine for each to compute an address, then clearing the byte at that address via another helper.
- `find_matching_grid_cell`: Clears four result globals, then divides pixel coordinates at offsets 3AD10 and 3AD12 by 24 and 30 to get grid cell indices.
- `read_byte_at_grid_position`: Computes an address into a global table at offset 3AE18 using three input parameters: d2 (row, decremented by 1 and multiplied by 112), d1 (column, multiplied by 14), and d0 (sub-column offset added to the column product), then returns the byte found at that computed address in d0.
- `clear_byte_at_grid_position`: Computes an address into a global table at offset 3AE18 using three input parameters: d2 (row, decremented by 1 and multiplied by 112), d1 (column, multiplied by 14), and d0 (sub-column offset added to the column product), then stores zero at that computed address.
- `store_byte_at_grid_position`: Computes an address into a global table at offset 3AE18 using three input parameters: d2 (row, decremented by 1 and multiplied by 112), d1 (column, multiplied by 14), and d0 (sub-column offset added to the column product), then stores the byte value from d3 at that computed address.
- `initialize_level_tile_grid`: Clears two byte tables (32 bytes at one table, 447 bytes at another), copies 112 bytes of tile data from a source record selected by a global index multiplied by 112 into two destination buffers, then runs a nested loop structure (3 outer iterations, 8 middle, 14 inner) that fills the grid tables with tile values or zeros depending on comparisons against a threshold, and finally stores 120 into a global counter.
- `update_random_table_entry`: Calls a helper to get an index, then reads a byte from a table at offset 3AFD8 indexed by that value.
- `blit_single_screen_region`: Saves a3, fills a blitter control block at a fixed global address with source pointer zero, destination pointer zero, width 303, height 201, mode word 40, control words 46 and 5, and chip memory addresses for source and destination, then calls the blitter execution routine to perform a single block copy.
- `blit_tile_pairs_in_loop`: Loops 7 times, each iteration extracting the high and low nibbles from successive bytes of a global table via pointer in a0, writing them into a blitter parameter block at a fixed address with control word 400 decimal, mode 8 by 5, and chip-memory pointers, then calling the blitter configuration routine twice per iteration and advancing the source pointer by a value in d2.
- `populate_grid_from_byte_table`: Saves registers d0-d3 and a0-a1, loads tile data from a buffer at address a fixed address, then runs three nested loops: an outer loop of 4 iterations over a depth counter, a middle loop of 8 iterations, and an inner loop of 14 iterations.
- `validate_grid_and_compute_offset`: Reads two coordinate words and a counter from global variables, calls another routine with a pointer to the third global, then checks that the counter is less than the stored value, both coordinates are nonzero, and the first coordinate does not exceed 12.
- `blit_two_tiles_with_divmod`: Computes column and row indices from d2 using division by 10 and multiplication by 34, derives a vertical offset from d3 shifted left by 5 plus 192, fills the blitter parameter block with control word 102 and mode 34 by 5, conditionally selects one of two source pointer values based on a global flag, calls the blitter routine twice, then sets up a second blit using the computed column and row offsets.
- `handle_intreq_and_read_mouse`: Saves all registers, writes 16 to the INTREQ register at offset 156 of the custom chip base in a6, clears a global word, calls the mouse reading routine, then checks a global flag and if zero jumps through a pointer stored in memory; returns via rte.
- `process_tile_data_with_loop`: Loops count times (from d2 minus 1), storing each byte read from the buffer in a0 into a global variable and calling another routine.
- `process_four_tile_blits_with_input`: Multiplies d0 by 10 and d1 by 11 for the blitter destination, then loops up to 4 times reading bytes from a global table, subtracting 32, dividing by 20 to compute row and column offsets, filling the blitter parameter block with control word 40 and mode 11 by 5, calling the blitter routine, checking CIAA_PRA bit 6 for fire button, and setting a global variable to 1 or 2 based on two other global flags.
- `frag_movem_moveq_mulu_add_move_rts_4`: Short code fragment that saves registers on the stack, then loads 14 into d2, then multiplies d2 by d1 (unsigned), then adds d0 to d2, then loads 0 into d0, then copies an indexed entry from a0 to d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_mulu_add_move_rts`: Short code fragment that saves registers on the stack, then loads 14 into d3, then multiplies d3 by d1 (unsigned), then adds d0 to d3, then copies d2 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a6 with 241, then branches if the last result was not zero, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then copies a0 to the memory at an offset from a6, then copies 256 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies 41000 to the memory at an offset from a6, then returns.
- `fill_tables_with_xor_seed`: Loops six times, each iteration reading the vertical blank register from custom chips and the CIA time-of-day low counter, XORing them together, and storing the result byte into two separate five-byte global tables at the same offset.
- `shift_register_and_compute_value`: Shifts a 64-bit value stored across three consecutive globals left by one bit 32 times, feeding in a new bit derived from XORing the second word with its upper 3 bits shifted right by 3; then multiplies the first global by 30, shifts right by 16 bits, adds 1, and clamps the result to a maximum of 30.
- `frag_movem_lea_divu_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then divides d1 by 100 (unsigned), then calls another routine, then divides d1 by 10 (unsigned), then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_addi_move_clr_swap_rts`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `check_coordinate_within_bounds`: Loads two boundary coordinates from consecutive global words into d4 and d5, then compares input coordinates in d0/d1 against those boundaries along with upper limits in d2/d3; returns 1 in d0 if both input coordinates fall within the rectangular region defined by the four bounds, otherwise returns 0.
- `read_mouse_and_update_position`: Reads the JOY0DAT register to get relative mouse X and Y movement, computes deltas from stored previous values with wrap-around clamping, subtracts them from two global position variables, clamps each position between 0 and 318 (X) or 254 (Y), stores the clamped positions through pointer globals, calls a helper routine to compute shifted values, and writes the result to two output pointers.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (negx.b) and then falls through into the code that follows, with no return of its own.
- `configure_blitter_for_tile_copy`: Sets up Amiga custom chip blitter registers (BLTAPTH, BLTBPTH, BLTCPTH, BLTDPTH, BLTCON0, BLTCON1, BLTA/BLTB/BLTC/BLTDMOD, BLTAFWM, BLTALWM, BLTSIZE) from a descriptor structure in a3, computing source and destination addresses with bitplane offsets and modulo values, then loops over multiple rows using a counter from the structure while calling a helper routine each iteration.
- `wait_while_flag_bit_set`: Polls a byte in a structure until bit 6 is clear, then returns.
- `compute_shifted_values`: Shifts and rotates register values through multiple operations, combines results into byte values, and returns the final computed value.
- `frag_movem_lea_adda_moveq_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then adds 95000 to a1, then loads the address of a fixed memory address into a0, then loads 31 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_addq_dbra_rts_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `initialize_chip_memory_pointers`: Writes a base value of 24304 into six consecutive word-sized global variables spaced two bytes apart, incrementing by 10240 for each subsequent pair, then stores the constant an address into one pointer global and its upper word into another location, and stores an address into a second pointer global with its upper word also stored separately.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_move_rts`: Short code fragment that copies an address to a6, then copies 49168 to the memory at an offset from a6, then copies a0 to a fixed memory address, then returns.
- `wait_for_disk_and_store_position`: Polls bit 6 of CIAA_PRA waiting for it to go high then low (disk access complete), copies two global position words into consecutive memory locations, executes a delay loop counting down from 12287, then polls bit 6 of CIAA_PRA again until it goes high before returning.
- `setup_system_libraries`: Opens a library, reads fields at offsets 38 and 50 into globals, closes it, then calls two subroutines.
- `frag_movea_move_ori`: Short code fragment that copies an address to a6, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies a fixed memory address to the memory at an offset from a6 (2 times in a row), then copies a fixed memory address to d0, then merges 49152 into d0, then copies d0 to the memory at an offset from a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_and_display_state`: Scans a table of 128 bytes to find the maximum value, computes an offset into a data area based on that maximum, then loops 30 times clearing longwords at successive addresses while storing pointers into another table.
- `advance_frame_tick_and_dispatch_audio`: Saves registers d0-d4 and a0-a6 on the stack, increments a global byte counter at offset an address, then compares it against another global byte; if the counter is greater or equal it clears the counter to zero.
- `update_audio_channel_periods_2`: Processes four audio channel command structures by calling a tile-command processor for each, then computes period values from a note table indexed by a global byte and writes them to the three Amiga audio period registers (AUD0LCH through AUD3LCH), handling pitch bend, portamento, vibrato, and volume commands via nibble-based dispatch with clamping against upper and lower bounds stored in adjacent globals.
- `process_tile_command_entry`: Processes a tile command structure pointed to by a6: if the pointer is null it calls another routine to fetch one, then combines high nibbles from bytes at offsets 0 and 2 into a type index, looks up a matching entry in a table indexed by that value (stride 30 bytes), and copies position, size, and scroll parameters into the structure.
- `dispatch_scroll_command_nibble`: Calls another routine, then reads the low nibble of the command word at offset 2 of the structure in a6 and branches to one of several handlers (nibbles 0 through 7, A, and E).
- `scroll_command_nibble_handler`: Dispatches scroll commands by reading a mode value from a table, then either extracts the high or low nibble of the command byte at offset 3 of the structure in a6, or adjusts the word at offset 16 of that structure by subtracting or adding the masked nibble value with clamping to bounds (113 and 856), toggling a global flag at offset 18 of the structure before and after the adjustment.
- `find_scroll_position_in_table`: Reads a 12-bit value from offset 0 of the structure in a6, multiplies the byte at offset 18 by 74 to index into a table, then scans up to 37 word entries looking for the first entry greater than or equal to the masked value.
- `update_scroll_offset_and_clamp`: Tests a word at offset 24 of the structure in a6; if nonzero, it adds or subtracts the byte at offset 23 from the scroll position at offset 16 depending on a direction flag at offset 22, then clamps the result against the value at offset 24 and clears that limit.
- `update_scroll_offset_and_advance`: Computes a scroll offset delta from a lookup table indexed by bits of the field at offset 27 in a6, scaled by the nibble at offset 26, adds it to the word at offset 16 and stores the result into offset 6 of the structure in a5.
- `dispatch_command_nibble_handlers`: Calls another routine, then reads the low nibble of the command type byte at offset 2 of the structure in a6 and branches to one of several handlers for values 9 through 15 or falls through to a default handler.
- `dispatch_nibble_command_handler`: Extracts the low nibble from the byte at offset 3 of the structure in a6 and dispatches to different handlers based on its value.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### Dragon Tiles v2.5 (1992)(S. Smith)(SW).adf:DRAGONTILES#unpacked

- `run_installer_from_workbench`: Program entry that checks whether the task has a CLI and, when it was started from Workbench, fetches the startup message.
- `wait_fire_button_and_check_state`: Calls several initialization subroutines, zeroes a global word at offset 2 of one data block, then enters a loop that polls bit 6 of CIAA_PRA (the joystick fire button) until pressed.
- `initialize_blitter_and_copy_regions`: Sets a global word to 1, calls an initialization routine with a source pointer, then fills the blitter parameter block four times with different source addresses, dimensions, and control words (400, 104, 457, 153 decimal) calling the blitter configuration routine after each setup, and finally calls another routine before returning.
- `run_main_game_loop`: Initializes a blitter parameter structure at offset 4 of a global block with two sets of values and calls the blitter setup routine for each, then enters a nested loop that iterates over a frame counter (initialized to 200) and an outer counter (initialized to 13).
- `process_cursor_selection`: Saves all registers, sets a mode flag to 1, loads input data, and calls another routine.
- `initialize_tile_grid_and_blit`: Saves all registers, loads a pointer to a data table and calls another routine to process it.
- `blit_tile_grid_from_data_table`: Sets up an initial full-area blit with control word 256 and mode 39 by 5, then loops over a 7-by-13 grid reading bytes from a buffer in a0; for each nonzero byte it computes a source address as (byte minus 1) times 16 plus 214, calculates destination coordinates from two global counters multiplied by 4 and offset by the base position, fills the blitter parameter block with mode 5 by 5, and calls the blitter routine.
- `unpack_packed_nibbles_and_run_game_loop`: The first part loops 6 times unpacking each byte from a packed global table into two separate nibble bytes (high then low) in another global buffer.
- `blit_thirteen_tiles_from_table`: Loops 13 times reading a byte from a global table via pointer in a0, shifts it left by 4 to form a source address, fills the blitter parameter block with control word 408 and mode 8 by 5 at destination offset 72 decimal, calls the blitter configuration routine, then increments the destination by 11 each iteration.
- `initialize_board_and_dispatch_input`: Initializes the game board by clearing selection counters and two global words, then calls sub-routines to unpack nibble data, configure video registers, read mouse input, clear pair-selection state, initialize tile-grid counters, and populate the tile grid from a 112-byte lookup table.
- `frag_bra_rts_2`: Short code fragment that jumps to another point in the code (2 times in a row), then returns.
- `read_mouse_button_state`: Checks bit 6 of CIAA_PRA for a fire button press; if pressed, checks bit 2 of POTGOR for the other button.
- `clear_and_copy_data_blocks`: Clears four consecutive longword globals to zero, then copies 112 bytes from one source table to a destination buffer using a byte loop, followed by copying 447 bytes from a second source table to another destination.
- `configure_video_registers`: Writes a pointer to a global variable into the structure at offset 160 from a6, then sets word values 419, 400, 64, and 32769 at offsets 164, 166, 168, and 150 respectively.
- `clear_pair_selection_state`: Saves all registers and zeroes four global words at offsets 5E through 6A. If a global word at offset 0E40 is nonzero it loads eight coordinate values from a table at offset 51A, calls a processing routine twice for each group of four values, then calls another routine with the first pair's coordinates and an incremented counter before calling it again with the second pair.
- `update_tile_coordinates`: Checks whether adjacent tiles are valid by testing the current position decremented and incremented by one; if no adjacent tile is valid, it configures a blitter with fixed parameters (value 70) and stores the current coordinates into the first set of global variables at offsets 5E through 64.
- `initialize_structure_fields`: Calls a subroutine five times with two source table pointers, stores the resulting pointers at offsets 84 and 80 of the structure in a6, then sets multiple word fields in that structure to specific constants including 65535, 2544, 12820, and zero.
- `commit_pair_of_coordinates_to_buffer`: Calls a coordinate-processing routine twice using two sets of global words at offsets 94 through 106, then copies eight consecutive words from those global locations into a buffer starting at a fixed address, sets a flag word to 1, zeroes four of the source globals, and decrements a counter by 2.
- `find_matching_grid_cell_for_position`: Divides two input coordinates by 24 and 30 to get grid indices, bounds-checks them to ranges 0-12 and 0-6, then loops up to 3 times reading offset pairs from a table at offset 128, computing cell boundaries using a lookup result multiplied by 3, testing whether the input coordinates fall within the resulting rectangle, and storing the matching cell coordinates and a computed value into global variables if found.
- `read_byte_at_computed_offset`: Masks three input registers to 16 bits, computes an address from a global table base using the third register minus one multiplied by 112 plus the second register times 14 plus the first register, then reads and returns the byte at that computed address.
- `clear_byte_at_computed_offset`: Masks three input registers to 16 bits, computes an address from a global table base using the third register minus one multiplied by 112 plus the second register times 14 plus the first register, then stores zero at that computed address.
- `store_byte_at_computed_offset`: Masks three input registers to 16 bits, computes an address from a global table base using the third register minus one multiplied by 112 plus the second register times 14 plus the first register, then stores the low byte of d3 at that computed address.
- `initialize_board_and_populate_tiles`: Clears multiple global memory regions (a 32-byte table, a 447-byte table, and several counters), then copies 112 bytes from a source lookup table indexed by a level byte into two destination buffers.
- `place_matching_tile_entry`: Calls a pseudo-random number generator and loops through entries in a global table, checking each for a value greater than 3.
- `initialize_blitter_with_fixed_params`: Loads a global parameter structure at offset 4 with fixed word values for dimensions, coordinates, and chip-memory pointers, then calls the blitter configuration routine to perform a single bitplane copy operation using those hardcoded parameters.
- `blit_six_rows_from_nibble_table`: Loops 6 times, reading successive bytes from a table pointed to by a0.
- `initialize_tile_grid_counters`: Saves registers, loads a pointer to a data block, then runs a triple-nested loop: the outermost counter iterates 4 times (offset 96), the middle 8 times (offset 90), and the innermost 14 times (offset 92).
- `set_tile_flag_on_valid_coords`: Reads coordinate values from global variables at offsets 146 and 144, calls another routine with a pointer to offset 152, then checks whether the value at offset 150 is less than a global counter and whether both coordinates are nonzero and the first coordinate is at most 12.
- `blit_with_division_and_mode_check`: Computes a row index by dividing a counter minus 1 by 10 and a column offset by multiplying the remainder by 34, then fills a blitter parameter structure with dimensions of 2 by 34 pixels.
- `frag_movem_movea_move_bsr_tst_bne_jsr_r`: Short code fragment that saves registers on the stack, then copies an address to a6, then copies 16 to the memory at an offset from a6, then copies 0 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_input_buffer_with_counter`: Copies bytes from the buffer pointed to by a0 into a global variable at offset 15EC one at a time, calling another routine after each copy.
- `process_input_and_blit_tiles`: Multiplies input coordinates in d0 and d1 by 10 and 11 respectively, then loops up to 4 times reading bytes from a global table, subtracting 32, dividing by 20 to compute blitter offsets, and calling the blitter configuration routine.
- `frag_movem_moveq_mulu_add_move_rts_2`: Short code fragment that saves registers on the stack, then loads 14 into d2, then multiplies d2 by d1 (unsigned), then adds d0 to d2, then loads 0 into d0, then copies an indexed entry from a0 to d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_mulu_add_move_rts_3`: Short code fragment that saves registers on the stack, then loads 14 into d3, then multiplies d3 by d1 (unsigned), then adds d0 to d3, then copies d2 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_rts_2`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares the memory at an offset from a6 with 241, then branches if the last result was not zero, then returns.
- `initialize_blitter_control_fields`: Tests bit 6 of a word at offset 2 from a6 twice and branches forward if set; otherwise stores a0 into offset 84, sets offset 64 to 256, clears offsets 66 and 102 to zero, and writes the value 41000 to offset 88 of the structure pointed to by a6.
- `update_random_data`: Reads hardware timer values from CIA and custom registers, performs bitwise operations on them, and stores the results in two memory locations repeatedly.
- `generate_pseudo_random_number`: Shifts a 48-bit linear feedback shift register across three consecutive global words for 32 iterations, computing a new bit from an XOR of shifted-out bits; then multiplies the result by 30, right-shifts by 16, adds one, and clamps the output to a maximum of 30.
- `frag_movem_lea_divu_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then divides d1 by 100 (unsigned), then calls another routine, then divides d1 by 10 (unsigned), then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_addi_move_clr_swap_rts_2`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `check_coordinate_within_bounds_2`: Loads two boundary values from a global pair of words, then compares input coordinates in d0 and d1 against those boundaries; returns 1 if both coordinates fall within range, otherwise returns 0.
- `read_mouse_update_scroll`: Reads the mouse port movement register, extracts the low byte as horizontal delta and the high byte as vertical delta, subtracts each from the previously stored values to compute per-frame movement, wraps the deltas into a signed range by adding or subtracting 256 when they exceed plus or minus 127, then calls a routine to wrap scroll coordinates.
- `wrap_scroll_coordinates`: Checks whether d2 is less than negative 127 and wraps it by adding 256 if so, then checks whether d3 exceeds 127 and wraps it by subtracting 256 if so, keeping both coordinate values within a signed range.
- `adjust_scroll_boundaries`: Compares d3 against negative 127 and branches if greater or equal; otherwise computes a wrapped value into d4, subtracts it from two global words at offsets 1870 and 1872, checks whether the first result is non-negative, and clamps it to zero if negative.
- `frag_cmpi_ble_move_bge_bra`: Short code fragment that compares a fixed memory address with 318, then branches if the comparison was less or equal, then copies 318 to a fixed memory address, then compares a fixed memory address with 0, then branches if the comparison was greater or equal, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `update_boundary_values`: Updates boundary values based on comparison results and performs memory operations with computed values.
- `configure_blitter_for_bitplane_copy`: Reads source and destination pointers and dimensions from a parameter structure in a3, computes chip-memory addresses for blitter A, B, C, and D paths, sets blitter control registers including BLTCON0 with a fixed value ORed with a shift field, configures modulo values, and loops over bitplanes calling another routine to set up each plane's size register.
- `wait_while_flag_bit_set_2`: Polls a byte in a structure until bit 6 is clear, then returns.
- `compute_shifted_values_2`: Shifts and rotates register values through multiple operations, combines results into byte values, and returns the final computed value.
- `frag_movem_lea_adda_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then adds 95000 to a1, then loads the address of a fixed memory address into a0, then loads 31 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `initialize_chip_memory_pointers_2`: Stores predefined 16-bit constants derived from two base addresses into multiple global word locations at offsets 258 through 294 and offsets 130 through 142, using swap operations to split 32-bit values into high and low words, and also stores two full 32-bit pointers into global variables.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_move_rts_2`: Short code fragment that copies an address to a6, then copies 49168 to the memory at an offset from a6, then copies a0 to a fixed memory address, then returns.
- `wait_for_fire_button_press_2`: Polls bit 6 of the CIAA_PRA register until it is set (button pressed), then waits until it clears (button released), copies two global words into a boundary pair, executes a delay loop counting down from 12287, and polls again until bit 6 is set before returning.
- `setup_system_libraries_2`: Opens the graphics.library, reads coprocessor list pointers from offsets 38 and 50 of the library structure into global variables, closes the library, then calls a routine to forbid tasks.
- `restore_system_state`: Restores saved global variable values to two system globals, writes stored coprocessor list pointers to COP1LCH and COP2LCH at offsets 128 and 132 of the custom registers, ORs saved INTENAR with 49152 into INTENA and saved DMACONR with 33024 into DMACON, writes 155 to CIAA interrupt control, then calls exec.Permit to re-enable tasks.
- `initialize_mod_tracker_data`: Stores a pointer to a global data block, then scans up to 128 bytes starting at offset 952 of that block to find the highest byte value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_channel_periods`: Loads base addresses for four Amiga audio channel period registers (AUD0LCH through AUD3LCH) into a5 with corresponding parameter tables into a6, then calls a shared subroutine four times to process each channel.
- `initialize_audio_channels_from_pattern`: Computes an offset into a table using a byte index from a global variable, shifts it left by 8 then by 2 to form a word address, adds a global base offset, and clears a global counter.
- `initialize_audio_channel_entry`: Allocates or retrieves an audio channel structure pointed to by a6, extracts a 12-bit instrument identifier from the command bytes, and populates the structure fields with sample pointers, loop boundaries, and playback parameters from a global instrument table indexed by that identifier.
- `process_audio_channel_command`: Processes an audio channel command structure pointed to by a6: computes an end address by adding a length value to the current position, stores it at offsets 10 and 36, loads a wave period from a table indexed by d4 into offset 14, and sets volume at offset 19 into a hardware register via a5.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `configure_channel_via_command_table`: Looks up the low 12 bits of the word at offset 0 of the structure in a6 against a 37-entry threshold table to select an index, then reads a word from a secondary table indexed by that value and byte 18 of the structure, storing the result at offset 16.
- `enable_audio_dma_and_advance_row`: Runs two delay loops of 300 iterations each, then enables audio DMA by ORing a saved value with 32768 into DMACON. Writes four pairs of sample pointer and length values from descriptor tables to AUD0 through AUD3 registers at offsets 160-212 of the custom chip area.
- `dispatch_fragment_command_type`: Calls another routine, checks whether the 12-bit field at offset 2 of the structure in a6 is zero (if so copies the word at offset 16 to output offset 6 and returns), then extracts the low nibble of that byte and branches through a series of comparisons to one of several handlers for values 0 through 6, 7, 10, and 14; if no match is found it copies the word at offset 16 to output offset 6 and returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_dispatch_branch_by_quotient`: Loads a byte from a global variable at offset 4389, divides it by 3, and branches based on whether the quotient is zero or two.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_sorted_table_for_value`: Computes an index from a byte at offset 18 of the structure in a6 multiplied by 72 to select a sub-table, then loops up to 36 times comparing each word entry against a value read from offset 16 of that structure.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_position_with_lower_bound`: If a global flag is zero, masks the low nibble from the byte at offset 3 of the structure in a6, subtracts it from the word at offset 16, and if the result's low 12 bits fall below 113 it clamps them to 113.
- `increment_position_with_upper_bound`: If a global flag is zero, masks the low nibble from the byte at offset 3 of the structure in a6, adds it to the word at offset 16, and if the result's low 12 bits exceed 856 it clamps them to 856.
- `search_threshold_table_entry`: Searches a 74-entry word table indexed by the byte at offset 18 of the structure in a6 for the first entry greater than or equal to the 12-bit value at offset 0, defaulting to the last entry if none qualifies.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_and_clamp`: If the word at offset 24 of the structure in a6 is nonzero, adds or subtracts the byte at offset 23 from the word at offset 16 depending on whether the flag at offset 22 is zero.
- `decrement_channel_period_and_lookup`: Subtracts the input value from the channel period and clamps it to the target when reached.
- `merge_nibbles_and_compute_displacement`: Reads the byte at offset 3 of the structure in a6 and selectively merges its low and high nibbles into the byte at offset 26, preserving existing nibbles where the source nibble is zero.
- `compute_displacement_from_table`: Reads a byte at offset 27 of the structure in a6, shifts it right by 2 and masks with 31 to index into a table.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compute_scaled_displacement_value_2`: Reads the low and high nibbles from offset 3 of the structure in a6 to build a combined scale factor at offset 28, then selects a base displacement by indexing a table or computing a signed multiple based on the mode bits at offsets 29 and 30.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `compute_scaled_displacement_value`: Reads a byte from a table indexed by d0 into d2, multiplies it by a nibble from offset 28 of the structure in a6, then shifts right by 6 to scale.
- `clamp_and_store_value`: Clamps the signed difference between d2 and d0 to a range between zero and sixty-four, stores the result as a word at offset 8 of a structure in a5, and updates a byte at offset 29 of a structure in a6 by adding the high nibble of the byte at offset 28 shifted right by two.
- `advance_scroll_offset_by_nibble`: Reads a byte at offset 3 of the structure in a6; if nonzero, stores it at offset 32, shifts it left by 7, and compares against a word at offset 8.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `add_nibble_to_position_counter`: Reads a byte at offset 3 of the structure in a6, extracts its high nibble by shifting right by 4, and adds it to a byte at offset 19.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_moveq_move_cmp_bls_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `compute_combined_nibble_offset`: Reads a byte at offset 3 of the structure in a6, extracts the high nibble by shifting right by 4, multiplies it by 10, adds the low nibble to form a combined value.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `dispatch_low_nibble_command`: Calls a setup routine, then reads the low nibble of the command byte at offset 2 of the structure in a6 and branches to one of seven handlers based on whether the value is 9, B, C, D, E or F; if none match it falls through to a default handler.
- `dispatch_high_nibble_command`: Reads the high nibble of the command byte at offset 3 of the structure in a6 and branches to one of fourteen handlers based on its value (1 through 15, skipping 8).
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `decrement_counter_and_set_flags`: Tests a global variable and exits if non-zero, otherwise reads the low nibble from offset 3 of the structure in a6 and checks the byte at offset 34.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `decode_and_copy_title_data`: Reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `clear_sprite_entry_2`: Reads a nibble from the byte at offset 31 of the structure in a6, uses it as an index into a local table to fetch a signed delta, and adds that delta to the byte at offset 35.
