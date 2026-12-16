# Game 4952 (Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04952). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902912 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 217 of 217 named (0 author symbols), 217 of 217 described (45 by rule, 105 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 636 of 636 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 642688 bytes, 161 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7188 of 7196 instructions identical in start and length, 5 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 13544 |
| code | 22260 |
| data | 692259 |
| padding | 4353 |
| unused | 170496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 401 | 15 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:SIMPMAIN2.EXE | 1 | 198 | 19 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:AGILE | 2 | 79 | 3 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:FILE.EXE | 2 | 79 | 3 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 503 | 15 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:SIMPMAIN2.EXE#unpacked | 1 | 503 | 11 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address (raw code file, load address unknown) | 1 | 4470 | 117 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address (raw code file, load address unknown) | 1 | 953 | 33 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (50688 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (20480 -> 65152 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (38912 -> 137984 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (17408 -> 47232 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (52288 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (19456 -> 65152 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (49664 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (27712 -> 64384 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (30208 -> 127104 bytes)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: (FIRE) Cruncher (xfd)-packed, unpacked with ancient (12288 -> 47488 bytes)
- runtime segment an address: 447 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:SIMPMAIN2.EXE: crunched executable unpacked with ancient scan (Double Action 1.0 (xfd), 6484 -> 108800 bytes), 6 of 6 windows confirmed in reference RAM, loaded at an address: recovered as u6
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:AGILE: ByteKiller 2.0 (xfd) stream found by ancient scan (62276 -> 131072 bytes) but only 0 of 33 sampled windows are in reference RAM: not used
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:FILE.EXE: ByteKiller 2.0 (xfd) stream found by ancient scan (1140 -> 1088 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- 4 never-loaded region(s), 510080 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `reset_sprite_and_clear_state`: Clears fields at offsets 212, 216, 992, 604, 608, and 612 of a structure in a2 to zero, then calls a sprite-frame advancement routine.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_sprite_offset_and_dispatch`: Computes a byte offset by shifting the long at offset 216 of the structure in a1 left by two and adding the long at offset 220, reads a byte from that position in the buffer pointed to by a0 into d2, then loads a pointer from offset 748 of a4 into a3, shifts it right by two into d1, sets type code 236 in d0, replaces a4 with the pointer at offset 296 of a2, and calls through a5 before branching forward.
- `fetch_command_byte_and_dispatch`: Computes an index by shifting the long at offset 216 of the structure in a1 left by two and adding the long at offset 220, then reads a byte from that computed address.
- `advance_sprite_frame_and_init`: Increments a frame counter at offset 220 of the structure in a1 and compares it against a byte loaded from a table indexed by offset 216.
- `initialize_sprite_animation_state`: Stores a value of 1 at offset 616 and offset 208 in the structure pointed to by a2, then repeatedly calls through a5 with type code 228 (228) and source pointers loaded from offsets 216, 220, 148, 248, and 292 of a2.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `parse_command_and_advance_counter_2`: Tests the long at offset 612 of the structure in a2 and exits if zero; otherwise it reads the long at offset 616 into d2, prepares a pointer from offset 124 of a4 shifted right by two, sets type code 16 in d0, loads a context pointer from offset 296 of a2 into a4, and calls through a5.
- `parse_command_and_advance_counter`: Calls through a5 with type code 16 using the structure in a2 as context.
- `free_sprite_animation_resources`: Conditionally calls through a5 with type code 12 (12) and pointers from offsets 244, 252, 248, and 256 of a2 when the values at offsets 604 and 608 are nonzero, then unconditionally calls through a5 with type 12 and the pointer at offset 8 of a2.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:SIMPMAIN2.EXE

- `boot_init_custom_and_copy_code`: Sets Custom chip registers DMACON to 16384 and INTENA to 512, writes three bytes to CIAA_PRA at the CIA base address, and sets bit 1 of a register at offset 3841 from that base.
- `decompress_and_decode_data_block`: Copies a source block of bytes into a destination buffer using forward or backward longword copy depending on pointer order, then performs a bit-decode pass reading packed bits from the copied data to produce output values.
- `frag_subq_move_lea_moveq_jmp`: Short code fragment that subtracts 1 from d6, then copies d6 to d3, then loads the address of a location in the code into a6, then loads 8 into d4, then jumps to the address in a4.
- `frag_move_dbra_lea_bra`: Short code fragment that copies d6 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra_moveq_lea_jmp`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code, then loads 3 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `initialize_decoder_and_dispatch`: Sets up multiple registers for a decoding operation: loads PC-relative addresses into a0, a1, a2, a4, a5, and a6, reads a long value from the stack into d5, clears d7 and d2, sets d4 to 3, then jumps through a4 to begin execution of a decoder routine.
- `frag_cmp_bcs_beq_lea_jmp`: Short code fragment that compares d6 with 6, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to the address in a5, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_beq_lea_moveq_jmp`: Short code fragment that compares d6 with 2, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then loads 1 into d4, then jumps to the address in a4.
- `frag_moveq_jmp_bra_tst_beq`: Short code fragment that loads 2 into d4, then jumps to the address in a4, then loads 3 into d3, then jumps to another point in the code, then loads 1 into d3, then tests d6, then branches if the last result was zero, then loads 9 into d4, then jumps to another point in the code.
- `frag_tst_beq_lea_bra`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bcs_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_lea_jmp_2`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_moveq_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads 8 into d4, then loads 10 into d3, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_lea_bra`: Short code fragment that adds d6 to d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_lea_bra_moveq_move`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to another point in the code, then loads 8 into d4, then loads 2 into d2, then jumps to another point in the code, then loads 12 into d4, then copies 258 to d2, then jumps to another point in the code.
- `frag_tst_beq_moveq_move_lea_jmp`: Short code fragment that tests d6, then branches if the last result was zero, then loads 16 into d4, then copies 4354 to d2, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `copy_bytes_backward_loop`: Adds a long value from d2 to d6, computes a source pointer by adding that offset to the address in a2, then copies bytes backward from the source into the buffer at a2 for d3 iterations using a dbra loop.
- `decode_byte_stream_to_buffer`: Decodes a packed byte stream from a source buffer into a destination buffer, expanding run-length encoded entries: single bytes are copied directly, while two special sentinel bytes trigger reading a repeat count and value to emit repeated bytes.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:AGILE

- `unpack_bitstream_to_chip_memory_2`: Reads a packed bitstream from chip memory starting at the last longword of a data block described by a header table, using two helper routines to refill and extract bits, and writes the decompressed bytes forward into chip memory at address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:FILE.EXE

- `unpack_bitstream_to_chip_memory`: Reads control bits from a packed bit stream using two helper routines (one for bit-buffer refill, one for multi-bit reads) and decodes them into literal bytes or back-references with offset and length, writing the result byte-by-byte downward into chip memory starting at address a fixed address.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `init_display_and_sprite_tables`: Reads two 16-bit values from hardware custom registers into a local table, builds sprite pointer arrays with stride arithmetic in chip memory, parses linked data nodes checking for a magic signature, computes sprite dimensions and counts via multiplication, then iterates over entries calling a subroutine to process each one.
- `decompress_and_initialize_display_system`: Decodes run-length compressed data by reading control bytes from a source buffer: positive values trigger literal byte copies and negative values trigger repeated-byte fills, both writing to a destination in chip RAM.
- `frag_tst_bmi_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a6, then returns.
- `frag_tst_rts`: Short code fragment that tests the memory at an offset from a6, then returns.
- `subtract_bcd_pair_pointers`: Tests a byte in a global variable and branches away if negative, otherwise performs a 32-bit BCD subtraction of the word at a0 minus one from the word at a1 minus one using an SBCD instruction with immediate value 32777, then returns.
- `frag_tst_bmi_subq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a6, then returns.
- `frag_tst_rts_2`: Short code fragment that tests the memory at an offset from a6, then returns.
- `shift_and_copy_word_tables`: Shifts two global word arrays backward by one element each (178 and 40 iterations respectively), saving the first element before overwriting and restoring it at the end.
- `process_mouse_scroll_and_dispatch`: Reads JOY0DAT (mouse port movement) and compares the delta against a stored global byte; if the change exceeds thresholds of 40 or -40 it updates two scroll position variables by plus or minus 23, clamping them at boundaries 97 and 166.
- `blit_screen_with_page_flip`: Tests a page-flip flag in d7; if set, it performs two blitter operations using source addresses offset by 10 from a PC-relative table and destination addresses offset by d5, with control words 12288 and 8192 respectively, then toggles the flip flag and clears a byte at offset 57.
- `blit_four_planes_with_modulo`: Loops four times, each iteration calling a blitter-wait routine then configuring the Amiga blitter with BLTCON0 set to an OR'd value including 2512, full first and last word masks, source pointer from a1, destination pointer from a2, both A and D modulo set to 40, and size from d1.
- `blit_four_planes_no_modulo`: Loops four times, each iteration calling a blitter-wait routine then configuring the Amiga blitter with BLTCON0 set directly from d1, full first and last word masks, source pointer from a1, destination pointer from a2, both A and D modulo set to 0, and size from d2.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then copies 32 to a fixed memory address, then returns.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:SIMPMAIN2.EXE#unpacked

- `frag_bsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `init_chip_display_and_sprites`: Reads two words from chip memory at offsets 2 and 28 into a global table, stores display-list addresses spaced by 10752 bytes apart, fills a 170-entry copper table with incrementing address values and fixed control words, then walks a linked data structure checking for a four-byte signature to extract sprite dimensions and compute row-stride values.
- `copy_run_length_encoded_data`: Decodes a run-length encoded byte stream from a source buffer into chip RAM at address a fixed address, using a count byte for literal runs and a negative count byte to repeat the next byte.
- `test_flag_and_decrement_counter`: Tests a byte at address zero and if non-negative decrements the byte at offset 41 of the structure in a6, otherwise tests the byte at offset 41 and returns.
- `copy_word_arrays_and_fill_table`: Copies 179 words from one global table to another, then copies 41 words between two other tables.
- `handle_joystick_direction_input`: Reads one byte from JOY0DAT and compares it against a stored previous value with a dead-zone threshold of 40; if movement is detected, updates the stored value and adjusts two word-sized position variables by plus or minus 23 depending on direction.
- `blit_screen_with_page_flip_alt`: Tests a page-flip flag in d7; if set, it performs two blitter calls using PC-relative source addresses offset by 10 and destination addresses offset by d5 with control words 12288 and 8192, then toggles the flag and clears a byte at offset 51.
- `blit_four_planes_with_modulo_2`: Loops four times, each iteration calling a blitter-wait routine then configuring the Amiga blitter with BLTCON0 set to the input d2 ORed with 2544, full first and last word masks of 65535, source pointer from a1, destination pointer from a2, modulo values of 40 for both A and D channels, and size from d1.
- `blit_four_planes_no_modulo_2`: Loops four times, each iteration calling a blitter-wait routine then configuring the Amiga blitter with BLTCON0 set directly from d1, full first and last word masks of 65535, source pointer from a1, destination pointer from a2, zero modulo for both A and D channels, and size from d2.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then copies 32 to a fixed memory address, then returns.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address (raw code file, load address unknown)

- `initialize_game_state_and_main_loop`: Initializes the game state structure at a6 with hardware registers, pointers, and default values, then enters the main loop processing input via subroutines and checking CIAA flags.
- `update_sprite_frame_and_swap_pointers`: Decrements a counter at offset 102 of the structure in a6 when a flag at offset 93 is set, then selects a word from a table indexed by that counter and another index at offset 118.
- `blit_sprite_row_strip`: Reads a word at offset 68 of the structure pointed to by a6, shifts it right by four bits and doubles it to compute a byte count, then loads a pointer from offset 0 of that structure; if the computed count is zero it returns immediately.
- `blit_background_scroll_tiles`: Selects base coordinates based on a direction flag at offset 112 of the structure in a6, computes a pixel destination from scroll offsets at 68 and 114, then blits eleven single-line sprite strips followed by two larger rectangular blocks from chip memory to screen bitmaps via the blitter.
- `blit_sprites_via_copper_blt`: Waits for the blitter to be idle by polling DMACONR bit 6, then configures BLTAPTH, BLTDPTH, and BLTSIZE registers to perform multiple single-line transfers of 1 word each from a source table offset by d0 into chip memory at address d1 plus a fixed base.
- `read_joystick_input_state`: Checks a global variable for the magic value a fixed address; if set, reads a word from offset 408 of the structure in a6, otherwise reads JOY1DAT and calls another routine to process it.
- `scramble_d0_bit_permutation`: Masks d0 with 771, derives a shifted copy in d1, XORs them, then rotates and add-extends bytes to produce a permuted result in d0 and d1 before returning.
- `pack_flags_and_shift_values`: Adds d1 to d2, shifts left by 8 setting bit 1 of d2 on carry, shifts d1 left by 8 setting bit 2 on carry, tests bit 0 of d0 to set bit 0 of d2, then combines the shifted values and returns the flag byte in the low word of d0.
- `adjust_position_with_wrap_around`: Reads a longword from offset 22 of the structure in a6, doubles it, then tests bit 23 and bit 1 of the result.
- `advance_object_list_pointers_by_2`: Checks a signed word at offset 222 of the structure in a6; if negative, it walks backward through linked lists at offsets 120/124 and 128/132 using a position value at offset 68 with node strides of 6 and 10 bytes.
- `advance_object_list_pointers_by_position`: Uses a position value at offset 68 of the structure in a6 to walk through two pairs of linked lists stored at offsets 120/124 and 128/132.
- `frag_lea_moveq_tst_beq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 19 into d2, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `initialize_structure_data`: Initializes a data structure with specific values including fixed words, registers, and multiple zero-filled longwords, setting up memory layout for subsequent operations.
- `update_object_pool_slots`: Iterates up to 20 object slots from a command buffer at offset 128 in a6, checking each slot's flags for bit 15 and bit 14 to determine visibility based on the camera position stored at offset 68; qualifying objects are copied into a 46-byte-per-entry pool table starting at a global address.
- `dispatch_object_command_table`: A large jump-table dispatcher that reads a command index from d3 and branches to one of many handlers.
- `process_sprite_table_entries`: Decrements a byte counter at offset 265 of the structure in a6 if nonzero, clears a word at offset 230, then loops 19 times over a table of 46-byte entries.
- `initialize_level_and_handle_transitions`: Copies 22 words and 17 longwords from a fixed table into fields starting at offset 290 of the structure in a6, clearing eight byte fields at offsets 47 through 56.
- `handle_level_transition_state`: Checks a word flag at offset 26 of the structure in a6; if nonzero, decrements a countdown byte at offset 95, resets it to 50 on expiry and calls a routine with a pointer to offset 28.
- `reset_objects_and_clear_inactive_slots`: Calls another routine 500 times in a loop, then stores a pointer to a data table at offsets 128 and 132 of the state structure in a6.
- `load_and_execute_boot_code`: Saves the stack pointer to a global variable at 8098, pushes all registers, calls a copy routine to transfer 12 longwords from chip RAM at a fixed address into WorkRAM, restores registers, then jumps through the saved address to execute the copied code.
- `decompress_fire_chunk_data`: Checks for a four-byte magic tag at the start of the input buffer; if absent, copies 120 bytes from the source into a stack buffer and returns.
- `frag_moveq_rol_move_dbra_rts`: Short code fragment that loads 3 into d1, then rotates d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `frag_add_beq_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then returns.
- `shift_bits_with_carry_chain`: Loops d0 times, shifting d7 left by one bit each iteration and using addx to propagate the carry from a previous overflow.
- `frag_moveq_bsr_subq_bpl_rts`: Short code fragment that loads 1 into d0, then calls another routine, then subtracts 1 from d1, then branches if the last result was not negative, then loads 0 into d0, then returns.
- `decode_run_length_bytes`: Decodes run-length encoded data by iterating over entries indexed through a table in a2, calling a helper routine with type codes (1, 2, or 7) and an index derived from each entry.
- `update_text_scroll_state_2`: Decrements a countdown byte at offset 153 of the structure in a6; when it reaches zero, copies 32 words from a pointer at offset 336 into a global table and calls another routine.
- `advance_animation_frame_state`: Tests a byte at offset 262 of the structure in a6 and returns if nonzero.
- `render_combination_screen_state`: Checks two state bytes at offsets 172 and 176 of the structure in a6, returning if both are zero.
- `update_text_scroll_state`: Reads a state byte at offset 156 of the structure in a6 and branches on it.
- `update_player_physics_movement`: Reads input bits, updates horizontal velocity at offset 222 with acceleration of 32 or 8 and clamps to a limit from offset 226, then applies the velocity to the position at offset 64 with boundary checks against offsets 70, 72, and 292.
- `initialize_sprite_table_and_check_flags`: Fills 16 word entries in a PC-relative table by alternating two constant values (12550 and 259).
- `compute_sprite_display_addresses`: Reads a pointer from offset 348 of the structure in a6, adds an offset from a2, then computes two screen positions by subtracting a scroll value at offset 68 and adding constants 128 and 52.
- `update_timed_sprite_positions`: Checks a byte at offset 240 against 255 and manages a countdown at offset 241, incrementing and masking offset 240 with 7.
- `check_zone_collision_and_tile_flags`: Checks whether a position value at offset 64 of the structure in a6 plus 8 falls within an X-range from a zone table pointed to by offset 120, iterating entries until past the end pointer at offset 124; on overlap it computes a Y-offset using a signed byte at offset 228, stores the result at offset 67, and sets collision-related fields at offsets 232-236 and 228 accordingly.
- `compute_sprite_y_offset`: Reads a base value from offset 246 and an index from offset 266 of the structure in a6, then branches on flags at offsets 232, 237, and 144 to select among several paths.
- `process_player_state_machine`: A large state handler that reads input bits from d0 and manages multiple state variables at offsets 222 through 276 of the structure in a6.
- `dispatch_state_machine_handler`: Tests a flag at offset 172 of the structure in a6 and branches if set, otherwise reads a word at offset 104 to select a handler via two jump tables: one for non-negative values indexed directly, and one for negative values masked with 127.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_tst_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `frag_move_addi_tst_bne_lea_addq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then adds 12 to d1, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a1, then adds 8 to d0, then jumps to another point in the code.
- `frag_lea_bsr_move_bset_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies the memory at an offset from a6 to the memory at an offset from a0, then sets bit 15 of the memory at an offset from a6, then returns.
- `frag_lea_move_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies d0 to the memory at an offset from a6, then returns.
- `frag_lea_tst_beq_rts_2`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `spawn_object_on_fire_button`: Tests bit 7 of the byte at offset 145 and checks that a word at offset 266 is zero.
- `frag_lea_tst_bne_move_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was not zero, then copies 6 to the memory at an offset from a6, then returns.
- `frag_lea_tst_beq_rts_3`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `test_flag_and_load_coordinates`: Tests a byte at offset 232 of the structure in a6, branching if nonzero.
- `frag_lea_subi_bsr_move_bset_rts`: Short code fragment that loads the address of a location in the code into a1, then subtracts 16 from d0, then calls another routine, then copies the memory at an offset from a6 to the memory at an offset from a0, then sets bit 15 of the memory at an offset from a6, then returns.
- `frag_lea_move_bne_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies the memory at a1 to d0, then branches if the last result was not zero, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a6, then returns.
- `update_sprite_position_and_flags`: Checks a word at offset 18 of the structure in a1 and compares a coordinate from offset 2 against a boundary derived from offset 64 of the structure in a6, adjusting an offset-8 field by 2 and clearing offset 16 when within range.
- `manage_sprite_display_and_blitter_setup`: Checks multiple state flags at offsets 146, 232, 222, 226, 262, and 245 of the structure in a6 to decide whether to update sprite positions.
- `dispatch_player_state_machine`: Reads the byte at offset 20 of the structure in a6, sign-extends and doubles it twice to form an index into a jump table, then performs an indirect jump through that table.
- `modify_flags_and_copy_table_entry`: Masks a longword through pointer a4, sets bits in a status byte at offset 390 of the structure in a6, toggles a bit in the byte pointed to by a2 with pre-decrement, and ORs a constant into the base of the structure in a6.
- `store_constant_and_adjust_position`: Stores the value 5 into the byte at offset 157 of the structure in a6, then reads a byte from offset 145 and tests bit 2.
- `modify_position_data`: Updates position-related data based on bit tests and conditional comparisons, then calls another routine to process the updated values.
- `manage_counter_loop`: Decrements a counter and manages loop control flow, updating memory values and performing arithmetic operations based on comparison results.
- `decrement_timer_and_check_scroll_boundary`: Stores 5 into offset 157 of the structure in a6, decrements a byte counter at offset 214, and reloads it with 50 when it goes negative.
- `frag_cmp_beq_moveq_addq_rts`: Short code fragment that compares d0 with the memory at an offset from a6, then branches if the last result was zero, then loads 0 into d0, then adds 4 to a7, then returns.
- `initialize_pointers_and_clear_fields`: Loads two PC-relative addresses into a0 and a1, stores the address from a1 into offset 8 of the structure pointed to by a0, clears a word at offset 16 of that structure, and clears the byte at offset 170 in a6.
- `frag_movea_move_bsr_lea_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 32768 to the memory at an offset from a0, then calls another routine, then loads the address of a location in the code into a0, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then copies 150 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies 1280 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then returns.
- `decrement_bcd_timer_counter`: Masks the status register to restore interrupts, then reads the BCD byte at offset 46 of the structure in a6 and adds 5 using abcd.
- `frag_addq_rts`: Short code fragment that adds 2 to the memory at an offset from a6, then returns.
- `frag_move_btst_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d2, then tests bit 1 of d2, then branches if the last result was zero, then clears the memory at an offset from a6, then copies 8 to the memory at an offset from a6, then returns.
- `subtract_bcd_digit_and_check_limit`: Loads a word from offset 180 of the structure in a6 into d0, sets d1 to 1, tests bit 2 of d2, and if clear performs an sbcd subtraction of d1 from d0.
- `add_bcd_value_and_check_limit`: Tests bit 3 of d2; if clear it skips ahead.
- `frag_movea_move_moveq_bsr_addq_rts`: Short code fragment that copies the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to d0, then loads 64 into d1, then calls another routine, then copies a0 to the memory at an offset from a6, then adds 2 to the memory at an offset from a6, then returns.
- `frag_tst_beq_movea_bne_clr_move_subq_rt`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then subtracts 4 from a7, then returns.
- `check_distance_and_dispatch_state`: Computes the absolute difference between a word at offset 2 of the structure in a0 and a word at offset 64 of the structure in a6, adding 8 if negative.
- `manage_state_machine_transitions`: A multi-entry dispatch routine that performs several distinct operations depending on which entry point is reached.
- `compute_scroll_position_from_distance`: Masks d3 with 15 to index into a PC-relative word table loaded into d1.
- `compute_object_vertical_offset`: Reads a word from a table indexed by the low nibble of d3, subtracts it from a value at offset 64 of the structure in a6, and compares the result.
- `initialize_object_position_and_lists`: Pushes d0 and d1 onto the stack, calls a helper with direction parameters, then checks offset 286 of the structure in a6.
- `reset_state_and_blit_screen`: Clears numerous fields in the structure pointed to by a6 at offsets including 92, 94, 100, 144, 174, 176, 170, 264, 222, 266, 232, 34, and 36.
- `check_level_transition_triggers`: Reads the current level number from offset 64 of the structure in a6 and compares it against four range entries in a lookup table; if the level matches, checks the vertical position at offset 66 to determine whether the player has reached the top or bottom boundary, then sets the position to a fixed value (129 or -30) and branches to a screen-clearing and blit routine.
- `update_bcd_countdown_timer`: When the 16-bit value at offset 64 of the structure in a6 falls within the range 2558 to 2814, initializes a BCD countdown timer (tens byte at offset 253 set to 96 decimal, units byte at offset 254 set to 50) along with several other state fields on first activation.
- `clear_and_set_sprite_priority_fields`: Calls a search routine for each of 9 entries in a table at offset 396 of a6, advancing by 10 bytes per entry.
- `search_table_and_clear_entry`: Loads a PC-relative table address into a1, sets d1 to 19 as a loop counter, and copies a0 into d2.
- `toggle_bitfield_entries_by_index`: Multiplies d0 by 5 to index into a PC-relative table, then loops 4 times reading a byte offset from that table and toggling bit 0 of the byte at that offset within the structure in a0.
- `search_table_clear_entry_word`: Loads a PC-relative table address into a1, sets d1 to 19 as a loop counter, and copies a0 into d2.
- `configure_blitter_for_display_list`: Extracts the lower nibble of a word at offset 68 of a6 into offset 118, then iterates over 21 display-list entries checking flags and calling a blitter setup routine for qualifying entries.
- `configure_blitter_operations`: Reads source pointer, dimensions, and coordinates from a parameter block in a0, adjusts them against lookup tables for blitter mask selection and clipping, then writes BLTCON0, BLTAMOD, BLTBMOD, BLTCMOD, BLTDMOD, BLTAPTH, BLTBPTH, BLTCPTH, BLTDPTH, and BLTSIZE registers at chip memory base.
- `or_combine_four_word_tables`: Loops 2703 times, reading one word from each of four source tables at offsets 0, 4288, 8416 and 12544 bytes from a base in a1, OR-ing the four values together, and writing the result to a fifth table at offset 10880 bytes from the same base.
- `blit_display_list_entries`: Reads a linked list of blit descriptors from a pointer in a global variable, setting BLTAPTH, BLTDPTH, BLTAMOD, BLTDMOD and BLTSIZE for each entry until a negative long is encountered; after the loop it swaps two pointers in the global structure.
- `initialize_blitter_and_fill_bitmap`: Writes to Custom chip registers to set up blitter DMA (disabling all channels, setting BLTDMOD to 36, BLTDPTH and BLTSIZE), waits for the blitter via DMACONR bit 6, then calls a color-register writer.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 27 into d0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `blit_single_fixed_block`: Disables blithog mode, sets BLTCON0 to 26-bit planemask mode, computes a source address by adding d0 to a fixed base, and triggers a single blit of width 2 pixels and height 25 rows from that source to a fixed destination.
- `render_multibitplane_font_characters`: Copies font glyph data from a table into eight chip-memory bitplanes spaced 160 bytes apart, using loops that extract nibbles via rotate-and-mask to index into the font pattern table.
- `fill_bitplane_mask_and_setup_blitter`: Toggles bits in memory pointed to by a4 and a6-1 using a modified d0, writes d0 to offset 50 of a0, then fills 27 rows of chip memory at 160-byte intervals with either zero or -1 based on a counter at offset 208 of a6.
- `copy_spread_byte_table`: Copies 37 individual byte values from a fixed source table at 40-byte intervals into the buffer pointed to by a1, writing each byte at matching offsets spaced 40 bytes apart in the destination.
- `clear_bitmap_rows_by_count`: Calls another routine to set up a base pointer, then tests a byte at offset 54 of the structure in a6 for nonzero.
- `blit_with_dma_wait_retry`: Sets up a blit from a fixed source to a fixed destination with width 1 and height 31, then polls DMACONR bit 6; if the blit is still busy it re-issues the same blit setup with a slightly different destination address before returning.
- `blit_selecting_destination_by_flag`: Disables blithog mode, sets BLTCON0 to 26-bit planemask mode, then tests a byte at offset 42 in the global structure; if nonzero it selects one fixed destination address for the blit, otherwise it selects a different one, both with width 1 and height 31.
- `render_sprite_with_optional_label`: Polls DMACONR bit 6 until the blitter is idle, then sets up blits using addresses from a PC-relative table indexed by d0.
- `render_font_string_to_bitmaps`: Reads characters from a null-terminated string in a0, converts each to an index into an 8-byte font table, and writes the 8 bytes of pattern data into eight destination rows spaced 160 bytes apart; also contains a second path that decodes nibbles from d0 and renders up to four characters in a loop.
- `copy_two_nibble_font_rows`: Extracts the high and low nibbles of d0, adds 16 to each to form font-table indices, then copies 8 bytes of pattern data from the font table into two sets of eight destination rows spaced 160 bytes apart from a0.
- `init_custom_and_copy_palette`: Disables interrupts and DMA, sets display control, installs a coprocessor list pointer, configures CIA data direction registers and interrupt control, sets two vector table entries, enables DMA with specific channels, calls a sub-routine, then restores the interrupt mask and copies sixteen words from a source table to a destination in chip RAM.
- `toggle_flag_and_call_dispatch`: Tests a global word and if zero inverts it, then makes three calls through fixed absolute addresses passing different address pointers in a0, writes a constant to the result, and jumps to another fixed address with a pointer in a0.
- `initialize_coppper_and_display_registers`: Stores pointers to two data tables into a structure at offsets 12 and 16 of the pointer in a6, fills each with -1, then clears 22 words spaced 46 bytes apart starting from a third table.
- `handle_cia_keyboard_interrupt`: Handles a CIA-A keyboard interrupt by reading the data register, rotating and inverting the scan code into a global byte at offset 147, clearing bit 6 of CIA-CRA, then searching a table of eight entries to set or clear the corresponding bit in a global byte at offset 409 before returning from exception.
- `frag_movem_move_lea_addq_bsr_jsr_rte`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then loads the address of a location in the code into a6, then adds 1 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `check_channel_identifier_and_mode`: Reads the signed byte at offset 147 of the structure in a6 into d0; if it is not positive, returns immediately.
- `dispatch_blit_and_text_render`: A multi-entry routine dispatched by value in d2.
- `write_chip_color_registers`: Writes five bytes from a source table into chip registers spaced 160 bytes apart, either filling the low nibble (masking with 15) or the high nibble (shifting right by 4 and masking with -16), selecting the half based on bit 0 of d1 and the register offset from d1 shifted right by 1.
- `frag_move_rts_2`: Short code fragment that copies a0 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6 (2 times in a row), then copies 15 to the memory at an offset from a6, then returns.
- `decrement_bcd_digit_counters`: Manages a countdown timer in the structure at a6, reloading and decrementing counters when they reach zero, then loops over 32 entries comparing each source word against its destination word digit by digit in BCD (hundreds, tens, ones), incrementing or decrementing the destination to match the source depending on the sign byte at offset 286.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_disk_and_check_input`: Calls an address loaded from a fixed location, then reads bytes and words from a1 into registers d0, d1, and d2 before calling another routine with those values.
- `run_nested_loop_with_bit_checks`: Calls several subroutines in sequence within nested loops controlled by d1 (counting to 12) and d2 (decremented via dbra).
- `frag_lea_move_ori_andi_rts`: Short code fragment that loads the address of a location in the code into a0, then copies d0 to the memory at a0, then merges 136 into the memory at an offset from a2, then masks the memory at an offset from a2 with 247, then returns.
- `configure_hardware_and_wait`: Modifies several registers in the CIA and Custom chips, including setting bits in CIAB_PRB and CIAB_CRA, then waits in a loop until bit 5 of CIAA_PRA is cleared.
- `deinterleave_bitfield_checksum`: Loops over 128 pairs of longwords from a table indexed by d1 multiplied by 1028, extracting even bits with mask a fixed address, shifting and combining them into a word written to the buffer at a0, while accumulating an XOR checksum; if the final 16-bit checksum is nonzero it rewinds a0 by 512 bytes, calls another routine, and retries.
- `frag_move_andi_beq_rts_3`: Short code fragment that copies a location in the code to the memory at an offset from a1, then copies 38940 to the memory at an offset from a1 (2 times in a row), then copies the memory at an offset from a1 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a1, then copies 16384 to the memory at an offset from a1, then returns.
- `scroll_display_with_direction`: Computes a difference between two halved 16-bit values; if negative, sets bit 1 of the byte at offset 256 from the pointer in a2 and negates the difference, then loops calling another routine that many times before clearing bit 1.
- `frag_andi_btst_bne_ori_rts`: Short code fragment that masks the memory at an offset from a2 with 251, then tests bit 0 of d0, then branches if the last result was not zero, then merges 4 into the memory at an offset from a2, then returns.
- `set_hardware_registers`: Clears and then sets bit 0 of a byte at an offset of 256 from a pointer, writes two bytes to offsets 1024 and 1280 from that pointer, and then waits in a loop until bit 0 of a byte at offset 2304 is set.

### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)[cr AGL][t +3 Schlappi].adf:an address (raw code file, load address unknown)

- `dispatch_boot_entry_points`: Contains four branch targets that each set up a stack frame, load a fixed address into a7, call an initialization routine with a parameter derived from d0, and then either return or proceed to further setup.
- `frag_move_clr_tst_rts_lea`: Short code fragment that copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then tests d0, then returns, then loads the address of a fixed memory address into a7, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `run_boot_and_level_init`: Raises the interrupt priority to 7, sets the stack pointer, then calls a sequence of initialization routines including disk loading, memory clearing, and custom chip setup.
- `copy_chip_memory_blocks_and_blit`: Loads an address into a0, sets d0 to 3, and calls a blit helper.
- `copy_memory_blocks`: Copies memory blocks between different address spaces in a loop, transferring data from one location to multiple destinations with specific offsets.
- `load_disk_and_check_memory_tag`: Loads an address into a0 and calls a routine, then loads another table address and calls a second routine.
- `initialize_and_load_disk_track`: Stores a0 into a structure field at offset 12 from a6, sets fields at offsets 20, 16, and 22, calls another routine, then loads two source addresses and branches to a third routine; alternate paths call the first routine again or reset DMA and interrupt registers at offsets 154 and 150 of the Custom chip base before jumping through an absolute vector at offset 1284 in fast RAM.
- `execute_sprite_command_stream`: Reads a command byte stream pointed to by offset 12 of the structure in a6, dispatching on opcodes: values below 3 call a sub-routine with a data byte, opcode 3 stores a byte as a counter at offset 16, opcode 4 blits two 18-by-18 pixel blocks from a source table to chip memory offsets and another offset via a blitter helper, opcode 5 sets a countdown at offset 22 and updates the stream pointer then returns.
- `load_level_data_and_run_frame_loop`: Indexes into a jump table by d0, loads a data pointer and size from the table entry, stores them at offsets 32 and 34 of the structure in a6, then calls a copy routine with those values.
- `advance_sprite_animation_frame`: Advances the current animation frame of a sprite structure pointed to by a5, cycling through frames based on the current frame index stored at offset 0 and the last frame index at offset 2.
- `init_level_blitter_strips`: Calls a blit helper twice with 36-pixel-wide, 50-row strip parameters (blitter modulo of 36 decimal, source and destination row lengths of 8192) using two different source pointers derived from a global pointer.
- `frag_move_clr_rts`: Short code fragment that copies d0 to the memory at a5, then clears the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then copies a2 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then returns.
- `setup_sprite_blit_transfers`: Processes two sprite command streams from structures at offsets 48 and 74 of the structure in a6, then configures and performs two blit transfers of 36-pixel-wide strips between a source pointer loaded from the structure in a6 (offset 4) and a destination at chip memory offset 26116, using a minterm of 2544 with full-word masks, enabling DMA for each transfer.
- `process_sprite_command_stream`: Reads opcodes from a command stream pointed to by offset 10 of the structure in a5, dispatching on values 3 through 11 to modify fields such as animation frame at offset 4, delay counter at offset 20, and flag at offset 18.
- `build_sprite_double_pointer_pair`: If the row count in d2 is zero it falls through to store pointers; otherwise it builds two 16-bit-per-word display lists starting at a1 and a1+72, each entry packed as a high byte from d1 plus low bytes copied from four interleaved planes in the source buffer at a0 (stride 40 bytes per row), with bit 7 set on the second list's first word.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was zero, then returns.
- `frag_move_clr`: Short code fragment that copies a0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6 (2 times in a row).
- `blit_tiles_and_wait_for_dma`: Calls a helper routine, then performs two blitter transfers of 10-by-10 regions from chip RAM to addresses in the a fixed address and a fixed address ranges.
- `execute_sprite_script_commands`: Reads opcodes from a script buffer pointed to by offset 12 of the structure in a6 and dispatches them: opcode 0 advances the row counter at offset 18 by 8, opcodes 1-2 call a helper routine, opcode 3 stores a byte into the tile index at offset 16, opcode 4 calls another subroutine, opcode 5 sets the active flag at offset 22 and returns.
- `read_input_and_update_fire_status`: Calls another routine to get an input value; if the result equals 64 it writes a constant to a global variable and returns zero, otherwise stores the value at offset 38 of the structure in a6.
- `process_input_without_global_write`: Calls another routine to get an input value; if the result equals 64 it returns zero immediately, otherwise stores the value at offset 38 of the structure in a6.
- `clear_bitmap_memory_regions`: Calls another routine, then loops 2000 times zeroing four-byte values at offsets 8192, 16384, and 24576 from two base pointers in chip RAM while advancing both pointers.
- `update_color_values`: Updates color values in a loop by comparing and modifying bytes from two memory locations, then copies updated values between memory regions based on a counter.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then jumps to another point in the code.
- `clear_table_and_dispatch_command`: Clears 16 consecutive 16-bit words starting from a table in PC-relative memory using a loop.
- `frag_asl_move_lea_movea_rts`: Short code fragment that shifts d0 left by 2, then shifts d1 left by 2, then copies a1 to the stack, then loads the address of a location in the code into a1, then copies a location in the code to the memory at a1, then copies the top of the stack to a1, then returns.
- `render_pixel_pattern`: Calculates memory addresses based on input parameters and global variables, then writes pixel pattern data to memory locations using bitwise operations and a loop that processes 8 rows of data.
- `init_custom_and_chip_ram`: Initializes the custom display registers, sets up a coprocessor list in chip RAM, enables interrupts and DMA, then clears three regions of chip memory by looping two thousand times writing zeros at offsets from two base pointers.
- `frag_clr_move_andi_lsl_bchg_st_rts`: Short code fragment that clears d1, then copies a fixed memory address to d0, then copies d0 to d1, then masks d1 with 65520, then shifts d1 left by 8, then copies d1 to the memory at a6, then flips bit 7 of d0, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `handle_vertical_blank_interrupt`: Checks a global flag and returns if already set, otherwise saves registers and decrements two countdown timers in the structure at a fixed base address.
- `blit_three_strips_via_dma`: Saves a5 on the stack, sets DMACON to 33792 to enable DMA, configures blitter first-word-low and last-word-low masks to 65535, writes d0 into BLTAMOD and d1 into BLTDMOD, sets BLTCON0 to 2544 with BLTCON1 cleared, then calls a helper routine three times advancing both a0 and a1 by d3 and d4 between calls.
- `blit_sprite_strip`: Stores source pointers and a counter into a structure at offsets 80, 84, and 88 of the base register, then returns.
- `frag_move_rts_3`: Short code fragment that copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5 (2 times in a row), then copies d2 to the memory at an offset from a5, then returns.
