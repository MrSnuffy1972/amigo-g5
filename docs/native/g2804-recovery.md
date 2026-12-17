# Game 2804 (BallGame v1.0 2051): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02804). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (854718 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 159 of 159 named (0 author symbols), 159 of 159 described (79 by rule, 79 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 797 of 797 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3066 of 3066 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 349787 |
| code | 10406 |
| data | 494523 |
| padding | 2 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 34 | 7 |
| logged disk load from Disk.1 | 1 | 3007 | 139 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 13 |

## Cases handled

- BallGame_v1.0_2051/BallGame_v1.0_2051_hdf/BallGame/Disk.1: raw disk image (360448 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BallGame_v1.0_2051/BallGame_v1.0_2051.hdf: hard-disk image (AmigaDOS OFS, 928 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree BallGame_v1.0_2051_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 1 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate
- BallGame_v1.0_2051/BallGame_v1.0_2051_hdf/BallGame/Disk.1: 1 logged loads cover 354304 bytes of the image
- BallGame_v1.0_2051/BallGame_v1.0_2051_hdf/BallGame/Disk.1: chunks 0-1 (bytes 0-512) outside the filesystem hold data, not code (opcode density 0.031, entropy 6.85)
- 1 packed track region(s), 5632 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system`: Sets up system variables and hardware registers including DMA control, interrupt masks, and CIA port states while clearing memory regions.
- `frag_move_jmp`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then copies 48 to a fixed memory address, then jumps to another point in the code.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### logged disk load from Disk.1

- `setup_stack_and_jump`: Configures the stack pointer and executes a jump to a memory location specified by a data word.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rte`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns from the exception.
- `frag_move_and_andi_rte`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a6 to d0, then masks d0 with the memory at an offset from a6, then masks d0 with 6144, then copies d0 to the memory at an offset from a6, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_and_andi_rte_2`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a6 to d0, then masks d0 with the memory at an offset from a6, then masks d0 with 896, then copies d0 to the memory at an offset from a6, then copies the top of the stack to d0, then returns from the exception.
- `handle_cia_keyboard_interrupt`: Reads the CIAA interrupt control register and, if bit 3 is set, reads the keyboard serial data register, looks up a byte from a table indexed by the shifted value, and stores it at offset 1 of the structure in a5.
- `frag_move_and_andi_btst_beq_jsr_rte`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a6 to d0, then masks d0 with the memory at an offset from a6, then masks d0 with 7, then copies d0 to the memory at an offset from a6, then tests bit 1 of d0, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `frag_btst_beq_move_bra`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was zero, then copies the status register to the stack, then jumps to another point in the code.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_move_rol_add_rts`: Short code fragment that copies a location in the code to d0, then rotates d0 left by 8, then adds the memory at an offset from a5 to d0, then adds d0 to a fixed memory address, then returns.
- `frag_move_andi_seq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 64, then sets the memory at an offset from a5 if the last result was zero, then copies a fixed memory address to d0, then masks d0 with 4, then sets the memory at an offset from a5 if the last result was zero, then returns.
- `read_joystick_fire_buttons`: Reads a 16-bit word from offset 12 of the structure in a6, tests bits for two joysticks by masking with specific bit patterns, and stores a boolean result at offset 124 of the structure in a5.
- `frag_cmpi_seq_rts`: Short code fragment that compares the memory at an offset from a5 with 32, then sets the memory at an offset from a5 if the last result was zero, then compares the memory at an offset from a5 with 129, then sets the memory at an offset from a5 if the last result was zero, then returns.
- `initialize_blitter_registers`: Calls another routine, then writes several configuration values into fields of the structure pointed to by a6: a long at offset 40 set to a specific constant, a long at offset 44 set to all-ones, clears the long at offset 100, stores a pointer and a value from a0 at offsets 50 and 54, and writes two words at offset 58.
- `frag_bsr_andi_cmp_beq_move_dbra_addq_rt`: Short code fragment that calls frag_move_rol_add_rts, then masks d0 with 63, then compares d2 with an indexed entry from a1, then branches if the last result was zero, then copies d2 to an indexed entry from a1, then loops back while counting down d1, then adds 1 to d2, then returns.
- `frag_movem_bra`: Short code fragment that saves registers on the stack, then jumps to another point in the code.
- `check_and_update_status_display`: Iterates through four entries, checking bits at offsets 131 and 91 of the structure in a5.
- `frag_move_addi_cmp_bne_clr_rts`: Short code fragment that copies the memory at a0 to d1, then adds an address to d1, then compares d1 with the memory at a1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d1, then adds an address to d1, then clears d1, then compares d1 with the memory at an offset from a1, then returns.
- `frag_move_bsr_dbra_bra`: Short code fragment that copies d0 to a fixed memory address, then calls another routine (2 times in a row), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_entry_and_fill_table_slots`: Saves registers, calls two helper routines with parameters from d1 and d2, then loads a pointer from offset 92 of a global base in a5 into a0.
- `alloc_entry_link_and_check`: Sets a global byte to 8, allocates an entry via a helper with parameters 16 and 19, computes a pointer into a table using tripled shifts of the returned index, stores it at offset 4 of the structure in a0, copies a byte from offset 3, clears offset 0, then loops calling two helpers while the byte at a0 is non-negative.
- `load_sprite_animation_frames`: Stores value 60 at offset 3 of the structure in a0, copies a pointer from a table into offset 4, clears byte 0, and sets a global variable to 12.
- `advance_sprite_frame_index`: Sets a global variable to 10, loads a word from offset 100 of the structure in a5, adds 2, and compares it against the word at offset 106; if greater, wraps the index to zero.
- `frag_bsr_move_tst_bne_moveq_movem_rts`: Short code fragment that calls another routine (2 times in a row), then copies d0 to the stack, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `decrement_countdown_timers`: Clears a flag byte at offset 3 of the structure in a5, then decrements three consecutive byte counters starting at offset 23 down to offset 21, resetting each to 9 when it goes negative and incrementing an overflow counter.
- `store_global_pointer_and_delay`: Stores the value of a6 into memory at an address computed as the sum of a0 and a signed offset from d0 minus 4.
- `copy_sprite_data_to_work_area`: Copies 32 longs (128 bytes) from a source table at an absolute address into a destination starting at another absolute address using a dbra loop.
- `advance_animation_frame_counter`: Reads a longword from offset 166 of the structure in a5 and exits if zero.
- `blit_bitplane_data_with_mask`: Reads a word from offset 8866 of the structure in a2 and stores it, then stores a0 into the output list.
- `frag_bsr_move_clr_rts`: Short code fragment that calls frag_btst_beq_move_bra, then copies an address to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then clears the memory at an offset from a6 (2 times in a row), then copies the memory at an offset from a5 to the memory at an offset from a6, then copies 25640 to the memory at an offset from a6, then returns.
- `copy_bitplane_rows_to_screen`: Adds an offset from the structure in a5 to a1, then runs nested loops: an outer loop of 66 iterations and an inner loop of 6.
- `frag_adda_moveq_move_lea_dbra_rts`: Short code fragment that adds the memory at an offset from a5 to a1, then loads 23 into d0, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `process_active_slot_entries`: Saves the pointer at offset 92 of the structure in a5 onto the stack, then tests four bits (0 through 3) of a byte at offset 88.
- `frag_movea_moveq_move_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then loads 0 into d2, then copies the memory at an offset from a0 to d2, then copies a location in the code to a1, then loads 6 into d0, then jumps to another point in the code.
- `decrement_bcd_counter_display`: Reads a word from offset 8866 of the structure in a2 and stores it, then saves registers and loops over three slots indexed from 3 down to 0.
- `frag_movea_moveq_bsr_move_dbra_movem_rt`: Short code fragment that copies a location in the code to a1, then loads 2 into d0, then calls another routine, then copies the top of the stack to d0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `split_value_into_digits`: Reads a byte from offset 8 of the structure at global pointer plus 92 in a5, divides it by 10 using divu, and stores the quotient as a byte at offset 0 and the remainder (from swap) as a byte at offset 1 of a local buffer.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (moveq, clr.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_bne_tst_beq_moveq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then branches if the last result was not zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_st_bsr_dbra_rts`: Short code fragment that sets the memory at an offset from a5 to all ones, then calls another routine, then loops back while counting down d0, then returns.
- `frag_moveq_move_bsr_dbra_rts`: Short code fragment that loads 0 into d3, then copies the memory at a0 (advancing a0) to d1, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_adda_btst_bne_lea_bra`: Short code fragment that copies a1 to the stack, then adds an address to a1, then tests bit 1 of d2, then branches if the last result was not zero, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then jumps to another point in the code.
- `blend_bitmaps_forward_offset_2`: Selects source and mask table base addresses, adjusting by fixed offsets if bit 0 of d3 is set.
- `blend_bitmaps_forward_offset`: Loops 10 times, each iteration ANDing a mask longword from the pointer in a3 and ORing a source longword from the computed pointer in a2 (offset by d1 plus 26 times 44) into both the bitmap at a1 and its copy at offset 32000 from a1, then advancing a1 by 40 bytes.
- `frag_lea_bchg_beq_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then flips bit 0 of d3, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_adda_btst_bne_lea_bra_2`: Short code fragment that copies a1 to the stack, then adds an address to a1, then tests bit 1 of d2, then branches if the last result was not zero, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then jumps to another point in the code.
- `blend_bitmaps_backward_offset_2`: Selects source and mask table base addresses, adjusting by fixed offsets if bit 0 of d3 is set.
- `blend_bitmaps_backward_offset`: Loops 10 times, each iteration ANDing a mask longword from the pointer in a3 and ORing a source longword from the computed pointer in a2 (offset by d1 minus 1 times 44) into both the bitmap at a1 and its copy at offset 32000 from a1, then advancing a1 by 40 bytes.
- `frag_lea_bchg_beq_rts_2`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then flips bit 0 of d3, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then returns.
- `frag_move_st_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then copies the memory at an offset from a5 to the memory at an offset from a5, then copies the top of the stack to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then returns.
- `frag_bsr_move_clr_rts_2`: Short code fragment that calls frag_btst_beq_move_bra, then copies an address to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then returns.
- `process_object_entries_and_set_flags`: Loops four times over object entries spaced 16 bytes apart starting from offset 72 of the structure in a5, testing bit 3 of the byte at offset 88 for each iteration.
- `find_free_slot_fill_entry`: Scans up to 8 entries starting at offset 20 of a table at absolute address a fixed address, looking for one whose first byte is non-negative.
- `load_coordinates_from_tables`: Reads a byte from offset 7 of the structure pointed to by global pointer plus 92 in a5, uses it to index two lookup tables via PC-relative addressing to obtain a word value stored at offset 178 in a5.
- `compute_scaled_offset_and_index`: Reads a byte from offset 7 of the structure pointed to by global pointer plus 92 in a5, multiplies it by 120 (120), and stores the result as a word at offset 178 in a5.
- `frag_move_andi_lsr_cmp_bne_rts`: Short code fragment that copies d0 to d1, then copies d0 to d2, then masks d1 with 7, then shifts d2 right by 3, then copies the memory at an offset from a5 to d3, then compares d3 with d0, then branches if the last result was not zero, then returns.
- `compare_deltas_and_adjust_counter`: Computes two signed differences: one from the low 3 bits of d3 minus d1, and one from the upper bits of d3 (shifted right by 3) minus d2.
- `frag_cmp_ble_subq_bra`: Short code fragment that compares d4 with d3, then branches if the comparison was less or equal, then subtracts 8 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `adjust_value_and_call_subroutine`: Subtracts d2 from d4, takes the absolute value if negative, compares with d3, and if greater adds 8 to the word at offset 180 in a5.
- `frag_cmp_ble_bra`: Short code fragment that compares d4 with d3, then branches if the comparison was less or equal, then jumps to another point in the code.
- `advance_bitmask_and_find_entry`: Reads a byte at offset 89 in a5, shifts it left by 1 and masks with 15; if zero resets it to 1.
- `add_value_to_bcd_digit_with_carry`: Saves d4 and a0, loads a pointer from offset 92 of a global base in a5 into a0, pushes it on the stack, then advances a0 by 7.
- `increment_counter_and_cap_at_limit`: After a loop controlled by d3 and d4 finishes, if d4 is 3 or less, it increments a byte at offset 8 of the object pointed to by a0.
- `update_bitplane_display`: Updates four bitplanes (each 40 bytes wide, 15 rows) by copying sprite data from a source table into the chipset's planar display memory at offsets 0, 8000, 16000 and 24000.
- `dispatch_sprite_type_byte`: Compares the type byte at offset 3 of the structure pointed to by a2 against values 40, 41, and 42, branching to different handlers for each.
- `frag_moveq_beq_subq_bra`: Short code fragment that loads 255 into d2, then loads 1 into d3, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies 25 to a fixed memory address, then adds d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_beq_lea_bra`: Short code fragment that compares the memory at an offset from a3 with 1, then branches if the last result was zero, then compares the memory at an offset from a5 with 1, then branches if the last result was zero, then loads the address of the memory at an offset from a3 into a3, then jumps to another point in the code.
- `advance_projectiles_emit_blit_list`: Loops over active projectile entries advancing each one's position fields (byte offsets 1, 2, 14, 16, and 18) by deltas read from a data stream in a3, decrementing a global countdown at offset 188 of the base structure in a5 and resetting it from offset 189 when it reaches zero.
- `frag_move_movea_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then copies a location in the code to a4, then jumps to another point in the code.
- `blit_shifted_bitplane_rows`: For each row count iteration, reads six 16-bit words from a source table selected by an index byte at offset 3 of a structure in a2, shifts them right by a variable amount stored in d3, and ORs the results into four bitplanes at offsets 0, 8192, 16384 and 24576 bytes from a3, advancing a3 by 40 bytes per row.
- `frag_bsr_move_addq_rts`: Short code fragment that calls another routine, then copies 5 to a fixed memory address, then adds 8 to d0, then calls another routine, then copies 14 to a fixed memory address, then returns.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 9 to a fixed memory address.
- `frag_andi_lea_adda_move_bra`: Short code fragment that masks d0 with 14, then loads the address of a location in the code into a1, then adds an indexed entry from a1 to a1, then copies 1285 to the memory at an offset from a5, then copies a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lea_add_adda_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then copies 3 to the memory at an offset from a0, then loads the address of a location in the code into a1, then adds d0 to d0, then adds an indexed entry from a1 to a1, then copies a1 to the memory at an offset from a0, then copies 771 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_movea_tst_beq_bpl_rts`: Short code fragment that calls another routine (2 times in a row), then copies the memory at an offset from a0 to a1, then tests the memory at a1, then branches if the last result was zero, then branches if the last result was not negative, then returns.
- `search_table_for_matching_byte`: Pushes d0 onto the stack, reads a byte from offset 3 of the structure in a0 into d1, then loops 14 times comparing d1 against bytes in a table indexed by d2.
- `frag_move_sub_cmpi_ble_subq_bra`: Short code fragment that copies a location in the code to d2, then subtracts d2 from d0, then compares d0 with 4, then branches if the comparison was less or equal, then subtracts 8 from d0, then jumps to another point in the code.
- `initialize_entries_from_table`: Normalizes a signed index in d0 by adding 8 if it is less than -3, then branches on sign to select a direction constant of -1 or another value.
- `initialize_entries_from_table_loop`: Uses d2 as an index into a PC-relative table to get a source pointer in a1, copies a byte from it into offset 3 of the structure in a0.
- `initialize_object_table_entries`: Stores a type byte of 43 and a data pointer into the object at offset 3 in a0, then loops incrementing an index from that value up to 58, calling initialization subroutines for each entry.
- `frag_move_lsr_bra`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a0 to d0, then shifts d0 right by 2, then jumps to another point in the code.
- `frag_bsr_tst_bne_move_rts`: Short code fragment that calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was not zero, then copies a location in the code to a fixed memory address, then copies the top of the stack to d0, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_bsr_move_subq_cmpi_bne_st_rts`: Short code fragment that calls another routine (2 times in a row), then copies 58 to the memory at an offset from a0, then calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a0, then compares the memory at an offset from a0 with 42, then branches if the last result was not zero, then sets the memory at a0 to all ones, then returns.
- `find_adjacent_grid_cell`: Reads an index from offset 9 of the object at pointer offset 92, looks up a table entry, calls a routine ten times on it, then clears bit 7 of the previously occupied grid cell and decrements a countdown byte at offset 8.
- `wrap_indices_and_compare`: Adds 3 to d2 and masks it with 63, then adds 3 to d0 and clears bit 3.
- `resolve_sprite_color_and_update_bitmask`: Computes a pointer into a table at address a fixed address by indexing with a value derived from offset 92 of the structure in a5, stores it at offset 96, and calls a sprite color update subroutine.
- `update_sprite_color_registers`: Takes a color index in d0, stores it into two self-modifying operands, then reads a 16-bit value from the structure at offset 96 of a5, combines its bytes (shifting one left by 3 and OR-ing with the other), and writes the new color back split across those two bytes masked to 3 bits each.
- `update_hardware_sprite_colors`: Computes an index from a PC-relative offset table and a base value read from a self-modifying code operand, then reads a byte from the hardware sprite data at absolute address a fixed address indexed by that offset.
- `frag_move_lea_andi_movea_or_moveq_rts`: Short code fragment that copies 4660 to d2, then loads the address of a fixed memory address into a2, then masks an indexed entry from a2 with 3, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to d4, then merges d4 into an indexed entry from a2, then loads 0 into d0, then returns.
- `build_bitmask_from_signed_bytes_2`: Reads two coordinate bytes from a structure pointed to by offset 96 of the base register, computes an 8x8 grid index as (row shifted left by 3) OR column, then iterates over four signed byte entries from a table at offset 5ad9c using a direction-offset lookup table.
- `build_bitmask_from_signed_bytes`: Iterates over 8 signed bytes from a table at offset 5ad9c, skipping negative entries; for each non-negative entry it looks up a value from a small lookup table indexed by the loop counter, adds it to an accumulator in d0, stores the result as a byte into a buffer pointed to by a2, and subtracts the same lookup value to restore the accumulator.
- `lookup_single_grid_cell_value`: Validates that two coordinate bytes in d0 and d1 are each at most 7, computes an index by shifting d1 left by 3 and OR-ing with d0, reads a byte from the table in a1 at that index, and if positive with a zero high nibble extracts the low nibble (adjusting value 3 to 4) then adds it to a word at offset 2 of the structure in a0.
- `validate_grid_cell_and_accumulate`: Validates that two coordinate bytes in d0 and d1 are each at most 7, computes a combined index as (d1 shifted left by 3) OR d0, and reads a byte from the grid table in a1 at that index.
- `accumulate_grid_values_in_loop`: Loops d6 times, each iteration adding offsets from three PC-relative tables indexed by d6 to registers d4, d5, and d3, then reads a byte from the table in a1 at index d3.
- `initialize_level_and_load_data`: Checks a global flag, sets it to 1 if clear, then writes display control values at offsets 154 and 162 of the structure in a5.
- `frag_cmpi_bhi_move_addq_bra`: Short code fragment that compares d7 with 7, then branches if the comparison was higher (unsigned), then copies d1 to an indexed entry from a2, then adds 1 to d7, then jumps to another point in the code.
- `frag_movea_moveq_move_addq_dbra_rts`: Short code fragment that copies the top of the stack to a1, then loads 7 into d1, then loads 11 into d0, then copies the memory at a2 (advancing a2) to an indexed entry from a1, then adds 1 to d0, then loops back while counting down d1, then returns.
- `frag_move_bra`: Short code fragment that copies a0 to the stack, then jumps to another point in the code.
- `frag_movea_move_ext_lsl_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to d0, then sign-extends d0, then shifts d0 left by 2, then copies a location in the code to a fixed memory address, then returns.
- `reset_game_state_and_wait`: Patches a global vector to an empty stub, calls initialization subroutines twice, clears several global variables at addresses around a fixed address, sets two words to 1 and two longs to a fixed value, then restores the original vector.
- `frag_tst_beq_lsr_mulu_move_bne_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then shifts d1 right by 8, then multiplies d1 by 10 (unsigned), then copies d1 to d0, then copies 8 to the memory at an offset from a5, then copies 6870 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_lea_move_lsl_adda_addi_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then copies the memory at an offset from a5 to d0, then shifts d0 left by 5, then adds d0 to a0, then copies d1 to the memory at an offset from a0, then adds 6939 to the memory at an offset from a0, then copies a0 to the stack, then jumps to another point in the code.
- `initialize_display_and_reset_state`: Tests a global flag and returns if already set, otherwise sets it to one.
- `clears_sprite_structure_entries`: Loads a word from offset 190 of the global data in a5, multiplies it by 20 to compute a byte offset, then loops 4 times storing zero into successive longword slots starting at that computed negative offset from a chip RAM base address held in a0.
- `blit_sprite_rows_from_structure`: Reads a word offset at byte 10 of the structure in a0 to compute a source address relative to chip RAM base, then advances a0 past the structure header by adding the word at offset 8.
- `reset_state_and_process_input`: Calls several sub-routines in sequence, clears two global longwords to zero, sets two global words to one and two more to a fixed value, installs a handler address into a global vector, then calls another routine.
- `processes_input_and_updates_state`: Calls several helper routines, clears 8000 longwords at the buffer pointed to by offset 150 of the global structure in a5, then reads a byte from offset 1 of that structure and subtracts 97 to derive an index.
- `increment_and_clamp_sprite_counter`: Increments a byte counter at offset 0 of the structure in a1, wraps it to 28 when it exceeds 31, and if a second byte at offset 20 equals 27 it also resets that byte to 28.
- `increment_and_clamp_sprite_counter_2`: Increments a byte counter at offset 20 of the structure pointed to by a1, then subtracts that counter from 58 and compares the result.
- `copy_alternating_sprite_data_blocks`: Toggles a flag byte at offset 121 of the structure in a5 to select between two source tables, then loops 10 times copying bytes from the chosen source into four interleaved destination arrays at offsets 154, 309, 463, and 621 of the structure in a1, advancing both pointers by one byte each iteration.
- `copy_alternating_block_data_rows`: Toggles a flag at offset 126 of the structure in a5 to choose between two source tables, then loops 7 times copying bytes from the selected source into four interleaved destination arrays at offsets 154, 309, 463, and 621.
- `clear_buffer_and_copy_tile_data`: Clears a byte buffer by writing zeros from the end down to index 28 (subtracting 28 from a global count), then sets bit 7 of the byte at offset 3.
- `clear_buffer_and_copy_sprite_data`: Clears a byte buffer by writing zeros from the end down to index 28 (subtracting 28 from a global count), then copies bytes from a source table into the buffer using a stride of 16.
- `copy_sprite_words_from_table`: Reads a byte from the buffer in a0 and, if non-negative, decrements it to index into a global word table at 64 bytes per entry.
- `update_pixel_data`: Processes pixel data through multiple memory locations using bitwise operations to modify and combine values based on loop counters.
- `process_pixel_data`: Processes pixel data through multiple memory locations using bitwise operations to modify and combine values based on loop counters.
- `update_pixel_mask`: Performs bitwise operations on pixel data arrays using shift and mask operations.
- `frag_lea_tst_beq_movea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then calls another routine, then jumps to another point in the code.
- `clear_thirty_entry_structure_array`: Loops 32 times, each iteration storing a longword zero at the address in a1, then a word zero two bytes later, and advancing a1 by 10 bytes to clear an array of 32 entries each occupying 10 bytes.
- `shift_and_write_bitplane_data`: Loops 32 times reading a longword from a global source table, right-shifts it by the variable amount in d2 (splitting into low and high word portions), writes the results as two words into the destination pointed to by a1, then advances the destination pointer by 40 bytes per iteration.
- `compute_bitmap_address_offset`: Combines coordinates in d0 and d1 into a single byte offset: extracts bits from d0 using masks and shifts, multiplies d1 by 40 (adding d1 shifted left by 3 and d1 shifted left by 5), adds the result to the base address stored at offset 146 of the structure in a5, and returns the pointer in a1.
- `update_ball_physics_state`: Decrements a countdown word at the structure pointed to by a1; when it reaches zero, calls three times into an external routine to generate random values, computes horizontal and vertical distances from fields at offsets 14 and 16, compares them, and stores velocity components as signed words at offsets 0 through 12 using unsigned division.
- `process_ball_data`: Reads a byte from a structure at offset 12 of a0, increments it, then uses that value as an index to read another byte from a table.
- `process_input_and_update`: Processes input conditions and updates ball position data, including boundary checks and velocity adjustments based on input values.
- `update_ball_position`: Updates the ball's position and velocity based on input conditions and performs boundary checks, modifying values in a structure referenced through a4.
- `frag_moveq_movea_move_rts`: Short code fragment that loads 0 into d0, then copies an address to a0, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0 (3 times in a row), then copies d0 to the memory at an offset from a4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a4 (2 times in a row), then returns.
- `bitwise_copy_and_store`: Performs bit-by-bit copying from one memory region to another while shifting and storing results in a destination buffer.
- `frag_move_add_lea_adda_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0, then loads the address of an indexed entry from a4 into a1, then copies the memory at a1 to d0, then loads the address of the memory at an offset from a4 into a1, then adds the memory at an offset from a4 to a1, then copies d0 to the memory at a1, then copies d0 to the memory at an offset from a1, then returns.
- `clear_and_process`: Clears a global variable and processes entries in a table based on conditions, updating values and calling other routines.
- `audio_sample_setup`: Configures audio sample parameters including channel settings, volume, and frequency values before writing them to hardware registers.
- `update_audio_parameters`: Modifies audio parameter values based on conditional checks and updates corresponding memory locations with new settings.
- `configure_audio_channels`: Writes audio channel configurations including period, volume, and length values to hardware registers while managing DMA control.
- `frag_clr_lea_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
