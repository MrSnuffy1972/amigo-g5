# Game 6144 (crack down (1990)(u. s. gold)[cr acc]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06144). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901472 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 47 raw-word lines |
| Functions named and described | pass, 194 of 194 named (0 author symbols), 194 of 194 described (40 by rule, 142 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 224 of 224 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 520708 bytes, 145 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7797 of 7805 instructions identical in start and length, 8 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 3280 |
| data | 665789 |
| padding | 2283 |
| unused | 229888 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:Type | 2 | 188 | 5 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:part1 | 1 | 155 | 3 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:part2 | 1 | 156 | 3 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3 | 1 | 178 | 6 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:acc1 | 2 | 119 | 3 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:crackd.fix | 6 | 230 | 17 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:bootblock | 1 | 112 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 87 | 6 |
| Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3#unpacked | 1 | 6580 | 145 |

## Cases handled

- runtime segment an address (play-lgpwide): 52 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part1: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (237116 -> 262144 bytes) but only 0 of 124 sampled windows are in reference RAM: not used
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part2: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (202108 -> 225280 bytes) but only 0 of 98 sampled windows are in reference RAM: not used
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 Pro (xfd), 159496 -> 520708 bytes), 94 of 94 windows confirmed in reference RAM, loaded at an address: recovered as u8
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:acc1: Mega Cruncher 1.2 (xfd) stream found by ancient scan (19024 -> 29896 bytes) but only 0 of 12 sampled windows are in reference RAM: not used
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:crackd.fix: Imploder (xfd) stream found by ancient scan (2508 -> 5156 bytes) but only 0 of 2 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part1: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part2: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- crack down (1990)(u. s. gold)[cr acc]/Crack Down (1990)(U. S. Gold)[cr ACC].adf:acc1: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 520708 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Crack Down (1990)(U. S. Gold)[cr ACC].adf:crackd.fix

## Copy protection found

- none found

## Functions


### Crack Down (1990)(U. S. Gold)[cr ACC].adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `poll_input_with_timeout_check`: Tests a global flag at offset 612 of the structure in a2; if nonzero it computes an address from offset 124 of a4 shifted right by two bits and calls a routine via a5 with type 16 against the pointer at offset 296, then calls again with the pointer at offset 216.
- `read_input_until_terminator`: Reads a value from the address in a1 by calling a routine via a5 with type 16 and the pointer at offset 224 of the structure in a2 as a4.
- `free_paired_resource_handles`: Tests two global fields at offsets 604 and 608 of the structure in a2; for each nonzero field it passes that value as d1 with type 12 to a routine via a5, freeing both the handle at offset 244 (or 248) and its pair at offset 252 (or 256).

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:part1

- `decompress_bitstream_into_bitmap_2`: Decompresses a bitstream into a bitmap by first copying literal bytes from a source table into the destination buffer, then entering a loop that reads variable-length codes via a bit-fetching helper routine.
- `store_byte_and_branch`: Pops a long from the stack into d0, stores its low byte in d7 and as a word at (a5), sets the condition code register to decimal 16, rotates d0 right through extend by one bit, and returns.
- `decompress_bitstream_into_bitmap`: Reads bits from a compressed source in d0, calling another routine to fetch the next 32-bit word when all bits are exhausted.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:part2

- `decompress_bitstream_into_bitmap_3`: Decompresses a bitstream into a bitmap buffer by first copying bytes from a source table, then reading variable-length codes via a bit-fetching subroutine to decode literal pixels and back-references (offset/length pairs) into the destination buffer using a stack of compressed data words.
- `store_byte_and_branch_variant`: Pops a long from the stack into d0, stores its low byte in d7 and as a word at (a5), sets the condition code register to decimal 16, rotates d0 right through extend by one bit, and returns.
- `extract_bits_from_bitstream`: Reads one bit at a time from the 32-bit value in d0 by shifting right and testing for zero; when all bits are exhausted it calls another routine to refill d0 with the next word, accumulating each extracted bit into d2 via addx.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3

- `frag_lea_moveq_move`: Short code fragment that loads the address of a fixed memory address into a6, then loads 0 into d7, then copies 32767 to d0, then copies d0 to the memory at an offset from a6 (4 times in a row), then copies 135 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `copy_chip_code_and_jump`: Raises the interrupt priority to level 7 via sr, sets the stack pointer to chip RAM at address 768, then copies 645 bytes from a local table into chip RAM starting at a fixed address in a dbra loop.
- `process_fill_byte_command`: Reads bytes from a source buffer pointed to by a1, and when it encounters a command byte of 137 (141), fills a count+1 repetitions of the following value byte into a table at absolute address 1276.
- `decode_arithmetic_coded_symbols`: Decodes arithmetic-coded symbols by reading variable-length bit fields via a bit-fetch helper, mapping them through a Huffman-like tree with offsets up to 265 and 273 into symbol indices, then copies each decoded byte from a lookup table at offset 49033 backwards into the output buffer pointed to by a2.
- `store_byte_and_branch_wide`: Pops a long from the stack into d0, stores its low byte in d7 and as a word at (a5), sets the condition code register to decimal 16, rotates d0 right through extend by one bit, and returns.
- `decode_arithmetic_bitstream`: Decodes an arithmetic-coded bitstream by repeatedly shifting a 32-bit range register right and calling a bit-fetch routine when it reaches zero, accumulating decoded bits into d2 over a loop of d1 iterations.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:acc1

- `decode_rle_compressed_data`: Decodes RLE-compressed data from a source table into a destination buffer, using a bitstream-driven opcode scheme: opcodes are read via a helper that fetches shifted bit words, and depending on the decoded value the routine either copies literal bytes (8 bits at a time), performs a run-length expansion by repeating a byte, or copies a back-reference from earlier in the output buffer.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:crackd.fix

- `execute_init_and_free`: Calls an initial routine and a loop that executes a function pointer from a global variable, then clears a value at an offset from a pointer and returns a concatenated register value.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `process_two_linked_entries`: Loops twice (counter in d5 compared against 2), each iteration calling a function pointer in a4 three times while advancing a1 by decimal 1815 between the first and second calls.
- `process_linked_list_entries`: Loops through entries by calling another routine to read values from a data stream.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_arithmetic_coded_block`: Decodes one arithmetic-coded block by reading a literal count and mode bytes from an inline table, then copying that many literal bytes backward from the compressed stream at a0 into the output buffer ending at a2.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_arithmetic_bitstream_symbol`: Reads bits from the backward-growing bitstream at a0 by shifting d1 left and pulling in new bytes when the carry is clear, using those bits as binary decisions against cumulative frequency thresholds in a table indexed by d7.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_arithmetic_compressed_stream`: Reads bits from a backward-growing bitstream pointed to by a0, using them as binary arithmetic coding decisions against a cumulative frequency table indexed by a symbol index in d3.
- `decode_rle_compressed_block`: Decodes one RLE-compressed block by reading a count byte from the compressed stream, then either copying literal bytes or expanding a repeated byte pattern (shifted left into d1) into the output buffer pointed to by a3.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:bootblock

- `boot_block_entry_point`: Checks for a magic signature at a data address, saves all registers, sets task fields, opens libraries via an exec library call, verifies the result, searches chip memory for a specific word value, copies 32 longwords to a new stack area, and jumps through a vector table entry.
- `open_libraries_and_install_vectors`: Opens disk.resource, dos.library, and intuition.library via the exec library base, checks for a successful result, copies 32 longwords from a code table to chip memory at address a fixed address, stores that address into a field of the exec library structure, calls another routine, and jumps to an absolute address in the kick ROM region.
- `frag_clr_lea_move`: Short code fragment that clears the memory at an offset from a6, then loads the address of a location in the code into a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then copies a0 to the memory at an offset from a6.
- `store_inverted_checksum_of_block`: Sums 24 words of a block starting at a fixed offset and stores the bitwise inverse of the sum in the following word.
- `check_disk_res_header`: Checks if bytes at offsets 26 and 30 of the structure in a1 match 'disk' and '.res'. If they do, it copies data from the structure into a local buffer, adjusts a pointer stored at offset -490 within the source structure to point to the new location, and jumps to an address loaded from a global variable.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies an address to d0, then copies d0 to the memory at a1 (advancing a1) (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_lea_moveq_tst_beq_subq_addq_dbra_r`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then adds 8 to a0, then loops back while counting down d0, then returns.
- `configure_dma_from_descriptor`: Looks up two descriptor tables indexed by d0 and d1 scaled by 8, compares a priority byte from the second table against the first, and conditionally jumps to another routine if the existing priority is higher.
- `setup_audio_dma_channels`: Loads the custom chip base address into a0, sets DMACON to enable audio DMA, then loops four times calling another routine to configure each of four audio channels.
- `configure_audio_channels`: Sets up audio channel control values in a structure pointed to by a0, writing constants to offsets 150, 154, and 156, then conditionally updates fields of a secondary data structure at a1 based on bitwise AND between a mask parameter d1 and a global value at offset 30 of the a0 structure.

### Crack Down (1990)(U. S. Gold)[cr ACC].adf:part3#unpacked

- `initialize_game_system`: Clears global state, enables custom chip interrupts and DMA, installs interrupt handlers for joystick and disk events, then enters a main loop that polls input flags and calls sub-routines to update game logic.
- `handle_joystick_input_interrupt`: Saves all registers, acknowledges interrupt request bit 5 in the custom chip, reads joystick data from offsets 10 and 12 of the custom chip through a bit-manipulation subroutine, tests CIAA_PRA bits 6 and 7 to set fire-button flags at offsets 20 and 21 of a global structure, increments a frame counter, then calls two other routines conditionally before restoring registers and returning from exception.
- `init_blt_and_set_bltsize`: Writes four 32-bit values into a table at a fixed address, each incremented by 8000, then sets BltSize and BltCon0 registers for blitting with source and destination pointers from a1 and a2.
- `blit_four_sprite_rows`: Waits for the blitter to be idle by polling bit 6 of DMACONR, then sets BLTAFWM and BLTALWM to 65535, BLTCON0 to 4042, configures A/B/C/D modulo and path registers from d1, d2, a1, a2, and a3, writes BLTSIZE from d0, advances source pointers by d3 and d4, and repeats the blit setup three more times with updated addresses for a total of four rows.
- `pack_three_bits_into_word`: Adds d1 to d2, shifts left by 8 and tests carry to set bit 1 in d2, shifts d1 left by 8 and tests carry to set bit 2 in d2, shifts d0 right by 1 and tests carry to set bit 0 in d0, then ORs d1 into d0, swaps d0, moves d2 into d0, and returns the packed result.
- `blit_two_sprite_passes`: Waits for blitter idle via DMACONR bit 6, clears BLTCON1, sets BLTAFWM and BLTALWM to 65535, configures A/B/C/D modulo registers from d1 and d2, writes BLTCON0 as 4094, computes three source addresses by adding d3 successively to a1, loads BLTAPTH/BLTBPTH/BLTCPTH/BLTDPTH and BLTSIZE, then waits again and performs a second blit with BLTCON0 set to 3580 using updated path pointers before returning.
- `perform_bit_manipulation_on_word`: Masks d0 with 771, copies to d1, shifts d1 right by 1 and clears bit 7, XORs d1 into d0, then performs a sequence of roxr and roxl operations shifting bits across the d0/d1 boundary to produce a transformed result in d0 before returning.
- `handle_disk_change_interrupt`: Clears the CIA-A interrupt request, reads the disk data register from offset 3072 of a hardware base at a fixed address, toggles CIA-A control register bits to reset the floppy timer and motor, then compares the inverted-and-rotated data byte against a global variable at 59052, clearing or updating it if they differ.
- `blit_copper_list_to_chip`: Sets up the blitter with full first/last mask words, then copies multiple copper list segments from chip memory at a fixed address plus a table offset into four interleaved destination buffers in chipset fast RAM (6400-byte stride), waiting for each blit to complete by polling DMACON bit 6 before starting the next.
- `search_table_for_value`: Loops up to 160 times searching a word table at an offset from a base address for a target value, storing the match index in a global variable and clearing another if the difference exceeds 70.
- `decompress_and_load_chip_data`: Checks that a global flag at offset 32 is nonzero and that d0 is between 30 and 108 decimal; if so, computes a source address in chip memory using the value in d0 scaled by 6144, then loops copying words from that source to a destination buffer pointed to by a1 for up to 1536 iterations per row across multiple rows controlled by d1.
- `frag_andi_nop_ori_move_dbra_rts`: Short code fragment that masks the memory at an offset from a2 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a2, then copies 8000 to d4, then loops back while counting down d4, then returns.
- `update_joystick_port_and_compare`: Writes to the CIA A parallel register, sets three word values at offsets 126, 150, and 158 of a structure in a0, then compares two position values (from d0 and a global variable) each shifted right by one.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.
- `frag_move_andi_btst_bne_ori_rts`: Short code fragment that copies the memory at an offset from a2 to d2, then masks d2 with 251, then tests bit 0 of d0, then branches if the last result was not zero, then merges 4 into d2, then copies d2 to the memory at an offset from a2, then returns.
- `decompress_chip_memory_data`: Sets up a structure in a0 with a pointer to chip memory at address a fixed address and writes control words to offset 36, calls another routine, then checks for a magic value of 18057 at the start of chip data.
- `decompress_tile_data_to_table`: Reads compressed tile data from a source table, decompresses it into a temporary buffer at chip memory address an address, then copies the result into an output table at chip memory address an address.
- `copy_word_data_with_stride_expansion`: Loops four times, each iteration copying 16 words from source pointer a3 to destination pointer a4, advancing the destination by 4 bytes per word (stride of 4) instead of 2, then advancing the destination an additional 64 bytes past the last write.
- `frag_moveq_move_asl_movea_adda_rts`: Short code fragment that loads 0 into d3, then copies the memory at a5 (advancing a5) to d3, then shifts d3 left by 7, then copies a2 to a3, then adds d3 to a3, then returns.
- `parse_command_byte_stream`: Reads bytes from a buffer in a3 until a zero terminator, dispatching on each byte value: values at or above 64 are shifted left by 4 and used as an index into a table for a subroutine call with pointer adjustment; special values 193, 194, and 195 advance a pointer by 640 bytes or load a callback address from a jump table.
- `look_up_table_entry_and_compute_address`: Doubles d1 as a word index into a lookup table at chip address 61076, loads the resulting word value, then checks it against 1840.
- `invoke_callback_for_each_sprite_slot`: Repeatedly reads a byte from the buffer in a1 into d0, calls the routine pointed to by a2 via jsr, then advances a0 by 40 bytes.
- `frag_btst_move_rts`: Short code fragment that tests bit d0 of d4, then tests bit d0 of the memory at a4, then tests bit d0 of the memory just below a4 (moving a4 down), then tests bit d0 of an indexed entry from a4, then copies d1 to the memory at an offset from a0 (3 times in a row), then returns.
- `reset_and_copy_display_tables`: Calls another routine until a counter at offset 0 of the structure in a6 reaches 3, then resets that counter to zero and swaps the 32-bit values at offsets 4 and 8.
- `run_initialization_and_main_loop`: Configures the COPPER by writing DMACON to enable DMA channels, setting a new COPPER instruction address, and jumping it.
- `reset_player_state_and_conditionally`: Loads a pointer to a structure at chip address 50898 into a5, sets the word at offset 68 to -1 (all bits set), then tests bit 7 of byte 21 in the structure pointed to by a6.
- `frag_bsr_cmpi_blt_clr_move_bra`: Short code fragment that calls another routine, then compares the memory at a6 with 2, then branches if the comparison was less, then clears the memory at a6, then copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to d1, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_handler_and_decrement_counter`: Tests the signed word at offset 24 of the structure in a6; if negative, reads a byte from the stream pointed to by a2, uses it doubled as an index into a PC-relative jump table and calls the resulting handler routine.
- `invoke_command_parser_twice`: Saves register a2 on the stack, then calls a command parser routine twice with the same buffer address and device parameters (value 187 in d1, value 17 in d2), passing command value 2 first and then command value 26.
- `send_two_command_sequences`: Saves register a2, then sends two command sequences by calling a routine twice with parameters from a buffer at offset 65245 in chip memory: first with value 2, then with value 26, both using the same secondary parameters.
- `blit_four_sprite_rows_2`: Saves register a2, sets up source address at an absolute location and destination at chip memory address an address, reads a pointer from offset 8 of the structure in a6 and adds 1200 to it, then loads blitter parameters (width 5332, height 0, start point 0, modulo 3320, count 8000) and calls another routine to perform a four-sprite-row blit.
- `clear_buffer_and_copy_table`: Clears a 16000-long word buffer at a fixed address, calls an external routine with argument 2, then calls a helper routine four times with arguments 0 through 3.
- `scatter_word_table_to_four_bitmaps`: Looks up a word-indexed entry in a global table at absolute address 53064, resolves it through an external routine, then copies 173 words from the resolved source into four interleaved chip-RAM bitmaps (spaced 32768 bytes apart) starting at offset 522 of the structure pointed to by a6+8, using a loop of 173 iterations that advances all four destination pointers by 40 bytes each pass.
- `clear_three_memory_regions_to_zero`: Zeroes 73 bytes starting at chip address 50898, then 73 bytes at chip address 50972, then 65 bytes at chip address 59048, using a byte-clear loop with dbra for each region.
- `copy_two_byte_tables_to_chip_memory`: Clears the word at offset 24 of the structure in a6, then copies 39 bytes from a PC-relative source table to chip address 58918 and 47 bytes from another PC-relative source table to chip address 56742, using byte-move loops with dbra.
- `execute_level_transition_sequence`: Reads a phase counter at offset 38 of the structure in a6, decrements it, and dispatches through an external routine based on its value.
- `copy_sprite_data_with_delay`: Copies 16-bit word data from two source tables (one at an offset within a global structure, one at a separate global buffer) into a destination buffer organized as rows of 40 bytes across four interleaved planes spaced 750 words apart.
- `zero_memory_table_blocks`: Loops 46 times, writing zero as a long word at eight positions (offsets 0, 2236, 4476, and 6716 within each of four consecutive 24-byte groups) in the chip-memory region starting at address a fixed address, then returns.
- `frag_lea_tst_beq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then loads the address of a fixed memory address into a5, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then returns.
- `adjust_state_counters_conditionally`: Tests a word at offset 2 of the structure in a5; if nonzero and the word at offset 8 is greater than or equal to 1008, it increments the word at offset 58 and sets the word at offset 60 to 3.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies 1 to the memory at an offset from a5, then returns, then copies 988 to d2, then copies 1 to the memory at an offset from a5, then returns.
- `validate_dual_player_state`: Checks two player structures at absolute addresses for valid state by testing that a word at offset 68 is non-negative, words at offsets 0, 46, and 62 are nonzero, and the word at offset 58 equals 1; if all conditions pass for both structures it calls two subroutines, otherwise it returns.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_addq_cmpi_bge`: Short code fragment that adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 17, then branches if the comparison was greater or equal.
- `run_level_transition_sequence`: Calls two external routines, clears the structure at a6 and a word at offset 24, then returns.
- `decrement_timer_add_bcd_score`: For each of two player structures, checks that a flag at offset 0 and a timer word at offset 40 are nonzero, decrements the timer by 1, then adds the BCD value 65536 to the score field at offsets 34 through 37 via a BCD addition routine.
- `subtract_bcd_from_timer_fields`: For each of two player structures, if a flag at offset 0 and a timer word at offset 32 are nonzero, subtracts a two-byte BCD constant from the field at offsets 34-35 using sbcd and adds 1280 in BCD; then if the word at offset 30 is nonzero, subtracts again from offsets 32-33 and adds 4096 in BCD.
- `decrement_counter_add_million_bcd`: For each of two player structures, checks that a flag at offset 0 and a counter word at offset 38 are nonzero, decrements the counter by 1, then adds the BCD value an address to the score field at offsets 34 through 37 via a BCD addition routine.
- `execute_gameplay_frame_update_loop`: Calls four subroutines for object processing, then adds the BCD value 50 to two global descriptor structures if their active flags are nonzero.
- `run_gameplay_frame_update_loop`: Calls an external routine, then runs several sub-routines for object updates and rendering.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 46 into d0, then copies d7 to the memory at a0 (advancing a0) (4 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `tick_countdown_and_advance_phase`: For each of two player structures, if the structure is inactive and a countdown word at offset 68 is positive, decrements it; when it reaches 128 it resets fields at offsets 58 and 60 to 5 and 2 respectively, checks bit 7 of a byte in the structure pointed to by a6, calls a subroutine, and increments the phase counter at offset 58 if below 8.
- `initialize_structure_state_fields`: Tests the sign of a word at offset 68 in the structure pointed to by a5; if non-negative it decrements the word at offset 42, copies words from offsets 54 and 56 into offsets 8 and 10, computes two derived values by shifting those right by 2 and adding base offsets from fields at 26 and 28, then sets several control fields to constants.
- `dispatch_tile_event_by_state`: For each of two player structures, checks that the word at offset 2 equals 1; if so, loads words from offsets 8 and 10 into d0 and d1 and calls a tile event handler subroutine.
- `dispatch_tile_event_handler`: Converts two input coordinates by adding 8 and shifting right by 4, sums them with a row offset from a lookup table at 62052, and bounds-checks the result against 0 and 1984 to index into a tile data area at a fixed address.
- `decompress_and_scatter_two_tile_blocks`: Checks a flag at offset 16 of the structure in a6, then for each of two global descriptor tables (at fixed addresses) decrements a countdown word at offset 46, calls a decompression routine with a source pointer from offset 8 of a6, and scatters the result into bitplane memory at offsets 3088 and 3108 respectively using a tile count from offset 52.
- `decompress_tile_block_to_bitplanes`: Reads 8 bytes of compressed data from a global table at a fixed address, using each byte as an offset (shifted left by 7) into a source dictionary at 62660, then copies 16-bit words from the dictionary into four interleaved bitplane destinations in chip RAM pointed to by a4.
- `clear_register_scratch_area`: Saves register a5 on the stack, sets a5 to the base of a scratch area at chip RAM address a fixed address, zeroes all data and address registers (d0–d7, a0–a4), then stores that zeroed set 41 times into consecutive longword slots growing downward from the scratch base, clearing a block of 328 bytes.
- `select_blit_mode_by_timer`: Reads a timer word from offset 52 of the structure in a6 and, for each of two player structures whose state at offset 2 is nonzero and phase at offset 58 is zero, selects a blit mode value based on the timer (zero, below 6, masked equal to 9, or above 256), masks it against flags at offset 24, and calls a blitter configuration subroutine; also decrements a counter at offset 72 of the a6 structure.
- `configure_blt_copier_display`: Sets up the Amiga blitter registers for a multi-pass bitplane copy, computing shift and modulo values from a structure in a5 and selecting source/destination addresses from lookup tables.
- `scatter_nibble_data_to_chip_buffers`: For each of two global descriptor tables, if the active flag is nonzero it calls a scatter routine three times with different source chip-memory addresses and loop counts (6, 4, 4 iterations), using values from offsets 30, 32, and 34 of the descriptor as nibble indices or shift amounts; for the second table it also calls an additional helper before the first scatter.
- `frag_move_cmp_bgt_bsr_lsl_dbra_rts`: Short code fragment that copies 65536 to d1, then copies 7 to d0, then compares d1 with the memory at an offset from a5, then branches if the comparison was greater, then calls another routine, then shifts d1 left by 1, then loops back while counting down d0, then returns.
- `frag_btst_bne_bset_addq_move_rts`: Short code fragment that tests bit d0 of the memory at an offset from a5, then branches if the last result was not zero, then sets bit d0 of the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then copies 4 to the memory at an offset from a5, then returns.
- `add_bcd_value_struct`: Adds a 32-bit BCD value from d0 to a four-byte big-endian BCD field at offsets 34 through 37 of the structure in a5, propagating carry across each byte using abcd instructions and BCD-adjusting after each addition.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_lea_tst_beq_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then tests the memory at a5, then branches if the last result was zero, then calls another routine, then loads the address of a fixed memory address into a5, then tests the memory at a5, then branches if the last result was zero, then calls another routine, then returns.
- `spawn_explosion_burst`: Checks bit 15 of a counter at offset 40 in the player structure; if set, masks it to 12 bits, decrements it, sets a flag at offset 34 in another structure, clears 23 sprite entries at an absolute table, then fills 8 new explosion-type sprites (type 15) positioned relative to the player's coordinates scaled by 4, calls a sub-routine, and plays a sound effect via a library call.
- `check_sprite_proximity_table`: Loops over 112 entries of a 12-byte table starting at an absolute address, masking each entry's low 6 bits and checking for type values 18, 19, or 22.
- `swap_three_table_words`: Reads three word indices from offsets 26, 28, and 30 of the structure in a6, then performs a three-way rotation of the corresponding 16-bit entries in a table at an absolute address.
- `copy_sprite_data_globals`: Reads a 16-bit word from offset 52 of the structure in a6, extracts three 4-bit indices from it, and uses each to look up a pointer in a global table.
- `scatter_bytes_stride_table`: Extracts successive nibbles from d0 to index a pointer table, calls a scatter-copy subroutine for each entry, and advances a0 by one byte per iteration in a loop controlled by d7; after the loop, processes one final nibble.
- `frag_move_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (6 times in a row), then returns.
- `clear_byte_field_array`: Writes zero to six bytes at offsets 6720, 6760, 6800, 6840, 6880, and 6920 from the base address in a0, clearing one byte every 40 bytes across six slots.
- `scatter_bytes_stride_triple`: Extracts three successive nibbles from d0 to index a pointer table, calling a scatter-copy subroutine each time; advances a0 by two bytes for the first copy and one byte for the second, leaving a third source address loaded in a1 without a trailing call.
- `scatter_bytes_stride_array`: Copies 12 consecutive bytes from the source buffer in a1 into the destination in a0 at offsets 19200 through 19640, writing one byte every 40 bytes to spread them across four interleaved planes.
- `write_sprite_rows_for_two_objects`: For each of two global descriptor tables, if a flag at offset 2 is nonzero it calls a row-writing subroutine twice with different column offsets (10 and 38 decimal) and row parameters; the row writer loops up to six times decrementing a counter in d0, calling another routine for each row.
- `clear_sprite_rows_counted`: Reads a row count from offset 38 of the structure in a5, clamps it to a maximum of six, then loops that many times calling a sprite-row write routine while decrementing d0 each iteration; after the loop, zeroes d2 and tail-calls the same routine.
- `clear_sprite_rows_conditional`: Reads a row count from offset 40 of the structure in a5 masked to twelve bits, clamps it to six, then loops calling a sprite-row write routine while decrementing both d0 and d2; if the word at offset 40 is below four, zeroes d2 and tail-calls the routine, otherwise returns.
- `write_sprite_row_buffers`: Computes a destination address by adding a table offset and a row index, then either copies or clears seven rows of four-byte-wide data at 6400-byte stride intervals.
- `check_two_entity_activation_flags`: Loads two global entity structures and tests each one: if the word at offset 0 is nonzero, the word at offset 2 is not greater than 1, and the word at offset 4 is zero, it calls a collision-checking subroutine.
- `check_tile_collisions_in_four_directions`: Reads pixel coordinates from offsets 8 and 10 of the structure in a5, adds 8 to each, divides by 16 to get tile indices, looks up a map offset from a global table at a fixed address, bounds-checks it, computes a base tile address, then calls a collision-check routine four times with different direction offsets and step counts covering left, up-left, down-right, and up-right directions.
- `check_tile_collision_direction`: Loops up to ten times stepping through map tiles by a direction offset in d7 from a base address in a0, checking each tile's type via a lookup table and testing whether a collision flag is set; when the opposing coordinate matches, sets bit 6, clears bit 7, writes a constant to offset 11, and ORs d6 into the low nibble of offset 1 in the tile entry.
- `validate_tile_and_update_facing`: Adds 8 to two coordinate values, divides by 16, applies a direction-based offset from lookup tables, and checks whether the resulting position maps to a valid tile with value 1 in a map at an absolute address.
- `clear_flag_for_active_objects`: Checks whether the word at offset 2 of each of two global descriptor tables equals 1; if so it calls a helper routine that clears a byte at offset 71 of the structure and checks adjacent tile types on the map.
- `check_adjacent_tile_type_flag`: Clears byte at offset 71 of the structure in a5, then computes a map position by adding eight to coordinates at offsets 8 and 10, dividing by sixteen, and looking up a row offset from a table; if the result is valid, calls a tile-type check subroutine four times on adjacent tiles and sets byte 71 to one when a specific type range is found.
- `check_adjacent_tile_type`: Masks d7 to a byte, decrements it, looks up an offset in a table, and reads a byte from the map in a4.
- `conditionally_initialize_hitboxes`: Checks two structures at fixed chip addresses by testing whether the word at offset 62 is zero and the word at offset 2 equals 1 for each.
- `compute_hitbox_and_check_tiles`: Initializes four 16-bit bounding-box fields at offsets 76, 78, 80, and 82 of the structure in a6 to default values of 2, 2, 18, and 18.
- `process_player_item_collision`: Looks up a map entry using an index from a table, determines its collision dimensions based on the tile type, and checks for overlap with the player's bounding box.
- `dispatch_tile_action_switch`: Reads a byte from a map entry indexed by d7, masks it to six bits, and branches: if the value is five or above fifty-two it calls a sound effect routine via a lookup table; otherwise it checks whether d1 is in a specific range and modifies fields at offsets 2, 18, 52, and 16 of the structure in a5, optionally calling an external library function through a jump table.
- `process_sprite_collision_flags`: Masks the top two bits of a byte at a4+d7 and branches on the result.
- `update_dual_sprite_frames`: Updates two sprite structures at offsets 4722 and 4796, each with an active flag, frame counter, position fields, and a type field checked against 6; on even frame counters it calls a blit routine to draw the sprite into one of two bitmap buffers, then decrements the frame counter.
- `decrement_two_entity_timers`: For each of two structures, checks whether the state word at offset 2 equals 1; if so and the word at offset 62 is zero while the word at offset 58 is nonzero, it decrements the counter at offset 58 by one.
- `decrement_timer_advance_phase`: Decrements a word at offset 52 of the structure in a5; if it reaches zero, jumps to another routine; otherwise if the value is twelve or less and the word at offset 58 is six or more, clears offset 2 and increments offset 58 when it is ten or below.
- `frag_move_subq_add_lea_adda_jmp`: Short code fragment that copies the memory at an offset from a5 to d0, then subtracts 2 from d0, then adds d0 to d0, then loads the address of a location in the code into a0, then adds an indexed entry from a0 to a0, then jumps to the address in a0.
- `frag_move_and_bne_cmpi_bge_addq_rts`: Short code fragment that copies 3 to d0, then masks d0 with the memory at an offset from a6, then branches if the last result was not zero, then compares the memory at an offset from a5 with 6, then branches if the comparison was greater or equal, then adds 2 to the memory at an offset from a5, then returns.
- `frag_cmpi_bge_addq_rts`: Short code fragment that compares the memory at an offset from a5 with 22, then branches if the comparison was greater or equal, then adds 2 to the memory at an offset from a5, then returns.
- `frag_cmpa_bne_move_rts`: Short code fragment that compares a5 with 50898, then branches if the last result was not zero, then copies 662 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies 786 to the memory at an offset from a5, then returns.
- `decrement_timer_and_update_state`: Decrements a word at offset 38 of a5.
- `set_animation_frame_for_active_objects`: For each of two structures at fixed chip addresses, checks whether the word at offset 58 is nonzero.
- `render_fragment_with_tile_dispatch`: Reads a difficulty or level counter from offset 58 of the structure in a5 and branches on its value.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 9 into d6, then calls another routine, then loops back while counting down d6, then returns.
- `tile_sixteen_rows_and_dispatch_type`: First copies four 16-bit words from a table at absolute address f444 into a0, a0+6400, a0+12800 and a0+19200, then loops 16 times advancing a0 by 40 bytes each iteration to replicate the pattern across 16 rows.
- `build_sprite_row_layout`: Iterates nineteen times calling a sprite-row-buffer routine with incrementing row indices, then processes a second group of rows using a height parameter from d3 to compute offsets and copy or clear seven rows of four-byte-wide data into the chip memory frame buffer via two different base addresses depending on whether the computed position exceeds 1839.
- `dispatch_table_of_handlers`: Loads the address of a global array into a5 and loops through entries of 12 bytes each.
- `draw_full_entity_sprite_groups`: For each of two structures, if the counter at offset 58 is less than 6 it loads a sprite data pointer and sets d7 to 109 (decimal), then calls the first or second sprite-group drawing routine respectively.
- `draw_partial_entity_sprite_groups`: For each of two structures, if the counter at offset 58 is less than 6 it loads a sprite data pointer offset by 1320 bytes and sets d7 to 11 (decimal), then calls the first or second sprite-group drawing routine respectively.
- `draw_first_sprite_group`: Checks a global state variable at offset 2 of the first structure for nonzero and offset 46 for zero, then iterates up to d7 times over a 12-byte-per-entry sprite table.
- `draw_second_sprite_group`: Checks a global state variable at offset 2 of the second structure for nonzero and offset 46 for zero, then iterates up to d7 times over a 12-byte-per-entry sprite table.
- `draw_sprites_with_count_check`: Checks both the first and second sprite structures for an active state at offset 2, inactive flag at offset 46, and a count below 6 at offset 58.
- `process_projectile_tile_interactions`: Iterates through thirty-one entries in a global array, calculating screen coordinates for each and checking for collisions against tile data at specific memory addresses.
- `handle_object_type_transformation`: Checks whether a byte at offset 9 of the structure pointed to by a4+d7 equals 8 or 10, branching to a fallback path if so.
- `check_two_structures_flag_bit`: Loads two structure pointers and for each one tests whether the word at offset 2 is nonzero and bit 2 of the word at offset 6 is set; when both conditions hold for a structure, it calls another routine to process it.
- `transform_tile_at_position`: Checks a flag at offset 50 of the structure in a5, then computes a tile-map offset from coordinates at offsets 8 and 10 (shifted right by four) and a direction index at offset 20, using lookup tables to resolve the position.
- `update_object_direction_state_2`: For each of two global descriptor structures, checks that the active flag at offset 2 is nonzero and the word at offset 62 is also nonzero; if so it stores byte value 8 into a byte at offset 20 or 21 of the structure in a6.
- `update_copper_lists_for_screens`: Checks two screen descriptor structures for valid state (non-zero active flag, zero secondary flag, and a mode value below 6), then loads width and height from each and branches to a shared blitter routine that copies copper list segments from chip memory into the hardware copper lists.
- `update_object_direction_state`: Clears a 16-bit field at offset 44, then decrements a counter at offset 50 and returns if nonzero.
- `spawn_projectile_and_update_movement`: Initializes animation speed at offset 16, sets a direction flag at offset 18 to 2, and aligns bits in the word at offset 6.
- `compute_scroll_boundary_values`: Stores 64 into the word at offset 16 of a5, then reads the word at offset 20, shifts it right by 1, adds the result to offset 16, and clears the word at offset 18.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `adjust_camera_scroll_position`: Reads two words from offsets 8 and 10 of a5, shifts each right by 2, then either subtracts fixed values (18 and 15) or adds base offsets from 26 and 28 depending on a flag at offset 12 of a6.
- `resolve_object_position_from_collisions`: If the word at offset 62 of the structure in a5 is zero, it calls a collision-checking routine twice using coordinates from d2 and d3 with offsets from the structure, then adjusts those coordinates based on the value at offset 20 (adding 18 or 12 as appropriate) and calls the collision routine again; finally it stores the resolved x and y into offsets 8 and 10 of the structure.
- `check_object_collision_flag`: Computes an offset by indexing two nibble-encoded tables using a word at offset 20 of the structure in a5, then adds that offset to a base address.
- `initialize_object_type_position`: Dispatches on a type value at offset 38 of the structure in a6, selecting among several object types (values 6, 9, 10, 12, and others).
- `spawn_object_with_position_offset`: Computes two coordinate values by shifting d4 and d5 left by 4 and adding 8, then conditionally subtracts 16 from each if a byte at offset -63 or -1 relative to a0 is greater than 6.
- `frag_move_tst_bne_bsr_cmpi_clr_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then compares the memory at an offset from a6 with 25, then branches if the last result was not zero, then clears the memory at an offset from a6 (2 times in a row), then returns.
- `advance_fragment_type_table`: Loads a byte from offset 22 of the structure in a6 and compares it against entries in a local table; when they match, it calls another routine to process the fragment, then advances the table pointer by one byte and repeats until a zero terminator is found, at which point it calls yet another routine before returning.
- `frag_move_movea`: Short code fragment that copies the memory just below a1 (moving a1 down) to d0, then copies the memory at a3 to d2, then copies d0 to a0, then copies the memory at a4 to d2, then copies d0 to d1.
- `set_palette_and_call_color_routine`: Writes 15 to the COLOR00 hardware register, then reads a byte at offset 22 of a6.
- `frag_ori_move_rts`: Short code fragment that merges 12 into d4, then copies 32 to the memory at an offset from a5, then returns, then copies 2457 to the memory at an offset from a5 (2 times in a row), then returns.
- `update_bitmask_planes`: Computes a base address by combining two coordinate values from d0 and d1 with a lookup table, then applies bitwise AND or OR operations using masks from a global variable to 16 word-sized fields at fixed offsets (spaced 880 bytes apart) within a structure at that base.
- `process_object_bitmask_updates`: Calls a screen-clearing routine, then iterates over a table of 121 object entries checking each entry's type field (masked with 63) for values 18 and 17, invoking a bitmask-update helper for matching objects.
- `blit_shifted_bitmask_to_planar`: Reads 16-bit words from a source bitmask table, rotates or shifts them by a shift amount derived from the x-coordinate in d0, computes a per-word mask as the bitwise NOT of the OR of all shifted words, and writes the result into four planar bitplane buffers at row offsets spaced 2238 bytes apart.
- `blit_sprite_to_bitmaps`: Sets up the Amiga blitter to copy a sprite defined by an entry in a lookup table (indexed by d0, scaled by 8) from a source bitmap into one or more destination bitmaps.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `update_score_counter`: Increments a 16-bit counter at offset 54 of the structure in a6, resetting it to zero when it reaches 50, then applies BCD subtraction via a lookup table.
- `initialize_game_state_structure`: Stores decimal 64 at offset 72 of the structure in a6, then tests a global byte: if it is zero, clears offset 32; if it equals one, switches a6 to an alternate structure and writes values 18, 20, 30, and 1 into offsets 26, 28, 30, and 32.
- `initialize_sprite_structure_fields`: Reads width and height from a data table pointed to by a1, stores them into the structure in a5 at offsets 8 and 10, then computes half-width and half-height offsets added to base values at offsets 26 and 28 to produce center positions stored at offsets 22 and 24.
- `decode_bitstream_into_buffer`: Reads a packed bitstream from memory pointed to by a0, using a bit-refill subroutine to fetch the next 32-bit word when bits are exhausted; based on decoded bit patterns it selects between literal byte copies and back-reference copies (reading an offset and length), writing decoded bytes into the output buffer pointed to by a2 in a loop until the buffer is fully filled.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `decompress_and_load_level_data`: Clears a status byte at offset 74 of the structure in a6, then uses a lookup table indexed by the word at offset 38 to decompress data into chip memory via a subroutine.
- `frag_lea_adda_addq`: Short code fragment that loads the address of a fixed memory address into a3, then adds the memory at a3 to a3, then adds 4 to a3, then adds a3 to a1.
- `copy_byte_blocks_in_loop`: Copies sixteen bytes per iteration from a source buffer pointed to by a1 to a destination buffer pointed to by a2, advancing both pointers by 16 each pass.
