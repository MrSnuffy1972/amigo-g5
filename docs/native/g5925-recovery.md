# Game 5925 (Arkanoid - Revenge of Doh (1990)(The Hit Squad)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05925). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 121 of 121 named (0 author symbols), 121 of 121 described (43 by rule, 50 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2092 of 2092 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4571 of 4571 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 370 |
| data | 6668 |
| padding | 642 |
| unused | 893440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf:bootblock | 1 | 62 | 3 |
| logged disk load from Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf boot-block load | 1 | 0 | 0 |
| logged disk load from Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf boot-block load | 1 | 4509 | 118 |

## Cases handled

- Arkanoid - Revenge of Doh (1990)(The Hit Squad)/Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf: the boot block reads 32256 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- Arkanoid - Revenge of Doh (1990)(The Hit Squad)/Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf: the boot block reads 360448 bytes from disk offset 43520 to an address (found statically); recovered as a unit
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target
- Arkanoid - Revenge of Doh (1990)(The Hit Squad)/Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf: 2 logged loads cover 0 bytes of the image
- Arkanoid - Revenge of Doh (1990)(The Hit Squad)/Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf: blocks 11-21 (bytes 5632-11264) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf:bootblock

- `load_and_display_disk_data`: Loads disk sectors into chip memory via repeated DoIO calls, sets up display registers for a graphics mode, copies palette data from a fixed address to hardware color registers, then loads more sectors and restores the original state.
- `frag_btst_beq_move`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### logged disk load from Arkanoid - Revenge of Doh (1990)(The Hit Squad).adf boot-block load

- `initialize_round_display_state`: Enables interrupts, sets a global variable to 5, zeroes a table of 16256 longwords starting at chip memory address a fixed address, then configures blitter fixed-block operations for a loop iterating over rows.
- `negate_pair_velocity_globals`: Loads a structure base address into a3, reads a word at offset 256 and exits early if it is 34 or greater or equals a global variable.
- `process_powerup_sequence`: Iterates through a table of power-up entries, triggering audio effects via setup_audio_channel_from_record and modifying global state variables based on the entry type.
- `read_signed_word_with_negation`: Reads a 16-bit word from a structure in a0 at offset 80 plus a global index and stores it into a global variable, negating the result if a signed value in d1 is negative.
- `clear_bitplane_display_memory`: Calls another routine with a source pointer and destination at address 78000, then loops over 100 rows of 40 pixels each, copying four words per pixel from the source row into a second buffer offset by 4000 bytes while zeroing the original four words in the source.
- `fill_tables_with_minus_one`: Loops 64 times, each iteration writing a word of all-ones to the first table, a longword of all-ones to the second table, and a longword of all-ones to the third table, advancing each pointer by its element size.
- `advance_position_with_countdown`: Counts a timer down and flips the sign of a step value when it expires, adding the step to two position values each cycle.
- `dispatch_input_code_event`: Masks an input code and branches on value ranges.
- `claim_first_free_slot`: Scans eight word-sized entries in a table for one whose value at offset 256 is negative; on the first match it computes a value from an input byte and registers d4/d5, writes several fields into the slot including calling compute_address_from_offset and call_routines_if_flags_clear, increments a global counter, and sets another global to 2.
- `frag_movea_bsr_suba_cmpa_bge_rts`: Short code fragment that copies 126 to a0, then calls another routine, then subtracts 2 from a0, then compares a0 with 96, then branches if the comparison was greater or equal, then returns.
- `copy_table_value_with_sign`: Computes an index from a global value shifted left by 4 plus a word at offset 896 of the structure in a0, reads a word from one table and another word from a second table using that index, then stores each into offsets 384 and 512 of the structure after negating them if their current sign is negative.
- `copy_table_value_to_slot`: Computes an index by shifting a global value left by 4 and adding a word at offset 896 of the structure in a0, then reads a word from one table at that index into offset 384 of the structure and a word from a second table at the same index into offset 512.
- `compute_indexed_word_value`: Saves registers, loads a global word at offset 39812, shifts it left by 4, and adds the global word at offset 39728 to form an index.
- `clamp_difference_with_threshold`: Compares d0 and d1; if they are equal it returns immediately.
- `play_sound_effect_by_type`: Dispatches on a global sound-type byte, loading different audio sample pointers and channel parameters into globals for each type (values 1, 2, 9, 10, 12), then calls setup_audio_channel_from_record to play the effect.
- `frag_move_rts_6`: Short code fragment that copies 7 to a fixed memory address, then copies 11 to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 16 to a fixed memory address, then copies 2080 to a fixed memory address, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 29 to a fixed memory address, then copies 215 to a fixed memory address, then copies 180 to a fixed memory address, then copies 29 to a fixed memory address, then clears a fixed memory address, then copies 180 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_bsr`: Short code fragment that calls another routine (2 times in a row).
- `run_counted_routine_loops`: Runs a first counted loop that calls another routine 23 times using a global counter, then a second loop of 63 calls, and if a separate mode variable equals 3 runs a third loop of calls before invoking a blit setup routine with d0 equal to 5.
- `frag_add_movea_adda_rts`: Short code fragment that adds d0 to d0, then copies an address to a5, then adds d0 to a5, then returns.
- `frag_move_rts_4`: Short code fragment that copies the memory at a5 to a fixed memory address, then copies the memory at an offset from a5 to a fixed memory address (7 times in a row), then returns.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to the memory at a5, then copies a fixed memory address to the memory at an offset from a5 (7 times in a row), then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 191 to d0, then copies the memory at a0 to d1, then copies the memory at a1 to the memory at a0 (advancing a0), then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movem_move_bsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies an address to d7, then calls another routine, then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `save_call_restore_position_state`: Pushes three global words onto the stack, computes a new value from d0 by shifting left 4 and subtracting 7 into one global, sets two other globals to fixed constants 194 and 24, calls configure_blitter_planes_from_index and two more subroutines, then pops the saved values back into those three globals and returns with d0 unchanged.
- `check_sprite_index_range`: Loads a word from a global variable into d1, calls another routine to compute a sprite table offset, then tests two bytes at offsets 0 and 1 of the structure in a6, branching past all further logic if either is zero.
- `check_sprite_collision_flags`: Reads two global words into d1 and d2, calls compute_sprite_table_offset to set a6, then tests bytes at a6 and a6+1; if the first byte is zero it XORs d1 with 8, masks to 4 bits, checks whether the second byte is nonzero and d1 is at least 3 before incrementing a6.
- `check_sprite_collision_alt_flags`: Reads two global words into d1 and d2, calls compute_sprite_table_offset to set a6, then tests bytes at a6 and a6+1; if the first byte is zero it XORs d1 with 8, masks to 4 bits, checks bytes at offsets 16 and 17 of a6, advancing a6 by 16 or 17 based on whether those bytes are nonzero and d1 is at least 3.
- `compute_sprite_table_offset`: Reads a word from a global variable, subtracts 8, shifts right by 4, and masks the low nibble into d6.
- `calculate_index_from_pointer`: Computes an offset from a base address stored in a6, derives two separate index values through nibble extraction and bit shifting, and stores the results in d1 and d2 before returning.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a0, then copies an address to a1, then jumps to another point in the code.
- `copy_block_rows_from_pointers`: Reads dimensions from a table: a word count plus 4 for columns, a row count, and an offset masked to 15 bits that adjusts three pointer registers a0, a1, and a4.
- `frag_move_movea_bsr_rts`: Short code fragment that copies 248 to a fixed memory address, then copies 121 to a fixed memory address, then copies 1 to a fixed memory address, then copies an address to a4, then calls frag_movem_moveq_move_beq_bsr_bra_2, then returns.
- `frag_move_movea_bsr_subq_rts`: Short code fragment that copies 248 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 1 to a fixed memory address, then copies an address to a4, then calls frag_movem_moveq_move_beq_bsr_bra_2, then subtracts 1 from a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `configure_blitter_for_sprite`: Looks up a source pointer from a table indexed by d0, sets blitter control and position registers for chip memory, calculates modulo values, and writes plane pointers spaced 8000 bytes apart.
- `configure_blitter_planes_from_index`: Reads an index from d0, uses it to look up two source pointers via helper calls and a third via another helper, then writes blitter control words, modulo values, and mask registers derived from the fetched data.
- `setup_blit_from_table_entry`: Uses an index in d0 to look up source and destination parameters from global tables, configures blitter control and position registers, and stores plane pointers into a record structure or writes a sentinel value if the entry is negative.
- `configure_blitter_fixed_block`: Writes fixed blitter control words, modulo values of 76 for B- and D-modulo, first-word mask of all ones, last-word mask of all ones, takes the destination pointer from a6 and source pointer from a5, and sets the size register to a fixed value derived from constant 400 shifted left by six plus two.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `return_register_d0`: Returns the current value held in register d0.
- `frag_move_bra`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_movem_moveq_move_beq_bsr_bra`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_font_glyph_pointer`: Subtracts 65 from a character code in d0, multiplies by 8 to compute an offset, adds a base address of 43712 plus any adjustment for offsets exceeding 160 (adding 2720), and stores the resulting pointer into a global variable.
- `frag_cmpi_bpl_beq_bne_addi_clr_rts`: Short code fragment that compares d0 with 48, then branches if the last result was not negative, then compares d0 with 32, then branches if the last result was zero, then compares d0 with 13, then branches if the last result was not zero, then adds 18 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_addi_bra`: Short code fragment that adds 43 to d0, then jumps to another point in the code.
- `reset_text_stream_state`: Calls another routine to enable interrupts and reset flags, then clears several counter globals to zero or sets them to fixed values of one, twelve, or two.
- `process_sequential_command_streams`: Decrements a global countdown; when it reaches zero, processes three sequential command streams by reading opcode bytes from pointer-tracked buffers.
- `enable_interrupts_and_reset_flags`: Sets two flag globals to one, clears two counters, then writes a value with the top bits set to the interrupt-enable register.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `setup_audio_channel_from_record`: Reads a channel index from the record pointed to by d7, computes a bit mask and register offset, then writes a long-word pointer and three word values into that audio channel's hardware registers.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `advance_multiplicative_seed`: Keeps a seed global, initialising it from the input when it is zero.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a fixed memory address, then copies 76 to a fixed memory address, then restores saved registers from the stack, then copies a fixed memory address to the stack, then returns.
- `read_bit_from_global_byte`: Reads a byte from a global address, branches away if it is zero, then rotates right through carry, inverts, and tests bit seven.
- `extract_low_nibble`: Returns the low four bits of a 16-bit register value.
- `setup_display_window_registers`: Writes a sequence of display window, data fetch and bitplane control values, sets the bitplane modulo values to zero, then calls a copper-list start routine and two more routines.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `build_four_segment_pointer_pairs`: Reads a base longword, writes its high and low words into four eight-byte records, increases the base by 8000 for each record, and returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `halt_in_infinite_loop`: Enters an unconditional infinite loop with no operations, so execution never returns from this point.
- `wait_and_reset_flag`: Waits until a counter global reaches two or more, then clears it and returns.
- `initialize_display_and_open_library`: Disables interrupts by writing 1920 to the interrupt-enable register and enables DMA channels by writing 15 to the DMA-control register, then stores three global pointers and calls a fragment-move routine.
- `install_copper_interrupt_handlers`: Disables DMA, writes a value to the copper pointer register and enables interrupts, then calls a routine to start the copper list.
- `frag_movem_bsr_addq_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then calls another routine (3 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_bra_2`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_rts_2`: Short code fragment that copies 128 to a fixed memory address, then returns.
- `configure_interrupt_dma`: When a pending mask is nonzero, it merges the mask into a shadow word and writes the mask in both set form and clear form to the DMA and interrupt registers, then clears the pending mask.
- `mask_interrupt_flags`: Writes a constant with the audio channel bits set, derives a four-bit field from it and clears matching bits in a shadow word, writing the field back when none were set.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_sub_ext_add_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies d1 to a fixed memory address, then subtracts d0 from d1, then sign-extends d1, then adds d1 to a fixed memory address, then returns.
- `toggle_global_top_bit`: Tests bit six of a CIA register; if clear it stores one into a global byte, otherwise zero.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 8000 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_movea_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 799 to d1, then copies a0 to a1, then copies 6 to d0, then copies 0 to the memory at a1 (advancing a1), then loops back while counting down d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d1, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `frag_move_add_cmpi_bcs_subi_subq_bra`: Short code fragment that copies 1 to d0, then adds the memory at a0 to d0, then copies d0 to the memory at a0, then compares d0 with 104, then branches if the carry flag is set, then subtracts 10 from d0, then copies d0 to the memory at a0, then subtracts 1 from a0, then jumps to another point in the code.
- `frag_add_move_cmpi_bcs_subi_subq_bra_rt`: Short code fragment that adds the memory at a0 to d0, then copies d0 to the memory at a0, then compares d0 with 104, then branches if the carry flag is set, then subtracts 10 from d0, then copies d0 to the memory at a0, then subtracts 1 from a0, then jumps to another point in the code, then copies 2 to a fixed memory address, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `check_global_byte_and_branch`: Calls a subroutine to read a value, compares it against 32 in two separate checks, and if both pass tests a global byte at an absolute address; if that byte is zero it writes the value 2 to another global word location.
- `copy_table_triple_into_record`: Reads a global index, multiplies it by 4 to offset into a table base, and copies three longwords from the table entry into fields of the record pointed to by a2, adding the first longword to the third before storing it.
- `compute_address_from_offset`: Takes an offset in a6 relative to a base address, decomposes it into row and column components using shifts and masks, scales each component, and sums them with a table base pointer loaded from a global variable to produce a final address in a0.
- `call_routines_if_flags_clear`: Saves a5, copies a6 into it, computes an index from d4 masked to 31, loads a base pointer from a global variable and adds a word-scaled offset from a table.
- `frag_movea_move_eori_rts`: Short code fragment that copies a3 to a1, then copies a2 to d1, then exclusive-ors 8 into d1, then copies d1 to a2, then returns.
- `call_blitter_setup_for_pointers`: Saves all data and address registers, then calls another routine three times (swapping a0 with a2 and then a1 around each call) to obtain three pointer values in a0, a2, and a1.
- `initialize_blitter_with_constants`: Sets blitter control registers using fixed constants for width and height, computes modulo values from those constants, writes source and destination plane pointers from a0 and a2 into the blitter, and branches to a loop that increments pointers by 8000.
- `configure_blitter_pointers_conditionally`: Calls a routine to compute an address from an offset, saves registers a0 and a5, then indexes into a table using a value in d4 masked to 31 to adjust a source pointer.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to the stack, then copies an address to a fixed memory address, then calls configure_blitter_planes_from_index, then copies the top of the stack to a fixed memory address, then returns.
- `frag_bsr_bra`: Short code fragment that calls frag_movea_move_rts (2 times in a row), then jumps to another point in the code.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_movem_moveq_move_beq_bsr_bra_2`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `draw_text_glyph_with_newline`: Maps a character code in d0 to a glyph pointer by subtracting 65 and scaling by 8, storing the result into a global pointer and setting a second pointer 2560 bytes further.
- `loop_blit_rows_with_subroutines`: Loops 95 times (counter initialized to 94 in d2), each iteration loading a base pointer from a global variable and adding offset 4160 for the source into a0, copying it to a1, calling a subroutine, then loading the same base pointer and adding offset 4200 into a2, setting d4 to 95, and calling three more subroutines in sequence before decrementing the loop counter.
- `setup_blit_row_pointers`: Writes fixed blitter control words with B- and D-modulo of 14, first-word mask of all ones, last-word mask of zero, then loops four times writing destination path from a2, source path from a1, and a size value computed from d4 shifted left by six plus fourteen.
- `configure_blit_from_pointer`: Writes fixed blitter masks, control and modulo values, a source pointer taken from a global and a fixed destination, then sets the size register to a fixed value.
- `frag_move_rts_3`: Short code fragment that copies 256 to a fixed memory address, then returns.
- `frag_move_bsr_movea_bra`: Short code fragment that copies 10 to d0, then calls another routine, then copies an address to a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies 33024 to a fixed memory address, then returns.
- `frag_move_bsr_subq_bne_rts`: Short code fragment that copies 15 to a fixed memory address, then calls another routine, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then returns.
- `xor_pixel_bit_into_planes`: Calls another routine twice in loops waiting for the returned low byte to be below 224 and then below 100, storing results into d6 and d7.
- `frag_move_movea_dbra_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 8000 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_dbra_rts_2`: Short code fragment that copies 8000 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `clear_four_plane_word_rows`: Clears one word in each of four plane regions spaced 8000 bytes apart starting from a fixed address.
- `copy_and_transform_data`: Copies 8192 long-words from one memory area to another, then processes eight blocks of sixteen words each by extracting bits with mask 2184, shifting, and combining to produce transformed values.
- `frag_movea_move_subi_addq_dbra_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 3811 to d0, then copies the memory at a0 (advancing a0) to d1, then subtracts 128 from d1, then copies d1 to the memory at a1 (advancing a1), then adds 1 to a0, then loops back while counting down d0, then returns.
- `decode_compressed_block_literal_run`: Reads packed data from a stream pointed to by a0, refilling a bit buffer when exhausted.
- `decode_bitstream_into_output_buffer`: Reads a compressed bitstream by calling a refill routine whenever the shift register is exhausted, then branches on decoded flag bits to choose between literal byte copies and back-reference copies.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_bra_rts`: Short code fragment that jumps to another point in the code, then returns.
