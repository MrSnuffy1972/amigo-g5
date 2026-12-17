# Game 5790 (Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05790). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915744 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 86 of 86 named (0 author symbols), 86 of 86 described (19 by rule, 23 by the local model) |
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
| Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf:bootblock | 1 | 238 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2542 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 290 | 8 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 1830 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 11-118 (bytes 5632-60928) outside the filesystem hold data, not code (opcode density 0.029, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.94)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 165-175 (bytes 84480-90112) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.71)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 177-376 (bytes 90624-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 379-999 (bytes 194048-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.00)
- Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy]/Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf: blocks 1001-1681 (bytes 512512-861184) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.60)
- 2 packed track region(s), 38912 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr QTX][h Trilogy].adf:bootblock

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then copies 242 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `boot_load_and_jump_to_code`: Calls an initialization routine, then another setup routine, then uses a copy routine to transfer data from a local table into chip memory at address 1024.
- `initialize_interrupt_and_blitter_vectors`: Populates a table of six function pointers with two specific routine addresses and configures the custom chip interrupt enable and DMA control registers.
- `decode_bitplane_and_color_data`: Copies 16 color values from the source buffer at a0 into the hardware color registers starting at COLOR00, doubling each value.
- `frag_clr_adda_addq_cmp_bne_suba_dbra_br`: Short code fragment that clears d3, then adds 7960 to a1, then adds 1 to d4, then compares d4 with 4, then branches if the last result was not zero, then clears d4, then subtracts 31960 from a1, then loops back while counting down d5, then jumps to another point in the code.
- `frag_move_addq_cmp_beq_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 1 to d3, then compares d3 with 40, then branches if the last result was zero, then loops back while counting down d1, then jumps to another point in the code.
- `frag_clr_adda_addq_cmp_bne_suba_dbra_rt`: Short code fragment that clears d3, then adds 7960 to a1, then adds 1 to d4, then compares d4 with 4, then branches if the last result was not zero, then clears d4, then subtracts 31960 from a1, then loops back while counting down d5, then returns.
- `set_bpl_concurrent_bitpaths`: Tests bit 5 of the INTREQ register; if set, it preserves d0 on the stack, writes four consecutive bitplane pointer high-word registers (BPL1PTH through BPL4PTH) with addresses spaced 8000 bytes apart starting at 77F00, restores d0, and acknowledges the interrupt by writing 32 to INTREQ.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `unpack_bitplane_sector_data`: Enables interrupts and floppy DMA by writing to the custom chip registers, then loops over tracks calling routines to reset the disk drive and configure audio.
- `reset_and_step_disk_motor`: Writes 255 to the disk control byte at a5, then toggles bits 7, 3, and 1 with delay calls between each toggle.
- `toggle_disk_motor_with_delay`: Sets bit 2 of a byte at a5, then loads the low byte of d0 into d2 as a loop counter.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_audio_chip_registers`: Calls another routine, then writes a sequence of 16-bit values to offsets within the structure in a4 (at offsets 32, 36, 126, 156, and 158) configuring audio channels.
- `pulse_disk_step_direction_line`: After five nop instructions for timing, clears bit 1 and bit 0 of the disk control byte at a5, calls a delay routine, sets bit 0 to pulse the direction line, then calls another delay routine before returning.
- `frag_bset_bsr_bclr_rts`: Short code fragment that sets bit 3 of the memory at a5, then calls another routine, then sets bit 7 of the memory at a5, then calls another routine, then clears bit 3 of the memory at a5, then calls another routine, then sets bit 3 of the memory at a5, then returns.
- `nop_padding`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_dbra_rts`: Short code fragment that copies 14336 to d7, then loops back while counting down d7, then returns.
- `frag_move_rts`: Short code fragment that copies 127 to a fixed memory address, then copies an address to a fixed memory address, then copies 16384 to a fixed memory address, then copies 17545 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 46336 to a fixed memory address, then returns.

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
- `fill_interleaved_word_planes`: Takes two 32-bit values from d3 and d4, splits each into high and low 16-bit halves, then writes all four words repeatedly into a buffer pointed to by a1 at four interleaved offsets spaced 8000 bytes apart (0, 8000, 16000, 24000), advancing the pointer by two bytes each repetition for twenty repetitions total.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `render_sprite_strip_to_bitmaps`: Reads a sprite descriptor (source address, dimensions, shift amount) from a global structure, computes vertical offsets via fixed-point multiplication, and writes four interleaved 16-bit-wide bitmap planes at stride 8000 bytes per plane.
- `update_sprite_visibility_and_apply_masks`: Iterates through a list of sprite structures, checking visibility flags and collision data against a lookup table indexed by a scaled value.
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
- `update_animation_and_sprite_state`: Sets bit 1 of CIAA_PRA, writes decimal 1920 to INTENA, then adds a byte from a constant table to a counter at offset 164 of a global structure in a3.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_position_and_animation`: Computes a vertical screen position for a sprite by combining base coordinates with scaled velocity values, writes it to chip memory at offset 9, then updates horizontal position using a signed lookup table and applies animation frame cycling with direction toggling via bit-flip operations on the structure's flag byte.
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_state_if_byte_matches`: Reads a byte from offset 1 of the structure in a0, adds two to it, and compares the result with the byte at offset 6.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_and_process_command`: Decrements a byte at offset 17 of the structure in a0 and returns if it is not zero.
- `store_command_bytes_and_dispatch`: Stores two bytes from the stream in a1 into offsets 168 and 169 of the structure in a3, increments a word at offset 6464 of that structure, sets byte 25 of the state block in a0 to one, then branches into a shared handler.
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
- `process_four_audio_channels`: Saves all registers, increments a global word counter and checks it against six.
- `dispatch_input_command_codes`: Reads a command nibble from offset 2 of the structure in a6 and dispatches on it.
- `update_audio_dma_channels`: Sets up four audio DMA channels by calling a sprite-copy routine for each, then writes DMACON to enable DMA. Checks per-channel flags and sets trigger bits in hardware registers, advances a 16-byte offset within a data block, and wraps the block index when the offset reaches 1024.
- `copies_sprite_entry_and_sets_dma`: Copies a longword from a table indexed by a register into the structure in a6, and when the high nibble of the byte at offset 3 is nonzero, loads several fields from a table entry into the structure and into a second structure in a5.
