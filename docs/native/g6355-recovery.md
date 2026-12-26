# Game 6355 (nevermind (1989)(psyclapse)[cr vsn]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06355). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922096 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 28 raw-word lines |
| Functions named and described | pass, 180 of 180 named (0 author symbols), 180 of 180 described (80 by rule, 97 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1120 of 1120 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 45568 bytes, 44 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3509 of 3535 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17145 |
| code | 17332 |
| data | 866103 |
| padding | 12 |
| unused | 21504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Nevermind (1989)(Psyclapse)[cr VSN].adf:bootblock | 1 | 6 | 1 |
| logged disk load from Nevermind (1989)(Psyclapse)[cr VSN].adf boot-block load | 1 | 167 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2423 | 133 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 2560-3584 (code never loaded by a reference run) | 1 | 121 | 14 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 6656-7168 (code never loaded by a reference run) | 1 | 88 | 2 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 10752-11776 (code never loaded by a reference run) | 1 | 229 | 18 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 623104-628736 (code never loaded by a reference run) | 1 | 0 | 0 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 629248-633856 (code never loaded by a reference run) | 1 | 111 | 1 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 634368-648704 (code never loaded by a reference run) | 1 | 31 | 1 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 649728-667648 (code never loaded by a reference run) | 1 | 359 | 8 |

## Cases handled

- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: custom-format (non-DOS) disk, 1716 non-empty blocks: matched against track-loaded segments
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: the boot block reads 5632 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 1120 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 2560-3584 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 6656-7168 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 10752-11776 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 623104-628736 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 629248-633856 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 634368-648704 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 649728-667648 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement+displacement
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: 9 logged loads cover 51200 bytes of the image
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: 18 track-loaded blocks found in recovered runtime segments and classified through them
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: blocks 25-1213 (bytes 12800-621568) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.31)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: blocks 1339-1339 (bytes 685568-686080) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.99)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: blocks 1341-1748 (bytes 686592-895488) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.66)
- 4 never-loaded region(s), 25088 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Nevermind (1989)(Psyclapse)[cr VSN].adf:bootblock

- `frag_movea_move_jsr_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 5632 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Nevermind (1989)(Psyclapse)[cr VSN].adf boot-block load

- `frag_moveq_andi_subq_lsr_beq_roxl_dbra`: Short code fragment that loads 0 into d5, then masks d6 with 255, then subtracts 1 from d6, then shifts d7 right by 1, then branches if the last result was zero, then rotates d5 left through the extend flag by 1, then loops back while counting down d6, then tests d5, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d7, then copies d7 to a fixed memory address, then copies 16 to the condition codes, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_full_game_initialization`: Calls a subroutine 120 times in a loop, then calls a sequence of about twenty subroutines interspersed with storing constants (zero, two) to global variables.
- `run_main_frame_loop`: Clears a global word, checks a global byte against 96, and branches accordingly.
- `run_main_initialization_loop`: Initializes fields at offsets 12, 26, 10, 14, and 16 of a global structure, sets a global counter to 100, clears another global word, then enters a loop calling seven subroutines repeatedly until a comparison flag reaches 3.
- `clear_bitmask_from_table`: Reads a 16-bit global variable, extracts bits 1 through 4, computes an index from it, and looks up a 32-bit bitmask from a table.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine (8 times in a row), then returns.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 32 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then returns.
- `run_frame_update_sequence`: Clears a global word at offset 5764, then calls ten subroutines in sequence to perform various updates including table processing, pointer management, and timer decrements.
- `copy_sprite_data_blocks`: Copies four blocks of 160 longwords each from a source structure (advancing by 8000 bytes per block) into two destination buffers: one receives words from offset 0 and the other from offset 7320 of each source block.
- `initialize_two_data_blocks`: Calls another routine, then loads a global pointer into a1, sets d2 to 1044 and d3 to zero, loads a fixed chip-memory address into a0, and calls another routine.
- `decrement_timer_entries`: Loops over six entries spaced 60 bytes apart in a table, decrementing a counter at offset 16 of each entry.
- `frag_eori_move_lea_movea_rts`: Short code fragment that exclusive-ors 4 into a fixed memory address, then copies a location in the code to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then copies a0 to a fixed memory address, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.l) and then falls through into the code that follows, with no return of its own.
- `advance_frame_and_reload_pointer`: Increments a global frame counter by 4; when it reaches 60 or more, decrements a repeat counter and resets the frame counter to zero if that counter also reaches zero.
- `store_pointers_with_stride`: Reads a global pointer value and stores it as two words (high then low halfword) at four consecutive 8-byte-spaced locations starting at a fixed address, incrementing the source value by 8000 each iteration.
- `frag_lea_move_bsr_tst_beq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 62040 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_bsr_tst_beq_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies an address to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_display_and_clear_flag`: Stores the value 1028 at offset 8 of a structure pointed to by a global pointer, then checks a byte at offset 5.
- `frag_lea_move_bsr_tst_beq_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 65160 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies an address to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `copy_compressed_data_to_buffer`: Calls another routine with fixed parameters, then checks a global word; if nonzero it calls the retry routine and loops back.
- `frag_lea_move_bsr_tst_beq_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 12284 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1.
- `decompress_run_length_data`: Reads a control byte from the source in a0: if zero it processes 16-bit words, if one it processes bytes.
- `initialize_display_and_interrupts`: Calls a helper routine, then configures the custom chips by writing DMACON to enable DMA channels, sets BPLCON0 and BPLCON2 for the display mode, installs a vertical blank interrupt handler address into a global variable, acknowledges pending interrupts via INTREQR/INTREQ, enables specific interrupts through INTENA, and programs DIWSTRT, DIWSTOP, DDFSTRT, and DDFSTOP for window position and disk read timing.
- `handle_vertical_blank_interrupt`: Saves all registers, reads and acknowledges the interrupt request register from custom chip memory at offset 30.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_move_moveq_clr_rts`: Short code fragment that copies 8 to the memory at an offset from a6, then loads 0 into d0, then copies a fixed memory address to d0, then clears a fixed memory address, then copies 32776 to the memory at an offset from a6, then returns.
- `read_keyboard_via_cia`: Sets the CIAA data direction register at offset 154 to 8, reads a byte from a global variable as an index into a table of key codes, clears that global variable, then restores the data direction register to 32776 and returns the looked-up value.
- `handle_keyboard_interrupt`: Saves registers, acknowledges interrupt request 15 in the custom chip INTREQ register, reads the CIAA serial data register, decodes a scancode by rotating and masking it, stores the result in a global variable and optionally in a lookup table.
- `frag_move_moveq_dbra_clr_tst_movem_rte`: Short code fragment that copies 81 to a fixed memory address, then loads 9 into d0, then copies 255 to a fixed memory address, then loops back while counting down d0, then clears a fixed memory address (2 times in a row), then tests a fixed memory address, then copies 16392 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.
- `parse_sprite_command_stream`: Calls another routine, sets up custom chip offsets from a global structure, then reads bytes from a command stream in a0 in a loop.
- `decompress_sprite_data`: Decodes compressed sprite data into a temporary buffer by expanding row indices and copying word-sized chunks, then ORs overlapping rows together.
- `clear_word_grid_region`: Reads a byte from the buffer in a0 as a width value, then computes a destination address by combining offsets 20 and 22 of the structure in a5 via a word lookup table indexed by offset 22 and a scaled offset-20 term added to the base pointer.
- `decrement_packed_nibble_array`: Calls another routine sixteen times in an outer loop, then for each pass iterates over thirty-one 16-bit entries in a global table, decrementing each of three four-bit nibbles (bits 0-3, 4-7, and 8-11) by one and clamping to zero if the result would be negative.
- `increment_packed_nibble_array`: Calls another routine three times per outer iteration for sixteen passes, then compares each of thirty-one 16-bit entries in a global table against corresponding words from the buffer in a1.
- `decrement_nibbles_with_counter`: Tests a global word variable; if nonzero it decrements it by one, then iterates over thirty-one 16-bit entries in a table decrementing each of three four-bit nibbles (bits 0-3, 4-7, 8-11) by one and clamping to zero when the result would be negative.
- `frag_move_cmp_beq_andi_bne_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 12, then branches if the last result was zero, then copies a location in the code to d0, then masks d0 with 1, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_lea_movea_jmp`: Short code fragment that copies a location in the code to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `increment_sprite_frame_counter`: Increments a global word counter; if it exceeds 63 it sets a separate global word to four, clamps the counter to 63, and clears another global word.
- `frag_move_addq_cmp_blt_bsr_rts`: Short code fragment that copies a location in the code to d0, then adds 1 to d0, then compares d0 with 240, then branches if the comparison was less, then copies 8 to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_subq_bpl_clr_addi_bra`: Short code fragment that copies a location in the code to d2, then subtracts 1 from d2, then branches if the last result was not negative, then copies 12 to a fixed memory address, then clears a fixed memory address, then adds 40 to a fixed memory address, then jumps to another point in the code.
- `copy_sprite_data_blocks_2`: Increments a global byte counter masked to four bits, uses it as an index into a pointer table to select a source address, then copies six-byte records from that source into a destination buffer.
- `initialize_display_structure_fields`: Calls another routine, then writes values into offsets of the structure in a6: stores 32 at offset 102, zero at offset 66, and 2544 at offset 64.
- `combine_bitplane_data_words`: Copies 1097 longwords from a source area at an absolute address to a destination area at another absolute address, ORing together four words spaced 4330 bytes apart (offsets 0, 2196, 4392, and 6588) from the source for each output word.
- `frag_movea_adda_move_clr_dbra_lea_bra`: Short code fragment that copies a fixed memory address to a0, then adds 32000 to a0, then copies 1999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies a location in the code to a1, then jumps to another point in the code.
- `frag_lea_move_bsr_tst_beq_bra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 24578 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 22000 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 6552 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `initialize_alternate_display_structure`: Calls another routine, then populates fields in the structure at a6: stores pointers to two absolute memory areas at offsets 72, 76, 80, and 84, writes 26 to offsets 96 and 102, zero to offset 66, 4042 to offset 64, and a computed size word of 5831 at offset 88.
- `read_chip_bytes_and_compare_threshold`: Loads a source pointer from a global variable and a destination table address into a1, calls another routine to decompress run-length data, then clears three bytes at offsets 0, 256, and 512 of chip memory.
- `swap_bitplane_buffer_halves`: Checks whether a global longword equals a specific address; if so it uses that address as source and an absolute address as destination, otherwise it reverses them.
- `wait_for_joystick_fire_button`: Reads the CIAA_PRA register repeatedly, waiting until bit 7 is clear or bit 6 is set.
- `frag_move_andi_bne_beq_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 112, then branches if the last result was not zero, then copies a location in the code to d0, then masks d0 with 112, then branches if the last result was zero, then returns.
- `clear_counter_and_check_flags`: Stores zero into a global word and a global byte, then tests the byte and branches if nonzero.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `read_joystick_and_pot_inputs`: Reads the CIAA_PRA register to test fire-button bits and sets corresponding flag bits in a local word.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a location in the code to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_move_beq_bsr_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `copy_sprite_row_to_chipmem`: Copies one byte from a source table into chip memory at address a fixed address (or a fixed address) plus an offset from a global word, repeating for 8 rows spaced 40 bytes apart.
- `frag_move_beq_bmi_bsr_bra`: Short code fragment that copies 0 to d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_cmp_beq_bne_move_bra`: Short code fragment that compares d0 with 134, then branches if the last result was zero, then compares d0 with 128, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 129, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_beq_bset_bra`: Short code fragment that compares d0 with 130, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_bsr_bra`: Short code fragment that compares d0 with 131, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d0 with 132, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_beq_bset_bra_2`: Short code fragment that compares d0 with 133, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra_2`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `fill_tile_rows_from_pattern`: Uses d0 shifted left by three as an index into a global table to select a source pattern address.
- `fill_tile_rows_and_advance_counters`: Copies bytes from a source in a3 to a destination in a2, advancing the destination by 40 bytes each iteration for d0 iterations.
- `frag_move_btst_beq_bsr_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d4, then tests bit 1 of d4, then branches if the last result was zero, then copies 14 to d0, then copies the memory at an offset from a5 to d0, then branches if the last result was zero, then calls another routine, then loops back while counting down d0, then returns.
- `zero_multiplane_bitmap_area`: Clears a large memory area by writing longwords of zero across five interleaved planes separated by a stride from a global variable.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `store_four_address_pairs`: Computes a base address by adding a constant to a global value, then stores four pairs of high-word and low-word addresses into consecutive 8-byte entries starting at a global pointer.
- `frag_bsr_lea_clr_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then clears the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then copies 65534 to the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `init_structure_with_fixed_values`: Stores values from registers a1, a0, and a2 into fields of the structure pointed to by a6 at offsets 76, 72, 84, 80, and 88.
- `init_structure_with_d4_values`: Similar to another initialization routine but uses d4 for offsets 66 and 64 (ORing with 4042), stores constant 32 to offsets 96 and 102, and loops four times advancing a0 by 8000 while writing a0, a0, a2, and d2 into structure fields at offsets 72, 84, 80, and 88.
- `advance_frame_and_cycle_pointer`: Increments a global word counter and compares it against 32; if the counter exceeds 32, resets it to zero, checks whether the value at a global pointer is negative, and if non-negative advances the pointer by one longword and calls another routine.
- `initialize_inactive_sprite_entries`: Loops six times over entries of 60-byte stride in a global table, checking offset 10 of each entry.
- `frag_movem_movea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a5 to a0, then copies 799 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `process_six_table_entries`: Calls another routine, then iterates over six entries in a table of pointers.
- `init_structure_at_offset_50`: Stores a1 at offset 84 of the structure in a6, clears offset 102, writes d3 to offset 100, zero to offset 66, and 2544 to offset 64.
- `iterate_six_table_entries_compute_params`: Calls another routine, then loops over six entries in a global pointer table.
- `init_structure_at_offset_54`: Stores a0 at offset 80 of the structure in a6, writes d3 to offset 102, clears offset 100, zero to offset 66, and 2544 to offset 64.
- `process_active_sprite_entries_type_c`: Calls another routine, then iterates over six entries in a global table.
- `init_structure_with_d3_d4_params`: Stores a1 at offset 76 of the structure in a6, writes d3 to both offsets 96 and 102, stores d4 at offset 66 and ORs d4 with 4042 into offset 64.
- `initialize_sprite_entry_table`: Clears 209 consecutive words starting at a global variable, then loops six times to populate entries of 60-byte stride in the same table.
- `frag_move_ori`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a0, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7.
- `shift_sprite_entry_fields_backward`: Loops six times over entries of 60-byte stride in a global table, shifting field values toward earlier offsets within each entry.
- `reset_and_reindex_sprite_table_entries`: Iterates over six entries in a global table spaced 60 bytes apart.
- `look_up_table_entry_by_index`: Compares d0 against 320; if d0 is greater or equal it zeroes d0.
- `configure_port_and_copy_buffer`: Saves all registers, stores the input pointer at two offsets in a local structure, scans a table of 6-byte entries comparing each entry's value with bit 30 masked off against the argument to find a match, reads a word from offset 4 of the matched entry and stores it at offset 758, sets a flag at offset 780 if bit 30 was set in that entry.
- `process_disk_and_audio_state`: Clears bit 3 of the byte in a5 and checks a word at offset 764 of the structure in a6; if zero it complements that word, clears offsets 766 and 770, sets bit 1, then tests bits 4 and 5 of a hardware register at offset 3841 of a5 to conditionally clear bit 0 with delay loops.
- `process_disk_sector_data`: Decodes a 16-bit value from d0 into quotient and remainder (dividing by 11) stored at offsets 770 and 772 of the structure in a6, then conditionally sets bit 2 or clears it in the byte at a5 based on parity checks.
- `pulse_hardware_with_timed_delays`: Reads a 16-bit value from offset 766 of the structure in a6, stores d0 into that offset, clears bit 1 of the byte at a5, then computes the difference between the new and old values.
- `decode_rle_compressed_block`: Decodes a run-length encoded block by reading a four-byte header for parameters, then iterating through compressed tokens.
- `frag_moveq_andi_subq_lsr_beq_roxl_dbra_2`: Short code fragment that loads 0 into d5, then masks d6 with 255, then subtracts 1 from d6, then shifts d7 right by 1, then branches if the last result was zero, then rotates d5 left through the extend flag by 1, then loops back while counting down d6, then tests d5, then returns.
- `frag_cmpa_bgt_bsr_bra`: Short code fragment that compares a4 with an address, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a4, then copies 1023 to d1, then copies the memory just below a0 (moving a0 down) to the memory just below a4 (moving a4 down) (2 times in a row), then loops back while counting down d1, then loads the address of a fixed memory address into a4, then returns.
- `frag_move_roxr_bra_2`: Short code fragment that copies the memory just below a4 (moving a4 down) to d7, then copies 16 to the condition codes, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `set_bltcon_and_call_driver`: ORs the value 24832 into the BltConReg at offset 0 of the custom chip base in a6, reads two bytes from an address computed as a2 plus 20085, saves registers, loads the custom chip base into a6, calls another routine, stores d7 into a global word, and restores registers before returning.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a fixed memory address into a6, then calls another routine, then copies 32776 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `reset_state_and_reload_coppper`: Clears two global words, loads a pointer from a table indexed by a doubled global value and calls another routine to process it, then sets the second global word to one and processes a second data block.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 159 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies d0 to a fixed memory address, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a location in the code into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_bsr_tst_beq_bra_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 78847 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `handle_audio_interrupt_and_update`: Reads INTENAR and INTREQR from the custom chip, masks with 1920 to check audio interrupt bits for channels 0 through 3, and if any are active writes stored length and period values to the corresponding AUDxLEN and AUDxPER registers then returns via RTE.
- `frag_tst_beq_lea_move_movea_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the memory at an offset from a5, then copies the memory at an offset from a0 to a1, then jumps to another point in the code.
- `process_structure_command_dispatch`: Loads a pointer from offset 18 of the structure in a0 into a1, then tests byte 70; if zero it branches elsewhere.
- `apply_command_bytes_to_structure`: Reads successive bytes from the stream pointed to by a1 and stores them into various byte offsets of the structure in a0 (offsets 36, 23, 64, 46, 47, 25, 24).
- `dispatch_command_byte_ranges`: Clears byte at offset 9 of the structure in a0, then compares d0 against thresholds 224, 192, 176, and 160 to branch into different handler paths.
- `accumulate_offset_and_copy_entry`: Reads a byte from offset 25 of the structure in a0; if nonzero, adds it to the byte at offset 24 and stores the result back.
- `decrement_counters`: Decrements various byte counters in a structure and performs conditional arithmetic operations based on the results, updating other values in the structure accordingly.
- `frag_move_cmp_bne_cmpi_beq_clr_bclr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then compares the memory at a1 with 133, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears bit 1 of the memory at an offset from a0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 2 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `decrement_timer_and_adjust_offset`: Tests bit 1 of byte 22 in the structure pointed to by a0 and byte 49; if both are nonzero it decrements byte 49, reads word at offset 50 into d0, and if that value is non-negative adds it to word at offset 6, otherwise masks d0 with 32767 and subtracts it from offset 6.
- `update_scroll_counter_byte`: Reads a word from offset 18 of the structure in a5, shifts it right by one to form an index into a byte table at a PC-relative address plus 154.
- `store_command_bytes_into_structure`: Reads bytes from the stream in a1 and stores them into various offsets of the structure in a0.
- `countdown_and_clear_sprite_fields`: Tests byte 4 of the structure in a5; if nonzero decrements byte 5, and when that reaches zero reloads it from byte 4 then decrements word 6.
- `lookup_table_and_set_offset`: Adds a byte from offset 23 of the structure in a5 to d0, doubles it, masks to 16 bits, and uses it as an index into a word table to load a value into offset 6 of the structure in a0.
- `initialize_state_from_table_entry`: Checks a byte at offset 8 of the structure in a5; if nonzero and the byte at offset 1 is zero, it copies the byte at offset 0 into offset 22.
- `initialize_structure_from_table_entry`: Reads a word from the table pointed to by a1, uses it as an index into a local pointer table to resolve two addresses, stores them at offsets 14 and 18 of the structure in a0.
- `dispatch_command_byte_ranges_2`: Clears the byte at offset 9 of the structure in a0, then compares d0 against thresholds 224, 192, 176, and 160 to branch into different handler paths.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 2560-3584 (code never loaded by a reference run)

- `frag_move_lea_beq_subq_rts`: Short code fragment that copies the memory just below a4 (moving a4 down) to the memory at an offset from a2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then returns.
- `compare_and_swap_word_pairs`: Reads two consecutive 16-bit words from the buffer in a0, compares them, and if they differ it writes the second word through a1, then swaps the high and low bytes of that stored word by reading them into d3 and writing them back in reversed order.
- `swap_bytes_copy_words`: Reads a 16-bit count from the source pointed to by a0, then loops that many times: each iteration reads a 16-bit word from a0, swaps its high and low bytes, writes the result to the destination pointed to by a1, and advances both pointers.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmp_beq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d0, then compares d1 with d0, then branches if the last result was zero, then copies d0 to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_move_beq_subq_bne_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at a1 (advancing a1), then subtracts 1 from d2, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `write_chip_config_and_store_return`: Stores a long from the address in a4 into chip RAM at a fixed address, then writes a series of 16-bit configuration values (including 30, 87e0, c018, 5000, 24, 85a0, 2c34, f4d4, 38, d0) at various offsets within the structure pointed to by a6.
- `frag_lea_move_dbra_rts_3`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_move_moveq_clr_rts_2`: Short code fragment that copies 8 to the memory at an offset from a6, then loads 0 into d0, then copies a fixed memory address to d0, then clears a fixed memory address, then copies 32776 to the memory at an offset from a6, then returns.
- `read_keyboard_mapping_table`: Sets the Copper wait register at offset 154 of the custom chip area to 8, reads a byte from a global variable, and if nonzero uses it as an index into a PC-relative table to fetch a mapped byte value.
- `handle_cia_keyboard_interrupt`: Saves registers, acknowledges interrupts by writing to INTREQ, reads the CIA A serial data register, rotates it right by one bit, and masks the result.
- `reset_cia_keyboard_interface`: Sets the CIA A Control Register A to enable serial transfer mode, writes nine bytes of 255 to the keyboard serial data register in a loop, then clears the serial data register and resets the control register.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 6656-7168 (code never loaded by a reference run)

- `read_joystick_mouse_state`: Reads two bytes of input state (a direction/fire byte and a secondary byte) and combines them into a bitmask: tests bits 9, 8, and 0 of one byte to set bits 1, 2, and 3 respectively, reads the CIA parallel register twice for fire-button and additional inputs at bits 4 and 5, and compares a mouse data counter against a stored global value to set bit 6 on change.
- `copy_sprite_data_to_bitplane`: Saves registers, checks a global word for zero to choose between two base addresses in chip memory offset by 320 or not, then uses d0 masked to 8 bits shifted left by 3 as an index into a source table at a fixed address.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 10752-11776 (code never loaded by a reference run)

- `sort_and_pack_display_buffer`: Performs a bubble-sort pass over 10 groups of 256 words each, swapping adjacent entries when the first is greater than or equal to the second at offset 514 within each group, repeating until no swaps occur.
- `delay_using_bit_pattern_loop`: Reads a 16-bit counter from offset 766 of the structure in a6, stores the input value into that location, clears bit 1 of the byte at a5, and computes the difference between the new and old values.
- `parse_bitfield_and_copy_blocks`: Scans backward through a data block for a nonzero byte, then tests each bit of that byte sequentially; depending on which bits are set it calls sub-routines via a function pointer in a5 to compute offsets, adds those offsets together, and copies the resulting number of bytes backward from a source buffer to a destination using two pointers.
- `frag_moveq_jsr_cmpi_beq_addq_bra`: Short code fragment that loads 2 into d6, then calls the routine whose address is in a5, then compares d5 with 3, then branches if the last result was zero, then adds 4 to d5, then jumps to another point in the code.
- `frag_moveq_jsr_cmpi_beq_addi_bra`: Short code fragment that loads 3 into d6, then calls the routine whose address is in a5, then compares d5 with 7, then branches if the last result was zero, then adds 7 to d5, then jumps to another point in the code.
- `copy_backward_byte_pairs_2`: Loads a fixed chip memory address into a4, then loops 1024 times copying two bytes from the buffer in a0 to the destination in a4 using pre-decrement addressing.
- `call_function_and_shift_bytes`: Loads 1 into d6 and calls the routine at a5; if the result is nonzero it branches away.
- `dispatch_via_function_pointer`: Loads 2 into d6 and calls the routine at a5, then compares d5 with 3 and branches if equal.
- `frag_moveq_btst_beq_jsr_bne_addi_bra`: Short code fragment that loads 1 into d6, then tests bit 0 of d3, then branches if the last result was zero, then loads 1 into d6, then calls the routine whose address is in a5, then branches if the last result was not zero, then loads 8 into d6, then calls the routine whose address is in a5, then adds 64 to d5, then jumps to another point in the code.
- `frag_move_jsr_addi_bra`: Short code fragment that copies a location in the code to d6, then calls the routine whose address is in a5, then adds 320 to d5, then jumps to another point in the code.
- `frag_moveq_jsr_cmpi_beq_addq_bra_2`: Short code fragment that loads 3 into d6, then calls the routine whose address is in a5, then compares d5 with 7, then branches if the last result was zero, then adds 6 to d5, then jumps to another point in the code.
- `encode_fragment_with_variable_length`: Calls a routine via a5 with d6 set to 1, then conditionally sets a length of 7 or 133 based on bit 1 of d3 and another call result.
- `frag_moveq_jsr_addi_bra`: Short code fragment that loads 0 into d6, then calls the routine whose address is in a5, then adds 13 to d5, then jumps to another point in the code.
- `frag_cmpa_bgt_rts`: Short code fragment that compares a1 with a2, then branches if the comparison was greater, then returns.
- `frag_moveq_andi_subq_lsr_beq_roxl_dbra_3`: Short code fragment that loads 0 into d5, then masks d6 with 255, then subtracts 1 from d6, then shifts d7 right by 1, then branches if the last result was zero, then rotates d5 left through the extend flag by 1, then loops back while counting down d6, then tests d5, then returns.
- `frag_cmpa_bgt_bsr_bra_2`: Short code fragment that compares a4 with an address, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `copy_backward_byte_pairs`: Loads a fixed chip memory address into a4, then loops 1024 times copying two bytes from the buffer in a0 to the destination in a4 using pre-decrement addressing on both pointers.
- `frag_move_roxr_bra_3`: Short code fragment that copies the memory just below a4 (moving a4 down) to d7, then copies 16 to the condition codes, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 629248-633856 (code never loaded by a reference run)

- `copy_longword_block_region`: Begins with 105 no-op instructions that OR zero into d0, then loads two PC-relative addresses into a0 and a1 and copies 179 longwords from the source to the destination using post-indexed moves in a loop.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 634368-648704 (code never loaded by a reference run)

- `conditionally_copy_interleaved_blocks`: Checks a global word against itself and returns early if they differ.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 649728-667648 (code never loaded by a reference run)

- `contains_zero_data_words`: A region of sixty-seven identical no-op instructions that are actually data words decoded as code, performing no operations and calling nothing.
- `wait_dma_then_process_entries`: Reads the DMACON register twice in a loop until bit 6 is clear.
- `clear_bitplane_and_init_struct`: Increments a global word counter, computes a clamped size value capped at decimal 48, derives a pointer into a chip memory table, then clears three blocks of thirty 40-byte records each (zeroing a long and a byte per record).
- `initialize_structure_and_process_entries`: Stores a0 at offset 80 of the structure in a6, sets offset 102 to 32 or 34 based on bit 2 of d2, clears offsets 100 and 66, writes 2544 to offset 64, then loops five times storing a1 at offset 84 and d2 at offset 88 while advancing a1 by 9600.
- `initialize_structure_fields_from`: Stores a1 into offset 84 and a0 into offset 80 of the structure in a6, clears offsets 66 and 102, sets offset 100 to 32 or 34 depending on bit 2 of d2, writes 2544 to offset 64, then loops four times storing d2 at offset 88 and advancing a0 by 9600 each iteration.
- `populate_blt_pointer_table`: Loops five times writing successive addresses into a table starting at chip memory address 24790, incrementing the source address by 9600 each iteration and advancing the table pointer by four words.
- `frag_bsr_lea_clr_move_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then clears the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `configure_blt_bitplane_registers`: Calls another routine to wait for DMA, then writes minus two into the BltAMod and BltBMod registers and sets the BltSize register to a specific value.
