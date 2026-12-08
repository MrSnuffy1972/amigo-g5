# Game 5787 (Out Run (1988)(U.S. Gold)[cr QTX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05787). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915744 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 86 of 86 named (0 author symbols), 86 of 86 described (31 by rule, 49 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1981 of 1981 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3070 of 3070 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8582 |
| code | 19532 |
| data | 881454 |
| padding | 32 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Out Run (1988)(U.S. Gold)[cr QTX].adf:bootblock | 1 | 238 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2542 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 290 | 8 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 1830 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 11-118 (bytes 5632-60928) outside the filesystem hold data, not code (opcode density 0.029, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.94)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 165-175 (bytes 84480-90112) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.71)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 177-376 (bytes 90624-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 379-999 (bytes 194048-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.00)
- Out Run (1988)(U.S. Gold)[cr QTX]/Out Run (1988)(U.S. Gold)[cr QTX].adf: blocks 1001-1681 (bytes 512512-861184) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.60)
- 2 packed track region(s), 38912 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr QTX].adf:bootblock

- `jump_to_bootblock_entry`: Loads the address of a fixed memory location into a0, stores that value into an absolute long address at 128, then executes a trap instruction.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then copies 242 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `loads_boot_program_from_disk`: Calls two initialization subroutines, then invokes a disk loading routine twice with different parameters to unpack data into chip memory at a fixed address and at address 1024, calls another routine in between, and finally jumps to the loaded code at address 1024.
- `initialize_interrupt_and_blitter_vectors`: Sets the custom interrupt enable register to 16384, then populates seven exception vectors at addresses 100 through 124 with two routine addresses.
- `decode_and_unpack_bitplane_data`: Copies 16 color values from the source buffer into the hardware color registers (COLOR00), doubling each value.
- `frag_clr_adda_addq_cmp_bne_suba_dbra_br`: Short code fragment that clears d3, then adds 7960 to a1, then adds 1 to d4, then compares d4 with 4, then branches if the last result was not zero, then clears d4, then subtracts 31960 from a1, then loops back while counting down d5, then jumps to another point in the code.
- `frag_move_addq_cmp_beq_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 1 to d3, then compares d3 with 40, then branches if the last result was zero, then loops back while counting down d1, then jumps to another point in the code.
- `frag_clr_adda_addq_cmp_bne_suba_dbra_rt`: Short code fragment that clears d3, then adds 7960 to a1, then adds 1 to d4, then compares d4 with 4, then branches if the last result was not zero, then clears d4, then subtracts 31960 from a1, then loops back while counting down d5, then returns.
- `configure_bpl_consecutive_mode`: Tests bit 5 of the interrupt request register at custom offset 31; if set, it saves d0, writes consecutive addresses starting at a fixed address with a stride of 8000 into the four BPLxPTH registers (offsets 224 through 236), restores d0, and sets bit 5 in INTREQ to acknowledge the interrupt.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `unpack_bitplane_sector_data`: Enables interrupts and floppy DMA by writing to the custom chip registers, then loops over tracks calling routines to reset the disk drive and configure audio.
- `reset_disk_drive_and_seek`: Writes 255 to the port addressed by a5, calls a delay routine, then clears bits 7 and 3 of that port with delays between each.
- `toggle_disk_motor_with_delay`: Sets bit 2 of a byte at a5, then loads the low byte of d0 into d2 as a loop counter.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_audio_chip_registers`: Calls another routine, then writes a sequence of immediate values into hardware registers via offsets from a4: offset 36 to 16384, offset 156 to 2, offset 158 twice (to 32512 then 38144), offset 126 to 17545, stores a6 into offset 32, and writes offset 36 twice with 39936.
- `toggle_disk_motor_single_pass`: After five no-op padding instructions, clears bits 1 and 0 of a byte at a5, calls another routine, sets bit 0 of that byte, then calls another routine once more before returning.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of the memory at a5, then calls another routine, then sets bit 7 of the memory at a5, then calls another routine, then clears bit 3 of the memory at a5, then calls another routine, then sets bit 3 of the memory at a5, then returns.
- `nop_padding`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_dbra_rts`: Short code fragment that copies 14336 to d7, then loops back while counting down d7, then returns.
- `frag_move_rts`: Short code fragment that copies 127 to a fixed memory address, then copies an address to a fixed memory address, then copies 16384 to a fixed memory address, then copies 17545 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 46336 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `apply_bitplane_scroll_masks`: Reads a word from a global variable and shifts it right by 4 to get a count.
- `copy_block_and_color_registers`: Copies 7999 longwords from one global pointer to another in a loop.
- `apply_bitmask_to_color_planes`: Calls a setup routine, then applies a 16-bit mask word read from a source table at a fixed address to a 3D array of 20-word planes (24 rows by 8 columns) stored in chip RAM via a pointer at a fixed address, clearing bits with AND where the mask bit is zero and setting bits with OR where it is one.
- `find_max_color_component_sum`: Loops 16 times over 16-bit entries in a table at a fixed address, summing the three nibble fields of each word (low nibble, middle nibble, high nibble).
- `blit_masked_bitplane_tiles`: Decodes a run-length-encoded tile source pointed to by a6, applying a rotation amount held in d2 via ror/rol on each 16-bit word.
- `unpack_bitfield_tiles_to_vram`: Decodes D1 rows of 4-bit packed tile data from an ASCII digit string pointed to by A0 into a display buffer at a global address indexed by D0, writing each row as eight 16-bit words spaced 152 bytes apart.
- `execute_tile_command_stream`: Reads command bytes sequentially from a stream pointed to by a0 in a loop until a zero terminator is found.
- `blit_bitmapped_tiles_to_bitplane`: Reads 16-bit tile descriptors from a table indexed by d1, extracts two bit patterns per word via variable rotation controlled by d0, and writes them into a planar bitmap through a pointer loaded from a global address.
- `initialize_display_and_scroll`: Clears two global bytes, copies 7999 longwords from a source table to a buffer at a fixed address while zeroing the source, then executes tile command streams from ROM into display memory via temporary pointer swaps.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d0, then multiplies d0 by 8 (unsigned), then adds d0 to a6, then returns.
- `rotate_bitplane_blocks`: Computes the difference between a global scroll value and a stored previous value, then circularly rotates blocks of 20 words across four bitplanes (stride 7648 bytes) by that amount in the forward or reverse direction depending on the sign.
- `copy_road_tile_block`: Calls another routine, subtracts a word value at offset 2 of the structure in a6 from a global counter stored at one address, then adjusts it by a second global value so it does not go negative.
- `frag_lea_mulu_bmi_suba_move_swap_jmp_rt`: Short code fragment that loads the address of a fixed memory address into a4, then multiplies d0 by 14 (unsigned), then branches if the last result was negative, then subtracts d0 from a4, then copies d3 to d0, then swaps the halves of d3, then copies d4 to d7, then swaps the halves of d4, then jumps to the address in a4, then returns.
- `fill_four_plane_bitplane_strip`: Extracts the low 16 bits of d3 and d4 and their high 16-bit halves via swap, then writes those four word values into four separate bitplanes at offsets zero, eight thousand, sixteen thousand, and twenty-three thousand nine hundred ninety-eight bytes from a1.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `render_sprite_to_bitplanes`: Reads a sprite descriptor from a global structure (source pointer, x/y coordinates, width, height), computes screen positions using fixed-point multiplication with an 8-bit fractional shift, and writes the scaled or shifted pixel data into four interleaved bitplanes at offsets spaced 7998 words apart.
- `update_sprite_visibility_and_apply_masks`: Iterates through sprite records, checking collision flags and calculating visibility based on depth and position.
- `set_bit_patterns_from_table`: Loops over 16 entries, reading a word offset and a bit index from a descriptor table at a fixed address.
- `iterate_tiles_with_bitmapped_blit`: Loops a number of times stored as a byte in a global variable at offset 21724, calling a tile-blitting subroutine each iteration.
- `write_display_data_to_chip_memory`: Computes a destination pointer into chip memory from a global base address using two input registers as row and column indices, then loops reading groups of four words from a source table at a fixed address.
- `reverse_bit_order_in_buffer`: Loops 255 times reading successive bytes from a global buffer at a fixed address.
- `decode_run_length_bitmap_data`: First copies 16 words from a source pointer into a global table at a fixed address, doubling each value.
- `copy_tile_data_to_display_memory`: Copies word data from a source table at a fixed address into chip memory via a global pointer, reading every fourth byte in an interleaved pattern across four passes of 3800 words each.
- `process_sprite_table_entries`: Iterates over a null-terminated table of sprite indices, marking active sprites in a 79-entry array by setting their state to 2.
- `decode_and_expand_color_tables`: Loops 15 times, calling a subroutine with mask values from a source table pointed to by a3 and writing results into three output buffers via pointers in a0, a1, and a2.
- `frag_moveq_clr_lsr_bcc_move_addq_dbra_r`: Short code fragment that loads 3 into d1, then clears the memory at a1, then shifts d0 right by 1, then branches if the carry flag is clear, then copies 65535 to the memory at a1, then adds 2 to a1, then loops back while counting down d1, then returns.
- `process_conditional_swaps`: Performs a series of checks on the high bit of d7 to conditionally swap the upper and lower bytes of d2 and d3 and perform bitwise OR operations with d6.
- `clear_memory_block_to_zero`: Loads a pointer to a global variable, adds an offset of 31948 bytes, then clears registers d1 through d7 and a1 to zero.
- `fill_display_blocks_with_pattern`: Reads a word from a global variable, subtracts one, and exits early if the result is 199 or greater.
- `fill_blocks_with_repeated_word`: Reads two consecutive words from the pointer in a2, combines them into a longword via swap and load, then replicates that value across d3 through d7.
- `initialize_coppper_and_dma_registers`: Writes two values to global variables, then sets up the Custom coprocessor by storing multiple handler addresses into COP jump table slots at offsets 100 through 124 of chip memory.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `handle_keyboard_interrupt_event`: Clears the CIA interrupt request register, reads the serial data register, sets bit 6 of the CIA control register, then clears the serial data register.
- `handle_bitplane_and_interrupt_requests`: Reads the interrupt request register; if bit 5 is set, loads four bitplane pointer registers from a global base and calls three sub-routines, then decrements a countdown variable and updates multi-byte counters with carry propagation across five bytes.
- `frag_lea_moveq_move_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 7 into d1, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then copies d0 to the memory at a1 (advancing a1), then copies d0 to the memory at a2 (advancing a2), then loops back while counting down d1, then returns.
- `update_sprite_dma_and_scroll`: Sets bit 1 of CIAA_PRA, writes a value to INTENA, then adds a byte from a data table to two scroll counters at offsets 164 and 166 of the structure in a3.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_dma_position`: Computes a vertical position for a sprite by combining fields at offsets 15, 16, 27, 20, 24 and 26 of the structure in a0 through table lookups and multiplications, then writes the result as a word to offset 6 of the sprite data area in Chip RAM (base a fixed address plus byte at offset 38).
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advances_stream_position_with_wrap`: Reads a byte from offset 1 of the structure in a0, adds 2 to it, compares against the byte at offset 6; if they differ it stores the new value back and branches into shared code, otherwise it reads bytes from offsets 7 and 4, sums them, indexes into a table via a3 to compute an address, stores a byte from that address into offset 1 of the structure, and branches into shared code.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `processes_sound_command_stream`: Decrements a counter byte at offset 17 of the structure in a0 and when it reaches zero masks the flags byte with 80, reads a command byte from a data area indexed by a word at offset 2, compares it against a threshold in d2, and branches through a series of range checks to store values into offsets 13, 18, or 26 of the structure or to jump through a lookup table for negative command bytes.
- `dispatches_command_byte_stream`: Reads two bytes from the buffer in a1 into offsets 168 and 169 of the structure in a3, increments a word at offset 6464, then processes a command byte: if it is negative it jumps through a table to another handler, otherwise it stores the byte at offset 20 of the structure in a0 and tests bits 3 and 7 of that structure to decide whether to increment or decrement the byte at offset 20.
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
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `update_audio_dma_channels_2`: Increments a global frame counter and, when it reaches 6, resets it to zero, enables DMA via DMACON, then conditionally sets the length registers of four audio channels (AUD0LCH through AUD3LCH) to 1 when corresponding flags in a table are set.
- `dispatch_input_command`: Reads a command code from offset 2 of the structure in a6 and dispatches on it: codes 1 and 2 call another routine then add or subtract a nibble from a clamped counter at a4 (range 113 to 856) storing the result at offset 6 of a5; code 0 stores a byte from offset 3 into a5+8; code 14 toggles bit 1 of CIAA_PRA; code 15 writes a nibble to an SMC operand.
- `update_audio_dma_channels`: Sets up four audio DMA channels by calling a sprite-copy routine for each, then writes DMACON to enable DMA. Checks per-channel flags and sets trigger bits in hardware registers, advances a 16-byte offset within a data block, and wraps the block index when the offset reaches 1024.
- `copies_sprite_entry_and_sets_dma`: Copies a longword from a table indexed by register d1 into the structure in a6, then when the high nibble of the byte at offset 2 is nonzero, loads several fields from a second table into the structure and into a companion structure in a5, writes a DMA control word to hardware address a fixed address, calls another routine to finalize audio state, and ORs a value from offset 22 into a global variable.
