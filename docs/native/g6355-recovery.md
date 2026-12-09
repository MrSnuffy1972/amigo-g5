# Game 6355 (nevermind (1989)(psyclapse)[cr vsn]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06355). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922096 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 30 raw-word lines |
| Functions named and described | pass, 180 of 180 named (0 author symbols), 180 of 180 described (81 by rule, 96 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 465 of 465 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 45568 bytes, 40 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3489 of 3515 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17061 |
| code | 17392 |
| data | 866127 |
| padding | 12 |
| unused | 21504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Nevermind (1989)(Psyclapse)[cr VSN].adf:bootblock | 1 | 6 | 1 |
| logged disk load from Nevermind (1989)(Psyclapse)[cr VSN].adf boot-block load | 1 | 167 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2459 | 137 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 2560-3584 (code never loaded by a reference run) | 1 | 84 | 11 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 6656-7168 (code never loaded by a reference run) | 1 | 88 | 2 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 10752-11776 (code never loaded by a reference run) | 1 | 210 | 17 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 623104-628736 (code never loaded by a reference run) | 1 | 0 | 0 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 629248-633856 (code never loaded by a reference run) | 1 | 111 | 1 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 634368-648704 (code never loaded by a reference run) | 1 | 31 | 1 |
| Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 649728-667648 (code never loaded by a reference run) | 1 | 359 | 8 |

## Cases handled

- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: custom-format (non-DOS) disk, 1716 non-empty blocks: matched against track-loaded segments
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: the boot block reads 5632 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 465 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 2560-3584 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 6656-7168 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 10752-11776 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 623104-628736 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 629248-633856 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 634368-648704 look like code no run loaded: recovered position-independently (load address unknown)
- nevermind (1989)(psyclapse)[cr vsn]/Nevermind (1989)(Psyclapse)[cr VSN].adf: bytes 649728-667648 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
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

- `initialize_game_and_enter_main_loop`: Calls another routine in a loop controlled by a counter initialized to 120, then performs a long sequence of subroutine calls that clear several global variables, set values such as two and zero into specific globals, and load a PC-relative address into a1 before calling another routine.
- `clear_counter_and_dispatch_subroutines`: Clears a global word at offset 1684 to zero, reads a global byte at offset 163E and compares it against 96, branching away if equal.
- `initialize_state_and_run_loop`: Stores initial values into a structure at offsets 10 through 26, sets a global counter to 100, clears a global flag, then calls seven subroutines in sequence.
- `clear_custom_registers_with_mask`: Computes a bitmask from a global variable using a lookup table, then loops 1097 times ANDing that mask into five Custom chip register pairs at fixed offsets from a base address, rotating the mask left by three bits each iteration.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine (8 times in a row), then returns.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 32 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then returns.
- `run_frame_update_sequence`: Clears a global word to zero, then calls ten subroutines in sequence to perform various table updates, timer decrements, buffer writes, and sprite processing.
- `copy_chunky_data_to_two_buffers`: Loops four times over a source block advancing by 8000 bytes per pass; in each pass copies 159 longwords from offset 0 and 159 longwords from offset 7320 of the source into two separate destination buffers using post-increment addressing.
- `initialize_two_display_buffers`: Calls another routine, then loads a global pointer into a1, sets d2 to 1044 and d3 to zero, loads a fixed chip address into a0, and calls a buffer initialization routine.
- `decrement_timer_entries_in_table`: Loops six times over a table with stride 60; for each entry whose word at offset 10 is nonzero, decrements the word at offset 16 and clears offset 10 when it reaches zero, setting a global flag to -1 if the word at offset 58 was also nonzero.
- `frag_eori_move_lea_movea_rts`: Short code fragment that exclusive-ors 4 into a fixed memory address, then copies a location in the code to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then copies a0 to a fixed memory address, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.l) and then falls through into the code that follows, with no return of its own.
- `advance_frame_counter_and_reload_pointer`: Increments a global word by four; if it reaches or exceeds 60, decrements another global counter, resets both to zero when that counter hits zero, then loads a new address from a table into a third global variable.
- `write_pointer_pairs_to_buffer`: Reads a longword from a global variable and writes it as two words into a local buffer at offset 4, then adds 8000 to the value and repeats for four entries advancing the buffer pointer by four bytes each time.
- `frag_lea_move_bsr_tst_beq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 62040 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_bsr_tst_beq_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies an address to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `set_flags_and_call_helper_routine`: Stores 1028 at offset 8 of a structure pointed to by a global, checks a byte at offset 5, clears a global word, calls another routine via bsr, then writes 256 to a fixed address and sets the cleared global word to 1.
- `frag_lea_move_bsr_tst_beq_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 65160 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies an address to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `load_word_list_with_padding`: Calls another routine with a fixed source address, then checks a global flag and loops back if nonzero.
- `frag_lea_move_bsr_tst_beq_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 12284 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1.
- `decompress_run_length_encoded_data`: Reads a control byte from a0; if zero it processes word-sized entries, if one it processes byte-sized entries, otherwise returns immediately; for each entry type it copies literal values to a1 or fills repeated runs, swapping adjacent bytes in the word case, until a terminator is found.
- `initialize_audio_hardware_registers`: Writes eight 16-bit values to offsets from a6 (142 through 260), configuring DMA and audio channel parameters.
- `handle_vertical_blank_interrupt`: Saves all registers, reads and acknowledges the INTENAR register at custom chip offset 30 into INTREQ at offset 156, then tests bit 4 for a vertical blank condition.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_move_moveq_clr_rts`: Short code fragment that copies 8 to the memory at an offset from a6, then loads 0 into d0, then copies a fixed memory address to d0, then clears a fixed memory address, then copies 32776 to the memory at an offset from a6, then returns.
- `read_serial_data_byte`: Sets a 16-bit register at offset 154 from a6 to 8, then reads a byte from a global variable and uses it as an index into a table of bytes referenced by PC-relative address, returning the indexed byte.
- `handle_cia_keyboard_interrupt`: Saves registers, clears the custom interrupt request bits at a fixed address, reads the CIA-A serial data register, rotates it right by 1 to extract a 7-bit scan code and a parity bit.
- `frag_move_moveq_dbra_clr_tst_movem_rte`: Short code fragment that copies 81 to a fixed memory address, then loads 9 into d0, then copies 255 to a fixed memory address, then loops back while counting down d0, then clears a fixed memory address (2 times in a row), then tests a fixed memory address, then copies 16392 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.
- `parse_text_command_byte_stream`: Calls another routine, loads a structure pointer into a5, stores a value derived from offset 26 of that structure minus 4 at offsets 96 and 102 of the structure in a6, then loops reading bytes from the buffer in a0 until a null terminator.
- `decode_sprite_tile_block`: Translates a character code in d0 into an index, looks up a record in a table pointed to by a long at offset a fixed address, clears a 39-long zero buffer, then copies four rows of word data from the record into that buffer using a row count and column offset from the record.
- `clear_tile_block_rows`: Reads a count byte from the buffer in a0, computes a destination address from two fields at offsets 20 and 22 of the structure in a5 via a lookup table, then clears a block of words: an outer loop of four iterations advances by a stride held in d7, each iteration writes sixteen rows of (count minus one) zero words followed by padding to reach twenty words per row.
- `frag_ori_bsr_rts`: Short code fragment that merges an address into the memory at an offset from a6, then merges 89 into the memory at an offset from a2, then merges 38 into an indexed entry from a7, then merges 3 into the memory at a4, then merges 1 into d2, then calls another routine (3 times in a row), then returns.
- `decrement_bcd_nibbles_array`: Calls another routine sixteen times, then for each of thirty-one words in a global table extracts three nibbles (bits 0-3, 4-7, and 8-11), decrements each by one if nonzero, and writes the result back, effectively performing a BCD-style decrement on each nibble independently with no borrow between them.
- `increment_bcd_nibbles_from_source`: Calls another routine three times per iteration for sixteen outer iterations, then compares each of thirty-one words in a global table against a corresponding word from the source array in a1: if a nibble differs it increments that nibble by one (with wraparound via masking), otherwise leaves it unchanged, writing the result back to the table.
- `decrement_bcd_nibbles_with_gate`: Tests a global word at an absolute address; if nonzero it decrements that counter by one, then loops over thirty-one words in a global table decrementing each of three nibbles (bits 0-3, 4-7, 8-11) by one if not already zero, performing a gated BCD-style decrement with no inter-nibble borrow.
- `frag_move_cmp_beq_andi_bne_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 12, then branches if the last result was zero, then copies a location in the code to d0, then masks d0 with 1, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_lea_movea_jmp`: Short code fragment that copies a location in the code to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `advance_animation_frame_counter`: Increments a global word and checks whether it exceeds 63; if so, sets another global word to 4, clamps the first to 63, and clears a third global word.
- `frag_move_addq_cmp_blt_bsr_rts`: Short code fragment that copies a location in the code to d0, then adds 1 to d0, then compares d0 with 240, then branches if the comparison was less, then copies 8 to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_subq_bpl_clr_addi_bra`: Short code fragment that copies a location in the code to d2, then subtracts 1 from d2, then branches if the last result was not negative, then copies 12 to a fixed memory address, then clears a fixed memory address, then adds 40 to a fixed memory address, then jumps to another point in the code.
- `advance_pointer_and_clear_entries`: Adds 40 to a global pointer, stores the low word of d2 into another global variable, calls another routine, then loads the original pointer and clears two 32-bit fields at offsets 0 and 4 for three entries spaced 800 bytes apart.
- `copy_sprite_data_to_vram`: Increments a global index masked to four bits, uses it to select a source pointer from a table of pointers, then copies data in a triple-nested loop: an inner loop copies count words (from a global) as long-word plus word pairs with a stride of 40 bytes between destination entries, a middle loop advances the source by 384 bytes and the destination by 8000 bytes, repeated four times.
- `initialize_display_structure_fields`: Calls another routine, then writes several fields into the structure pointed to by a6: sets offset 102 to 32, offset 66 to zero, offset 64 to 2544, and stores source and destination pointers plus a computed stride value at offsets 80, 84, and 88 in a loop of four iterations advancing the source by 384 bytes and the destination by 8000 bytes each time.
- `copy_or_combine_longwords`: Loops 1097 times copying from a source area to a destination area, ORing together four longwords read at offsets zero, 2256, 4504, and 6752 bytes apart in the source, and storing the combined result as one longword to consecutive destination addresses.
- `frag_movea_adda_move_clr_dbra_lea_bra`: Short code fragment that copies a fixed memory address to a0, then adds 32000 to a0, then copies 1999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies a location in the code to a1, then jumps to another point in the code.
- `frag_lea_move_bsr_tst_beq_bra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 24578 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 22000 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_lea_move_bsr_tst_beq_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 6552 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `initialize_alternate_display_fields`: Calls another routine, then populates fields of the structure in a6 with fixed values: offset 76 gets an address derived from a base plus 1092, offsets 96 and 102 are set to 26, offset 66 to zero, offset 64 to 4042, and offsets 72, 80, 84, and 88 receive source pointers and a stride value in a loop of four iterations advancing the pointer by 8000 bytes.
- `decompress_and_read_chipset_registers`: Loads a source pointer from a global variable, sets up a destination in a1, calls a decompression routine, then clears three bytes at offsets 0, 256, and 512 of the chip RAM address in a0.
- `swap_copy_display_buffers`: Checks a global longword against a fixed address to decide which of two buffer addresses is source and which is destination, then copies data in a loop of 1999 iterations: each iteration copies five longwords from the source side (at offsets zero, 16000, 32000, 48000, and 64000 bytes) to corresponding positions on the destination side.
- `wait_for_cia_pra_button_change`: Polls the CIAA_PRA register in a loop: waits until bit 7 is set and bit 6 is clear, then reads the upper two bits (mask 192) and loops until they differ from a previously captured value of those same bits, effectively waiting for a joystick fire button transition on lines 6-7.
- `frag_move_andi_bne_beq_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 112, then branches if the last result was not zero, then copies a location in the code to d0, then masks d0 with 112, then branches if the last result was zero, then returns.
- `check_and_reset_flags`: Stores zero to a global word and a global byte, then tests the byte; if it is nonzero it branches away.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `read_joystick_and_pot`: Reads the joystick data register at custom chip offset 10, tests individual bits for fire button and direction inputs, sets corresponding flag bits in a result byte, checks CIAA_PRA bit 7 and bit 6 for additional conditions, reads the potentiometer value from custom offset 18, compares it to a stored global byte, and stores the final flag byte into a global variable.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a location in the code to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_move_beq_bsr_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `copy_sprite_row_to_bitplane`: Copies one byte from a source table indexed by the low byte of d0 shifted left by 3 into chip memory at offset 320 or 512 plus a scroll offset, repeating for 8 rows spaced 40 bytes apart in a bitplane.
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
- `fill_tile_rows_from_pattern`: Computes a source address by tripling d0 and adding it to a base, then reads a word from a table indexed by the value at offset 10 of a structure in a5 to compute a destination address.
- `fill_tile_rows_and_advance_counters`: Copies bytes from a source in a3 to a destination in a2, advancing the destination by 40 bytes each iteration.
- `frag_move_btst_beq_bsr_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d4, then tests bit 1 of d4, then branches if the last result was zero, then copies 14 to d0, then copies the memory at an offset from a5 to d0, then branches if the last result was zero, then calls another routine, then loops back while counting down d0, then returns.
- `clear_five_parallel_buffers`: Loads a base pointer and stride from a global table, computes five buffer addresses spaced by the stride, then zeroes nine longwords in each of five buffers across 199 outer iterations using nested dbra loops, clearing a total of 200 rows of data.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `initialize_object_from_table`: Sets bit 0 of a byte at the address in a4, calls another routine to get an index, looks up a pointer from a table indexed by that value, copies fields from the pointed-to structure into offsets 66, 80, 64, 68, and 84 of the object in a6, then loops four times storing incrementing values at offset 84 with a step of 8000.
- `fill_address_table_entries`: Computes a base address by adding a global word to decimal an address, then writes that 32-bit value as two words into a table at offset 1766 in chip memory, repeating for four entries each spaced 8 bytes apart with the address incremented by 8000 each time.
- `frag_bsr_lea_clr_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then clears the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then copies 65534 to the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `init_four_sprite_slots_fixed`: Stores registers a1, a0, and a2 into fields at offsets 76, 72, 84, and 80 of the structure in a6, sets fixed word values 34 at offsets 96 and 102, stores 0 and 4010 at offsets 66 and 64, then loops four times writing a0 (incremented by 8000 each iteration) to offsets 72 and 84, a2 to offset 80, and the constant 707 to offset 88.
- `init_four_sprite_slots_variable`: Stores registers a1, a0, and a2 into fields at offsets 76, 72, 84, and 80 of the structure in a6, sets word value 32 at offsets 96 and 102, stores d4 and d4 ORed with 4010 at offsets 66 and 64, then loops four times writing a0 (incremented by 8000 each iteration) to offsets 72 and 84, a2 to offset 80, and d2 to offset 88.
- `advance_frame_counter_and_rotate_pointer`: Increments a global word counter and returns if the result does not exceed decimal 32.
- `initialize_inactive_entries_and_merge`: Loops six times over entries spaced 60 bytes apart starting from a global pointer, returning early if any entry has a nonzero word at offset 10.
- `frag_movem_movea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a5 to a0, then copies 799 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `process_six_table_entries`: Calls another routine, then loops six times over entries from a global pointer table.
- `init_four_entries_a1_pointer`: Stores a1 at offset 84 of the structure in a6, clears the word at offset 102, stores d3 at offset 100, writes zero and 2544 at offsets 66 and 64, then loops four times storing a0 (incremented by 8000 each iteration) at offset 80 and d2 at offset 88.
- `initialize_active_sprite_entries_type_b`: Calls another routine, then iterates over six entries from a global table.
- `init_four_entries_a0_pointer`: Stores a0 at offset 80 of the structure in a6, stores d3 at offset 102, clears the word at offset 100, writes zero and 2544 at offsets 66 and 64, then loops four times storing a1 (incremented by 8000 each iteration) at offset 84 and d2 at offset 88.
- `initialize_active_sprite_entries_type_c`: Calls another routine, then iterates over six entries from a global table.
- `initialize_sprite_state_structure`: Stores a1, d3, d4, a0, a2, and d2 into fields at offsets 76, 96, 102, 66, 64, 72, 84, 80, and 88 of the structure in a6, setting bits 3 and 4 via an OR with 4042 on the value stored at offset 64.
- `clear_and_populate_sprite_table`: Clears 210 consecutive words starting at a global data area using a loop.
- `frag_move_ori`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a0, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7, then merges 152 into d7, then merges 24 into d7.
- `shift_six_struct_records`: Loops six times over consecutive 60-byte records starting at a global table, shifting word and long fields from lower offsets to higher offsets within each record, then advancing the pointer by 60 bytes.
- `reset_and_lookup_sprite_table_entries`: Iterates over six entries spaced 60 bytes apart starting from a global table.
- `look_up_table_entry_by_index`: Clamps d0 to zero if it is greater than or equal to 320 decimal, then uses d1 as a word index into a global table at address 6340 relative to the program counter.
- `search_table_and_reset_cia_ports`: Saves all data and address registers, searches a table of six-byte entries comparing each entry's masked value against d0, and stores the matching entry's second word.
- `update_display_and_copy_buffer`: Clears bit 3 of a hardware register pointed to by a5, then checks a word at offset 764 of the structure in a6; if zero it toggles that word, clears two longwords at offsets 766 and 770, sets bit 1, and tests bits 4 and 5 of a byte at offset 3841 to conditionally clear bit 0 and run two delay loops.
- `decode_rle_sprite_block`: Decodes a run-length-encoded sprite block from a packed source buffer at address a fixed address into a 10-row by 32-column word bitmap, using mask 21845 to extract nibble-packed pixel data and expanding runs of identical words.
- `delay_with_direction_flag_update`: Reads the previous value at offset 766 of the structure in a6, stores d0 there, clears bit 1 of the byte in a5, then computes the difference between the new and old values.
- `decode_rle_compressed_block`: Decodes one RLE-compressed block by reading four offset bytes and a flag byte from the source, then iterating over bit-coded tokens: each token either copies a literal byte from the source or performs a back-reference copy of 1 to 8 bytes from a previously decoded position, writing results into the output buffer pointed to by a1.
- `frag_moveq_andi_subq_lsr_beq_roxl_dbra_2`: Short code fragment that loads 0 into d5, then masks d6 with 255, then subtracts 1 from d6, then shifts d7 right by 1, then branches if the last result was zero, then rotates d5 left through the extend flag by 1, then loops back while counting down d6, then tests d5, then returns.
- `frag_cmpa_bgt_bsr_bra`: Short code fragment that compares a4 with an address, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a4, then copies 1023 to d1, then copies the memory just below a0 (moving a0 down) to the memory just below a4 (moving a4 down) (2 times in a row), then loops back while counting down d1, then loads the address of a fixed memory address into a4, then returns.
- `frag_move_roxr_bra_2`: Short code fragment that copies the memory just below a4 (moving a4 down) to d7, then copies 16 to the condition codes, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `set_cop_and_search_cia_table`: Sets bits 13-14 and 0-8 of a custom chip register via a6, reads two bytes from offset 19829 through a2 into d0, saves all registers, calls a table-search routine, stores d7 into a global variable, then restores registers and returns.
- `frag_tst_beq_subq_move_dbra_rts`: Short code fragment that tests d3, then branches if the last result was zero, then subtracts 1 from d3, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d3, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a fixed memory address into a6, then calls another routine, then copies 32776 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `reset_and_reinitialize_scene`: Calls several sub-routines, clears two global word variables at offsets from a base, loads a pointer from a table indexed by a doubled global value and passes it to another routine, then sets one of those globals to 1 and loads a second data block.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 159 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies d0 to a fixed memory address, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a location in the code into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_bsr_tst_beq_bra_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 78847 to d3, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `handle_audio_interrupt_and_update_objects`: Saves registers, reads INTENAR and INTREQR from the custom chip, masks for audio interrupt bits decimal 1920, and if any are set writes AUD0LCH/AUD0LEN, AUD1LCH/AUD1LEN, AUD2LCH/AUD2LEN, or AUD3LCH/AUD3LEN from a table of saved values, then clears the interrupts via INTENA and INTREQ before returning with rte.
- `frag_tst_beq_lea_move_movea_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the memory at an offset from a5, then copies the memory at an offset from a0 to a1, then jumps to another point in the code.
- `process_active_object_frame`: Loads a pointer from offset 18 of the structure in a0 into a1, then checks whether byte 70 is zero and branches if so.
- `process_sprite_command_bytes`: Reads bytes from the stream pointed to by a1 into fields of the structure in a0 at offsets 36, 23, 64, 46, and 47 depending on the command type.
- `dispatch_command_byte_handler`: Clears byte 9 of the structure in a0, then compares d0 against thresholds 224, 192, 176, and 160 to select a handler range.
- `advance_counter_and_copy_record`: Reads a byte from offset 25 of the structure in a0; if nonzero it adds that byte to the byte at offset 24, reads the result back into d0, and calls another routine.
- `decrement_counters`: Decrements various byte counters in a structure and performs conditional arithmetic operations based on the results, updating other values in the structure accordingly.
- `frag_move_cmp_bne_cmpi_beq_clr_bclr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then compares the memory at a1 with 133, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears bit 1 of the memory at an offset from a0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 2 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `decrement_timer_and_adjust_scroll`: Tests bit 1 of a byte at offset 22 of the structure in a0 and a byte at offset 49; if both are nonzero it decrements the byte at offset 49, reads a word at offset 50, and if that word is non-negative adds it to the word at offset 6, otherwise masks it with 32767 and subtracts it from the word at offset 6.
- `update_scroll_and_dispatch`: Updates a global 16-bit scroll offset by incrementing or decrementing it each call, writing a byte value of 127 or 128 into a table indexed by half the offset, and toggling bit 6 of a flags byte at offset 22 of the structure in a0 when the index reaches its boundary.
- `parse_object_command_bytes`: Reads bytes from the stream in a1 into fields of the structure in a0: stores one byte at offset 42, extracts the high nibble of the next byte into offsets 62 and 63, and the low nibble into offset 41.
- `countdown_and_clear_structures`: Tests a byte at offset 4 of the structure in a5; if nonzero it decrements a byte at offset 5, and when that reaches zero reloads it from offset 4 then decrements a word at offset 6.
- `resolve_sprite_frame_pointer`: Adds a byte at offset 23 of the structure in a5 to the index in d0, doubles it, masks to a byte, and loads a word from a lookup table into offset 6 of the structure in a0.
- `advance_object_phase_counter`: Checks a status byte at offset 8 of the structure in a5 and, if nonzero, copies the phase counter from offset 0 to offset 22 when the phase flag at offset 1 is clear.
- `initialize_object_from_template`: Reads a word from the address in a1, uses it as an index into a PC-relative table to resolve two code addresses, stores them into offsets 14 and 18 of the structure in a0, clears bytes at offsets 22 and 46, and sets bytes at offsets 23 and 70 to 1.
- `dispatch_command_byte_handler_2`: Clears byte 9 of the structure in a0, then compares d0 against thresholds 224, 192, 176, and 160 to select a handler range.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 2560-3584 (code never loaded by a reference run)

- `frag_move_lea_beq_subq_rts`: Short code fragment that copies the memory just below a4 (moving a4 down) to the memory at an offset from a2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then returns.
- `compare_and_swap_word_pairs`: Reads two consecutive 16-bit words from the buffer in a0, compares them, and if they differ it writes the second word through a1, then swaps the high and low bytes of that stored word by reading them into d3 and writing them back in reversed order.
- `swap_bytes_copy_words`: Reads a 16-bit count from the source pointed to by a0, then loops that many times: each iteration reads a 16-bit word from a0, swaps its high and low bytes, writes the result to the destination pointed to by a1, and advances both pointers.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmp_beq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d0, then compares d1 with d0, then branches if the last result was zero, then copies d0 to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_move_beq_subq_bne_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at a1 (advancing a1), then subtracts 1 from d2, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `write_chip_config_and_store_return`: Stores a long from the address in a4 into chip RAM at a fixed address, then writes a series of 16-bit configuration values (including 30, 87e0, c018, 5000, 24, 85a0, 2c34, f4d4, 38, d0) at various offsets within the structure pointed to by a6.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_move_moveq_clr_rts_2`: Short code fragment that copies 8 to the memory at an offset from a6, then loads 0 into d0, then copies a fixed memory address to d0, then clears a fixed memory address, then copies 32776 to the memory at an offset from a6, then returns.
- `read_keyboard_mapping_table`: Sets the Copper wait register at offset 154 of the custom chip area to 8, reads a byte from a global variable, and if nonzero uses it as an index into a PC-relative table to fetch a mapped byte value.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 6656-7168 (code never loaded by a reference run)

- `read_joystick_mouse_state`: Reads two bytes of input state (a direction/fire byte and a secondary byte) and combines them into a bitmask: tests bits 9, 8, and 0 of one byte to set bits 1, 2, and 3 respectively, reads the CIA parallel register twice for fire-button and additional inputs at bits 4 and 5, and compares a mouse data counter against a stored global value to set bit 6 on change.
- `copy_sprite_data_to_bitplane`: Saves registers, checks a global word for zero to choose between two base addresses in chip memory offset by 320 or not, then uses d0 masked to 8 bits shifted left by 3 as an index into a source table at a fixed address.

### Nevermind (1989)(Psyclapse)[cr VSN].adf bytes 10752-11776 (code never loaded by a reference run)

- `sort_and_pack_display_buffer`: Performs a bubble-sort pass over 10 groups of 256 words each, swapping adjacent entries when the first is greater than or equal to the second at offset 514 within each group, repeating until no swaps occur.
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
