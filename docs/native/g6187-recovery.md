# Game 6187 (e.t.'s rugby league (1992)(audiogenic)[cr tic]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06187). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 36 of 36 named (0 author symbols), 36 of 36 described (3 by rule, 28 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 34 of 34 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 10240 bytes, 15 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1555 of 1561 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8154 |
| code | 6266 |
| data | 825252 |
| padding | 8 |
| unused | 61440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf:bootblock | 1 | 35 | 1 |
| logged disk load from E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf boot-block load | 1 | 107 | 2 |
| logged disk load from E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf boot-block load | 1 | 435 | 18 |
| E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf bytes 245248-255488 (code never loaded by a reference run) | 1 | 984 | 15 |

## Cases handled

- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: custom-format (non-DOS) disk, 1636 non-empty blocks: matched against track-loaded segments
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: the boot block reads 4096 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: the boot block reads 9216 bytes from disk offset 236032 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: bytes 245248-255488 look like code no run loaded: recovered position-independently (load address unknown)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: 3 logged loads cover 23552 bytes of the image
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 2-460 (bytes 1024-236032) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.19)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 500-913 (bytes 256000-467968) outside the filesystem hold data, not code (opcode density 0.032, entropy 4.54)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 926-1093 (bytes 474112-560128) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.00)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1111-1211 (bytes 568832-620544) outside the filesystem hold data, not code (opcode density 0.050, entropy 5.68)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1214-1219 (bytes 621568-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.03)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1221-1226 (bytes 625152-628224) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.45)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1229-1234 (bytes 629248-632320) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.47)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1237-1242 (bytes 633344-636416) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.79)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1245-1250 (bytes 637440-640512) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.75)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1253-1258 (bytes 641536-644608) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.51)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1261-1266 (bytes 645632-648704) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.29)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1269-1274 (bytes 649728-652800) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.71)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1277-1282 (bytes 653824-656896) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.71)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1285-1290 (bytes 657920-660992) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.63)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1293-1299 (bytes 662016-665600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.49)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1301-1311 (bytes 666112-671744) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.66)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1313-1457 (bytes 672256-746496) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.02)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1688-1706 (bytes 864256-873984) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.76)
- e.t.'s rugby league (1992)(audiogenic)[cr tic]/E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf: blocks 1708-1759 (bytes 874496-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.42)
- 2 packed track region(s), 79872 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf:bootblock

- `initialize_boot_block`: Sets up an I/O request in a1 with command 2 and chip memory parameters, calls DoIO to perform disk access, then jumps to the loaded code at address a fixed address.

### logged disk load from E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf boot-block load

- `decompress_bit_stream_byte`: Pops a longword from the stack pointed to by a0, stores its low byte into a global word via a5, sets the condition code register to 16, and rotates the longword right through extended to prepare the next bit.
- `count_set_bits_in_word`: Loops d1 times, shifting d0 right by one bit each iteration and calling another routine when d0 becomes zero to refill it, accumulating a count of set bits into d2 via rotate-left through carry on each iteration.

### logged disk load from E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf boot-block load

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `handle_disk_interrupt`: Saves registers d0-d4 and a0-a4, reads bytes from two CIA hardware addresses at a fixed address and a fixed address, inverts and rotates the result by one bit, then writes it to the custom chip disk-related registers at a fixed address and a fixed address.
- `frag_ori_moveq_sub_bne_andi_rts`: Short code fragment that merges 64 into a fixed memory address, then loads 32 into d0, then subtracts 1 from d0, then branches if the last result was not zero, then masks a fixed memory address with 191, then returns.
- `handle_vbi_interrupt`: Clears the interrupt request for vertical blank, increments a frame counter, and at 120 frames copies a copper list from memory to chip RAM by updating the cop1low register.
- `initialize_game_environment`: Clears global flags, initializes system vectors, and loads data from chip RAM into work RAM using a decompression routine.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 7 into d0, then clears the memory at a2 (advancing a2), then clears the memory at a1 (advancing a1), then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32 to a fixed memory address, then returns.
- `copy_word_arrays`: Copies 16 word-sized values from a source array at a fixed address into a destination array at a fixed address, and simultaneously copies 16 words from another source at a fixed address into a second destination at a fixed address, using a loop that decrements d7 from 15 to 0 while advancing all four pointers by one word each iteration.
- `refresh_animation_frame`: Increments a global frame counter modulo 16; every 16th tick, optionally clears a 256-byte buffer or calls another routine, then copies sprite animation data from four interleaved tables into a player structure array of 118 entries spaced 40 bytes apart.
- `copy_struct_data_from_table`: Calls another routine, then loops 119 times over four structures spaced 40 bytes apart starting at a global address, copying 16 longwords from offset 160 of each structure to the front of that structure and advancing by 160 bytes per iteration.
- `unpack_sprite_words_to_bytes`: Loops through a null-terminated list of signed indices, using each index multiplied by 64 to look up fourteen 32-bit words from a table and unpacking them into interleaved byte values at a destination buffer starting at offset a fixed address.
- `frag_move_rts_bra`: Short code fragment that copies a0 to a fixed memory address, then returns, then jumps to another point in the code.
- `initialize_graphics_hardware`: Calls a supervisor routine, disables DMA and interrupts, sets chip memory configuration bytes, then calls a blitter or copy routine with a source address and length.
- `setup_copper_list_entry`: Writes a series of words to memory starting at address in a0, including values from register d7 and its swapped half, followed by a final 32-bit value.
- `build_copper_list_with_palette`: Constructs a copper list in memory pointed to by a0, starting with a wait-for-vpos instruction and a copper-end marker.
- `setup_copper_list_entry_2`: Writes a series of words to memory starting at address in a0, including values from register d7 and its swapped half, followed by a final 32-bit value.
- `build_simple_copper_list`: Writes a copper list to memory at a0 beginning with a loop of 16 iterations that stores incrementing timing values starting at 384 decimal paired with zero words.
- `wait_forever_loop`: Contains an unconditional infinite loop that jumps back to itself without performing any other operation or calling any routine.

### E.T.'s Rugby League (1992)(Audiogenic)[cr TIC].Adf bytes 245248-255488 (code never loaded by a reference run)

- `initialize_display_parameters`: Clears several global words, stores pointer constants into a series of global longword slots, writes an address to offset 20 of a work-base structure, and calls multiple initialization subroutines.
- `initialize_render_states`: Writes the constant 130 to a global variable and then stores values 3, 2, and 0 into an adjacent global, calling a rendering function after each write.
- `handle_game_state_rendering`: Checks a global state variable for values 1 and 2, testing bit 2 of a flags word each time.
- `process_character_data_entries`: Tests a global word and if nonzero loads a pointer and calls a subroutine with d0 set to 28.
- `decrement_counter_and_render`: Decrements a global variable by 1, calls a rendering subroutine, sets that same global variable to 255, then calls another rendering subroutine before returning.
- `calculate_display_parameters`: Clears several global words and stores a value from a global incremented by 1 into one of them.
- `copy_table_bytes_to_globals`: Reads a global index, doubles it, and uses the result as an offset into two source tables at fixed addresses.
- `copy_table_data_to_globals`: Computes an offset into a table at an absolute address using a global variable shifted left by 3 and added to itself shifted left by 2.
- `frag_move_rts`: Short code fragment that copies 87 to a fixed memory address (6 times in a row), then returns.
- `manage_frame_sequence_state`: Tests several global flags in sequence; when a specific flag is set it clears frame indices, calls a memory-clearing subroutine, and resets state variables.
- `clear_memory_block`: Clears a block of memory by writing zero bytes in a loop that repeats 14000 times starting from a fixed chip-RAM address.
- `unpack_frame_and_update_state`: Reads a global index, multiplies it by 164 to compute an offset into a packed data buffer at a fixed address, then calls an unpacking subroutine 34 times in a loop.
- `update_display_colors_and_registers`: Copies values between global variables, then conditionally sets a global to 255 and calls two subroutines based on flag tests.
- `pack_coordinates`: Combines scaled X and Y coordinates from the structure in a1 with a byte value at offset 15 and a lookup index derived from a longword at offset 24 into a packed 32-bit word, then stores it at the memory location pointed to by a0.
- `unpack_coordinates`: Extracts scaled X and Y coordinates, a byte value, and a lookup index from a packed 32-bit word read through a0, writes them back into offsets 18, 20, and 15 of the structure in a1, then selects one of ten constant values based on the index and stores it at offset 24.
