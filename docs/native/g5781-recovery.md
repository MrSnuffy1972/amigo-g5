# Game 5781 (Out Run (1988)(U.S. Gold)[cr Defjam - CCS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05781). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (916400 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 100 of 100 named (0 author symbols), 100 of 100 described (27 by rule, 28 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2845 of 2845 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3366 of 3366 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8070 |
| code | 19682 |
| data | 887624 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load | 1 | 123 | 5 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load | 1 | 227 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2658 | 61 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 304 | 10 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: the boot block reads 1024 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 2369 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 196 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (63 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: 2 logged loads cover 2048 bytes of the image
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: 24 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 6-118 (bytes 3072-60928) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.67)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 143-155 (bytes 73216-79872) outside the filesystem hold data, not code (opcode density 0.017, entropy 4.36)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 159-159 (bytes 81408-81920) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.50)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 165-175 (bytes 84480-90112) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.71)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 177-376 (bytes 90624-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 379-1681 (bytes 194048-861184) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.89)
- 2 packed track region(s), 38912 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf:bootblock

- `load_chip_via_disk_then_jump`: Sets up an Exec disk I/O request with command 2, loads one track of 1024 longwords from a sector at chip memory address a fixed address (length 2048 bytes), then calls the loaded code at that address.

### logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_addi_rts`: Short code fragment that copies d0 to the memory at a2 (advancing a2), then copies an address to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then adds 256 to d0, then returns.
- `initialize_display_and_sprites`: Calls a helper to build a command list, then allocates chip memory via three library calls and stores the resulting pointers into linked structures.
- `frag_andi_movea_moveq_rts`: Short code fragment that masks the memory at an offset from a7 with 20142, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `call_library_pair_twice`: Calls two library functions at fixed offsets from a base, alternating between them twice.

### logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then copies 242 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `load_boot_code_and_jump`: Calls a delay routine twice, loads a pointer to an embedded data block and reads one sector from disk into it with retry parameters of 1 track and 1 attempt, then repeats the read for 39 tracks and 3 attempts into chip RAM at address 1024.
- `initialize_interrupt_and_blitter_vectors`: Populates a table of six function pointers with two specific routine addresses and configures the custom chip interrupt enable and DMA control registers.
- `load_colors_and_bitmaps`: Reads 16 color entries from the data in a0, doubles each value, and writes them to the custom chip color registers starting at offset 0.
- `set_bpl_concurrent_mode`: Tests bit 5 of the custom chip interrupt request register; if set, it saves d0 on the stack, writes consecutive display pointers at 77f00 with increments of 8000 decimal into the four BPLxPTH registers to configure concurrent mode, restores d0, and sets bit 5 in the interrupt request register to trigger a re-trigger.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `read_disk_with_retry_loop`: Calls a disk initialization routine followed by a delay routine, then enters a retry loop that calls a track-read routine up to a count in d2.
- `frag_andi_bset_bra`: Short code fragment that masks a fixed memory address with 252, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bsr_subq_dbra_rts`: Short code fragment that sets bit 2 of a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from d7, then calls another routine, then loops back while counting down d7, then returns.
- `read_disk_track_data`: Saves registers, disables interrupts via the interrupt request register, sets up DMA and disk registers pointing at address 58000, then polls the interrupt request register for bit 1.
- `interleave_bits_into_output_buffer`: Masks d0 with 25, shifts left by one, then masks with alternating bit patterns (a fixed address and a fixed address) to interleave bits, storing the result through a pointer in a0.
- `frag_bclr_ori_nop_andi_bra`: Short code fragment that clears bit 7 of a fixed memory address, then merges 120 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 119, then jumps to another point in the code.
- `frag_ori_nop_andi_bsr`: Short code fragment that merges 248 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 247, then calls another routine.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 4000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bset_bclr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 127 to a fixed memory address, then copies an address to a fixed memory address, then copies 16384 to a fixed memory address, then copies 17545 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 46336 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_sprite_tiles_with_clipping`: Iterates over a list of 10-byte sprite descriptors, computing per-row tile indices and writing masked word pairs into four screen planes offset by 8000 words each across multiple rows.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_movea_move_jsr_jmp`: Short code fragment that pauses for one no-operation step, then copies a fixed memory address to a6, then copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_dbra_bra`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `blit_shifted_bitplane_rows`: Reads four words from a source table at a global pointer, rotates them right by a bit offset derived from the low nibble of d0, computes an inverted mask as the bitwise NOT of their OR, then loops writing each original word and its masked-and-ORed result into four planar destinations spaced 8000 bytes apart.
- `copy_bitplane_data_to_screen`: Reads a destination pointer and a word count from a global variable, clears the pointer, then loops copying 16-bit words from a source table into four chip memory planes spaced 8000 bytes apart (offsets 0, 8000, 16000, 24000), advancing the destination by 40 bytes per iteration.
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
- `fill_four_plane_word_buffer`: Unrolls a loop that writes four 16-bit words per iteration into a planar bitmap buffer pointed to by a1, with each plane separated by an offset of 8000 bytes.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `render_sprite_to_planar_bitmap`: Reads a sprite descriptor from a global table, computes source row offsets using fixed-point multiplication, and writes scaled pixel data into a four-plane bitmap buffer with 8000-byte plane separation.
- `process_sprite_collision_visibility`: Iterates backward through a per-frame sprite list, computing each sprite's visibility by comparing its depth against a distance table at address a fixed address, then calls a masked bitplane tile blit routine to render visible sprites with rotation applied.
- `set_bit_patterns_from_table`: Loops over 16 entries, reading a word offset and a bit index from a descriptor table at a fixed address.
- `iterate_tiles_with_bitmapped_blit`: Loops a number of times stored as a byte in a global variable, calling a tile-blitting subroutine each iteration.
- `write_display_data_to_chip_memory`: Computes a destination pointer into chip memory from a global base address using two input registers as row and column indices, then loops reading groups of four words from a source table at a fixed address.
- `reverse_bit_order_in_buffer`: Loops 256 times reading successive bytes from a global buffer at a fixed address.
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
- `update_sprite_positions_and_dma`: Sets bit 1 of CIAA_PRA, writes interrupt-enable mask 780 to INTENA, advances a global byte counter at offset 164 of the structure in a3 with carry detection, toggles entries in a display buffer between zero and 128 based on a direction flag at offset 170, then loops four times calling a sprite-position update routine.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_dma_position`: Computes a vertical position for a sprite entry at offset 9 of a structure in a fixed address by scaling fields from the object in A0, then updates horizontal and vertical coordinates stored at offsets 6 and 8 of that entry based on movement deltas, direction flags, and lookup-table values.
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_byte_field_with_wrap`: Reads a byte at offset 1 of the structure in a0, adds two, and compares it to the byte at offset 6.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_and_fetch_next_opcode`: Decrements a countdown byte at offset 17 of the object in a0 and returns if it is not yet zero.
- `dispatch_command_byte_stream`: Copies two bytes from the input pointer into offsets 168 and 169 of the structure in a3, then increments a word at offset 6464.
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
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `update_audio_channels_in_loop`: Saves all registers, increments a global phase counter, and when it reaches six resets it and calls the input handler for four channel structures at successive chip-memory addresses.
- `process_input_command_dispatch`: Reads the low nibble of a command byte at offset 2 of the structure in a6 and branches on values zero, one, two, twelve, fourteen, or fifteen.
- `update_audio_dma_channels`: Sets up four audio DMA channels by calling a sprite-copy routine for each, then writes DMACON to enable DMA. Checks per-channel flags and sets trigger bits in hardware registers, advances a 16-byte offset within a data block, and wraps the block index when the offset reaches 1024.
- `copies_sprite_entry_and_sets_dma`: Copies a longword from a table indexed by a register into the structure in a6, and when the high nibble of the byte at offset 3 is nonzero, loads several fields from a table entry into the structure and into a second structure in a5.
- `frag_bchg_ori_bclr_move`: Short code fragment that flips bit d0 of the memory at a3, then merges 64 into d0, then merges 0 into d1, then merges 6 into d0, then clears bit d0 of the memory at a2, then copies the memory at a4 (advancing a4) to the memory at a0 (advancing a0), then merges 146 into d6.
- `frag_ori_bclr_move`: Short code fragment that merges 166 into d0, then merges 64 into d0, then merges 0 into d2, then merges 6 into d0, then clears bit d0 of the memory at a2, then copies the memory at a4 (advancing a4) to the memory at a0 (advancing a0), then merges 146 into d6.
