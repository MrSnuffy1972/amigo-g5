# Game 5281 (Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05281). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902016 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 293 of 293 named (0 author symbols), 293 of 293 described (119 by rule, 154 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1216 of 1216 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5926 of 5928 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 34346 |
| code | 25296 |
| data | 705660 |
| padding | 10 |
| unused | 136704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf:bootblock | 1 | 38 | 2 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf boot-block load | 1 | 124 | 4 |
| logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf boot-block load | 1 | 5541 | 264 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 225 | 23 |
| Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: custom-format (non-DOS) disk, 1489 non-empty blocks: matched against track-loaded segments
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: the boot block reads 1024 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: the boot block reads 60416 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 190 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate+displacement
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: 3 logged loads cover 62464 bytes of the image
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 6-10 (bytes 3072-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.19)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 132-237 (bytes 67584-121856) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.73)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 242-292 (bytes 123904-150016) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.94)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 297-390 (bytes 152064-200192) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.76)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 396-437 (bytes 202752-224256) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.20)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 440-487 (bytes 225280-249856) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.98)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 495-529 (bytes 253440-271360) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.79)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 539-611 (bytes 275968-313344) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.84)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 616-625 (bytes 315392-320512) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.34)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 627-667 (bytes 321024-342016) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.53)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 671-688 (bytes 343552-352768) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.36)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 693-723 (bytes 354816-370688) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.39)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 726-766 (bytes 371712-392704) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.52)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 770-777 (bytes 394240-398336) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.54)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 781-848 (bytes 399872-434688) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.44)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 858-863 (bytes 439296-442368) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.29)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 869-914 (bytes 444928-468480) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.55)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 924-925 (bytes 473088-474112) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.99)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 936-1078 (bytes 479232-552448) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.93)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 1089-1586 (bytes 557568-812544) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.08)
- Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS]/Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf: blocks 1593-1594 (bytes 815616-816640) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.01)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf:bootblock

- `load_chip_memory_and_jump`: Loads two chip memory segments via DoIO (one 2048 bytes to address a fixed address, another 5632 bytes to address a fixed address), then jumps into the first segment.
- `frag_move_lea_subq_bne_jmp`: Short code fragment that copies 32767 to a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 61440 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf boot-block load

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_addi_rts`: Short code fragment that copies d0 to the memory at a2 (advancing a2), then copies an address to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then adds 256 to d0, then returns.
- `initialize_audio_and_input`: Allocates an audio channel of size 768 and a message port via library calls, writes value 33664 to a hardware register at a5, then iterates over a data table calling a subroutine for each entry.
- `call_library_pair_twice`: Calls two library functions at fixed offsets from a base, alternating between them twice.

### logged disk load from Thunder Blade (1989)(U.S. Gold)[cr Defjam - CCS][t +1 Defjam - CCS].adf boot-block load

- `frag_move_jsr_rts`: Short code fragment that copies d0 to the stack, then calls another routine (2 times in a row), then copies the top of the stack to d0, then copies an address to d1, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `initialize_game_state_variables`: Tests bit d0 of the byte at a4 minus one; if set it stores 100 in a global variable.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was zero, then returns.
- `copy_globals_to_table_with_offsets`: Copies two consecutive global words from offsets 452 and 450 into a local table at offset 7832, adding 100 to the first value and 144 to the second before storing.
- `initialize_table_and_clear_globals`: Copies two consecutive global words from offsets 452 and 450 into a local table, stores the constant 72 as the first entry and the second global plus 144 as the third.
- `dispatch_state_to_handler_chain`: Reads a global word at offset 374 and compares it with the previous value stored at offset 386; if unchanged it returns immediately.
- `frag_move_bsr_rts`: Short code fragment that copies an address to the memory at a0, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to the memory at a0, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies an address to the memory at a0, then calls another routine, then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_3`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_4`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_5`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_6`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_jsr_rts_3`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_7`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_8`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_jsr_rts_4`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `check_flags_and_set_globals`: Loads a table address into a0, tests the byte at offset 88; if zero it branches away.
- `check_flags_and_store_constant`: Tests byte at offset 80 of the structure in a0; if nonzero it clears a global word at offset 518 and then tests bytes at offsets 69 and 96, branching away if either is zero.
- `setup_stage_bitmaps_and_scroll`: Copies four bitplane sprite or tile blocks from chip memory into display buffers using a blit routine, indexed by counters from global variables.
- `copy_bitplane_data_via_blitter`: Sets d7 to 65280, loads a pointer from a global address and adds an offset of 1972, loads a source address into a1, then calls another routine.
- `copy_bitplane_data_via_blitter_variant`: Sets d7 to 255, loads a pointer from a global address and adds an offset of 1984, loads a different source address into a1, then calls another routine.
- `copy_and_or_bitplane_rows`: Copies five longwords per row for eight rows from a source table at chip address to a destination, advancing both by 40 bytes each iteration.
- `initialize_and_verify_entry_field`: Loads a table address via PC-relative lea into a0, compares the word at offset 14 against 253 and exits early if equal.
- `save_context_compare_and_advance`: Saves the pointer in a6 into a global variable, loads a table address into a0, calls another routine, then sets d0 to 3 and calls a second routine.
- `initialize_display_and_bitplanes`: Sets three bytes at offsets 16, 17, and 18 of the structure in a6 to 28, stores the base pointer, loads chip memory pointers, calls a blitter setup routine with value 12820, then ORs an address into eight offsets across four bitplanes to clear them.
- `update_direction_state`: Tests bit 1 of d0; if set, stores 2 into a global state variable at offset 262.
- `frag_addq_cmpi_bcs_andi_subq_bcc_move_b`: Short code fragment that adds 2 to a fixed memory address, then compares a fixed memory address with 4, then branches if the carry flag is set, then masks a fixed memory address with 3, then subtracts 1 from a fixed memory address, then branches if the carry flag is clear, then copies 27 to a fixed memory address, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `advance_frame_counter_and_update`: Checks a global flag at offset 266; if zero, sets it to one, loads a pointer from offset 270 into a0 and adjusts it by 16 bytes, then reads a frame counter from offset 264 and a value from offset 268.
- `frag_cmpi_beq_move_bsr_addi_bra`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was zero, then copies d2 to an indexed entry from a0, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `draw_three_sprite_pairs`: Computes an offset from a global index multiplied by 12 added to a base table address, then reads three consecutive pairs of 16-bit screen coordinates from the table.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a5, then copies 7999 to d6, then copies the memory at a6 (advancing a6) to the memory at a5 (advancing a5), then loops back while counting down d6, then returns.
- `select_and_process_scroll_table`: Reads a global selector at 260 into d1 and chooses one of four source tables at addresses 33588, 33700, 33812, or 33924 based on whether the value is 0, 1, 2, or other.
- `compute_scroll_wrap_offset`: Adds fixed offsets of 133 and 153 to d1 and d0 respectively, then computes a row index as 27 minus d7.
- `compare_sorted_entry_byte_arrays`: Walks through a chain of 20-byte entries starting at 34052, checking a sentinel byte (255) at offset 20 of each entry.
- `copy_interleaved_data_blocks`: Sets a2 and a3 to offsets 5 from a0 and a1, loads d7 with 7, and calls a copy subroutine to transfer 8 bytes.
- `frag_move_dbra_rts_2`: Short code fragment that copies the memory at a2 to d0, then copies the memory at a3 to the memory at a2 (advancing a2), then copies d0 to the memory at a3 (advancing a3), then loops back while counting down d7, then returns.
- `clear_bitplane_and_select_strip`: Clears two 16-bit global variables, copies 9999 longwords from chip memory at address a fixed address into the bitplane work area at 49152, then copies 5000 pairs of longwords from a source table pointed to by a global pointer into the same bitplane area.
- `copy_bitplane_data_and_check_input`: Calls a subroutine, then checks a global flag at 298 and compares d7 against a counter at 296; if they match it increments the counter and copies 5000 longwords from a source buffer (pointed to by a global pointer) into chip memory starting at 49152.
- `scan_flag_table_for_match`: Loads addresses of a structure at pc-relative offset 4204 and a table at pc-relative offset 5270 into a6 and a3.
- `check_indexed_flag_byte`: Reads a 16-bit word from a global variable into d0, loads byte at offset 4 of the structure in a6 into d2, and compares d0 with 4.
- `frag_tst_beq_ori_dbra_cmpi_bcs_clr_move`: Short code fragment that tests an indexed entry from a3, then branches if the last result was zero, then merges 2 into d3, then loops back while counting down d1, then compares d3 with 2, then branches if the carry flag is set, then clears a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `increment_counter_and_flash_color`: If d3 equals 1, increments a global counter and stores 1 into another global.
- `clear_bitplanes_and_load_display`: Clears two 16-bit global words, loads two data tables via helper routines, sets a mode flag to 2, then checks a hardware status register and if bit 4 is clear copies 9999 longwords from chip memory at address a fixed address into the display buffer pointed to by a global pointer.
- `blit_forward_sprite_strip`: Loops 18 times, reading a 16-bit value from a1 each iteration.
- `blit_reversed_sprite_strip`: Advances a0 by 19 bytes, then loops 18 times reading a 16-bit value from a1 each iteration.
- `blit_masked_sprite_rows`: Validates that d0 is below 320 and d1 below 200, then computes source and destination addresses for a sprite blit.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decompress_body_block`: Calls another routine at a fixed address to decompress data into a buffer pointed to by a global variable, then searches up to 1000 bytes for a four-byte signature of 'B', 'O', 'D', 'Y'. If found, it skips eight bytes past the match and performs a run-length decode of up to 40000 bytes from that position into the decompressed buffer.
- `frag_addq_dbra_rts`: Short code fragment that adds 1 to a0, then loops back while counting down d7, then returns.
- `decompress_run_length_data_block`: Loads a global pointer into a1 as the destination and sets d7 to 39999.
- `frag_neg_move_subq_dbra_addq_bra`: Short code fragment that negates d0, then copies the memory at a0 to the memory at a1 (advancing a1), then subtracts 1 from d7, then loops back while counting down d0, then adds 1 to a0, then jumps to another point in the code.
- `copy_block_to_bitplanes`: First copies 9999 longwords from a source pointed to by a global variable into the destination also pointed to by that global.
- `or_five_planes_into_sixth`: Sets up six pointers into a buffer starting at a global address, each offset by 8000 bytes from the previous.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 50 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 8 to a fixed memory address, then returns from the exception.
- `handle_keyboard_serial_interrupt`: Checks bit 3 of the custom chip interrupt request register and bit 7 of the CIAA interrupt control register, exiting if either is clear.
- `clear_byte_and_init_cia`: Clears bit 7 of d0, writes zero to the byte at (a0 + d0), then sets CIAA timer A high byte to 255, CIAA control register A to 65, and CIAA serial data register to 255.
- `read_joystick_and_fire_buttons`: Reads JOY1DAT and JOY0DAT from the custom chip area, passing each through a subroutine that returns a processed value in d7, storing results into two global words.
- `calculate_bit_mask`: Performs bitwise operations on a word value including bit testing, setting, shifting, and XOR calculation, then applies masking based on specific bit conditions to produce a result in a register.
- `frag_move_dbra_rts`: Short code fragment that copies 799 to d7, then loops back while counting down d7, then loops back while counting down d0, then returns.
- `frag_clr_move_cmpi_bne_rts_movem_bsr_ad`: Short code fragment that clears d2, then copies the memory at a0 (advancing a0) to d2, then compares d2 with 255, then branches if the last result was not zero, then returns, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds d6 to d0, then jumps to another point in the code.
- `apply_mask_to_bitplane_rows`: Reads a byte from a1, subtracts 29, and exits if the result is out of range 0 to 9.
- `swap_bitplane_pointers_and_cop`: Clears a global word, then compares a global pointer against a fixed address.
- `load_colour_registers_from_buffer`: Copies thirty-two words from a source buffer into the colour registers starting at COLOR00.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_bset_move_rts`: Short code fragment that sets bit d0 of the memory at a6 (advancing a6), then copies an indexed entry from a0 to a fixed memory address, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_cmpi_beq_add_bcs_subi_subq_moveq_b`: Short code fragment that compares the memory at a0 with 28, then branches if the last result was zero, then adds d0 to the memory at a0, then compares the memory at a0 with 39, then branches if the carry flag is set, then subtracts 10 from the memory at a0, then subtracts 1 from a0, then loads 1 into d0, then jumps to another point in the code.
- `compare_and_ripple_increment`: Compares four bytes from a fixed memory area against four bytes in a local table, exiting early if any source byte exceeds its counterpart.
- `increment_wrapping_byte_pair`: Loads the address of a global byte, increments it by 1, and resets it to decimal 29 if it reaches decimal 39.
- `find_first_active_flag_index`: Tests a global word and returns if it is zero, otherwise loads a table base into a0 and scans bytes at offsets 10, 1, 2, 3, 4, 5, 6, 7, 8, 32, and 53 from that base.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns (2 times in a row).
- `update_fragment_timers_and_types`: Toggles bits in two global status bytes using a bit index, decrements a global counter twice, then iterates over an entity list checking each entity's type field at offset 14 and its active flag at offset 12.
- `frag_tst_beq_bne_move_lsl_lea_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then shifts d0 left by 1, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then calls another routine, then jumps to another point in the code.
- `manage_camera_entity`: Allocates a new entity via a library call if a global flag is unset, initializing its position and dimensions based on a parent structure.
- `update_entity_direction_state`: Tests bits 4, 2, and 3 of d0 as direction flags; if bit 4 is set it branches elsewhere, otherwise if bit 2 is set it increments a word counter at offset 4 in the structure pointed to by a0 (capped at 15), and if bit 3 is set it decrements that same counter when a global flag is zero and the counter is nonzero.
- `double_counter_with_cap_check`: Loads a table address into a3, tests the byte at offset 4c from a3, and branches away if it is zero.
- `frag_tst_beq_move_lsr_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then copies a fixed memory address to d0, then shifts d0 right by 1, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `double_wrapping_global_word`: Tests bit 3 of d0 and exits if clear, then reads a global word at offset 314 and exits if it is greater than or equal to 16.
- `frag_btst_beq_move_lsr_bra`: Short code fragment that tests bit 2 of d0, then branches if the last result was zero, then copies a fixed memory address to d0, then shifts d0 right by 1, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `update_entity_position_velocity`: If a global flag at offset 346 is zero, adds a global velocity value at offset 314 to the word at offset 0 of the structure in a0 and calls a sub-routine, then copies offsets 2 and 0 of the structure into globals at offsets 312 and 316 respectively (adding the global at offset 358 to the latter), and mirrors offsets 4, 2, 0 and 4 into globals at offsets 318, 320, 322 and 324.
- `frag_clr_move_bsr_beq_tst_bne_bra`: Short code fragment that clears a fixed memory address, then clears the memory at an offset from a0, then copies 16 to d0, then calls another routine, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `dispatch_object_type_code`: Reads a 16-bit type code at offset 8 of the structure pointed to by a1 and dispatches through it: if zero, jumps to one handler; if equal to 99 (decimal), jumps to another; if equal to 1, 70, 71, 72, or 61, jumps to a shared handler; otherwise falls through to a default handler.
- `frag_tst_bne_move_cmp_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a1, then branches if the last result was not zero, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_paired_structures_from_globals`: Checks a global word twice, branching away if nonzero.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d7, then returns.
- `frag_move_cmpi_beq_bcs_bcc_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 6, then branches if the last result was zero, then compares d0 with 11, then branches if the carry flag is set, then compares d0 with 15, then branches if the carry flag is clear, then jumps to another point in the code.
- `dispatch_fragment_type_behavior`: Reads a type word at offset 14 of the entity structure in a0 and dispatches behavior based on its value, handling types 1, 5, 6, 8, 9, 15, 16, and game-mode values 3 and 6.
- `check_offset_and_reset_field`: Compares a word at offset 8 of a structure in a6 against decimal 254 and exits if equal.
- `update_entity_spawn_timer`: XORs a 16-bit value at offset 14 of the entity structure in a0 with 31, then checks whether the spawn timer at offset 12 is zero; if so it reads the entity's position word at offset 0 and subtracts a global variable, exiting early if the result is negative or 128 or greater.
- `initialize_entity_fields_from_globals`: Tests the word at offset 12 of the entity in a0 and exits if nonzero.
- `increment_timer_update_position`: Increments a 16-bit counter at offset 12 of the structure in a0, decrements a timer at offset 2 by 20 (or by 10 when a global variable equals 4), and on successful decrement doubles the counter, adds it to a base value from a global table pointer, and stores the result as a position word at offset 0 of the structure.
- `initialize_entity_fields_from_globals_2`: Tests the word at offset 12 of the entity in a0 and exits if nonzero.
- `update_sprite_x_position`: Increments a 16-bit counter at offset 12 of the structure in a0, subtracts 40 from the value at offset 2 and branches if it underflows.
- `advance_fragment_spawn_state`: Tests the word at offset 32 of the structure in a0; if nonzero, increments the word at offset 4 and branches based on whether it falls below 5 or at or above 14.
- `initialize_fragment_timers`: If the word at offset 4 of the structure in a0 is zero, calls a random-number routine twice: the first result masked to three bits plus four is stored at offset 4 and the word at offset 8 is cleared; the second result masked to two bits, shifted left by two, plus two is stored at offset 16.
- `frag_move_sub_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `advance_position_with_timer_step`: Tests the word at offset 12 of the structure in a0 and branches if nonzero.
- `frag_sub_bra`: Short code fragment that subtracts d0 from the memory at an offset from a0, then jumps to another point in the code.
- `decrease_position_with_timer_step`: Tests the word at offset 12 of the structure in a0 and branches if nonzero.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a1 (3 times in a row), then returns.
- `initialize_entry_from_source_fields`: Calls another routine and exits early if a condition is met.
- `compute_absolute_distance_sum`: Reads three 16-bit values from offsets 0, 2, and 4 of the structure in a0, subtracts corresponding global words at offsets 13c, 138, and 13e respectively, takes the absolute value of each difference by negating when negative.
- `frag_move_bra`: Short code fragment that copies 255 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at an offset from a0, then returns.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then shifts d0 left by 1, then copies an indexed entry from a6 to d0, then returns.
- `update_fragment_entity_type`: Increments a 16-bit timer at offset 12 of the structure in a0, then branches on the entity type word at offset 14: for types 65 and 66 it jumps to dedicated handlers.
- `update_fragment_state_and_collisions`: Updates a fragment's state by selecting a lookup table based on a global flag, calling a sub-routine to obtain a value stored at offset 20 of the structure in a0, then decrementing a countdown field at offset 4 and advancing the pointer at offset 0 by 12 or 18 bytes (adding a global scroll offset when the flag is set).
- `frag_tst_bne_move_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_type_and_timer`: Increments a 16-bit timer at offset 12 of the structure in a0, then branches on the entity type word at offset 14: for types 65 and 66 it jumps to dedicated handlers, otherwise it loads a table into a6, calls a distance routine, stores the result at offset 20, and if a global variable equals 4 adds a value from offset 32 to the position at offset 0.
- `frag_subi_cmpi_bcs_bsr_beq_move_bra`: Short code fragment that subtracts 6 from the memory at an offset from a0, then compares the memory at an offset from a0 with 8, then branches if the carry flag is set, then calls another routine, then branches if the last result was zero, then copies 6 to the memory at an offset from a0, then jumps to another point in the code.
- `select_table_and_call_distance_routine`: Loads a table address into a6 and compares a global word against 4; if equal it selects a different table address, calls another routine via bsr, and stores the result at offset 14 of the structure in a0.
- `frag_subi_cmpi_bcs_bsr_beq_move_bra_2`: Short code fragment that subtracts 8 from the memory at an offset from a0, then compares the memory at an offset from a0 with 8, then branches if the carry flag is set, then calls another routine, then branches if the last result was zero, then copies 6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 15 to the memory at an offset from a0, then jumps to another point in the code.
- `update_fragment_position_and_check_screen`: Updates the position of a fragment by adding velocity values from offsets 18 and 24 to its Y and X coordinates, then calculates a screen proximity value.
- `update_entity_timer_and_position`: Decrements a timer at offset 12 of the structure in a0, toggles a counter at offset 4, and when it wraps increments the timer again.
- `frag_move_sub_bcc_neg_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a1 from d0, then branches if the carry flag is clear, then negates d0, then copies the memory at an offset from a0 to d1, then subtracts the memory at an offset from a1 from d1, then branches if the carry flag is clear, then negates d1, then returns.
- `check_fragment_screen_proximity`: Loops 49 times through a table of 34-byte entries, checking each entry's type field at offset 8 against 255 and the current type in a0, then testing whether the Y-range (offset 4) and X-position (offset 0) overlap within thresholds derived from offsets 26 and 28 plus a global scroll value.
- `reset_counter_and_check_global`: Advances a pointer by 34 decimal bytes and decrements a counter, branching back to an earlier address outside this routine.
- `tiny_clr_and_rts`: Small routine of 3 instructions that clears d7, then masks d7 with d7, then returns.
- `check_scroll_and_compare_field`: Compares a word at offset 4 of the structure in a0 against 12, then reads a word at offset 2 and compares it through a cascade of thresholds (364, 452, 748, 836) to select one of two branch targets, finally branching unconditionally to an exit.
- `compare_offsets_with_threshold`: Subtracts the word at offset 2 of the structure in a0 from the word at offset 16 of the structure in a1 and checks that the absolute difference is at least 20, then subtracts the same value from the word at offset 22 and requires it to be non-negative and at least 20 before branching to one of two targets.
- `check_distance_threshold`: Computes the difference between a 16-bit value at offset 2 of the structure in a0 and a table-derived base (from a word at offset 0, indexed via a lookup table plus 640), then checks whether the absolute difference is less than 100.
- `spawn_fragment_and_update_position`: If the frame counter at offset 12 of the entity structure in a0 is zero, calls a routine with parameters (2, 11, 0, 894, 60) to allocate a fragment.
- `frag_clr_move_bsr_beq_tst_bne_bra_2`: Short code fragment that clears a fixed memory address, then copies 16 to d0, then calls another routine, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `frag_move_tst_beq_bra`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then tests a fixed memory address, then branches if the last result was zero, then copies 63 to the memory at an offset from a0, then jumps to another point in the code.
- `update_explosion_fragment_state`: Updates an explosion fragment entity by checking its phase counter at offset 12, optionally spawning debris with randomized velocity based on a global value, and advancing its animation frame index at offset 20 clamped to a maximum of two.
- `reset_entity_timer_and_flags`: Stores 100 into word offset 12 of the structure in a0, then if word offset 20 is less than 2 increments it and increments offset 12 again.
- `update_entity_animation_timer`: Increments a 16-bit timer at offset 12 of the entity in a0, stores half its value minus one into offset 20 clamped to a maximum of 2, then if the timer reaches 10 decrements a global counter and on underflow sets fields at offsets 8 and 14 to -1 before branching out.
- `frag_move_bra_3`: Short code fragment that copies 40 to a fixed memory address, then copies 63 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_bra`: Short code fragment that compares a fixed memory address with 11, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then copies 11 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `spawn_enemy_and_update_scroll`: Reads a global scroll position into offset 2 of the structure in a0 (adding 144), then conditionally spawns two types of enemy objects by calling a helper routine to find a free slot and copying position, speed, and animation fields from the source structure into the new object.
- `frag_btst_beq_cmpi_bcc_addq_subq_bra`: Short code fragment that tests bit 3 of d7, then branches if the last result was zero, then compares a fixed memory address with 16, then branches if the carry flag is clear, then adds 1 to a fixed memory address, then subtracts 4 from a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_bne_cmpi_beq_bcs_bra`: Short code fragment that copies d7 to d0, then masks d0 with 3, then branches if the last result was not zero, then compares a fixed memory address with 8, then branches if the last result was zero, then branches if the carry flag is set, then jumps to another point in the code.
- `update_position_and_wrap_counter`: Decrements a global counter at 316, stores it plus 100 into offset 2 of the structure in a0, and stores the decremented counter plus 100 into offset 0 of that structure.
- `adjust_speed_copy_fields`: Decreases the word at offset 0 of the structure in a0 by 5 if bit 2 of d7 is set and the value exceeds 24, then increases it by 5 if bit 3 of d7 is set and the value is below 112.
- `run_frame_update_pipeline`: Calls five sub-routines in sequence to perform terrain initialization, scroll phase processing, camera speed keyframe application, game mode scroll setup, and object table reset.
- `render_gameplay_scene_layer`: Dispatches based on a global state variable; for state one it builds a camera scroll structure, populates sprite descriptor entries from a table indexed by a level counter selecting among four data sets, then calls three sub-routines to render background layers and finally calls the blitter setup routine with mode four and a control value of 1554.
- `frag_btst_bne_adda_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was not zero, then adds 640 to a0, then jumps to another point in the code.
- `copy_sprite_tile_rows`: Computes a source address from the low two bits of d0 and adds an offset derived from those bits multiplied by 640 to a0, then shifts d0 right by 2 to get a row index.
- `setup_blt_dma_copies`: Reads a global mode variable; if it equals 4 or 7, uses a fixed blitter size of 9234 words, otherwise shifts the value left by 6 bits and ORs with 18 to compute the size.
- `reset_object_table_entries`: Tests a global flag; if nonzero, clears the 16-bit word at offset 6 of each of 48 entries with stride 34 bytes in a table, then calls another routine and conditionally sets that field to -1 for one entry before calling yet another routine.
- `scan_object_table_for_minimum_field`: Tests a global flag; if nonzero, iterates over 48 entries of stride 34 bytes in a table starting at a PC-relative address, selecting the entry with the smallest 16-bit value at offset 0 among those whose type at offset 8 is not 255 and whose field at offset 6 is zero.
- `dispatch_terrain_object_handler`: Reads a 16-bit type field at offset 8 of the structure in a0 and branches to one of several handlers based on whether it is below 3 or equals 61, 64, 70, 71, or 72; otherwise it returns.
- `compute_camera_scroll_offsets`: Computes horizontal and vertical scroll offsets stored at two global word variables based on a camera state flag and position deltas from a structure in a0.
- `scale_position_by_scroll_divisor`: Masks d0 to 16 bits, reads the scroll level word at offset 10 of the structure in a0, doubles it and adds 16 to form a divisor, shifts d0 left by 4, then divides d0 by that divisor and masks the quotient to 16 bits.
- `scale_and_compute_deltas`: Scales d0 left by 6, masks to 16 bits, divides by a global divisor at offset 256, and returns the masked quotient.
- `set_scroll_level_from_threshold`: Compares d1 against a descending series of sixteen thresholds and stores the matching level (0 to 15) at offset 10 of the structure in a0, defaulting to 15 if no threshold is met.
- `compute_strip_blitter_masks`: Checks a global game mode and position fields at offsets 4 and 14 of the structure in a0 to select a return value, or loops four times advancing offset 0 by 16 each iteration, computing blitter boundary values from globals at offsets 130 and 134 via a scaling call, setting mask registers d0-d3 based on mode and loop index, then calling a mask-application routine before restoring offset 0.
- `initialize_terrain_blit_state`: Calls another routine then returns if a global mode variable does not equal 1; otherwise it loads scroll parameters into a local structure, decrements a global vertical position by 10, stores the value 91 at offset 20 of that structure, calls another routine, and computes a source pointer from a global row index multiplied by 40.
- `expand_bitmask_to_words`: Takes a bitmask in d0, copies it to d3, then tests each of four successive bits (bit 0 through bit 3) by shifting right and checking the carry; for each set bit it stores -1 into the corresponding word register d0, d1, d2, or d3 respectively, otherwise leaves that register at zero.
- `clamp_four_global_values`: Clamps two pairs of global 16-bit values: the first pair (at offsets 296 and 300) is reset to zero if negative or clamped to a maximum of 287, and the second pair (at offsets 304 and 308) is reset to zero if negative or clamped to a maximum of 143.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_four_sprite_rows_via_copper`: Calls another routine and exits if it returns nonzero, then computes a blit width from two global words shifted right by 4.
- `blit_terrain_strip_rows`: Computes a row count from two global position values, sets up blitter mode and control registers for a terrain strip with modulo-based masking, then loops up to ten times issuing copper-wait-gated bitplane blits that copy source data into chip memory at offsets of 0, 8192, 16384, and 24576 bytes from a base pointer, advancing the destination by 8192 each iteration.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_terrain_tile_block`: Reads a tile index from the caller's structure, adjusts horizontal and vertical scroll offsets against per-tile dimension tables with boundary clamping, then sets up four sequential copper-wait blits that copy a rectangular block of 40-pixel-wide rows from chip memory to a destination buffer using custom blitter registers for modulo, control, mask, path, and size.
- `configure_blt_dma_copies`: Disables DMA, waits for the blitter to finish, then sets up BLT control registers including BLTCON0 with value 2544 and first/last word masks to all-ones.
- `blit_four_bitplane_copy`: Copies a block of four bitplanes by running the blitter five times, each pass advancing source and destination pointers by 8000 bytes to cover successive plane pairs, using a fixed blitter function for word-wide transfer with full first- and last-word masks.
- `deinterleave_bitplane_rows`: Reads 16-bit words sequentially from a source table pointed to by a4 and writes them into four separate bitplanes at offsets 0, 8000, 16000, and 24000 bytes from a destination pointer in a0, clearing the fifth plane word at offset 32000; repeats this for multiple rows advancing by d7 each time, controlled by outer and inner DBRA loops.
- `compute_sprite_source_dest_pointers`: Computes blitter source and destination pointers from two global coordinate variables, selecting a row-offset table entry based on the low nibble of one variable.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `format_four_digits_with_separators`: Saves all data and address registers on the stack, calls a binary-to-ASCII conversion subroutine four times in succession to produce four numeric digit characters, then appends a space character (32) and a comma character (44) by calling another routine twice with those values in d1, before restoring all registers and returning.
- `convert_binary_to_ascii_digit`: Shifts the combined bits of d0 and d1 left four times through the extend flag, then masks d1 to its low 4 bits and adds 48 to form an ASCII character.
- `dispatch_camera_effect_setup`: Issues a supervisor trap with fixed arguments then returns, or clears a field at offset 4 of a0 and loops up to four times computing scaled offsets from a global position variable.
- `load_mission_layout_data`: Reads a global mission index at offset 374, divides it by three to store a sub-index at offset 388, then uses a switch on the mission index (0 through 12) to load a sprite graphics pointer into offset 370, camera or scroll bounds into offsets 450 and 496, an altitude or depth value into offsets 494 and 496, and a terrain or object data length into offset 454.
- `frag_move_cmpi_beq_clr_addq_bra_movea_r`: Short code fragment that copies a1 to the stack, then compares the memory at a1 with 43690, then branches if the last result was zero, then clears the memory at an offset from a1, then adds 6 to a1, then jumps to another point in the code, then copies the top of the stack to a1, then returns.
- `spawn_entries_from_source_queue`: Checks a global flag, then loops over a table of 48 entries spaced 34 bytes apart to deactivate those whose type field at offset 8 is not 62 and whose position word is below a computed threshold.
- `clear_entry_field_in_table`: Loops over a table of entries spaced 34 bytes apart, checking the word at offset 8 of each entry.
- `initialize_sprite_from_tile_index`: Clears the 16-bit field at offset 26 of the structure in a1, then dispatches on the tile index at offset 8 to set sprite dimensions and animation parameters.
- `initialize_entry_from_tile_index`: Sets words at offsets 26, 28, and 30 of the structure in a1 to 32768, 16, and 16 respectively.
- `copy_and_adjust_entry_fields`: Calls another routine to find a free slot, then copies two words from the source entry in a4 into the destination in a1, decrements the word at offset 0 of the destination by 1 and the word at offset 4 by 2, sets the word at offset 14 to 4 and the word at offset 8 to 1.
- `decrement_global_timer_counter`: Reads a 16-bit global variable, performs a multi-step subtraction using intermediate values derived from shifting and masking that variable, and writes the result back.
- `store_immediate_bytes_and_test_bits`: Stores a series of immediate byte values into memory locations relative to registers a4, a6, a7, and sr using various addressing modes with offsets.
- `frag_ori`: Short code fragment that merges 54 into d5, then merges an address into the memory at a3 (advancing a3), then merges an address into the memory at an offset from a3, then merges an address into the memory at an offset from a4, then merges an address into the stack, then merges an address into the memory at an offset from a5.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_14`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_15`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_16`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `select_data_table_by_index`: Tests a zero-based index in d0 against values from zero to fifteen using a sequence of decrement-and-branch checks.
- `process_visible_entry_list`: Checks that a global mode variable is at least 2, calls seven subroutines for various data-processing tasks, then loads a pointer to an entry list and computes a visible window from a scroll counter by shifting right 4, multiplying by 64, and subtracting 192.
- `copy_strided_word_entries`: Computes a source pointer from a masked index in a0 multiplied by two values from a configuration table pointed to by a6, then loops copying between 1 and 7 consecutive words per iteration from the source into a destination buffer in a2 with a stride of 64 bytes, branching on the word at offset 0 of the configuration table to select how many words are copied each iteration.
- `copy_word_entries_to_strided_table`: Loops 32 times (or 6 iterations for the alternate path), copying five consecutive words from the source pointed to by a1 into the destination at a2, then advancing the destination pointer by 64 bytes each iteration.
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a2 (7 times in a row), then adds 64 to a2, then loops back while counting down d7, then returns.
- `initialize_entry_coordinates`: After calling two subroutines and checking a type field equal to 4, computes a position by doubling a word from the source entry, dividing by 64, and shifting left by 4, then stores that value plus scaled offsets from a configuration table into the destination entry at offsets 0 and 2.
- `validate_and_copy_entry_coordinates`: Saves registers d0 and d1 on the stack, calls another routine whose return value is masked with 7, and branches away if the result is nonzero.
- `lookup_tile_data_and_match_table`: Computes an index from two words at offsets 0 and 2 of the structure in a0 by shifting right 4, multiplying one by 32, adding the other, then doubling.
- `frag_cmpi_bcc_addi_bra`: Short code fragment that compares d6 with 131, then branches if the carry flag is clear, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movea_cmp_beq_cmpi_addq_bra`: Short code fragment that copies a fixed memory address to a6, then compares d6 with the memory at a6, then branches if the last result was zero, then compares the memory at a6 with 43690, then branches if the last result was zero, then adds 4 to a6, then jumps to another point in the code.
- `frag_lsr_sub_movea_cmpi_beq_cmp_addq_br`: Short code fragment that shifts d7 right by 1, then subtracts the memory at an offset from a6 from d7, then copies a fixed memory address to a6, then compares the memory at a6 with 43690, then branches if the last result was zero, then compares d7 with the memory at a6, then branches if the last result was zero, then adds 6 to a6, then jumps to another point in the code.
- `frag_cmpi_beq_move_moveq_or_rts`: Short code fragment that compares the memory at an offset from a6 with 2, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then loads 1 into d0, then merges d0 into d0, then returns.
- `copy_words_with_bitwise_operations`: Performs bitwise AND operations on bytes at offsets 53 and 69 relative to a4 using d0 as an index, toggles bits in the byte at a3 using d3, adds 1638 to words at negative offsets from a6, then conditionally copies 120 words between two memory regions spaced 4 bytes apart based on a global variable check.
- `select_and_copy_display_data`: Checks a global mode variable against values 2, 5, and 8 to select one of three data tables.
- `process_chip_memory_entries`: Checks that a global mode variable equals 2, then loads a base address for chip memory and reads three words from a local data table.
- `copy_chip_memory_by_game_mode`: Checks a global variable for values 5 or 11 and performs chip-to-chip memory block copies using a subroutine call.
- `frag_move_dbra_rts_3`: Short code fragment that copies 31 to d7, then copies the memory at a0 to d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_sprite_data_by_mode`: Checks that a global mode variable equals 8, then reads a control word and tests bit 0 to choose between two source data tables.
- `advance_game_state_machine`: Checks a global state variable against several thresholds, transitions it through states one to four based on a frame counter and modulo checks, calls a sprite-copy routine with parameters thirty-two and two hundred eighty, and sets a word at offset fourteen of a data structure to one hundred twenty-eight when the state reaches six or above.
- `advance_phase_and_copy_entries`: Checks that a global variable equals 11, then dispatches on a phase counter: if it is 0 and another global exceeds 124 it sets the phase to 1; if the phase is between 2 and 4 it calls another routine twice and adjusts the phase among values 2, 3, and 4; if the phase is 10 or more it sets the phase to 5; otherwise it increments the phase when its low two bits are zero.
- `rotate_and_blend_chip_bitmaps`: Checks that a global mode variable equals 5, then rotates a block of longs in chip memory downward by two positions over 15 iterations using a loop.
- `blend_longs_with_mask_table`: Loops 31 times, reading a mask long from a table at chip memory address 1C800, a selection long from a1, and a data long from a0.
- `initialize_blitter_and_wait`: Loads two custom chip base pointers from global variables, clears d0, sets d1 to a blitter control value, and calls a blitter setup routine.
- `dispatch_terrain_scroll_phase`: Reads a global phase variable and exits early if it equals 3, 4, 6, or 7; otherwise branches on a second global state variable being zero or one.
- `blit_terrain_rows_to_bitmaps`: Copies two 80-byte terrain records from a source table indexed by d0 into a destination buffer, then uses the Amiga blitter to transfer rows of bitmap data from chip memory into bitplane DMA memory.
- `setup_terrain_blit_planes`: First shifts five 16-bit words right by one bit each (propagating the carry from a constant) across four separate structures pointed to by a0 through a3, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then tests bit 14 of d7, then branches if the last result was not zero, then returns.
- `frag_jsr_or_adda_dbra_move_rts`: Short code fragment that calls the routine whose address is in a2, then calls the routine whose address is in a3, then merges d0 into the memory at a0, then merges d1 into the memory at a1, then adds d6 to a0, then adds d6 to a1, then loops back while counting down d7, then copies d7 to a fixed memory address, then returns.
- `rotate_left_scan_d0`: Adds a global value in a4 to d2, swaps the halves of d2, and tests the low word as a loop counter.
- `frag_subq_bne_swap_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `rotate_left_scan_d1`: Adds a global value in a5 to d3, swaps the halves of d3, and tests the low word as a loop counter.
- `frag_subq_bne_swap_rts_2`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `rotate_right_scan_d1`: Adds a global value in a5 to d3, swaps the halves of d3, and tests the low word as a loop counter.
- `frag_subq_bne_swap_rts_3`: Short code fragment that subtracts 1 from d3, then branches if the last result was not zero, then swaps the halves of d3, then returns.
- `rotate_right_scan_d0`: Adds a global value in a4 to d2, swaps the halves of d2, and tests the low word as a loop counter.
- `frag_subq_bne_swap_rts_4`: Short code fragment that subtracts 1 from d2, then branches if the last result was not zero, then swaps the halves of d2, then returns.
- `compute_ratio_from_two_values`: Adds a constant of 5000 to both d4 and d6, then compares them for equality.
- `initialize_scroll_on_game_mode`: Compares a global state variable against 3 and 6; if neither matches it returns immediately.
- `advance_terrain_scroll_rows`: If a global row counter is below 2, increments the word at offset 20 of the structure in a0.
- `advance_terrain_scroll_row`: Calls a setup routine, then subtracts 192 from a global vertical scroll variable and stores it back.
- `apply_camera_speed_keyframes`: Checks whether a global state variable equals 6 and exits otherwise.
- `apply_camera_scroll_transitions`: Calls a setup routine, reads a speed index from offset 10 of the structure in a0, looks up a value from a table indexed by that number doubled, and derives two deltas by shifting right by 2.
- `pulse_floppy_drive_select_lines`: Reads three parameters from the pointer in a0 (a pointer into a5, a long value into d5, and a word into d4), then sets bit 7 of CIAA_PRA at custom offset 256 and clears bit 3 to deselect the floppy drive.
- `frag_bsr_cmp_beq_subq_addi_bra`: Short code fragment that calls another routine, then compares d1 with d4, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then adds 5632 to d5, then jumps to another point in the code.
- `frag_move_cmp_beq_bsr_bra`: Short code fragment that copies a location in the code to d4, then compares d2 with d4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `toggle_hardware_register_bits`: Copies a4 to a5, reads a word from a local table and increments it, stores the result in a global variable, then shifts right by 1.
- `frag_move_bsr_bra`: Short code fragment that copies 3840 to the memory at an offset from a0, then calls another routine, then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_dbra_rts_4`: Short code fragment that copies 8192 to d0, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `decompress_sprite_data`: Sets up blitter registers via offsets in the structure pointed to by a0, then scans chip memory at address 51200 for 16-bit marker values of 17545 to locate sprite entries.
- `frag_beq_movea_cmp_bne_move`: Short code fragment that branches if the last result was zero, then copies a1 to a2, then compares d4 with the memory at a2 (advancing a2), then branches if the last result was not zero, then compares d4 with the memory at a2, then branches if the last result was zero, then copies an address to d7.
- `unpack_run_length_encoded_data`: Reads 16-bit markers from a table pointed to by a2, comparing each against an expected index in d2; on a match it advances through the table and decodes a run of up to 128 words using XOR with two mask values from offsets within the structure, writing the decoded results as bytes or words to a buffer at a5 depending on a remaining-count value in d5.
- `frag_bset_bra`: Short code fragment that sets bit d1 of an indexed entry from a2, then jumps to another point in the code.
- `pulse_hardware_register_with_delay`: Stores d4 into a global variable, shifts it right by one and subtracts a table value to compute a count; if the result is negative it sets bit 1 of the byte at offset 256 of a2, otherwise it clears that bit.
- `reset_state_and_pulse_hardware_register`: Writes 127 to the byte at offset 256 of a2, clears bit 3, sets bit 1, calls another routine, then enters a loop that clears bit 0 and sets bit 1 of the same byte while calling another routine each iteration.
- `copy_and_verify_chip_blocks`: Computes a block count by adding 6143 to d0, dividing by 6144, and subtracting 1; if non-negative it loops that many times, each iteration pulsing the CIA port at offset 256 of a2 via two subroutines, then copying 1536 longwords from a table pointed to by a3 into chip memory at 51200 while accumulating their sum in d1 and storing the total as a terminator longword.
- `frag_move_andi_btst_beq_bra`: Short code fragment that copies 255 to the memory at an offset from a2, then masks the memory at an offset from a2 with 127, then masks the memory at an offset from a2 with 247, then copies a location in the code to d0, then tests bit 0 of d0, then branches if the last result was zero, then masks the memory at an offset from a2 with 251, then jumps to another point in the code.
- `initialize_display_registers_and_check`: Sets bit 2 of the byte at offset 256 of a2, calls two subroutines, then writes several hardware register values through a0 including offsets 156, 36, 150, 158, and 32.
- `fill_bitmask_planes_with_xor_pattern`: Fills memory at a4 with the pattern a fixed address for 506 iterations, then applies bitwise XOR operations using masks 43690 and 21845 on a global word value and stores results back.
- `wait_for_bit_toggle`: Waits for bit 6 of a global variable to become zero, then waits for it to become one, and performs two empty loops before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `load_disk_side_data`: Masks d0 to 2 bits, uses it as an index into a table at chip address to select one of four entries, then calls another routine to look up the corresponding data.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies 246 to a fixed memory address, then copies 34 to a fixed memory address, then copies 85 to a fixed memory address, then copies 129 to a fixed memory address, then returns, then copies 33280 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_tst_bsr_rte`: Short code fragment that copies 8 to a fixed memory address, then tests a fixed memory address, then calls another routine, then returns from the exception.
- `dispatch_frame_update_subroutines`: Tests a global 16-bit flag; if nonzero, saves all registers, calls four subroutines that advance linked-list entries via pointer-and-index dispatch tables, then reads a 32-bit global value and adds it to another 32-bit global accumulator (likely a frame counter or timer), restores registers, and returns.
- `process_dma_command_stream`: Reads a 16-bit command word from a stream via a global pointer, advancing past it after a bounds check.
- `dispatch_command_stream_entries`: Reads the next 16-bit command word from a stream pointed to by a global pointer, advancing past it after bounds-checking against a global limit.
- `process_command_stream_entry`: Reads the next 16-bit word from a command stream via a global pointer, checks bounds against a global counter, and dispatches based on the value: zero triggers a call with argument one, positive values index into a lookup table at offset minus fifty to load parameters and branch onward, and negative values clear two globals and write nine hundred sixty to a fixed address.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 896 to a fixed memory address, then copies 7 to a fixed memory address, then returns.
- `processes_command_stream_entries`: Reads the next 16-bit command word from a stream pointed to by a global pointer, advancing the pointer past it.
- `load_dma_and_interrupt_vectors`: Masks d0 with 3, uses the result as an index into a table at a fixed address with stride 4, and writes the word at offset 18 to DMACON (a fixed address) and the word at offset 16 to INTENA (a fixed address), then returns.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
