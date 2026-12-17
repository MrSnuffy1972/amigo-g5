# Game 5783 (Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05783). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915744 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 73 of 73 named (0 author symbols), 73 of 73 described (13 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1977 of 1977 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2977 of 2977 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9917 |
| code | 19112 |
| data | 793267 |
| padding | 264 |
| unused | 93184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf boot-block load | 1 | 130 | 6 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2542 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 290 | 8 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: custom-format (non-DOS) disk, 1576 non-empty blocks: matched against track-loaded segments
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: the boot block reads 2048 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1826 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: 2 logged loads cover 3072 bytes of the image
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 8-118 (bytes 4096-60928) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.75)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.94)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 165-175 (bytes 84480-90112) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.71)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 177-376 (bytes 90624-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 379-946 (bytes 194048-484864) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.11)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 957-968 (bytes 489984-496128) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.46)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 979-990 (bytes 501248-507392) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.38)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1001-1012 (bytes 512512-518656) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.99)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1023-1034 (bytes 523776-529920) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.04)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1045-1056 (bytes 535040-541184) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.32)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1067-1078 (bytes 546304-552448) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.79)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1089-1100 (bytes 557568-563712) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.37)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1111-1122 (bytes 568832-574976) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.11)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1133-1144 (bytes 580096-586240) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.67)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1155-1166 (bytes 591360-597504) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.07)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1177-1188 (bytes 602624-608768) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.93)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1199-1210 (bytes 613888-620032) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.17)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1221-1232 (bytes 625152-631296) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.94)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1243-1254 (bytes 636416-642560) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.42)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1265-1276 (bytes 647680-653824) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.83)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1287-1298 (bytes 658944-665088) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.35)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf: blocks 1309-1441 (bytes 670208-738304) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.07)
- 3 packed track region(s), 156672 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf:bootblock

- `load_and_decompress_boot_data`: Issues two disk read commands via DoIO to load compressed data into chip memory at offset an address, then calls a routine at address an address to decompress it.

### logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS][t +4 Defjam].adf boot-block load

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_addi_rts`: Short code fragment that copies d0 to the memory at a2 (advancing a2), then copies an address to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then adds 256 to d0, then returns.
- `initialize_display_and_load_sprites`: Calls a helper to allocate chip memory via three library calls, stores the resulting pointers into linked structures, then loops over sprite data from a table using a repeat count in d7.
- `frag_andi_movea_moveq_rts`: Short code fragment that masks the memory at an offset from a7 with 20142, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `call_library_pair_twice`: Calls two library functions at fixed offsets from a base, alternating between them twice.
- `frag_lsl_cmp_bls_moveq_lea_move_jmp`: Short code fragment that shifts d0 left by 2, then compares d0 with 255, then branches if the comparison was lower or same (unsigned), then loads 255 into d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `apply_bitplane_scroll_masks`: Reads a word count from a global variable and shifts it right by 4 to get the number of iterations.
- `copy_block_and_color_registers`: Copies 7999 longwords from one global pointer to another in a loop.
- `apply_bitmask_to_color_planes`: Calls a setup routine, then applies 16-bit mask words read forward from a source table at a fixed address to a 3D array of 20-word color planes (24 rows by 8 columns) stored in chip RAM via a pointer at a fixed address, clearing bits with AND where the mask bit is zero and setting bits with OR where it is one.
- `find_max_color_component_sum`: Loops 16 times over 16-bit entries in a table at a fixed address, summing the three nibble fields of each word (low nibble, middle nibble, high nibble).
- `blit_masked_bitplane_tiles`: Decodes run-length-encoded tile data pointed to by a6, applying a rotation amount held in d2 via ror/rol on each 16-bit word.
- `unpack_bitfield_tiles_to_vram`: Decodes D1 rows of 4-bit packed tile data from an ASCII digit string pointed to by A0 into a display buffer at a global address indexed by D0, writing each row as eight 16-bit words spaced 152 bytes apart.
- `execute_tile_command_stream`: Reads command bytes sequentially from a stream pointed to by a0 in a loop until a zero terminator is found.
- `blit_bitmapped_tiles_to_bitplane`: Reads 16-bit tile descriptors from a table indexed by d1, extracts two bit patterns per word via variable rotation controlled by d0, and writes them into a planar bitmap through a pointer loaded from a global address.
- `initialize_display_and_scroll_planes`: Clears two global bytes, copies 7999 longwords from a source table to a buffer at address 68500 while zeroing the source, then executes tile command streams from ROM into display memory via temporary pointer swaps; finally runs a nested loop that ORs rotated word data from the buffer into a destination across four interleaved planes with offsets 0, 7998, 15998, and 23998.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d0, then multiplies d0 by 8 (unsigned), then adds d0 to a6, then returns.
- `rotate_bitplane_blocks`: Computes the difference between a global scroll value and a stored previous value, then circularly rotates blocks of 20 words across four bitplanes (stride 7648 bytes) by that amount in the forward or reverse direction depending on the sign.
- `copy_road_tile_block`: Calls another routine, subtracts the word at offset 2 of the structure in a6 from a global counter stored at one address, then adjusts it by a second global value so it does not go negative.
- `frag_lea_mulu_bmi_suba_move_swap_jmp_rt`: Short code fragment that loads the address of a fixed memory address into a4, then multiplies d0 by 14 (unsigned), then branches if the last result was negative, then subtracts d0 from a4, then copies d3 to d0, then swaps the halves of d3, then copies d4 to d7, then swaps the halves of d4, then jumps to the address in a4, then returns.
- `fill_interleaved_word_pattern`: Repeatedly writes four 16-bit values derived from registers d3 and d4 (low words and high words via swap) into a buffer pointed to by a1, at offsets spaced 8000 bytes apart, for 21 iterations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `render_sprite_strip_to_bitplane`: Reads a sprite descriptor from a global structure (source bitmap pointer, dimensions, scroll offsets, palette flag) and renders it into a four-chipplanar interleaved bitmap buffer.
- `update_sprite_visibility_and_render`: Iterates backward through a sprite table starting near the top of screen memory, clearing visibility flags and computing vertical positions from per-sprite velocity data.
- `set_bit_patterns_from_table`: Loops over 16 entries, reading a word offset and a bit index from a descriptor table at a fixed address.
- `iterate_tiles_with_bitmapped_blit`: Loops a number of times stored as a byte in a global variable, calling a tile-blitting subroutine each iteration.
- `write_display_data_to_chip_memory`: Computes a destination pointer into chip memory from a global base address using two input registers as row and column indices, then loops reading groups of four words from a source table at a fixed address.
- `reverse_bit_order_in_buffer`: Loops 255 times reading successive bytes from a global buffer at a fixed address.
- `decode_run_length_bitmap_data`: First copies 16 words from a source pointer into a global table at a fixed address, doubling each value.
- `copy_tile_data_to_display_memory`: Copies word data from a source table at a fixed address into chip memory via a global pointer, reading every fourth byte in an interleaved pattern across four passes of 3800 words each.
- `process_sprite_table_entries`: Iterates over a null-terminated table of sprite indices at address a fixed address, marking active sprites (state 1) as state 2 in two arrays of 5-word entries (22 entries at a fixed address and 9 at a fixed address).
- `decode_and_expand_color_tables`: Loops 15 times, calling a subroutine with mask values from a source table pointed to by a3 and writing results into three output buffers via pointers in a0, a1, and a2.
- `frag_moveq_clr_lsr_bcc_move_addq_dbra_r`: Short code fragment that loads 3 into d1, then clears the memory at a1, then shifts d0 right by 1, then branches if the carry flag is clear, then copies 65535 to the memory at a1, then adds 2 to a1, then loops back while counting down d1, then returns.
- `process_conditional_swaps`: Performs a series of checks on the high bit of d7 to conditionally swap the upper and lower bytes of d2 and d3 and perform bitwise OR operations with d6.
- `clear_memory_block_to_zero`: Loads a pointer to a global variable, adds an offset of 31948 bytes, then clears registers d1 through d7 and a1 to zero.
- `fill_display_blocks_with_pattern`: Reads a word from a global variable, subtracts one, and exits early if the result is 199 or greater.
- `fill_blocks_with_repeated_word`: Reads two consecutive words from the pointer in a2, combines them into a longword via swap and load, then replicates that value across d3 through d7.
- `initialize_copper_and_dma_registers`: Stores two values into global variables at offsets 63480 and 63484, then populates a series of COP jump table slots in chip memory starting at offset 100 through 124 with handler addresses (mostly a default handler, plus two distinct routines and one data address).
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `handle_keyboard_interrupt_event`: Clears the CIA interrupt request register, reads the serial data register, sets bit 6 of the CIA control register, then clears the serial data register.
- `handle_bitplane_and_interrupt_requests`: Reads the interrupt request register; if bit 5 is set, loads four bitplane pointer registers from a global base (spaced by decimal 32768), zeroes that base, calls three sub-routines, then decrements a countdown variable and updates multi-byte counters with carry propagation across five bytes.
- `frag_lea_moveq_move_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 7 into d1, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then copies d0 to the memory at a1 (advancing a1), then copies d0 to the memory at a2 (advancing a2), then loops back while counting down d1, then returns.
- `update_sprite_positions_and_effects`: Sets bit 1 of CIAA_PRA, writes INTENA, then adds a byte from a table to a counter at offset 164 of a structure in a3; on carry it toggles entries in a global array between zero and 128 while updating a count at offset 167, calls another routine four times for sprite DMA positions, and conditionally calls the command-stream processor four more times.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_dma_position`: Computes a sprite's horizontal position by combining fields at offsets 15, 16, 27, 20, and 24 of the structure in a0 through table lookups and multiplications, then writes the result as a byte to offset 9 and a word to offset 6 of a hardware sprite entry in chip memory (base a fixed address plus an index from offset 38).
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_stream_pointer_and_branch`: Reads a byte from offset 1 of the structure in a0, adds two to it, and compares with the byte at offset 6; if equal it reads another byte from offset 7, adds it to a word at offset 4, uses the sum as an index into a table addressed through a3 to advance the stream pointer stored at offset 1, then branches into shared command-processing code.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_process_command_stream`: Decrements a byte counter at offset 17 of the structure in a0; when it reaches zero, masks the flags byte with 50, reads a command byte from a stream pointed to by a word at offset 2 of the structure, and processes it through range comparisons that store values into offsets 13, 18, or 26 of the structure or branch into shared command-processing code.
- `store_command_bytes_and_dispatch`: Stores two bytes from the stream in a1 into offsets 168 and 169 of the structure in a3, increments a word at offset 6464, sets byte 25 of the structure in a0 to one, then branches into shared command-processing code that tests bits of the structure and may jump through a table.
- `reset_stream_position_state`: When a flag at offset 36 of the structure addressed by A0 is clear, it resets a counter field, sets a state byte to two and stores a value into a global.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `decrement_counter_and_write_dma`: Multiplies a value from a register by ten, then, when a counter byte at offset 37 of the structure addressed by A0 is nonzero, decrements that counter.
- `initialize_sprite_entry_records`: Calls another routine first, then saves registers and loops 14 times clearing words at offsets 0, 40, 80, and 120 within each of several records.
- `write_table_data`: Calculates an offset based on a register, then writes a byte and several words from a table into a global memory area.
- `frag_movem_not_andi_add_addi_lea_move_r`: Short code fragment that saves registers on the stack, then inverts d0, then masks d0 with 255, then adds d0 to d0, then adds 180 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_andi_lsl_addi_lea_move_rts`: Short code fragment that saves registers on the stack, then masks d0 with 255, then shifts d0 left by 2, then adds 124 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_move_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then jumps to another point in the code, then returns.
- `initialize_audio_and_track_pointers`: Stores a base address into a global variable, then scans 128 bytes from that structure looking for the first byte greater than a running maximum.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `process_four_audio_channel_commands`: Increments a global counter and when it reaches six resets it and calls another routine; otherwise checks four structures at fixed addresses for a nonzero byte at offset 3, and for each active one sets a5 to a corresponding output address and calls the command dispatch routine.
- `dispatch_input_command_codes`: Reads a command nibble from offset 2 of the structure in a6 and dispatches on it: codes 1 and 2 call another routine then add or subtract a nibble from a clamped counter at a4 (range 113 to 856) storing the result at offset 6 of a5; code 0 stores a byte from offset 3 into a5+8; code 14 toggles bit 1 of CIAA_PRA; code 15 writes a nibble to an SMC operand.
- `update_audio_dma_channels`: Sets up four audio DMA channels by calling a sprite-copy routine for each, then writes DMACON to enable DMA. Checks per-channel flags and sets trigger bits in hardware registers, advances a 16-byte offset within a data block, and wraps the block index when the offset reaches 1024.
- `copies_sprite_entry_and_sets_dma`: Copies a longword from a table indexed by a register into the structure in a6, and when the high nibble of the byte at offset 3 is nonzero, loads several fields from a table entry into the structure and into a second structure in a5.
