# Game 6340 (Mike Read's Computer Pop Quiz (1989)(Elite)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06340). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921888 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 141 raw-word lines |
| Functions named and described | pass, 332 of 332 named (0 author symbols), 332 of 332 described (84 by rule, 185 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1289 of 1289 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 313856 bytes, 151 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8942 of 8955 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7117 |
| code | 12226 |
| data | 213278 |
| padding | 1651 |
| unused | 687616 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Echo | 2 | 241 | 10 |
| Mike Read's Computer Pop Quiz (1989)(Elite).adf:MikeReadsPopQuiz | 1 | 125 | 8 |
| Mike Read's Computer Pop Quiz (1989)(Elite).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 84 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 591 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2593 | 144 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| Mike Read's Computer Pop Quiz (1989)(Elite).adf:MikeReadsPopQuiz#unpacked | 1 | 5298 | 151 |

## Cases handled

- runtime segment an address: 84 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 111 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1043 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Mike Read's Computer Pop Quiz (1989)(Elite)/Mike Read's Computer Pop Quiz (1989)(Elite).adf:MikeReadsPopQuiz: crunched executable unpacked with ancient scan (TetraPack 2.2 Pro (xfd), 192876 -> 313856 bytes), 121 of 121 windows confirmed in reference RAM, loaded at an address: recovered as u7

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `decode_misaligned_data_block`: Reads a 32-bit value from the stack, shifts it right by 2, stores the result through the pointer in a1, then sets d3 to 80 and copies the shifted value into d2.
- `initialize_echo_buffer_iteration_2`: Sets up an echo iteration by computing start and end indices from a question table indexed via a1, clamping them to valid ranges, then loops calling a subroutine for each index in that range before conditionally invoking further subroutines.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_echo_buffer_iteration`: Sets a counter at offset 328 of the structure in a1 to 1, then checks whether an entry indexed by the value at offset 0 of a1 (scaled by 4) is nonzero in a table at offset 12 of a0.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `iterate_and_invoke_callback`: Loops using a counter from offset 328 of the structure in a1, comparing it against a bound at offset 340.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `conditionally_call_three_subroutines`: Tests a long at offset 584 of a2 and exits if zero.

### Mike Read's Computer Pop Quiz (1989)(Elite).adf:MikeReadsPopQuiz

- `initialize_chip_and_copy_code`: Loads the custom chip base address, disables DMA and interrupts by writing 32767 to DMACON, INTENA, and ADKCON, then sets CIAB_PRB to 135.
- `expand_marker_stream_to_buffer`: Reads bytes from the source pointed to by a1 into chip RAM at address a fixed address.
- `decode_compressed_byte_stream`: Reads a bitstream from d0, refilling it via a subroutine call when exhausted, and uses the decoded bits as run-length codes to expand compressed data into a descending buffer pointed to by a2.
- `frag_moveq_bra`: Short code fragment that loads 7 into d1, then loads 8 into d4, then jumps to another point in the code.
- `store_and_transform_word`: The routine stores a word into a memory location using a combination of a register and a high byte from another register, then returns a bitwise shifted version of the loaded word.
- `frag_moveq_move_nop_addq_bsr_dbra_cmpa`: Short code fragment that loads 9 into d1, then copies d2 to d3, then pauses for one no-operation step, then adds 2 to d3, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_roxl_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `dispatch_based_on_subroutine_result`: Loads 2 into d1 and calls another routine via bsr, then compares the returned value in d2 against 2 and branches if less, or against 3 and branches if equal.

### Mike Read's Computer Pop Quiz (1989)(Elite).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_rle_and_fill_chip_memory`: Reads bytes from a source buffer in a1 into chip memory at address 30000.
- `read_byte_and_extract_bits`: Pops a long from the stack pointed to by a0, stores its low byte into d7 and writes that word to the address in a5, then sets the full interrupt mask in the status register.
- `extract_bits_from_value`: Loops d1 times, shifting a 32-bit value in d0 right by one bit each iteration and accumulating the carry into d2 via rotate-left; when d0 becomes zero it calls another routine to supply a new value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_btst_bne_bclr_beq_rts`: Short code fragment that jumps to another point in the code (2 times in a row), then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `shift_xor_feedback_global`: Reads a longword from a global variable into d0, then loops 17 times shifting it left by one bit while computing each new carry bit as the XOR of bit 24 and bit 31 of the current value.
- `initialize_memory_blocks_iteratively`: Loops by reading a value from a global variable, storing it into a pointer target, calling another routine twice per iteration, and advancing the pointer by 4 while checking a counter.
- `generate_random_bitmask_entry`: Reads a byte index from a lookup table, calls the random seed routine 1000 times, and for each result compares it against two boundary bytes at a computed offset; if within range, sets the corresponding bit in a global bitmask array.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `set_random_bit_in_register`: Calls the random seed routine 1000 times, extracts the low 3 bits of each result, and sets that bit position in register d1; exits early if the targeted bit is already set.
- `shuffle_word_array_elements`: Initializes a four-element word array at a global address with sequential values 0 through 3, then loops 500 times calling the random seed routine twice per iteration to select two indices (masked to 0-3) and swaps the corresponding words in place.
- `copy_and_swap_byte_array`: Copies 12 bytes from a table at a PC-relative address into a global buffer, then loops 500 times calling the random seed routine twice per iteration to select two byte indices (masked to 0-15 with values above 11 wrapped by subtracting 12) and swaps those bytes in the buffer.
- `setup_memory_pointer_tables`: Reads a global index, scales it by 4, uses it to locate two data blocks via offsets 68 and 88 from a base structure, computes pointer addresses into multiple global variables based on word values at the start of each block, calls an initialization routine, and clears two global words to zero.
- `initialize_game_state`: Calls another routine once and then returns, serving as a top-level game state initialization entry point invoked during setup.
- `initialize_game_state_variables`: Calls another routine then stores constants and values from a global variable into a series of consecutive memory locations starting at offset 6566, including setting specific configuration parameters and counters before calling three more routines in sequence.
- `configure_state_structure_fields`: Calls another routine, loads the address of a global structure into a6, stores a value from a global variable at offset 22, writes 40 to offset 26, stores a PC-relative address at offset 28, reads a pointer from a global base and stores it at offset 62, then clears the word at offset 48 and sets bits 1 and 4 in that byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_input_buffer_characters`: Reads bytes sequentially from a buffer in a0, skipping negative-valued characters.
- `frag_move_bpl_tst_bmi_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not negative, then tests the memory at a0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `lookup_table_and_rotate_nibble`: Saves all registers, then loops d1 times: masks the low nibble of d0, uses it as an index into a local table to fetch a byte, pushes that word and a routine address onto the stack, rotates d0 right by 4 bits, and decrements the counter.
- `frag_move_bra_4`: Short code fragment that copies the top of the stack to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_tst_beq_cmp_bne_subq_rts`: Short code fragment that copies d1 to the stack, then tests d0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to d1, then compares d1 with 255, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d1, then returns.
- `render_composite_sprite_layers`: Saves the blitter pointer at offset 28 of the structure in a6, adjusts coordinate pairs in d0-d3 by fixed offsets, then performs two bit-block transfers with swapped blitter data pointers.
- `disable_interrupts_and_trap`: Writes 32767 to three consecutive Amiga custom chip interrupt request and enable registers at offsets 150, 154, and 158 from the custom chip base in a6.
- `initialize_display_and_interrupts`: Clears chip memory starting at offset 2048, then configures the Amiga display by writing BPLCON0, BPLCON1, BPLxMOD, DDFSTRT/DDFSTOP, DIWSTRT/DIWSTOP, and disabling all eight hardware sprites.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 15 into d1, then copies d0 to the memory at a1 (advancing a1), then adds 2 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `copy_and_filter_word_stream`: Reads words from a source pointer in a0, copies each to a destination in a1, and if the value is between 384 and 447 inclusive reads an additional word and passes it through a transformation routine before storing the result; continues until two consecutive sentinel values 65535 and 65534 are encountered.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `combine_nibble_multiplications`: Extracts three 4-bit nibbles from d0 by successive right shifts of 4 bits, multiplies each nibble by the unsigned value in d3 using mulu, then masks and shifts each product to positions at bit offsets 0, 4, and 8 respectively.
- `initialize_coprocessor_incrementally`: Loops 17 times starting from a counter of zero; each iteration calls two library routines, copies filtered word data between pointers, writes a global variable to the COP1LCH hardware register, and increments the counter until it reaches 17.
- `initialize_coprocessor_decrementally`: Loops 17 times starting from a counter of 16; each iteration calls two library routines, copies filtered word data between pointers, writes a global variable to the COP1LCH hardware register, and decrements the counter until it goes negative.
- `handle_port_interrupts`: Saves all registers, reads the interrupt request register at CIA-A and tests bits 4 and 5 to branch.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `conditionally_update_state_pointer`: Tests a global word for a negative value; if non-negative it calls another routine up to three times based on whether two other global variables equal 1 or 2, then loads a pointer from a global address, adds an offset of 1288 to it, calls another routine with that pointer, and finally stores the address of a local data label into a global variable.
- `clear_bitplanes_and_check_counter`: Tests a global word flag; if nonzero, loads the chip memory base pointer, adds a global offset, clears four bit planes via a fill routine with zero.
- `transfer_data_and_check_counter`: Loads a source buffer pointer from a global variable, computes a destination offset using a table lookup and multiplication by 40, then calls a transfer routine to copy data.
- `update_and_dispatch_data_block`: Adds a global increment to a global accumulator, XORs the new value with the old one, and if the upper 16 bits are nonzero uses the low word as an index into a table of pointers from a global base structure, then calls two routines with computed source and destination addresses; if the index equals 64 it clears the increment variable.
- `process_data_blocks_twice`: Loads a pointer from a global variable, dereferences it at offset 8, loads another global pointer into a1, sets a callback address in a2, passes a size of 32 and a count of 5, then calls a processing routine; repeats the identical sequence a second time before returning.
- `iterate_and_call_with_offset`: Loops a counter down from the value computed as (32 minus d0) halved and multiplied by 40, adjusting a pointer in a1 by an offset derived from the counter each iteration, then calls another routine that OR-folds pairs of longwords before returning.
- `compute_offset_and_call_transfer`: Saves registers d0-d1 and a1 on the stack, computes a destination offset by subtracting d0 from 48, halving the result, and multiplying by 4.
- `compute_offset_and_transfer_data`: Saves registers d0-d1 and a1 on the stack, computes a destination offset by subtracting d0 from 48, halving the result, and multiplying by 40, then calls a transfer routine.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_lea_add_adda_movea_jsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then adds d6 to d6, then adds an indexed entry from a3 to a3, then copies a1 to a2, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `scatter_words_across_four_planes`: Reads 28 consecutive words from the buffer pointed to by a0 and writes them into four interleaved destination planes relative to a2, at byte offsets 0, 7998, 15998, and 23998.
- `execute_blitter_operation_sequence`: Reads a short index from a global table scaled by 2 using d6 as an offset, then enters a loop that calls through a function pointer loaded from the indexed table entry.
- `frag_move_dbra_rts`: Short code fragment that copies 3999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loops back while counting down d0, then returns.
- `xor_data_blocks_in_place`: Reads an outer count from the stream in a0, then for each block reads a word offset shifted right by 2 to compute a destination address relative to a1.
- `rotate_left_word_block`: Performs a left rotate operation on 13 consecutive words starting at a global memory location, repeating this process for 47 iterations.
- `blit_and_apply_bitmask`: Performs four sequential blit operations by configuring Amiga custom chip registers (BLTCON0, BLTSIZE, etc.) and waiting for completion via DMACONR checks, then applies a bitwise mask from a source table to a destination buffer across 24 iterations using AND/OR operations on word-sized chunks.
- `frag_move_clr_bmi_bsr_bra`: Short code fragment that copies a1 to the stack, then clears d1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then clears d1, then calls another routine, then jumps to another point in the code.
- `process_byte_stream_with_checks`: Reads bytes from a buffer pointed to by a0 in a loop; if a byte equals 255 it branches away, otherwise it masks the byte with 127 and calls a handler routine.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_bmi_cmp_bcs_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then compares d0 with 32, then branches if the carry flag is set, then calls another routine, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmp_beq_bra`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to d0, then calls another routine, then copies the memory at a0 (advancing a0) to d0, then calls another routine, then jumps to another point in the code.
- `lookup_table_entry_by_index`: Reads a byte from the buffer in a0, multiplies it by 8 to form an offset into a table at absolute address 2554, loads a word from offset 2 of the selected entry, then calls another routine with that value before branching back.
- `index_table_entry_by_byte`: Reads a single byte from the buffer in a0, multiplies it by 8 to form an offset into a table at absolute address 2554, loads a word from offset 4 of the selected entry, then calls another routine with that value and finally jumps to yet another routine after restoring a0 from the stack.
- `store_byte_to_ring_buffer`: Writes the byte in d0 to a 1000-byte buffer at absolute address 26C0 using a write index stored at absolute address 26BC, increments the index, and wraps it to zero when it reaches 1000 unless the read index at absolute address 26BE equals that value.
- `read_byte_from_ring_buffer`: Reads a byte from a 1000-byte buffer at absolute address 26C0 using a read index stored at absolute address 26BE, increments the index, and wraps it to zero when it reaches 1000; returns zero if the read index equals the write index at absolute address 26BC.
- `frag_move_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `decrement_timer_load_question`: Decrements a global countdown word; when it reaches zero, reads a question index from another routine, computes an offset as three times the index shifted left by five bits (multiplying by 96), and loads 40 consecutive words from the indexed entry in a table via pointer at address 12298 into a display buffer starting at 8172.
- `frag_addi_subq_beq_bra`: Short code fragment that adds 32 to d0, then subtracts 1 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `load_question_sprite_pointer`: Calls a random-number routine three times: stores the first result doubled into a global word, uses the second to index an eight-byte entry at offset 2554 and resolve a pointer from a graphics structure into a global pointer at offset 2AAA, then tests the third result; if nonzero sets two global words to 2, otherwise branches to shared code.
- `frag_move_bra_5`: Short code fragment that copies 32 to a fixed memory address, then copies 65534 to a fixed memory address, then jumps to another point in the code.
- `or_accumulate_with_bit_shift`: Loops 32 times reading pairs of longwords from a source in a0 and OR-ing their words into four interleaved destination planes at offsets 0, 2, 8000, and 8002 from a base in a1, advancing the destination by 40 bytes and clearing each new block when a shift counter derived from d0 reaches zero or below.
- `or_negate_accumulate_with_shift`: Loops 32 times reading pairs of longwords from a source in a0, OR-folds their upper and lower halves together, computes the bitwise NOT of the combined value, then writes the result words to four interleaved destination planes at offsets 0, 2, 8000, and 8002 from a base in a1, advancing by 40 bytes when a shift counter reaches zero or below.
- `copy_words_with_bit_interleave`: Loops 32 times copying pairs of longwords from a source in a0 into four interleaved destination planes at offsets 0, 2, 8000, and 8002 from a base in a1 by swapping upper and lower halves of each word, advancing the destination by 40 bytes when a shift counter reaches zero or below, then copies a final pair to negative offsets from the last destination block.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 31 to d2, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `transfer_and_set_ones_data_2`: Loops up to 48 times, reading six 32-bit words from the source buffer in a0 and writing their low halves as words to two interleaved destination regions offset by 16384 bytes from a base pointer, then writes their high halves (after swap) to two other regions offset by minus and plus 16384 bytes.
- `transfer_and_set_ones_data`: Loops a number of times controlled by d7, reading six 32-bit words from the source buffer in a0 and writing their low halves as words to two interleaved regions around a1 (at offsets 0, 2, 4 and 8000, 16000) while writing their high halves via swap to mirrored negative offsets (-8000, -7999, -3998 and 8000, 16000 relative to the adjusted pointer).
- `transfer_and_clear_zeros_data_2`: Structurally identical to the set-ones transfer routine: loops up to 48 times, reading six 32-bit words from the source buffer in a0 and distributing their low halves as words to two destination regions offset by 16384 bytes and their high halves to two other regions.
- `transfer_and_clear_zeros_data`: Identical in structure to the first routine: loops controlled by d7, reading six 32-bit words from a0 and distributing their low and high halves via swap to interleaved word offsets around a1.
- `fill_bit_planes_with_pattern`: Loops 48 times writing three copies of the word in d0 across six interleaved destination planes at offsets 0, 1F40, 3E80, and 5DC0 from a base in a1, advancing the base by 40 bytes each iteration to fill all bit-plane memory with the same pattern.
- `fill_bit_planes_clear_last_block`: Loops 48 times writing three copies of the word in d0 across four interleaved destination planes at offsets 0, 2000, 4000, and 6000 from a base in a1, then clears a longword at offset 6000 and a word at offset 6004, advancing the base by 40 bytes each iteration.
- `compute_bitmask_planes`: Reads pairs of 16-bit words from a source structure, ORs them together, computes the bitwise NOT of the combined value, then stores four results (the original OR'd values and their complements) into four separate planes of a destination buffer at offsets 0, 8192, 16384, and 24576 bytes.
- `frag_adda_move_bsr_movea_lea_bra`: Short code fragment that adds 6572 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_2`: Short code fragment that adds 6574 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 1 to d0, then copies 65534 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_3`: Short code fragment that adds 6584 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_jsr_lea_dbra_rts`: Short code fragment that calls the routine whose address is in a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d2, then returns.
- `frag_moveq_move_lea_dbra_rts`: Short code fragment that loads 0 into d0, then copies 311 to d1, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_move_lea_moveq_addi_dbra_rts`: Short code fragment that copies an address to a fixed memory address (3 times in a row), then copies 199 to d0, then loads the address of a fixed memory address into a0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 40 to d1, then loops back while counting down d0, then returns.
- `compare_and_call_edge_routines`: Compares coordinate pairs in d0/d1 against d2/d3, swapping each pair so that d0 and d1 hold the smaller values.
- `call_function_with_loop_advance`: Scales a register by two, indexes into a local table to compute an address, then adds offsets from that table and a global base pointer in a6 to form a target address.
- `call_function_with_conditional_advance`: Scales a register by two, indexes into a local table to compute an address, then adds offsets from that table and a global base pointer in a6 to form a target address.
- `blit_pattern_copy`: Performs multiple bit-block transfers using pattern data from a table, copying rows of pixels with specific horizontal and vertical offsets into graphics memory locations.
- `frag_move_add_lea_adda_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then adds d0 to d0, then loads the address of a location in the code into a0, then adds an indexed entry from a0 to a0, then copies a0 to the memory at an offset from a6, then returns.
- `frag_btst_bchg_and_rts`: Short code fragment that tests bit d0 of the memory at a2, then tests bit d0 of the memory just below a6 (moving a6 down), then tests bit d0 of a location in the code, then flips bit d0 of the memory just below a2 (moving a2 down), then masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_or_and_rts`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_and_or_rts`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_or_and_rts_2`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_and_or_rts_2`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_3`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_3`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_4`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_4`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_5`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_5`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_6`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_6`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_7`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_7`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_8`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_eor_and_rts`: Short code fragment that exclusive-ors d0 into the memory at a1, then exclusive-ors d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `dispatch_key_event_handler`: Saves all registers, then checks bit 0 of a status byte at offset 48 in the structure pointed to by a6.
- `set_interrupt_mask`: Raises the interrupt mask level to 1 in the status register and sets bit 0 of a global word variable, then writes a descending sequence of byte values into data registers d1, d2, and d4 before returning.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_addq_rts`: Short code fragment that adds 8 to the memory at an offset from a6, then returns.
- `frag_clr_move_bsr_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then calls another routine, then returns.
- `frag_clr_move_rts_movem`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then returns, then restores saved registers from the stack, then returns.
- `update_and_process`: Updates counters and pointers in a structure, performs bitwise operations on data from a buffer, and calls a handler routine based on computed values.
- `decode_and_blit_rle_chunk`: Reads two length bytes from a chunk at an offset computed from a structure field, advances a cursor with wrap-around against a limit, then loops over a count of pixels: for each pixel it reads two bytes and writes them into four interleaved bitplane rows using a mask derived from the low nibble of the current x-position (zero-fill, full word, or variable rotate-and-mask).
- `frag_movea_move_bra`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 4649 to d0, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 300 to d0, then jumps to another point in the code.
- `start_audio_dma_playback`: Checks the DMA control register for an active channel, and if busy acknowledges the audio interrupt, disables DMA, sets period to 2 and volume to 0, then polls until the interrupt clears.
- `poll_event_loop_dispatch`: Tests a global variable; if nonzero it calls another routine in a loop until that routine returns zero.
- `execute_dispatch_with_flag_one`: Sets d0 to 1, loads a pointer from an absolute address, dereferences offset 40 of that pointer, and adds 28 to form a table base in a0.
- `execute_dispatch_with_mask_two`: Sets d0 to 2, loads a pointer from an absolute address, dereferences offset 40, and adds 28 to form a table base in a0.
- `frag_bra`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `setup_audio_dma_parameters`: Configures audio channel registers by calculating offsets from a data table, copying values into a parameter structure, and writing to DMA control and ADKCON hardware registers.
- `frag_tst_bmi_subq_bne_movea_clr_move_jm`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a2, then branches if the last result was not zero, then copies the memory at an offset from a2 to a3, then clears d4, then copies the memory at a3 (advancing a3) to d4, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `process_bytecode_with_flags`: Reads a byte operand from the stream in a3, stores it as a word at offset 0 of the structure in a2, then tests the word at offset 6 of that structure against the word at offset 2 of the structure in a0.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then sign-extends d4, then copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `store_operand_and_branch`: Reads a byte from the stream in a3, stores it as a word at offset 0 of the structure in a2, copies the word at offset 6 of that structure to offset 150 of the structure in a0, then branches to a shared exit point.
- `read_operands_store_fields`: Reads a byte from the stream in a3, uses it as a word offset into the pointer at offset 14 of the structure in a2, and stores the longword found there into offset 6 of the structure in a5.
- `parse_bytecode_and_dispatch`: Reads two bytes from the stream in a3 to form a 16-bit index in d4, pushes the updated pointer onto a stack linked list at offset 22 of the structure in a2, then uses the second byte as an index into a jump table to compute a new source pointer.
- `frag_moveq_move_movea_bra`: Short code fragment that loads 0 into d4, then copies the memory at a3 (advancing a3) to d4, then copies the memory at an offset from a2 to a4, then copies a3 to the memory just below a4 (moving a4 down), then copies d4 to the memory just below a4 (moving a4 down), then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_subq_beq_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then subtracts 1 from the memory at a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a3, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a4, then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to a4, then copies a3 to the memory just below a4 (moving a4 down), then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then copies the memory at a4 to a3, then jumps to another point in the code.
- `frag_movea_move_lea_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then copies the memory at a4 (advancing a4) to a3, then copies a4 to the memory at an offset from a2, then loads the address of a location in the code into a4, then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `update_flags_and_clear_bits`: Stores 65535 (all bits set) into the word at offset 0 of the structure in a2, copies the word at offset 6 of that structure into a global variable at offset 150 of a0, then computes the bitwise complement of that value and ANDs it with a global variable at another address to clear specific bits.
- `initialize_cia_and_custom_registers`: Sets CIA-A timer low/high words, writes two values to the interrupt control register, stores a value in the data direction register, reads back the interrupt control register, sets an interrupt request mask, and enables interrupts.
- `handle_cia_keyboard_interrupt`: Reads a scan code from the CIA-A keyboard serial data register and decodes it into joystick direction bits stored in two global word variables, setting or clearing individual bits for cursor keys (L, M, N, O) and numeric keypad keys (1, 2, 4, etc.).
- `read_joystick_one_state`: Reads the JOY1DAT register, tests bits 9 and 1 to set bits 2 and 3 of a working word, then shifts the value left by one and XORs it back to test for direction changes setting bits 0 and 1.
- `read_joystick_two_state`: Reads the JOY0DAT register, tests bits 9 and 1 to set bits 2 and 3 of a working word, then shifts the value left by one and XORs it back to test for direction changes setting bits 0 and 1.
- `frag_move_lea_movea_add_dbra_rts`: Short code fragment that copies 27 to d0, then loads the address of a location in the code into a0, then copies a0 to a1, then copies the memory at a1 to d1, then adds a0 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_code_and_set_vector`: Disables all DMA and interrupts by writing 32767 to DMACON, INTENA, and ADKCON, then copies a block of code from chip memory at address a fixed address to address a fixed address in a loop that advances both pointers until the source reaches a fixed address.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### Mike Read's Computer Pop Quiz (1989)(Elite).adf:MikeReadsPopQuiz#unpacked

- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_btst_bne_bclr_beq_rts`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was not zero, then clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `shift_random_seed_bits`: Loads a 32-bit global variable, then loops 18 times shifting it left by one bit while computing the new carry bit as the XOR of bits 24 and 31 of the current value.
- `initialize_memory_blocks`: Loads a pointer from a global variable and stores it into a table at the same address, then calls another routine twice per iteration in a loop of 255 passes, advancing the pointer by 4 each time.
- `generate_bitfield_random_value`: Reads a byte index from a lookup table using d0 as offset, loads a pointer from a global variable and adds the index to it, then calls a seed-shifting routine 1000 times, masking each result to 8 bits.
- `frag_move_bsr_rts_3`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `set_random_bit_in_register_2`: Calls the random seed routine 1000 times, masking each result to 3 bits and setting that bit position in register d1 using bset.
- `shuffle_array_elements`: Initializes four consecutive words in a global array with values 0 through 3, then loops 500 times calling the random seed routine twice per iteration.
- `swap_byte_array_elements`: Copies three longwords from a table into a global buffer, then loops 500 times calling the random seed routine twice per iteration.
- `parse_and_convert_text_entry`: Reads a word index from a global variable, doubles it twice to compute a byte offset, looks up a pointer from a table at 10938, loads a source buffer and destination buffer from global variables, and calls a text-parsing routine.
- `parse_and_display_answer_characters`: Calls parse_text_buffer to read text into a temporary buffer, draws a bordered rectangle at position (74, 8) with dimensions (172, 52), then calls parse_buffer_and_process_characters to render the buffered text.
- `draw_four_score_displays`: Draws a background rectangle at position (74, 8) with dimensions (172, 52), then repeatedly draws a string from a table, reads a word value from one of four consecutive global variables, calls a text-rendering routine with that value, and draws another string from the same table, repeating this pattern four times for each of the four global variable slots.
- `select_and_parse_menu_entry`: Reads a word index from a global variable, doubles it twice, looks up a pointer from a table at 10938, saves d0 on the stack, and calls a routine with parameter 1.
- `parse_text_buffer`: Reads bytes from a0 into the output buffer pointed by a2, copying positive bytes directly and expanding escape sequences (bytes with bit 7 clear) by calling another routine to fetch replacement text.
- `initialize_display_and_parse_text_menu`: Sets up pointers into graphics data blocks from a global index, calls an initialization routine, then configures Amiga display hardware registers including blitter control and bit-plane length.
- `initialize_display_and_coprocessor`: Loads a base address from a global pointer at offset 9534 into a0, calls a setup subroutine via bsr, then returns immediately.
- `setup_game_state_variables`: Calls an initialization routine, then populates a game state structure at absolute address with memory pointers, configuration constants (including 40, an address, and color value), and flag bits 1 and 4.
- `initialize_game_state_variables_2`: Calls a subroutine, then populates a game state structure at an absolute address with memory pointers, configuration constants (including 40, an address, and an address), and flag bits before drawing a rectangular border region.
- `update_bcd_counters_with_wrap`: Processes two pairs of BCD counters stored in global words.
- `refresh_four_display_counters`: Loads word values from two consecutive global variables (at offsets 12242 and 12244), loads a pointer from another global variable into a1, and calls four different subroutines in sequence, each time passing one of the two counter values as d0 with the same a1 pointer.
- `initialize_quiz_round_state`: Selects a question type from an input value, looks up a configuration entry from a table at offset 2554 with eight-byte stride, and stores the entry pointer, two parameters (20 and 10), and a selected index into global variables.
- `compare_coordinates_set_flags`: Loops calling another routine a number of times from a global counter, then compares two coordinate values at offset 14 of the structure in a5 against a global value using masks of bits 2-3 and bits 0-1.
- `process_quiz_question_round`: Takes a question index in d0, stores it into two bytes of a display template, draws the question text from a table at offset 2554, then enters an answer loop that reads joystick input via a callback, maps nibble values to one of four answer slots at a global array, and waits for confirmation.
- `update_state_and_dispatch_event`: Reads a type field from offset 0 of the structure in a6 to select a text string pointer, then checks a mode field at offset 6 and branches accordingly.
- `compare_single_axis_flags`: Loops calling another routine from a global counter, then checks a global flag at offset 12234.
- `evaluate_quiz_answer_attempts`: Sets a global attempt counter to 2, reads question data from a table indexed by d0, then up to three times reads an input character, validates it as a letter (a-z range check with uppercase conversion), displays feedback messages, and decrements the attempt counter.
- `process_quiz_answer_choices`: Reads up to three answer choices by calling the text parser into a buffer, validates each character against the ASCII range for lowercase letters (97-122) and converts it to uppercase via bitwise AND with 223, then decrements a remaining-attempts counter at offset 2fea after each choice.
- `process_single_question_round`: Sets a global mode variable to 3, indexes into an eight-byte-stride table by the input value in d0, and copies a byte from that entry into two display templates before drawing them.
- `validate_coordinate_and_init_scene`: Reads a type field at offset 0 of the structure in a6 to select one of two text pointers from a table, then checks a mode field at offset 6 to choose between two subroutines.
- `run_two_player_match_loop`: Sets a global mode variable to 5, clears two globals, pushes a counter of 1 onto the stack, and reads key input in a loop that repeats until the counter reaches 10.
- `process_game_state`: Updates a global variable based on input conditions and bit operations, then performs conditional execution paths including loops and subroutine calls before returning a status value.
- `read_and_copy_question_data`: Reads a word value from the structure pointed to by a6, uses it as an index (multiplied by 8) into a table at offset 2554 in memory, and copies bytes from that indexed entry into several global variables.
- `display_question_and_update_score`: Calls a setup routine, checks a global flag and clears it if set, then displays a question string selected by an index from the structure in a6 along with a score display; increments either a correct-answer counter or a wrong-answer counter at a global address depending on whether the question type is less than 3, and finally tail-calls another routine via the return address on the stack.
- `display_messages_and_initialize`: Prints a text string from a table via a display routine, then loops 40 times calling a wait routine.
- `process_input_and_update_position`: Loops reading input bits via a callback pointer, testing bits 7 through 3 to select one of four direction values stored at offsets 10–13 of a 16-byte entry in a table; when the selected value is not -1 it updates a position index and redraws the old and new positions by looking up coordinates from two tables indexed by type bytes.
- `frag_move_bsr_btst_bne_clr_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bsr_btst_bne_clr_bra_2`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `poll_input_with_timeout`: Reads a countdown from offset 16 of the structure in a5 and loops calling another routine while polling a global status word at 9000.
- `poll_input_with_countdown`: Reads a countdown value from offset 16 of the structure in a5 and calls another routine once per iteration, checking bit 7 of a global word each time; clears the word at offset 18 when bit 7 is clear, or returns the global word when bit 7 is set and the offset-18 word is zero.
- `parse_buffer_and_process_characters`: Reads bytes sequentially from a buffer in a0, checking each byte's high bit to decide whether to continue.
- `scan_buffer_for_high_bit_bytes`: Reads bytes from a buffer in a0 in a loop, advancing the pointer each time.
- `push_nibbles_to_stack`: Saves all registers, then loops d1 times: masks the low nibble of d0, looks up a byte in a table indexed by that nibble, pushes the byte and a return address onto the stack, then rotates d0 right by 4 bits.
- `frag_move_bra_6`: Short code fragment that copies the top of the stack to d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `skip_null_terminated_strings`: Loops d0 times, each time scanning forward through memory at a0 byte by byte until it finds a byte equal to 255 (255), advancing the pointer past it.
- `draw_nested_rectangles_with_borders`: Reads a rectangle from d0-d3 (x1, y1, x2, y2), expands it by 16 pixels on each side and draws two border rectangles using two different pattern tables via a blit routine, swapping the interrupt handler pointer at offset 28 of the structure in a6 between them.
- `initialize_amiga_hardware_and_display`: Clears chip memory at address 800, sets up the Amiga display with BPLCON0, DDFSTRT/DIFSTOP, DIWSTRT/DIWSTOP registers, disables all eight sprites, initializes the copper list pointer and DMA control, enables interrupts via INTENA and INTREQ, calls subroutines for audio and game state initialization, then branches to the main loop.
- `copy_memory_block_2`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `frag_moveq_move_addq_dbra_rts_2`: Short code fragment that loads 15 into d1, then copies d0 to the memory at a1 (advancing a1), then adds 2 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `copy_and_filter_data`: Copies words from source a0 to destination a1 in a loop.
- `frag_movea_move_rts_2`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `multiply_bcd_digits_by_factor`: Extracts three 4-bit nibbles from d0 by shifting and masking, multiplies each nibble by the value in d3 using unsigned multiply, then repositions the results into bits 0-3, 4-7, and 8-11 respectively and combines them with bitwise OR into d0.
- `initialize_coprocessor_loop`: Loops seventeen times, each iteration calling another routine twice, then a third routine, copying data from a fixed address to a destination, and writing a global variable at offset 6012 to the COP1LCH hardware register.
- `decrement_coprocessor_init_loop`: Loops seventeen times by decrementing a counter in d3 from sixteen down to zero, each iteration calling another routine twice, then a third routine, copying data from a fixed address, and writing a global variable at offset 6012 to the COP1LCH hardware register.
- `handle_vertical_blank_interrupt`: Saves all registers, reads the INTREQR hardware register, and tests bits four and five to determine which interrupt is pending.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_lea_move_rts_2`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `check_flag_and_dispatch_handler`: Tests a global word variable for negative and exits if so, otherwise calls another routine up to three times while comparing the same global against values 1 and 2.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `clear_bitplane_and_deinterleave_data`: Checks a global word flag at offset 4340; if nonzero, clears four bit planes via a fill routine using the chip memory base pointer and an offset.
- `xor_update_and_dispatch`: Adds a global offset to a global counter, stores the sum back, then XORs the new value with the old one and checks whether the upper 16 bits are nonzero.
- `process_bitplane_data_blocks`: Loads a graphics structure pointer from a global variable at offset 300A, follows its field at offset eight to get a bitplane data pointer into a0, loads another global variable at offset 2536 into a1, sets up a callback address in a2, passes thirty-two in d0 and five in d1, and calls a processing routine.
- `iterate_and_offset_bitplanes`: Saves d0-d1 and a1 on the stack, then in a loop decrements d1 starting from its input value.
- `frag_ori_btst_eori`: Short code fragment that merges 32 into d4, then tests bit d2 of d4, then tests bit d2 of the memory just below a0 (moving a0 down), then exclusive-ors 32 into d4.
- `frag_moveq_movea_lea_move_bsr_rts`: Short code fragment that loads 30 into d0, then copies a fixed memory address to a1, then loads the address of a location in the code into a3, then copies an indexed entry from a3 to d0, then loads 11 into d1, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then loads the address of a location in the code into a2, then calls another routine, then returns.
- `compute_offset_and_deinterleave_loop`: Saves registers d0-d1 and a1 on the stack, advances a1 by a word offset from the address in a2, then computes a destination offset by subtracting d0 from 48, halving the result, and multiplying by 40.
- `write_and_clear_bit_registers`: Writes the low word of d3 to a hardware register at offset 1934 from a0, clears the bit selected by d3 in two separate memory locations pointed to by a4 and a2 (post-incrementing a2), then reads a long from offset 3854 of a0 into d7 and tests that bit against the same two memory locations.
- `render_sprite_rows_with_clear_and_copy`: Looks up a source pointer from a table indexed by doubled d0, adds it to a graphics base pointer, and computes a destination in chip memory using d1.
- `render_question_bitplane_columns`: Loops sixteen times over columns of a question graphic, each time resolving a source pointer from a table entry and a global structure at offset 12, calling two subroutines to prepare the data, then computing a destination address in the bitplane memory by subtracting a per-column value from 48, halving it, multiplying by 40, and adding it to the base.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (andi.l, andi.l) and then falls through into the code that follows, with no return of its own.
- `process_bytes_with_bitplane_ops`: Loops 12 times, reading a control byte from the buffer in a2 each iteration.
- `dispatch_question_display_index`: Takes an index in d0, doubles it, and reads two 16-bit values from a PC-relative word table using that doubled offset as an index.
- `frag_move_lea_bra`: Short code fragment that copies 65535 to a fixed memory address, then loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 64 to d0, then copies 16 to d1, then copies 191 to d2, then copies 55 to d3, then jumps to another point in the code.
- `frag_lea_move_bsr_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 128 to d0, then copies 112 to d1, then copies 63 to d2, then copies 63 to d3, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 96 to d0, then copies 16 to d1, then copies 127 to d2, then copies 95 to d3, then jumps to another point in the code.
- `initialize_and_execute_functions`: Saves all registers, stores a global base address into offset 22 of the graphics system structure, calls a setup routine with coordinates (64, 0, 191, 71), then invokes two sub-routines with specific parameters and source offsets from a global data area.
- `frag_move_bsr_movea_adda_lea_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then adds the memory at a0 to a0, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then calls another routine, then returns.
- `conditionally_initialize_and_copy_blocks`: Calls a routine with zero, then tests a global flag; if the flag is zero it clears two globals, stores a base address into offset 22 of the graphics structure, calls a setup routine with coordinates (128, 112, 63, 63), and invokes another routine using data from an object pointer.
- `fill_table_with_value`: Loops 64 times writing the value in d0 as a long to consecutive entries spaced 10 bytes apart starting at offset 36496 from a global base address, storing the same value in both the current and next slot of each entry.
- `frag_lea_add_adda_movea_jsr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a3, then adds d6 to d6, then adds an indexed entry from a3 to a3, then copies a1 to a2, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `call_function_table_loop`: Loads a jump table address into a3, indexes it by d6 doubled to find a function pointer, copies a1 to a2, calls that function, then advances a1 by 40 bytes and loops back while counting down d7.
- `call_routine_table_entries`: Loads the address of a jump table into a3, doubles d6 to form a word index, then adds the indexed entry from the table to a3 to obtain a routine address.
- `initialize_blitter_registers`: Tests a global word value and spins until it is non-negative, then sets the blitter data, control, and size registers at custom chip base to specific values including BLTCON0 to 496 and BLTSIZE to 19968.
- `frag_move_dbra_rts_2`: Short code fragment that copies 3999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loops back while counting down d0, then returns.
- `xor_data_blocks_nested`: Reads an outer count from a0, then for each iteration reads an inner count and a base offset, shifts it right by 2 to compute a destination address relative to a1.
- `rotate_left_word_array`: Sets the condition code register to extend mode with andi.b 224, then performs 13 consecutive rotate-left-through-carry operations on words at a global memory area using pre-decrement addressing.
- `setup_blt_copper_masks`: Performs four Blitter DMA transfers using different BLTCON0 function codes (copy, clear, complement-copy) to copy mask data from a source table at chip memory offset 7680 and set up copper list masks in the playfield area.
- `parse_and_dispatch_byte_stream`: Reads bytes sequentially from the buffer in a0, returning when it encounters a byte with the high bit set.
- `store_byte_to_circular_buffer`: Saves d1 and a1, loads the current write index from a global word variable, stores the byte in d0 into a table at that index, then increments the index.
- `read_byte_from_circular_buffer`: Clears d0 as a default return value, then checks whether two global word variables differ.
- `frag_move_cmp_bne_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `load_question_and_answers`: Decrements a global countdown variable; when it reaches zero, reads a question index via a helper routine, looks up the corresponding question data from a table, and copies 40 answer strings (each 26 bytes) into a display buffer.
- `compute_bitwise_or_negation_planes`: Loops 32 times reading two long values from a0, ORing them into accumulators d0 and d1.
- `copy_words_to_bit_planes`: Loops 32 times reading pairs of long values from source a0 and distributing their high and low words into four bit-plane destinations at offsets 0, 8000, 16000, and 24000 from a1.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies 31 to d2, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `process_table_entry`: Reads a table entry using a counter value in d0, calculates offsets based on the entry, and processes data through two subroutine calls before returning.
- `render_bit_planes_decrementing_counter`: Loops from a counter of 32 down to zero in steps of two, each iteration copying the destination pointer from a1 to a0, clearing two registers, calling two subroutines, then looking up an offset in a table indexed by the counter value and adjusting a1 by that offset multiplied by 40 before calling another subroutine; exits when the counter goes negative.
- `render_bit_planes_incrementing_counter`: Loops from a counter of zero up to 32 in steps of two, each iteration copying the destination pointer from a1 to a0, clearing two registers, calling two subroutines, then looking up an offset in a table indexed by the counter value and adjusting a1 by that offset multiplied by 40 before calling another subroutine; exits when the counter reaches 32.
- `deinterleave_words_set_ones_terminator_2`: Loops up to 48 times reading six longs from a source buffer in a0 and distributing their low words as three consecutive words at a1 and high words at separate offsets, writing a long of all-ones and a word of -1 as terminators per block, then advancing the destination pointer by 40 bytes when the counter wraps.
- `deinterleave_words_set_ones_terminator`: Loops d7 times, each iteration reading six longs from a0 and distributing their low words as three consecutive words at a1 and their high words as three consecutive words at an offset of 8000 bytes below a1, then writing a long of all-ones and a word of all-ones at offsets 24000 and 24004 from a1; advances a1 by 20 when a secondary counter d6 is non-positive.
- `deinterleave_words_clear_terminator_2`: Loops up to 48 times reading six longs from a source buffer in a0 and distributing their low words as three consecutive words at a1 and high words at separate offsets, writing a long of zero and a word of zero as terminators per block, then advancing the destination pointer by 40 bytes when the counter wraps.
- `deinterleave_words_clear_terminator`: Loops d7 times, each iteration reading six longs from a0 and distributing their low words as three consecutive words at a1 and their high words as three consecutive words at an offset of 8000 bytes below a1, then writing a long of zero and a word of zero at offsets 24000 and 24004 from a1; advances a1 by 20 when a secondary counter d6 is non-positive.
- `fill_bit_plane_blocks_pattern`: Copies d0 into d1 and d2, then loops 47 times storing three words at offsets -8000, 0, 8000, and 16000 from a1 to fill four bit planes.
- `fill_bit_planes_clear_last`: Copies d0 into d1 and d2, then loops 48 times storing three words at offsets -8000, 0, 8000, and 16000 from a1 while clearing a long and a word at offset 24000 to zero.
- `compute_bitmask_planes_2`: Reads pairs of 16-bit words from a source structure (offset by an index passed in d0 added to a global pointer), ORs them together, computes the bitwise NOT of the combined value, and stores four results per pair into four separate planes of a destination buffer pointed to by a1 at offsets 0, 8192, 16384, and 24576 bytes.
- `frag_adda_move_bsr_movea_lea_bra_4`: Short code fragment that adds 6572 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_5`: Short code fragment that adds 6574 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 1 to d0, then copies 65534 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_6`: Short code fragment that adds 6584 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `apply_bitmask_planes_repeatedly`: Adds 6586 to a1, saves it on the stack, calls another routine, then loops 27 times with d0 set to 1, d1 set to 65534, and d2 as the loop counter, calling a function through a pointer loaded from a table; each iteration advances a1 by 40 bytes.
- `frag_moveq_move_lea_dbra_rts_2`: Short code fragment that loads 0 into d0, then copies 311 to d1, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_move_lea_moveq_addi_dbra_rts_2`: Short code fragment that copies an address to a fixed memory address (3 times in a row), then copies 199 to d0, then loads the address of a fixed memory address into a0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 40 to d1, then loops back while counting down d0, then returns.
- `normalize_bounds_call_fill_routines`: Compares coordinate pairs in d0/d1 against d2/d3, swapping them so that d0 and d1 hold the smaller values, then computes width and height as differences; pushes all six values onto the stack and calls two different subroutines twice each with the stored coordinates and dimensions, skipping any call when the corresponding count on the stack is zero.
- `call_function_with_complement_loop`: Scales a register by four to index into a local table, uses another register as a word index into chip memory at offset 768, and combines offsets from the base in a6 at offsets 22 and 26 with values read from the table entry.
- `fetch_and_call_table_functions`: Loops d2 times, computing a data pointer from a per-entry offset table indexed by d0 and a word-table entry at offset 3072 in memory indexed by d1 doubled.
- `blit_pattern_copy_2`: Performs multiple bit-block transfers using pattern data from a table, copying rows of pixels with specific horizontal and vertical offsets into graphics memory locations across four interleaved planes spaced 32768 bytes apart.
- `frag_move_add_lea_adda_rts_2`: Short code fragment that copies d0 to the memory at an offset from a6, then adds d0 to d0, then loads the address of a location in the code into a0, then adds an indexed entry from a0 to a0, then copies a0 to the memory at an offset from a6, then returns.
- `frag_btst_bchg_and_rts_2`: Short code fragment that tests bit d0 of the memory at a2, then tests bit d0 of the memory just below a6 (moving a6 down), then tests bit d0 of a location in the code, then flips bit d0 of the memory just below a2 (moving a2 down), then masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_or_and_rts_9`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_and_or_rts_8`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_or_and_rts_10`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_and_or_rts_9`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_11`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_10`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_12`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_11`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_13`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_12`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_14`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_13`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_15`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_14`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_16`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_eor_and_rts_2`: Short code fragment that exclusive-ors d0 into the memory at a1, then exclusive-ors d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `accumulate_keypresses_dispatch_action`: Tests bit 0 of a flag at offset 48 in the structure pointed to by a6; if clear and the key code in d0 is below 32, it calls one of two subroutines based on bit 3 of that flag.
- `dispatches_quiz_menu_actions`: Contains a jump table of opcode values (decreasing by 4 from 128 down to 4) that selects among several action stubs.
- `advance_counter_and_call_handler`: If d0 is zero, adds the value at offset 58 of the structure in a6 to the counter at offset 50 and returns.
- `decode_chip_bitplane_data`: Decodes chip-memory bitplane data from a compressed record in the structure pointed to by a6, writing 16-bit words into four interleaved bitplanes at offsets 0, 8000, 16000 and 24000 bytes.
- `frag_movea_move_bra_4`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 4649 to d0, then jumps to another point in the code.
- `frag_movea_move_bra_5`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 300 to d0, then jumps to another point in the code.
- `setup_audio_dma`: Checks the DMA control register for an active audio channel, clears the interrupt request bit and resets AUD0LCH, AUD0LEN, AUD0PER, and AUD0VOL while waiting for the interrupt flag in loops.
- `check_condition_and_execute`: Tests a global variable at address 9912; if nonzero it enters a delay loop calling another routine 300 times.
- `execute_function_with_parameter`: Sets d0 to 1, navigates through the graphics library structure at offset 40 of the system resource pointer to obtain a table pointer via a local data reference, calls two function pointers from that table in sequence, and if the second call returns zero it calls a third function pointer before returning.
- `process_input_with_mask`: Sets d0 to 2, navigates through the graphics library structure at offset 40 of the system resource pointer to obtain a table pointer via a local data reference, calls two function pointers from that table in sequence, masks the result with 7, and if the masked value is zero it calls a third function pointer before returning.
- `init_audio_channels_and_adk`: Initializes four audio playback structures at offset 0 of a global table, each with an active flag, a bytecode stream pointer computed from a base address in a0 plus a relative offset from a sub-table indexed by d0, a shared interpreter routine pointer, a channel number (1, 2, 4, 8), and a volume value (128, 256, 512, 1024).
- `execute_bytecode_opcodes`: Decrements a counter at offset 0 of the structure in a2 and when it reaches zero reads an opcode byte from the stream pointed to by offset 2, dispatching through a jump table of 15 entries.
- `initialize_hardware_registers`: Initializes multiple hardware registers including CIAA_ICR, CIAA_PRA, CIAA_TAHI, CIAA_TALO, INTENA, and INTREQ with specific values.
- `cia_keyboard_irq_handler`: CIA-A keyboard interrupt handler that reads the raw scancode from CIA-A SDR, acknowledges the interrupt via CRA and clears CIAB SDR, then decodes key press and release events.
- `read_joystick_one_state_2`: Reads JOY1DAT from the custom chip and tests bits 9 and 1 for directional movement, building a bitmask in d2 with bits set at positions 0 through 3.
- `read_joystick_zero_state`: Reads JOY0DAT from the custom chip and tests bits 9 and 1 for directional movement, building a bitmask in d2 with bits set at positions 0 through 3.
