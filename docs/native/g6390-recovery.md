# Game 6390 (piece 'n' space (1993)(h. mueller)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06390). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 43 of 43 named (0 author symbols), 43 of 43 described (8 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1189 of 1189 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2067 of 2067 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 348742 |
| code | 7992 |
| data | 40581 |
| padding | 1021 |
| unused | 502784 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Piece 'n' Space (1993)(H. Mueller).adf:Piece-N-Space | 2 | 2057 | 42 |
| Piece 'n' Space (1993)(H. Mueller).adf:bootblock | 1 | 10 | 1 |

## Cases handled

- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 212-212 (bytes 108544-109056) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.81)
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 215-215 (bytes 110080-110592) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 217-217 (bytes 111104-111616) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.54)
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 883-884 (bytes 452096-453120) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.64)
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 1154-1154 (bytes 590848-591360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- piece 'n' space (1993)(h. mueller)/Piece 'n' Space (1993)(H. Mueller).adf: blocks 1157-1157 (bytes 592384-592896) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.77)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Piece 'n' Space (1993)(H. Mueller).adf:Piece-N-Space

- `initialize_game_main_loop`: Opens graphics.library, waits for vertical blank, saves DMA and interrupt state, installs custom copper lists, adds two interrupt servers, initializes game data tables, then enters the main loop reading CIAA_PRA for joystick input and dispatching to sub-routines for piece placement, grid matching, and map drawing.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `handle_input_event`: Reads a byte from a global variable, processes it through another routine three times, then writes it back to a table.
- `frag_move_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d1, then compares d1 with the memory at an offset from a6, then branches if the last result was zero, then returns.
- `save_regs_call_routines_return_minus_one`: Saves registers d1-d7 and a0-a6 onto the stack, calls two subroutines in sequence, restores all saved registers from the stack, and returns minus one in d0.
- `format_integer_as_decimal_string`: Converts the signed 32-bit integer in d2 into an ASCII decimal string stored at a global buffer, using a table of eight place-value divisors (powers of ten) to extract each digit.
- `poll_joysticks_mouse_update_sprite`: Reads JOY1DAT for directional button presses, adjusting a horizontal position (clamped 0–319) and a vertical position (clamped 10–255) by steps of two, then reads JOY0DAT as a mouse, computing clamped deltas from previous values to further adjust both positions.
- `set_graphics_from_tile_coordinates`: Computes a pointer into a table at a base address using d0 and d1 as tile coordinates (d1 multiplied by 160, d0 high nibble doubled for row offset), then stores color values derived from d0's low nibble plus a constant of 4042, boundary sizes computed from d3, and the table pointer into fields at offsets 64 through 102 of the structure in a6.
- `set_graphics_from_alternate_table`: Identical logic to R1 but uses a different base table address for computing the tile pointer from d0 and d1 coordinates.
- `draw_tile_grid_with_edge_checks`: Iterates over a grid of 10 rows by 15 columns, reading tile data from a pointer in a0, comparing adjacent tiles to detect edges by setting bits 0 through 3 in a mask register, then calls another routine to draw each tile using the computed edge mask offset into a table.
- `frag_move_addq_bsr_lea_moveq_bra`: Short code fragment that copies a location in the code to d2, then adds 1 to d2, then calls another routine, then loads the address of a location in the code into a0, then loads 34 into d0, then loads 23 into d1, then jumps to another point in the code.
- `frag_move_bsr_lea_moveq_bra`: Short code fragment that copies a location in the code to d2, then calls another routine, then loads the address of a location in the code into a0, then copies 128 to d0, then loads 23 into d1, then jumps to another point in the code.
- `frag_move_bsr_lea_moveq_bra_2`: Short code fragment that copies a location in the code to d2, then calls another routine, then loads the address of a location in the code into a0, then loads 99 into d0, then loads 65 into d1, then jumps to another point in the code.
- `format_and_draw_two_values`: Reads two global variables into d2, calls a decimal formatting routine for each, then loads an address from a PC-relative table and calls another routine with column values 19 and 49 respectively at row 65 to draw or display the formatted results.
- `parse_string_draw_tiles`: Reads bytes from a string pointed to by a0 until a zero terminator is found, subtracts 48 from each byte to use as an index doubled into two tables, then calls another routine with column counter 15 and row 1, advancing the column by 15 after each call and looping back.
- `draw_column_from_table_entry`: Reads a longword from a table via a4, doubles it to index into two other tables for source and destination pointers, then calls another routine with column count 7 and row 1, advancing the column by 26 after each call, repeating 11 times.
- `frag_lea_move_mulu_adda_moveq_dbra`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to d0, then multiplies d0 by 25 (unsigned), then adds d0 to a0, then loads the address of a location in the code into a1, then loads 24 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7.
- `draw_map_with_border_check`: Iterates over a 4-by-4 grid reading tile presence bytes from a table via a5, checks neighbors above, below, left, and right for non-zero values to set edge bits in d4, then calls another routine with column count 11 and row 1 using the computed edge offset, advancing by 11 per column; after the grid loop it draws an additional border region and calls another routine to finalize.
- `load_graphics_select_by_sign`: Tests a global variable's sign bit; if non-negative it loads four pairs of source and destination addresses from one set of tables, otherwise from another set, calling a copy routine four times with each pair in both branches.
- `populate_graphics_with_fixed_parameters`: Stores fixed color and control values (all-ones mask at offset 68, constant a fixed address at offset 64, constant a fixed address at offset 100) then performs four sequential writes to offsets 80, 84, and 88 of the structure in a6 using pointers from a0, a1, and a2 with increments of 2 bytes for source addresses and 40 bytes for the destination pointer.
- `place_piece_on_board`: Converts two pixel coordinates into grid positions by subtracting fixed offsets and dividing by 11, then scans a 5-by-4 region starting at those positions minus 2 in a board array (stride 60 bytes per row) to verify all cells are empty.
- `clear_matching_grid_cells`: Reads two global pixel coordinates, converts them to grid positions by subtracting offsets and dividing by 11, then looks up a long-word entry in a grid table.
- `find_matching_block_in_grid`: Searches a 15-by-10 grid of long-word entries (each row spaced 60 bytes apart) for all cells matching the value in d2, computing the bounding box and storing its top-left corner into two global variables with adjustment when the span is small.
- `decrement_cascading_timer_counters`: Decrements a primary timer at one global variable; when it goes below zero it resets it to 49.
- `frag_lea_move_beq_dbra_moveq_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 149 to d7, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then loops back while counting down d7, then loads 1 into d7, then returns, then loads 0 into d7, then returns.
- `wait_flag_then_init_globals`: Waits in a loop until bit 6 of the byte at offset 2 from a6 is clear, then stores fixed values into global variables at offsets 64, 68, 80, 84, 88, and 100 relative to a6.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `copy_and_clear_map_data`: Copies 12 longwords from a source table indexed by a global variable into a destination buffer, fills 599 bytes with the value 255 in another buffer, then computes row and column offsets based on values at offsets 0 and 4 of the source entry and clears a two-dimensional grid of longwords to zero.
- `find_max_byte_init_pointers`: Scans 127 bytes starting at offset 952 of a data block to find the maximum byte value, uses it to compute an address by multiplying by 1024 and adding an offset, then stores pointers into 30 entries of a global table while advancing by a stride read from offset 42 of each entry, sets bit 1 in CIAA_PRA, and clears several global bytes and a word.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `increment_wraparound_frame_counter`: Saves registers d0-d4 and a0-a6, increments a global byte counter at offset 12567, and compares it against a threshold at offset 12566; if the counter has reached or exceeded the threshold it is cleared to zero.
- `process_audio_channels_scroll`: Processes four audio channels by computing scroll positions from a global index into a lookup table, scaling and adding an offset, then calls tile entity rendering for each of four chip memory regions using per-channel data descriptors.
- `process_tile_entity_frame`: Processes tile entities by reading their type from a structure, looking up graphics data in a table indexed by type, computing scroll positions and dimensions, dispatching input events based on action nibbles, writing DMA control for display state, and updating global scroll counters with wraparound logic.
- `dispatch_tile_scroll_action`: Calls another routine, reads a 16-bit word at offset 2 of the structure in a6, and branches on its low nibble to perform tile-table searches, scroll adjustments with clamping against bounds stored in the structure, or multi-step scrolling with direction flags read from offsets 30 and 31, storing the resulting scroll position into offset 6 of the structure in a5.
- `dispatch_tile_scroll_action_2`: Copies the 16-bit word at offset 16 of the structure in a6 to offset 6 of the structure pointed to by a5 and returns, or adjusts that scroll position by a nibble selected from byte 3 of the structure in a6 using a mask stored in a global variable.
- `find_next_tile_threshold`: Searches a tile table indexed by a type byte at offset 18 of the structure in a6 for the first entry whose value exceeds the low 12 bits of the word at offset 0.
- `update_scroll_and_find_tile`: Adjusts a scroll position at offset 16 of the structure in a6 by adding or subtracting a speed byte from offset 23, clamping it against a limit at offset 24.
- `process_joystick_input_dispatch`: Reads joystick or controller bytes at offsets 26 through 30 relative to a6, uses a lookup table indexed by shifted and masked values to compute directional deltas, updates position fields at offsets 6 and 16 of the structure in a5, and dispatches to different sub-handlers based on the command byte at offset 3 including scroll, fire button, and mode selection operations.
- `dispatch_input_event_handler`: Calls another routine, then reads the low nibble of byte 2 in the structure pointed to by a6 and branches on values 9, 11, 12, 13, 14, or 15, falling through for other values.
- `dispatch_joystick_input_handler`: Dispatches joystick input by reading the low nibble of a byte at offset 3 in the structure pointed to by a6 and branching through multiple handler paths.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `frag_movem_lea_move_addq_cmp_bne_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at a0 to d0, then adds 4 to d0, then copies the memory at a0 to d1, then compares d1 with d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.

### Piece 'n' Space (1993)(H. Mueller).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
