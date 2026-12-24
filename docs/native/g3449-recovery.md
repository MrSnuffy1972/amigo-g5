# Game 3449 (dragonstone (1994)(core design)(m3)(disk 1 of 4)[cr hlm]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03449). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3610272 top-level bytes in 24 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 29 raw-word lines |
| Functions named and described | pass, 99 of 99 named (0 author symbols), 99 of 99 described (12 by rule, 62 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 331 of 331 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 157156 bytes, 47 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2611 of 2612 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2478 |
| code | 3542 |
| data | 3412764 |
| unused | 191488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf:bootblock | 1 | 32 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:bootblock | 1 | 21 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:bootblock | 1 | 21 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:bootblock | 1 | 21 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 969 | 44 |
| Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked (raw code file, load address unknown) | 1 | 573 | 17 |
| Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked (raw code file, load address unknown) | 1 | 482 | 15 |
| Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked (raw code file, load address unknown) | 1 | 493 | 15 |

## Cases handled

- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf: custom-format (non-DOS) disk, 1684 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf: custom-format (non-DOS) disk, 1562 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: custom-format (non-DOS) disk, 1672 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpc01): 331 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: blocks 2-992 (bytes 1024-508416) hold 6 packed streams (C: Compact, RNC1: Rob Northen RNC1 Compressor) found by scanning, 96% of the bytes
- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: blocks 1069-1759 (bytes 547328-901120) hold 9 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 94% of the bytes
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf: blocks 2-1685 (bytes 1024-863232) hold a RNC1: Rob Northen RNC1 Compressor stream (862208 -> 53582 bytes)
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf: blocks 2-1563 (bytes 1024-800768) hold a RNC1: Rob Northen RNC1 Compressor stream (799744 -> 46894 bytes)
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: blocks 2-991 (bytes 1024-507904) hold a RNC1: Rob Northen RNC1 Compressor stream (506880 -> 56680 bytes)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: blocks 1078-1759 (bytes 551936-901120) hold a RNC1: Rob Northen RNC1 Compressor stream (349184 -> 67840 bytes)
- 3 never-loaded region(s), 157156 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 7 packed track region(s), 29696 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `poll_flag_update_custom_regs` (runtime segment an address (play-lgpc01)): The routine writes a constant to memory derived from a register and conditionally calls another routine. Kind: disk hardware check. Pass path: The routine proceeds through the loop without breaking early, and the check passes if the disk drive status allows continuation (i.e., CIAA_PRA bit 3 is set)..
- `set_audio_dma_control` (runtime segment an address (play-lgpc01)): The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable. Kind: disk hardware sync check. Pass path: branch taken when bne.b an address is not taken (i.e., the condition for the bne is false, meaning the check passed).
- `frag_lea_move_bsr_btst_bne_moveq_bra` (runtime segment an address (play-lgpc01)): Short code fragment that loads the address of a fixed memory address into a1, then copies 2500 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code. Kind: disk hardware check. Pass path: bne.b an address.
- `frag_move_tst_bpl_moveq` (runtime segment an address (play-lgpc01)): Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1. Kind: disk hardware check. Pass path: beq.b an address (branch taken when check passes).
- `frag_move_addq_bclr_bset_rts` (runtime segment an address (play-lgpc01)): Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: CIAB_PRB is set to the result of the bit manipulation operation, indicating a successful hardware state check.
- `frag_moveq_move_bclr_bsr_bra` (runtime segment an address (play-lgpc01)): Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code. Kind: disk hardware check. Pass path: tst.b -an address(a6) branches to an address (likely success path), followed by bsr.w an address (continues execution).
- `update_port_bits` (runtime segment an address (play-lgpc01)): Modifies specific bits in a hardware port register based on input conditions, clears certain bits, writes the modified value to memory, then sets a bit and writes again before returning. Kind: disk hardware check. Pass path: The routine updates CIAB_PRB (port B of CIAB) with specific bit patterns, likely checking for presence of certain hardware (like a disk drive or specific peripheral) by reading and writing port bits. The check passes if the hardware is pres.
- `frag_bsr_move_rts` (runtime segment an address (play-lgpc01)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: CIAB_PRB is set to the value returned by sub_1604(), indicating successful hardware verification.
- `mask_input_byte` (runtime segment an address (play-lgpc01)): Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1. Kind: disk hardware check. Pass path: The check passes if the value in CIAB_PRB matches expected bits after masking, and the branch condition (likely based on a lookup or bit test) leads to a successful continuation of execution..

## Functions


### Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf:bootblock

- `boot_entry_point`: Sets up initial register state, stores address in memory, executes a trap instruction, and handles conditional branching based on carry flag status.
- `initialize_coprocessor`: Sets up coprocessor registers with specific values, enables DMA and interrupts, and performs data copying and XOR operations before calling another routine.

### Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:bootblock

- `frag_lea_move_trap_addi_btst_subq_bgt`: Short code fragment that loads the address of a location in the code into a6, then copies a6 to a fixed memory address, then raises software trap 0, then adds 31493 to d1, then tests bit d2 of the memory at an offset from a1, then tests bit d4 of the memory at a2, then tests bit d2 of d2, then subtracts 4 from the memory at a6, then branches if the comparison was greater.
- `reset_custom_and_copy_boot_data`: Writes the value 32767 to four Custom chip registers (DMACON, INTENA, INTREQ, ADKCON) at offsets 150, 154, 156, and 158 from the Custom base in a6.

### Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:bootblock

- `boot_block_entry_loader`: Loads a PC-relative address into a6, stores it at absolute address 128, executes a supervisor trap to call the Kickstart reset routine, then tests bits in registers and memory locations before decrementing a byte at a6 and branching back if greater than zero.
- `reset_custom_and_copy_boot_data_2`: Writes the value 32767 to four Custom chip registers (DMACON, INTENA, INTREQ, ADKCON) at offsets 150, 154, 156, and 158 from the Custom base in a6.

### Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:bootblock

- `boot_block_entry_loader_2`: Loads a PC-relative address into a6, stores it at absolute address 128, executes a supervisor trap to call the Kickstart reset routine, then tests bits in registers and memory locations before decrementing a byte at a6 and branching back if greater than zero.
- `disable_dma_and_copy_block`: Writes 32767 to DMACON, INTENA, INTREQ and ADKCON to disable all DMA channels and interrupts, then copies 1024 bytes from a source table to the chip memory at address a fixed address using a byte-by-byte loop with DBRA on D7, and finally jumps to an address in the copied region.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `wait_vbg`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `initialize_and_process_input`: Initializes a memory area with zeros, performs interpolation calculations, processes input from a global variable, and updates a counter based on bit tests of the global variable and a status byte from CIAA_PRA.
- `initialize_global_variable`: Sets a global variable to a specific 32-bit constant value and then calls another routine multiple times, returning a value from the stack.
- `calculate_and_accumulate`: Processes a sequence of words from memory, performing conditional calculations and accumulation operations on data pointers based on signed word values.
- `fill_and_interpolate`: Initializes a memory area with zeros, then performs multi-step interpolation calculations on word values using division, negation, and bit manipulation operations.
- `process_input_condition`: Loads a word value from a table using a scaled index, calls another routine with that value, stores the result to a memory location, and then loads two additional words from the same table.
- `process_input_data`: Checks input value against a specific constant and sets bits in a global variable based on the comparison result, then calls another routine with different values.
- `handle_input_conditions`: Processes input conditions by testing bits in a global variable, calling another routine for each set bit, and comparing results against fixed values from memory.
- `process_input_loop`: Processes input data through a loop that calls another routine, performs comparisons against specific values, and executes conditional code paths based on those comparisons.
- `decode_intro_index_table`: The routine calculates an index from input registers using division and modulo arithmetic, then iterates through a table to accumulate a result while checking global flags.
- `initialize_game_state`: Initializes game state variables and performs validation checks based on input conditions, updating internal structures and handling conditional logic for game flow control.
- `poll_flag_update_custom_regs`: The routine writes a constant to memory derived from a register and conditionally calls another routine.
- `write_sync_gap_words`: Writes a repeated MFM sync longword into the track buffer on each of eleven passes, calling helper routines between writes.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_and_update_state`: Validates various game state conditions through multiple checks including bit tests, comparisons, and subroutine calls, updating internal counters and returning different values based on validation results.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `decode_512_byte_sector_3dgalax`: Combines alternating bits from two source halves separated by 512 bytes into 128 destination longwords while preserving d0 through d3 and a0 through a2.
- `loop_clear_flag_bitwise_mix`: Derives a loop count from d0 shifted right by two, calls two routines on each pass until the counter wraps past zero, calls the same two routines once more, and returns with d0 and d1 unchanged.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `set_audio_dma_control`: The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 2500 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_steps`: Looks up a word in a table by a stored index, compares the 15-bit fields of two inputs, repeats an unnamed routine for the difference, then stores the new value back into the table.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `update_port_bits`: Modifies specific bits in a hardware port register based on input conditions, clears certain bits, writes the modified value to memory, then sets a bit and writes again before returning.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `setup_and_validate`: Prepares stack space, initializes registers, calls a validation routine, compares results against specific values, and handles conditional execution based on those comparisons.

### Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked (raw code file, load address unknown)

- `dispatch_event_via_jump_table`: Shifts the low word of d0 left by two and uses it as an index into a global jump table; if the result is non-negative it performs an indirect jump through that table.
- `initialize_scene_data_and_display`: Writes 32 to offset 156 of the structure in a6, then checks bit 5 of the byte at offset 31 and returns immediately if clear.
- `scatter_byte_rows_into_strided_buffer`: Reads a character code from the buffer in a0, subtracts 32, multiplies by 24 to index into a global table via a2, then loops 40 times copying one byte per iteration from consecutive source bytes into destination positions spaced 40 bytes apart starting at a1.
- `scatter_word_rows_into_strided_buffer`: Reads a character code from the buffer in a0, subtracts 32, multiplies by 96 to index into a global table via a2, then loops 48 times copying one word per iteration from consecutive source words into destination positions spaced 40 bytes apart starting at a1.
- `lookup_string_index_and_scatter_words`: Reads a character from the buffer in a0 and searches a global null-terminated string table via a3 to find its index by comparing bytes until a match.
- `frag_movem_addq_bsr_moveq_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then adds 1 to the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then compares the memory at an offset from a5 with 15, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_movem_subq_bsr_moveq_tst_bne_rts`: Short code fragment that saves registers on the stack, then subtracts 1 from the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `copy_record_block_to_scratch_buffer`: Reads a 16-bit index from offset 26 of the structure in a5, multiplies by 46, and adds it to offset 476 of that structure to locate a source record.
- `increment_index_and_copy_records`: Increments the 16-bit counter at offset 22 of the structure in a5, calls another routine to copy paired records to scratch tables, then returns -1 unless the counter equals 15, in which case it returns 0.
- `decrement_index_and_copy_records`: Decrements the 16-bit counter at offset 22 of the structure in a5, calls another routine to copy paired records to scratch tables, then returns -1 unless the counter equals 0, in which case it returns 0.
- `copy_paired_records_to_scratch_tables`: Reads a 16-bit index from offset 22 of the structure in a5, multiplies by 14, and adds it to offsets 252 and 28 of that structure to locate two source arrays.
- `increment_second_index_and_copy`: Increments the 16-bit counter at offset 24 of the structure in a5, calls another routine to copy records and interpolate bitmaps, then returns -1 unless the counter equals 15, in which case it returns 0.
- `decrement_index_and_copy_bitmaps`: Decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps using that index.
- `copy_records_and_interpolate_bitmaps`: First copies 6 words from offset 252 plus index times 14 of the structure in a5 into a PC-relative table.
- `accumulate_offsets_and_fill_display`: Increments a global frame counter, computes a combined offset from two PC-relative tables indexed by masked values of that counter, writes three consecutive 32-bit entries spaced 14 bytes apart into a buffer area, accumulates ten longword deltas across another table, then calls two sub-routines eleven times with fixed destination addresses to populate display data.
- `decode_word_into_display_fields`: Reads a 16-bit word from a0, masks with 127, and advances a0 by 4.
- `unpack_bitfield_entry_data`: Reads a 16-bit word from the buffer in a0, masks it with 127, and stores the low nibble multiplied by 17 (bitwise NOT) as a byte at offset 3 of the structure in a2.

### Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked (raw code file, load address unknown)

- `dispatch_event_via_jump_table_2`: Shifts the low word of d0 left by two and uses it as an index into a global jump table; if non-negative it jumps indirectly through that entry.
- `initialize_scene_data_and_display_2`: Writes 32 to offset 156 of the structure in a6, then checks bit 5 of the byte at offset 31 and returns if clear.
- `scatter_byte_font_glyphs`: Reads 40 character codes from the buffer in a0, subtracts 32 from each to index into a byte font table with stride 24, and copies 24 bytes per glyph into a destination buffer in a1 using a stride of 40 bytes between columns.
- `scatter_word_font_glyphs`: Reads 20 character codes from the buffer in a0, subtracts 32 from each to index into a word font table with stride 96, and copies 48 words per glyph into a destination buffer in a1 using a stride of 40 bytes between columns.
- `scatter_named_word_glyphs`: Reads 20 character codes from the buffer in a0, searches a null-terminated name table to find each code's index, then copies 48 words per glyph from a word font table with stride 96 into a destination buffer in a1 using a stride of 40 bytes between columns.
- `increment_index_and_copy_word_array`: Increments the 16-bit counter at offset 26 of the structure in a5 by one, then calls another routine to copy a word array from the structure using that index.
- `decrement_index_and_copy_word_array`: Decrements the 16-bit counter at offset 26 of the structure in a5 by one, then calls another routine to copy a word array from the structure using that index.
- `copy_word_array_from_struct`: Reads a 16-bit index at offset 26 of the structure in a5, multiplies it by 44 to compute an offset into data starting at offset 486 of the same structure, and copies 21 consecutive words from that location into a global buffer.
- `increment_index_and_copy_dual_arrays`: Increments the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy dual word arrays from the structure using that index.
- `decrement_index_and_copy_dual_arrays`: Decrements the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy dual word arrays from the structure using that index.
- `copy_dual_word_arrays_from_struct`: Reads a 16-bit index at offset 22 of the structure in a5, multiplies it by 14 to compute an offset into two arrays starting at offsets 262 and 38 respectively, then loops 6 times copying one word from the first array to each of two global buffers and one word from the second array to a third global buffer.
- `increment_index_and_interpolate_grid`: Increments the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy a word array and interpolate a grid using that index.
- `decrement_index_and_interpolate_grid`: Decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy a word array and interpolate a grid using that index.
- `copy_word_array_and_interpolate_grid`: The first part copies 6 words from an array at offset 262 plus index times 14 in the structure in a5 into a global buffer.
- `update_scroll_and_fill_color_slots`: Adds 32768 to a global scroll counter, computes an address from the lower 6 bits masked and multiplied by 36 plus a base offset, then writes that address as two 32-bit entries with stride 12 into a local buffer.

### Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked (raw code file, load address unknown)

- `dispatch_via_function_table`: Takes a 16-bit index in the low word of d0, shifts it left by 2, and if non-negative uses it as an offset into a global jump table to dispatch to one of several handlers via an indirect jump.
- `load_scene_data_and_init`: Sets a word at offset 156 of the structure in a6 to 32, checks bit 5 of the byte at offset 31, and returns if clear.
- `scatter_byte_glyphs_alternate_table`: Reads 40 character codes from the buffer in a0, subtracts 32 from each to index into a byte font table with stride 24, and copies 24 bytes per glyph into a destination buffer in a1 using a stride of 40 bytes between columns; functionally identical to another routine but referencing a different font data table.
- `scatter_word_glyphs_alternate_table`: Reads 20 character codes from the buffer in a0, subtracts 32 from each to index into a word font table with stride 96, and copies 48 words per glyph into a destination buffer in a1 using a stride of 40 bytes between columns; functionally identical to another routine but referencing a different font data table.
- `copy_sprite_entries_from_table`: Reads 19 byte indices from the buffer in a0, matches each against a PC-relative lookup table to find an index, multiplies by 96 to offset into a global data table, then copies 48 words with stride 40 into the output buffer at a1, advancing a1 by 2 after each entry.
- `frag_movem_addq_bsr_moveq_cmpi_bne_rts_2`: Short code fragment that saves registers on the stack, then adds 1 to the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then compares the memory at an offset from a5 with 15, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_movem_subq_bsr_moveq_tst_bne_rts_2`: Short code fragment that saves registers on the stack, then subtracts 1 from the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `copy_word_records_to_scratch`: Reads a 16-bit index from offset 26 of the structure in a5, multiplies it by 56, adds it to offset 486 of that structure to locate source data, then copies 27 words with stride 4 into a PC-relative global table.
- `increment_index_and_copy_paired_records`: Increments the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy paired records to scratch tables using that index.
- `decrement_index_and_copy_paired_records`: Decrements the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy paired records to scratch tables using that index.
- `copy_paired_records_to_scratch_tables_2`: Reads a 16-bit index from offset 22 of the structure in a5, multiplies by 14, and adds it to offsets 262 and 38 of that structure to locate two source arrays; then copies 6 words from each source into three separate PC-relative global tables with stride 4.
- `increment_index_and_copy_bitmaps`: Saves all registers, increments the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps.
- `decrement_index_and_copy_bitmaps_2`: Saves all registers, decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps.
- `copy_records_and_interpolate_bitmaps_2`: First copies 6 words from offset 252 plus index times 14 of the structure in a5 into a PC-relative table.
- `update_sprite_pointers_and_copy_tiles`: Adjusts two counters at offsets 30 and 34 of the structure in a5 by subtracting constants, masks each to 7 bits, multiplies by 36, adds a base address, and stores the resulting addresses into two pairs of PC-relative entries.
