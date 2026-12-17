# Game 5785 (Out Run (1988)(U.S. Gold)[cr FLT - NS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05785). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915744 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 71 of 71 named (0 author symbols), 71 of 71 described (12 by rule, 41 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1977 of 1977 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3012 of 3012 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9060 |
| code | 19466 |
| data | 886162 |
| padding | 32 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Out Run (1988)(U.S. Gold)[cr FLT - NS].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr FLT - NS].adf boot-block load | 1 | 165 | 4 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr FLT - NS].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2542 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 290 | 8 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: the boot block reads 1024 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1826 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: 2 logged loads cover 2048 bytes of the image
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 6-118 (bytes 3072-60928) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.67)
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.94)
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 165-175 (bytes 84480-90112) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.71)
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 177-376 (bytes 90624-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr FLT - NS]/Out Run (1988)(U.S. Gold)[cr FLT - NS].adf: blocks 379-1681 (bytes 194048-861184) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.87)
- 2 packed track region(s), 38912 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr FLT - NS].adf:bootblock

- `load_chip_programs_and_jump`: Calls the DoIO dispatch routine twice to load two chip memory programs, each time setting up an IO request structure in a1 with command 2, length 1024 bytes, a destination address, and a source address.

### logged disk load from Out Run (1988)(U.S. Gold)[cr FLT - NS].adf boot-block load

- `frag_lea_jsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then copies d3 to d0, then calls another routine, then returns.
- `emit_chip_move_commands`: Loops while d0 is less than d1, calling a helper routine each iteration and writing three 16-bit values (constants 65496 and 386 plus the current value of d2) followed by a 16-bit value of 2 into the buffer pointed to by a0.
- `frag_move_addi_rts`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then adds 1 to d0, then copies 1 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then returns.
- `build_sprite_word_entries`: Loops 19 times, each iteration adding d7 to a byte at a1 and clamping it between 37 and 254 (setting it to 40 if above 253 or to 255 if below 37).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `apply_bitplane_scroll_masks`: Reads a word from a global variable and shifts it right by 4 to get a count.
- `copy_block_and_color_registers`: Copies 7999 longwords from one global pointer to another in a loop.
- `apply_bitmasks_to_color_planes`: Calls a setup routine, then applies two 16-bit mask words read from separate source tables to a 3D array of 20-word bit planes (24 rows by 8 columns) stored in chip RAM via a pointer at a fixed address, clearing bits with AND where the mask bit is zero and setting bits with OR where it is one.
- `find_max_color_component_sum`: Loops 16 times over 16-bit entries in a table at a fixed address, summing the three nibble fields of each word (low nibble, middle nibble, high nibble).
- `blit_masked_bitplane_tiles`: Decodes run-length-encoded tile data pointed to by a6, applying a rotation amount held in d2 via ror/rol on each 16-bit word.
- `unpack_bitfield_tiles_to_vram`: Decodes D1 rows of 4-bit packed tile data from an ASCII digit string pointed to by A0 into a display buffer at a global address indexed by D0, writing each row as eight 16-bit words spaced 152 bytes apart.
- `execute_tile_command_stream`: Reads command bytes sequentially from a stream pointed to by a0 in a loop until a zero terminator is found.
- `blit_bitmapped_tiles_to_bitplane`: Reads 16-bit tile descriptors from a table indexed by d1, extracts two bit patterns per word via variable rotation controlled by d0, and writes them into a planar bitmap through a pointer loaded from a global address.
- `initialize_display_and_scroll_planes`: Clears two global bytes, copies 7999 longwords from a source table to a buffer at address 68500 while zeroing the source, then executes tile command streams from ROM into display memory via temporary pointer swaps.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d0, then multiplies d0 by 8 (unsigned), then adds d0 to a6, then returns.
- `rotate_bitplane_blocks`: Computes the difference between a global scroll value and a stored previous value, then circularly rotates blocks of 20 words across four bitplanes (stride 7648 bytes) by that amount in the forward or reverse direction depending on the sign.
- `copy_road_tile_block`: Calls another routine, subtracts a word value at offset 2 of the structure in a6 from a global counter stored at one address, then adjusts it by a second global value so it does not go negative.
- `frag_lea_mulu_bmi_suba_move_swap_jmp_rt`: Short code fragment that loads the address of a fixed memory address into a4, then multiplies d0 by 14 (unsigned), then branches if the last result was negative, then subtracts d0 from a4, then copies d3 to d0, then swaps the halves of d3, then copies d4 to d7, then swaps the halves of d4, then jumps to the address in a4, then returns.
- `fill_four_plane_sprite_columns`: Takes two 32-bit values from d3 and d4, splits each into high and low 16-bit halves, and writes all four words as a single sprite row at four planes spaced 8000 bytes apart in the bitmap buffer pointed to by a1.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `render_sprite_list_to_bitplane`: Iterates over a linked list of sprite descriptors starting at a global pointer, computing each sprite's screen position via fixed-point multiplication of its depth and coordinates, then reads four 16-bit words from one of two pixel data tables (selected by bit 5 of the sprite type byte) and writes them as a four-plane chunky sprite row into the bitplane memory at offsets spaced 8000 bytes apart.
- `update_sprite_visibility`: Iterates through a sprite list, calculating visibility based on vertical position and flags, updating a global counter of active sprites.
- `set_bit_patterns_from_table`: Loops over 16 entries, reading a word offset and a bit index from a descriptor table at a fixed address.
- `iterate_tiles_with_bitmapped_blit`: Loops a number of times stored as a byte in a global variable at offset 21724, calling a tile-blitting subroutine each iteration.
- `write_display_data_to_chip_memory`: Computes a destination pointer into chip memory from a global base address using two input registers as row and column indices, then loops reading groups of four words from a source table at a fixed address.
- `reverse_bit_order_in_buffer`: Loops 255 times reading successive bytes from a global buffer at a fixed address.
- `decode_run_length_bitmap_data`: First copies 16 words from a source pointer into a global table at a fixed address, doubling each value.
- `copy_tile_data_to_display_memory`: Copies word data from a source table at a fixed address into chip memory via a global pointer, reading every fourth byte in an interleaved pattern across four passes of 3800 words each.
- `process_sprite_table_entries`: Marks active sprites (state 1) as state 2 across two sprite arrays, then iterates over a null-terminated table of sprite indices to mark additional entries.
- `decode_and_expand_color_tables`: Loops 15 times, calling a subroutine with mask values from a source table pointed to by a3 and writing results into three output buffers via pointers in a0, a1, and a2.
- `frag_moveq_clr_lsr_bcc_move_addq_dbra_r`: Short code fragment that loads 3 into d1, then clears the memory at a1, then shifts d0 right by 1, then branches if the carry flag is clear, then copies 65535 to the memory at a1, then adds 2 to a1, then loops back while counting down d1, then returns.
- `process_conditional_swaps`: Performs a series of checks on the high bit of d7 to conditionally swap the upper and lower bytes of d2 and d3 and perform bitwise OR operations with d6.
- `clear_memory_block_to_zero`: Loads a pointer to a global variable, adds an offset of 31948 bytes, then clears registers d1 through d7 and a1 to zero.
- `fill_display_blocks_with_pattern`: Reads a word from a global variable, subtracts one, and exits early if the result is 199 or greater.
- `fill_blocks_with_repeated_word`: Reads two consecutive words from the pointer in a2, combines them into a longword via swap and load, then replicates that value across d3 through d7.
- `initialize_copper_and_dma_registers`: Writes two values to global variables at offsets 53560 and 53564, then stores multiple handler addresses into COP jump table slots at offsets 100 through 124 of chip memory.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `handle_keyboard_interrupt_event`: Clears the CIA interrupt request register, reads the serial data register, sets bit 6 of the CIA control register, then clears the serial data register.
- `handle_bitplane_and_interrupt_requests`: Reads the interrupt request register; if bit 5 is set, loads four bitplane pointer registers from a global base address with offsets of 0, 32768, 65536, and 98304 bytes, resets that base to zero, calls three sub-routines, then decrements a countdown variable and updates multi-byte counters with carry propagation across five byte-sized fields.
- `frag_lea_moveq_move_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 7 into d1, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then copies d0 to the memory at a1 (advancing a1), then copies d0 to the memory at a2 (advancing a2), then loops back while counting down d1, then returns.
- `update_lights_and_sprite_positions`: Sets bit 1 of CIAA_PRA, writes 1920 to INTENA, then adds a constant byte to a global counter at offset 164; on carry it toggles entries in a table at address 33B0 (setting or clearing bytes to 128 or 0) and adjusts a counter at offset 167.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_position_and_animation`: Computes a sprite's vertical position by combining fields at offsets 15, 16, 28, 20, 24, 26, and 27 of the structure in a0 through table lookups and multiplications, then writes the result as a byte to offset 9 and a word to offset 6 of a hardware sprite entry addressed via a base at a fixed address plus an index from offset 38.
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_sprite_field_with_wraparound`: Reads a byte from offset 1 of the structure in a0, adds 2, and compares it to the byte at offset 6; if they are equal it reads a byte from offset 7 and a word from offset 4, sums them, uses that sum as an index into a table addressed through a3 to compute a new pointer, then stores the byte from offset 7 back into offset 1 of the structure before branching into a shared command-processing block.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_and_dispatch_command`: Decrements a byte counter at offset 17 of the structure in a0; when it reaches zero, masks flags with 80, reads a command byte from a data stream pointed to by a3 plus an offset stored at word 2 of the structure, and dispatches on its value: values below d2 branch away, negative values use a jump table, and other values update fields such as offsets 13, 18, or 26 based on ranges relative to constants 224 and 32.
- `process_command_stream_entry`: Copies two bytes from the input pointer into offsets 168 and 169 of a global structure, increments a word at offset 6464, sets byte 25 of the state structure to one, then enters a shared command-processing block that reads opcodes, dispatches on negative values via a jump table, and updates fields such as offsets 18, 20, and 36.
- `reset_stream_position_state`: When a flag at offset 36 of the structure addressed by A0 is clear, it resets a counter field, sets a state byte to two and stores a value into a global.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `decrement_counter_and_write_dma`: Multiplies a value from a register by ten, then, when a counter byte at offset 37 of the structure addressed by A0 is nonzero, decrements that counter.
- `initialize_sprite_entry_records`: Calls another routine first, then saves registers and loops 14 times clearing words at offsets 0, 40, 80, and 120 within each of several records.
- `write_table_data`: Calculates an offset based on a register, then writes a byte and several words from a table into a global memory area.
- `frag_movem_not_andi_add_addi_lea_move_r`: Short code fragment that saves registers on the stack, then inverts d0, then masks d0 with 255, then adds d0 to d0, then adds 180 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_andi_lsl_addi_lea_move_rts`: Short code fragment that saves registers on the stack, then masks d0 with 255, then shifts d0 left by 2, then adds 124 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_move_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then jumps to another point in the code, then returns.
- `initialize_audio_and_track_pointers`: Stores a base address into a global variable, then scans 128 bytes from offset 470 of that structure looking for the first byte greater than a running maximum.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `update_audio_dma_channels_2`: Increments a global frame counter and compares it to 6; when equal, calls an input dispatch routine four times and then sets up four audio DMA channels by calling a sprite-copy subroutine for each active channel (checking the flag at offset 3 of each of four descriptor structures), writing to AUD0LCH through AUD3LCH.
- `dispatch_input_command_codes`: Reads a four-bit command code from offset 2 of the structure in a6 and dispatches on it: codes 1 and 2 call another routine then add or subtract a nibble from a clamped counter at a4 (range 113 to 856) storing the result at offset 6 of a5; code 0 stores a byte from offset 3 into a5+8; code 14 toggles bit 1 of CIAA_PRA; code 15 writes a nibble to an SMC operand.
- `update_audio_dma_channels`: Sets up four audio DMA channels by calling a sprite-copy routine for each, then writes DMACON to enable DMA. Checks per-channel flags and sets trigger bits in hardware registers, advances a 16-byte offset within a data block, and wraps the block index when the offset reaches 1024.
- `copies_sprite_entry_and_sets_dma`: Copies a longword from a table indexed by a register into the structure in a6, and when the high nibble of the byte at offset 3 is nonzero, loads several fields from a table entry into the structure and into a second structure in a5.
