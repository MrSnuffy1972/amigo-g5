# Game 5554 (Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05554). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2705120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 80 of 80 named (0 author symbols), 80 of 80 described (33 by rule, 44 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 470 of 470 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 37888 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1752 of 1752 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 184257 |
| code | 5974 |
| data | 2250394 |
| padding | 10031 |
| unused | 254464 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf:bootblock | 1 | 54 | 3 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf boot-block load | 1 | 1224 | 62 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 452 | 14 |
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf bytes 591872-629760 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 2 of 3)(1)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 3)(1)[cr Angels].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: custom-format (non-DOS) disk, 1264 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: the boot block reads 176128 bytes from disk offset 629760 to an address (found statically); recovered as a unit
- 6 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: bytes 591872-629760 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: 3 logged loads cover 236544 bytes of the image
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: blocks 2-1152 (bytes 1024-590336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf: blocks 1574-1715 (bytes 805888-878592) hold ASCII text
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: blocks 990-1759 (bytes 506880-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.72)
- 1 never-loaded region(s), 37888 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 1153024 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf:bootblock

- `load_boot_disk_then_write_code`: Calls two subroutines for initialization, then executes a long sequence of NOPs.
- `issue_two_disk_read_commands`: Sets command 2 in an IORequest at a1, fills the data pointer at offset 36 and length at offset 40 with hardcoded chip-memory addresses, calls DoIO via the exec base, then jumps to the loaded code at address 60000.
- `frag_lea_move_eor_cmpi_beq_sub_addq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then exclusive-ors d0 into the memory at a0, then compares the memory at a0 with an address, then branches if the last result was zero, then subtracts the memory at a0 from d0, then adds 4 to a0, then jumps to another point in the code, then returns.

### logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC The Patient][t +1 Thyrone].adf boot-block load

- `patch_vectors_then_clear_memory_range`: Loads a global base into a1, sets d1 to a constant, and calls another routine.
- `compute_chip_offset_and_call_handler`: Loads the Custom chip base into a5, shifts d1 right by 1 into d2, copies it to d3, masks d1 with 65472 to get an aligned address, subtracts that from d2 to compute a remainder, then calls another routine.
- `init_control_block_fields`: Tests bit 6 of a byte at offset 2 in the structure pointed to by a5 and branches back to itself while that bit is set, forming an infinite wait loop.
- `store_pointer_and_trap`: Stores the address of a global variable into a global pointer location and then raises a system trap with number 0 and no arguments.
- `copy_table_and_jump_chip`: Loads the address of an inline table, copies three longwords from it into global variables at offsets 96, 124 and 128, then loads the address of a byte immediately following the table.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `patch_vector_table_entries`: Tests the byte at global address 60; if zero it skips ahead.
- `frag_lea_move_rte`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address (2 times in a row), then returns from the exception.
- `run_boot_initialization_sequence`: Raises the interrupt priority to level 7, saves the Exec base vector into a global variable and zeroes it, then calls a series of initialization subroutines including command-table setup, display-list emission, and hardware configuration.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a5, then copies 128 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 32896 to the memory at an offset from a5, then copies the top of the stack to a5, then returns.
- `frag_move_lea_bset_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a5, then copies 2031 to the memory at an offset from a5, then sets bit 15 of d1, then copies d1 to the memory at an offset from a5, then copies the top of the stack to a5, then returns.
- `copy_bytes_to_chip_memory_block`: Copies 23 bytes from a PC-relative source table to absolute address D0 using a DBRA loop with post-increment on both pointers.
- `clear_longword_table_entries`: Loads a longword from a PC-relative constant, splits it into four words stored at offsets 2, 6, 10, and 14 of a structure at a PC-relative address.
- `frag_lea_movea_adda_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then copies a1 to a2, then adds 6400 to a1, then adds 12800 to a2, then copies a1 to the memory at a0 (advancing a0), then copies a2 to the memory at a0, then returns.
- `swap_pointer_pair_and_store_fields`: Loads a global pointer, adds an offset to it, then swaps two longwords at a PC-relative table location.
- `start_blit_with_fixed_size`: Loads the Custom chip base into a5 and a global pointer into a1.
- `configure_blt_copper_dma`: Waits until the bit-4 flag in the DMA control register clears, then checks bit 5 of a status byte at offset two of the custom chip base; if that bit is set it returns immediately.
- `blit_bitmap_rows_with_mask_loop`: Loads Custom base, sets up source and destination pointers from globals with offsets.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then adds 50060 to a0, then copies the memory just below a0 (moving a0 down) to d1, then copies 511 to d0, then copies the memory just below a0 (moving a0 down) to the memory at an offset from a0, then loops back while counting down d0, then copies d1 to the memory at an offset from a0, then returns.
- `process_bitmask_rows_into_word_table`: Checks a global byte against 7 and increments it if not equal, otherwise clears it and processes an 8-by-8 grid of bit tests from a source table into word values stored at stride 76 in a destination structure, advancing a global index on completion.
- `wait_vpos_zero_update_scroll_table`: Waits until bits 0 through 8 of VPOSR are zero, then calls a routine via a computed pointer.
- `decode_nibble_packed_blitter_commands_2`: Reads nibble-packed commands from the buffer in a1, where each byte holds two 4-bit opcodes extracted by rotating right.
- `decode_nibble_packed_blitter_commands`: Contains several short paths that read bytes from the buffer in a1, rotate them right by 4 bits to extract nibbles, and combine two nibbles into a word by shifting one left by 8 and adding the other.
- `compute_nibble_differences_across_rows`: Iterates over 16 rows comparing nibble pairs masked by 3840 between two source pointers, accumulating the positive differences into word fields at offset 2 of each 8-byte output entry in a0.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 14 into d0, then copies the memory at a1 to d1, then copies the memory at an offset from a1 to the memory at a1 (advancing a1), then loops back while counting down d0, then copies d1 to the memory at a1, then returns.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a1, then loads 14 into d0, then copies the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to the memory just below a1 (moving a1 down), then loops back while counting down d0, then copies d1 to the memory just below a1 (moving a1 down), then returns.
- `emit_blitter_command_list_for_display_2`: Writes a sequence of Amiga blitter coprocessor command words through pointer a1 into chip memory at offset 19808 from a global base.
- `emit_blitter_command_list_for_display`: Builds a sequence of Amiga blitter coprocessor command words through pointer a1, writing load-raster and load-modulo commands with nibble-split values from d2, then emits 16 pairs of move-word commands incrementing or decrementing by d5 for each of 16 rows.
- `blit_memory_regions_via_bitblt`: Waits for the blitter to be idle by polling DMACONR bit 6, then performs two blits: first a small 64-word transfer between two chip memory regions, then a larger 12288-word copy from one region back to the source area.
- `frag_moveq_btst_beq_lea_clr_rts`: Short code fragment that loads 0 into d0, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears the memory at a1, then loads the address of a location in the code into a1, then clears the memory at a1, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_tst_bne_moveq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then loads 1 into d0, then jumps to another point in the code.
- `update_counter_with_command`: Checks a global flag, then dispatches based on d2 value (4, 2, or 1), updating a counter at offset 14D6 with bounds checking against 26, and for command 1 performs BCD increment/decrement on table entries indexed by a byte from another routine.
- `frag_lea_cmpi_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at a0 with 1, then branches if the last result was zero, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_move_andi_mulu_rol_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies the memory at a0 to d0, then masks d0 with 255, then multiplies d0 by 39 (unsigned), then copies an indexed entry from a1 to d1, then copies an indexed entry from a1 to d2, then copies an indexed entry from a1 to d3, then rotates d2 left by 4, then returns.
- `toggle_flag_and_dispatch_command`: Checks a global byte flag; if zero, inverts a word value, calls another routine, reads a byte from the buffer in a0, doubles it to form an index into a table at offset 1 of a global structure, toggles bit 0 of that entry, and branches based on whether the result is clear.
- `frag_lea_move_moveq_bsr_rts`: Short code fragment that loads the address of a location in the code into a1, then copies d3 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then loads 8 into d1, then calls another routine, then loads 0 into d0, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `increment_bcd_display_value`: Increments a counter word at a2, calls another routine, then reads a word from a table indexed by a byte in a0.
- `decrement_bcd_display_value`: Compares the low byte of d1 against a target word at a2 and returns if equal.
- `convert_hex_word_to_ascii_text`: Takes the low 16 bits of d1, extracts three nibbles (bits 11-8, 7-4, and 3-0), converts each to its ASCII digit by adding 48, packs them into a long with two space characters as a prefix, stores the result at offset 4 of the buffer in a1, then calls the nibble-packed command decoder with d1 set from d3.
- `initialize_command_table_loop`: Stores two pointers into global slots, calls another routine with 8 in d1, then enters a loop that reads nibble-packed commands via another routine.
- `frag_btst_bne_movem_lea_lsl_move_bra`: Short code fragment that tests bit 0 of d5, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a location in the code into a1, then shifts d6 left by 1, then copies 32768 to an indexed entry from a2, then jumps to another point in the code.
- `send_commands_and_read_mouse_port`: Saves all registers, loops over d7 iterations writing the value 32769 into a table indexed by d6 shifted left by 1, stores d3 and d1 into a global parameter block, calls the nibble-packed command decoder with d1 equal to 0, restores registers, shifts d5 right by 1, increments d6, and repeats.
- `track_mouse_delta_and_blit_block`: Reads JOY0DAT from the custom chips, compares the high byte with a stored previous value in a global word, and if changed computes the signed difference to determine scroll direction.
- `blit_single_block_from_indexed_source`: Computes a source address by rotating a byte from offset 2 of a1 left by 4 bits and shifting left 8, then waits for blitter idle and initiates a single blit of 528 words from that computed address to itself using bitplane fetch mode.
- `frag_movea_move_moveq_bsr_rts`: Short code fragment that copies the memory at a2 to a1, then copies the memory at an offset from a2 to a2, then copies a2 to the stack, then loads 8 into d1, then calls another routine, then copies the top of the stack to a1, then loads 0 into d1, then calls another routine, then returns.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 0 into d2, then calls another routine, then copies d1 to d2, then calls another routine, then jumps to another point in the code.
- `wait_for_bitplane_pattern_match`: Reads the VIC viewport offset from VHPOSR, rotates VPOSB by the lower bits of VPOSR plus VPOSB again, masks to 3 bits, then loops comparing a word from a lookup table at that index against d2 until they match.
- `initialize_copper_lists_and_set_color`: Fills four entries in two tables with alternating values from d1 and d2 at offsets 0, 8, 16, and 24, then reads the vertical position to index a byte table and writes the constant 167 to offset 128 of a structure reached through a global pointer.
- `adjust_coordinate_pair_with_bounds`: Reads two 16-bit values from offsets 2 and 6 of a structure, extracts high and low bytes, decrements or increments each byte unless it equals specific boundary constants (64, 7, 161), then writes the modified bytes back.
- `frag_movea_adda_moveq_move_lsr`: Short code fragment that copies a location in the code to a0, then adds 20012 to a0, then loads 0 into d7, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then copies d0 to d2, then copies d1 to d3, then shifts d0 right by 8, then shifts d1 right by 8.
- `clamp_and_store_coordinate_bytes`: ORs a constant into a stack location pointed to by a3, then adjusts three byte values in d1, d2, and d3 by decrementing or incrementing unless they match boundary constants 164, 255, and 61 respectively, and stores the results as two words at offsets 2 and 6 of the structure in a0.
- `clear_display_buffer_and_initialize`: Clears 103 longwords starting at chip memory offset 48640 to zero, then fills 8 entries in a global table with pointers spaced 13 longwords apart into the cleared region, storing each pointer's low and high words at offsets 2 and 6 of each 8-byte entry.
- `frag_lea_move_rol_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies 862 to d0, then copies the memory at a1 to d1, then rotates d1 left by 4, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decompress_freed_data_block`: Validates a four-byte magic tag at the buffer in a0, then decompresses data from a source table into a destination buffer pointed to by a2 using repeated calls to helper routines for bit extraction and byte copying.
- `frag_lsr_roxl_subq_bne_move_moveq_btst`: Short code fragment that shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then tests bit 0 of d0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_roxl_subq_bne_move_dbra`: Short code fragment that loads 0 into d0, then shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then loops back while counting down d1, then returns.
- `frag_addq_btst_bne_move_rts`: Short code fragment that adds 1 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies 102 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clamp_coordinates_and_store_pair`: Combines d0 into d6, writes a constant long to the stack, then clamps three byte values: decrements d1 unless it equals 164, increments d2 unless it is -1, and decrements d3 unless it equals 61.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_lea_bclr_tst_beq_bset_bra`: Short code fragment that loads the address of a location in the code into a5, then clears bit 0 of the memory at an offset from a5, then tests d0, then branches if the last result was zero, then sets bit 1 of the memory at an offset from a5, then jumps to another point in the code.
- `initialize_display_handler_pointers`: Clears bit 1 of the byte at offset 290 from the structure in a5, then stores seven PC-relative code addresses into consecutive longwords starting at offset 0 of that structure.
- `select_input_slot_and_configure_state`: Loads the structure base into a5, masks d0 to a byte, and branches if zero.
- `initialize_input_state_structure`: Sets bit 1 in CIAA_PRA, clears bytes at offsets 28 and 30 of the structure in a5, copies bytes from offsets 8 and 10 of the input buffer in a0 into fields at offsets 29, 313, and 31, then conditionally sets additional fields when d1 is nonzero.
- `frag_tst_bne_moveq_move_bclr_rts`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then copies d0 to a fixed memory address, then clears bit 0 of the memory at an offset from a5, then returns.
- `process_display_list_commands`: Checks two bits at offset 290 of the structure in a5, decrements a counter at offset 291 and reloads it with 6 when it reaches zero.
- `frag_move_bra`: Short code fragment that copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_movea_adda`: Short code fragment that copies d0 to the memory at an offset from a5, then jumps to another point in the code, then copies a4 to a3, then adds d2 to a3, then copies a3 to the memory at an offset from a0 (2 times in a row), then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 1 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_clr_bra_2`: Short code fragment that copies 255 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then jumps to another point in the code.
- `clear_display_sync_registers`: Clears bit 0 of a global byte at offset 290 from a5, then loops 4 times clearing words at decreasing addresses starting from a fixed address (a6 initialized to a fixed address minus 16).
- `process_display_list_commands_2`: Processes display list commands for multiple layers, computing scroll positions from lookup tables and decrementing per-layer counters that reload from command parameters when they reach zero.
