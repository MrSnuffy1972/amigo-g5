# Game 6384 (peter schmeichel soccer (1994)(zeppelin)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06384). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907296 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 126 of 126 named (0 author symbols), 126 of 126 described (39 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 442 of 442 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 27136 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2072 of 2072 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 51503 |
| code | 9680 |
| data | 807713 |
| unused | 38400 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf:bootblock | 1 | 38 | 2 |
| logged disk load from Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf boot-block load | 1 | 1069 | 85 |
| logged disk load from Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf boot-block load | 1 | 155 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 482 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 290 | 11 |
| Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf bytes 432640-437760 (code never loaded by a reference run) | 1 | 38 | 2 |
| Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf bytes 439296-457216 (code never loaded by a reference run) | 1 | 0 | 0 |
| Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf bytes 576512-579072 (code never loaded by a reference run) | 1 | 0 | 0 |
| Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf blocks 855-857 (bytes 437760-439296) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: custom-format (non-DOS) disk, 1675 non-empty blocks: matched against track-loaded segments
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: the boot block reads 30720 bytes from disk offset 53248 to an address (found statically); recovered as a unit
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: the boot block reads 22528 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- runtime segment an address: 313 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: bytes 432640-437760 look like code no run loaded: recovered position-independently (load address unknown)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: bytes 439296-457216 look like code no run loaded: recovered position-independently (load address unknown)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: bytes 576512-579072 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: 5 logged loads cover 78848 bytes of the image
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: 7 track-loaded blocks found in recovered runtime segments and classified through them
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 2-103 (bytes 1024-53248) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.91)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 164-251 (bytes 83968-129024) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.38)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 253-393 (bytes 129536-201728) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.10)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 398-531 (bytes 203776-272384) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.51)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 541-576 (bytes 276992-295424) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.16)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 579-779 (bytes 296448-399360) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.89)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 792-810 (bytes 405504-415232) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.49)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 815-818 (bytes 417280-419328) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.98)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 839-842 (bytes 429568-431616) outside the filesystem hold data, not code (opcode density 0.023, entropy 2.60)
- Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf blocks 855-857 (bytes 437760-439296) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 1536 bytes decode)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 898-944 (bytes 459776-483840) outside the filesystem hold data, not code (opcode density 0.030, entropy 5.73)
- peter schmeichel soccer (1994)(zeppelin)[cr csl]/Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf: blocks 966-1026 (bytes 494592-525824) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.16)
- 4 never-loaded region(s), 27136 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 349184 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf:bootblock

- `boot_load_and_jump_to_code`: Calls a helper, allocates 30720 bytes of fast memory via AllocMem with MEMF_CLEAR and MEMF_CHIP flags, fills an IO request structure in a1 with the allocated buffer address, length 30720, command word 2, and a target address of 53248, then calls DoIO to load data.
- `execute_io_request_and_jump`: Saves all registers, fills fields of an IO request structure in a1 with a task address, unit number, command word, and length, then calls DoIO to execute it.

### logged disk load from Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf boot-block load

- `mute_audio_and_initialize_system`: Clears all four audio channel volume registers, sets a global variable to 45, then makes two supervisor-mode trap calls that each set the stack pointer to a new value.
- `main_game_initialization_entry`: Saves all data and address registers to chip RAM at 8192, calls a hardware setup sub-routine, then jumps through a chip RAM pointer at 16384.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `copy_words_and_configure_audio`: Copies 61 words from a source table in chip RAM to a destination buffer at address 48000, then initializes multiple fields of an audio channel structure via a6, setting volume, period, length, and control registers for four audio channels.
- `invoke_movement_queue_handler`: Loads constants into d0 through d3 (zero, 40 decimal, 63 decimal, zero), sets a0 to a chip RAM address minus 34 bytes and a1 to a PC-relative data table, then calls the movement processing routine.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_move_lea_bsr_tst_bne_rts`: Short code fragment that loads 0 into d0, then copies 311 to d1, then copies 655 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_moveq_move_lea_bsr_tst_bne_rts_2`: Short code fragment that loads 0 into d0, then copies 980 to d1, then copies 145 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_moveq_move_lea_bsr_tst_bne_rts_3`: Short code fragment that loads 0 into d0, then copies 166 to d1, then copies 145 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_moveq_move_lea_bsr_tst_bne_rts_4`: Short code fragment that loads 0 into d0, then copies 1126 to d1, then copies 243 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `process_movement_queue_entry`: Saves registers, extracts a direction from the low bits of d0 and a speed from d1 divided by 11, then enters a loop that calls a sub-routine to process each step.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times, checking flags and conditionally writing constant patterns to table entries while calling validation routines.
- `retry_disk_read_operations`: Loops up to four times attempting disk operations by configuring DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ registers.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_track_parameters_and_compute`: Calls a helper routine and checks its result against a global value at offset -18 from a6.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `validate_and_process_object_collision`: Loads an object pointer from a stack frame, scales an index by multiplying by 1120 to offset into an array, calls several helper routines to compare state fields and check bit flags, tests whether a computed value falls within a range defined by two words on the stack, and conditionally performs collision checks and data copies between structures at offsets 8, 48, 56, and 64 of the object.
- `validate_and_advance_object_state`: Calls two helper routines with pointers derived from a5 and compares their results; if they differ it exits early.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `check_audio_and_status`: Clears register d1, calls one routine, checks if the high byte of a value from a hardware register is 60, and if so calls another routine; otherwise it checks bit 6 of a global variable and calls a third routine before returning.
- `process_audio_data_and_reset_volumes`: Scans up to 128 bytes from a source buffer comparing each against a running maximum, then builds a pointer table of 30 entries using stride values read from a structure.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_lea_addq_move_cmp_blt_clr_br`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then clears a fixed memory address, then jumps to another point in the code.
- `initialize_audio_channel_descriptors`: Loads four PC-relative descriptor addresses into a6 paired with four hardware audio register block addresses starting at a fixed address in a5, calling a setup sub-routine for each pair.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `queue_audio_samples_from_display_list`: Sets up chip RAM pointers, reads a byte index from a global variable to look up a value from a table at offset 952 in chip RAM, scales it by 4 and adds a second global word offset.
- `process_display_list_entry`: Reads a 4-byte entry from a display list indexed by d1, extracts a high-nibble command type from the first two bytes, looks up parameters from a table via a pointer table at offset 9376, and populates fields in the structure pointed to by a6 including DMA control data.
- `dispatch_effect_by_low_nibble_2`: Adds d3 to a long at offset 4 of the structure in a6 and stores the sum at offset 10, copies a word from an indexed table into offset 14, transfers a word from offset 18 to a5, then masks the word at offset 0 with 4095; if nonzero it reads the low nibble of byte 2 and branches to one of several handlers based on whether the value equals 3 or not.
- `configure_dma_and_dispatch_effect`: Masks the word at offset 0 of the structure in a6 to 12 bits and stores it back, writes the word at offset 20 to DMACON, clears byte 27, copies a pointer from offset 4 into a5 along with two masked values into offsets 4 and 6 of that structure, ORs the DMACON value into a global variable, then branches to another routine that dispatches based on the low nibble of the byte at offset 2.
- `update_audio_channel_addresses`: Waits with two delay loops of 300 iterations each, then enables DMA via DMACON. It loads precomputed audio address and length pairs from four table entries into AUD0 through AUD3 LCH and LEN registers.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `clamp_scroll_value_to_maximum_2`: Reads a byte from offset 3 of the structure in a6, stores it at offset 23 if nonzero and clears offset 3, then checks a word at offset 24; if nonzero it adds or subtracts the stored byte from the word at offset 16 depending on a sign flag at offset 22, clamps the result to the value at offset 24 if it exceeds it, clears offset 24, and writes the final value to offset 6 of the structure in a5.
- `clamp_scroll_value_to_maximum`: Subtracts d0 from the word at offset 16 of the structure in a6, compares the result against the word at offset 24, and if the value at offset 24 is greater or equal it stores that value into offset 16 and clears offset 24.
- `compute_phase_offset_increment`: Reads a byte from offset 3 of a structure in a6 and stores it at offset 26 if nonzero.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_scroll_mode_handler`: Reads a 12-bit field at offset 2 of the structure in a6; if zero, copies a word from offset 16 to offset 6 of the structure in a5 and returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrement_position_clamp_minimum`: Subtracts a byte parameter from a 16-bit position.
- `increment_position_clamp_maximum`: Adds a byte parameter to a 16-bit position.
- `dispatch_effect_by_low_nibble`: Reads the byte at offset 2 of a structure in a6, masks it with 15, and branches to one of five handlers based on the result.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then inverts a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_cmpi_ble_move_rts`: Short code fragment that compares the memory at an offset from a6 with 64, then branches if the comparison was less or equal, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.

### logged disk load from Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf boot-block load

- `refill_bit_stream_from_buffer`: Reads a long from the address pointed to by a0 (pre-decremented), stores the low byte into d7 and a word into a global variable at a5, sets the CCR extend flag to 1, rotates d0 right through extend by one bit, and returns.
- `extract_bits_from_stream`: Shifts a 32-bit value in d0 right one bit at a time, calling another routine to refill the stream when it becomes zero, accumulating extracted bits into d2 over a loop controlled by d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_palette_nibbles`: Decrements red, green, and blue palette nibble values across 16 words while maintaining the counter state through 17 steps.
- `fade_palette_nibbles_to_target`: When enabled, compares 16 palette words with target words, increments each differing color nibble, and clears the counter after 17 updates.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (7 times in a row), then clears the memory at a0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0) (7 times in a row), then copies the memory at a1 to the memory at a0, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2) (7 times in a row), then copies the memory at a1 to the memory at a2, then returns.
- `copy_table_entries_split_words`: Reads a global index, doubles it to select a pointer from a table, then loops three times copying each 40-byte-stride source entry into an 8-byte destination block by storing the low word at offset 6 and the high word at offset 2.
- `tiny_or_rts`: Small routine of 2 instructions that merges d0 into d0, then returns.
- `initialize_display_registers`: Sets up multiple hardware display registers including interrupt control, DMA configuration, and bitplane settings while initializing a table of word values.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `configure_blitter_channels`: Tests a global flag to select one of two base offsets (320 or 480) into a structure, then loops 19 times over entries spaced 2 bytes apart, clearing a word at each entry's offset and calling a blitter setup routine with the value from a nearby field masked to 16 bits.
- `setup_blitter_parameters_2`: Selects between two base offsets (240 or 480) based on a global flag, then loops 19 times copying words from the structure at offsets 0, 80, and 160 into three global variables, calling a blitter setup routine, storing the result into offset 400 or 560 of each entry, and setting a word at offset 320 or 480 to 1.
- `configure_blitter_registers_for_transfer`: Loads a source pointer from a global variable, adds an offset in d4 to form both the Blitter A path (chip RAM at 68000 plus offset) and the Blitter D path.
- `setup_blitter_parameters`: Computes blitter source and destination addresses from global variables for a chip memory table at base address 48450, then configures all blitter registers (path pointers, modulo values of 14 and 154, control words with function code 4010, first/last minterm masks, and size) and calls a subroutine to start the blit.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `wait_while_bit6_set`: Loops while bit 6 of the byte at offset 2 of the structure in a6 is set, and otherwise returns.
- `handle_vbi_blank_interrupt`: Reads the Amiga custom interrupt-enable and interrupt-request registers, masks with bits 4 through 6 to identify a vertical-blank-class interrupt, acknowledges it by writing back to the interrupt-request register, and branches on which bit was set.
- `process_keyboard_input`: Reads a byte from a hardware register, performs bit manipulation on it, and stores the result in two global variables while managing CIA interrupt control registers.
- `apply_keyboard_display_geometry`: Reads a keyboard byte from a global variable and selects one of two display configurations by writing DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, BPLCON0, BPL1MOD, and BPL2MOD with different constants for each case.
- `process_joystick_input`: Initializes a global byte to 255, reads JOY1DAT, and tests individual direction bits (bit 1, bit 9) and edge-detect transitions to clear corresponding bits in the global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_beq_clr_bsr_addq_cmpi_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then compares a fixed memory address with 9, then branches if the last result was not zero, then returns.
- `configure_blitter_operation`: Loops reading a word from an indexed table until it is non-negative, then writes BLTDPTH, BLTAPTH, BLTAMOD (32), BLTDMOD (32), BLTCON0 (2544), BLTCON1 (0), BLTAFWM and BLTALWM (both 65535), and BLTSIZE (14340) to the custom blitter registers, calls another routine, and increments a counter word in a global table.
- `copy_sprite_data_between_buffers`: Calls a copy routine twice for two sprite buffers at offsets from chip RAM base, then reads an index from a global variable, bounds-checks it between 10 and 13, looks up a word in a table at offset 5D0EA, uses that as an offset into another table to load two words from offsets 6000 and 7200 of a structure, stores them into globals, and calls a second routine twice with each value applied to the sprite buffers.
- `copy_sprite_data`: Copies sprite-related data between memory locations by iterating through multiple offsets and performing word-sized moves across several data structures, then adjusts pointers to continue processing.
- `apply_pattern_mask_to_sprites`: Fills a block of sprite data pointed to by a0 with the pattern 43690 (43690) across multiple rows spaced 80 bytes apart, looping over a count derived from a global variable.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lsr_andi_lea_rts`: Short code fragment that copies d0 to d4, then shifts d0 right by 4, then masks d0 with 15, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to the memory at a0 (advancing a0), then masks d4 with 15, then copies an indexed entry from a2 to the memory at a0, then returns.
- `select_matching_overlay_entry`: Clears several global state variables, reads two width values from offsets 8 and 88 of a structure at a fixed address, shifts each right by 3 bits, and stores them as globals.
- `update_animation_counter`: Decrements an animation counter and resets it when reaching zero, increments another counter with modulo arithmetic, and updates a memory location with the current animation frame value.
- `process_mouse_movement`: Reads JOY0DAT twice to extract horizontal and vertical mouse deltas by comparing current position bytes against stored previous values.

### Peter Schmeichel Soccer (1994)(Zeppelin)[cr CSL].adf bytes 432640-437760 (code never loaded by a reference run)

- `initialize_structure_fields_and_wait`: Stores a value from d1 into offset 84 of the structure in a6, writes constants 14 and 154 to offsets 100, 98, 102, and 104, copies registers d5 and d4 into offsets 64 and 66, stores -1 and 0 at offsets 68 and 70, copies d6 into offset 88, then calls another routine that waits while bit 6 of the byte at offset 2 of the structure is set.
- `wait_while_bit6_set_2`: Loops while bit 6 of the byte at offset 2 of the structure in a6 is set, and otherwise returns.
