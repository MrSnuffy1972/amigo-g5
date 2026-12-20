# Game 4003 (Indy Heat): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04003). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906912 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 106 of 106 named (0 author symbols), 106 of 106 described (55 by rule, 42 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 332 of 332 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 73834 bytes, 58 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1783 of 1792 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15226 |
| code | 3578 |
| data | 884524 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Indy Heat.adf:bootblock | 1 | 115 | 3 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 94 | 2 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 106 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 747 | 32 |
| Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown) | 1 | 730 | 58 |

## Cases handled

- Indy Heat/Indy Heat.adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- Indy Heat/Indy Heat.adf: the boot block reads 10752 bytes from disk offset 512 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 2048 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 512 bytes from disk offset 893952 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 1024 bytes from disk offset 894464 to an address (found statically); recovered as a unit
- runtime segment an address: 332 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Indy Heat/Indy Heat.adf: 4 logged loads cover 14336 bytes of the image
- Indy Heat/Indy Heat.adf: blocks 22-92 (bytes 11264-47616) hold a IMP: File Imploder stream (36352 -> 73834 bytes)
- Indy Heat/Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Indy Heat/Indy Heat.adf: blocks 1742-1745 (bytes 891904-893952) hold a IMP: File Imploder stream (2048 -> 1276 bytes)
- Indy Heat/Indy Heat.adf: blocks 1749-1753 (bytes 895488-898048) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.71)
- Indy Heat/Indy Heat.adf: blocks 1755-1759 (bytes 898560-901120) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.91)
- 1 never-loaded region(s), 73834 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 839168 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `manage_dma_operations` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Manages DMA operations by testing bits in hardware registers, calling multiple routines for data processing, and performing various arithmetic and memory operations. Kind: disk hardware check. Pass path: branch taken when ADKCON, DSKLEN, and DSKPTH values match expected hardware configuration.
- `setup_disk_dma_parameters` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Loads a hardware register address into a1, writes various values to offsets 36, 150, 158, 126, 32, and 156 of the register space, shifts d0 right by one bit, sets bit 15, and writes the result twice to offset 36 before returning. Kind: disk hardware sync/check. Pass path: branch taken when DSKSYNC check passes (bne.b an address or bne.b an address).
- `frag_move_tst_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns. Kind: disk hardware check. Pass path: rts instruction is executed, followed by moveq #an address, d2 and clr.w -an address(a3).
- `frag_move_tst_bpl_moveq` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then loads 255 into d1. Kind: disk hardware check. Pass path: branch taken when ADKCON register check passes.
- `frag_move_addq_bclr_bset_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a3 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: branch taken when CIAB_PRB reading confirms valid disk hardware.
- `frag_moveq_move_bclr_bsr_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.
- `modify_cia_port_bits` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Modifies bits in a CIA port register by clearing specific bits, writing the modified value to a memory location, setting a bit, and writing again. Kind: disk hardware check. Pass path: The check passes when CIAB_PRB reads expected hardware values, typically following the dbra/d2 loop path in sub_B540 or the subq.w/d2 path in sub_B4EC, where the code continues to load data rather than jumping to a sabotage routine.
- `frag_bsr_move_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: The check passes when CIAB_PRB reads expected hardware state, typically branching to load data or continue execution. Based on the call sites and the use of CIAB_PRB (which is a hardware register for Amiga's CIAB chip), this appears to be c.
- `update_cia_port_bits` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Saves registers d1 and d2 to stack, reads a byte from memory at offset a fixed address, sets bits 0-6, adds 3 to register d0, clears bit d0 of the read value, subtracts 3 from d0, uses d0 as an index into a table, tests bit 0 of the table value, and clears bit 2 of the original byte before returning. Kind: disk hardware check. Pass path: tst.b d1; bmi.b an address; bclr.b #an address, d0.

## Functions


### Indy Heat.adf:bootblock

- `initialize_dma_transfer`: Configures DMA transfer parameters through a series of memory writes to specific offsets, then invokes a library routine to execute the transfer before proceeding with additional setup operations.
- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `process_data_block`: Processes a data block by decrementing a counter in register d1, clearing register d2, shifting register d0 right by one bit, and looping back if the result is not zero.

### logged disk load from Indy Heat.adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Indy Heat.adf boot-block load

- `jump_through_pointer`: Loads a 32-bit address from offset 2 of the data at a0 into a0 and jumps to that address.
- `frag_moveq_bra`: Short code fragment that loads 16 into d7, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_movem_bsr_addq_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 1 to d0, then loops back while counting down d7, then returns.
- `call_os_function`: Performs a library call through a function pointer located at offset 12 of the structure in a6, with an offset of -288 from that pointer.
- `copy_and_process_data`: Copies 2048 bytes from a source address to memory location 4096, then processes a series of data structures by updating their fields and calling a library routine.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d4, then loads 3 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d4, then loads 2 into d0, then jumps to another point in the code.
- `initialize_processing_loop`: Initializes processing loop variables by setting register d4 to 2 and register d0 to 1, then branches to a label.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_game_state`: Updates global variables and performs audio hardware configuration, including setting timer periods and sample pointers, then copies data from a table to multiple memory locations.
- `frag_move_jmp`: Short code fragment that copies 20037 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies an address to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies a0 to the memory at an offset from a7, then returns from the exception.
- `update_position_counters`: Updates four 16-bit counters by adding three to each, then decrements them while checking against a threshold value.
- `increment_and_conditionally_update`: Increments two word-sized counters by two each, checks if one reaches a specific value, and updates a global variable when the condition is met.
- `update_counters_and_copy`: Increments four word-sized counters by two each, checks if one reaches a specific value, and updates a global variable when the condition is met.
- `update_and_calculate_coordinates`: Checks a condition based on a global byte value, updates two word-sized counters, and calculates coordinate offsets by loading values from tables.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `initialize_structure_parameters`: Sets a 32-bit value at offset 64 of a structure in a6, copies a pointer to a6 offset 84, clears a 16-bit word at offset 102, and writes 276 and 33248 to offsets 88 and 150 respectively.
- `batch_calculate_coordinate_offsets`: Loads four 16-bit values from a source list into registers and calls another routine to process them into a destination structure pointed to by a1.
- `frag_ext_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that sign-extends d0, then subtracts d0 from d2, then branches if the last result was negative, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 17 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra`: Short code fragment that exchanges d2 and d3, then loads 1 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 25 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_2`: Short code fragment that exchanges d2 and d3, then loads 5 into d4, then jumps to another point in the code.
- `frag_neg_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that negates d2, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 21 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_3`: Short code fragment that exchanges d2 and d3, then loads 9 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra_2`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 29 into d4, then jumps to another point in the code.
- `calculate_coordinate_offset`: Processes coordinate data from input registers and stores the results into various global variables at fixed offsets.
- `update_bitfield_from_tables`: Updates a global variable by XORing it with a constant, then enters a loop that reads values from four tables to set bits in a bitfield at a memory location pointed to by a2.
- `initialize_audio_and_sample_data`: Sets audio hardware registers to specific period and volume values, configures a DMA-driven structure with sample pointers and metadata, and calls another routine four times to process individual sample data entries.
- `initialize_structure_fields`: Clears multiple fields in a structure pointed to by a0, sets a byte at offset 29 to 63, and populates several other fields using values from a table indexed by a calculated offset.
- `update_dma_and_return`: Modifies a global byte and a counter, calls four routines with different pointer offsets, writes a word to the DMA controller register, and returns via an exception return.
- `update_entity_dma`: Updates DMA-related fields in a structure based on entity data and clears several counters.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_state_and_counters`: Iterates through a table to find a valid entry, updates a pointer and a counter in a structure, and performs several arithmetic operations on various counters and values within the same structure, including bitwise inversion and clamping values to a maximum of twelve or fifteen.

### Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)

- `decompose_value_into_digits`: Copies the input value from d0 into d5 and d1, then calls a helper routine six times with decreasing divisors (an address, an address, 10000, 1000, 100, 10) to extract each decimal digit.
- `calculate_and_store_byte`: Calculates a value by adding 48 to register d0, subtracts register d2 from register d1, and branches based on the carry flag.
- `frag_moveq_subq_bpl_move_rts`: Short code fragment that loads 0 into d6, then subtracts 1 from d7, then branches if the last result was not negative, then copies d0 to the memory at a0 (advancing a0), then returns.
- `manage_dma_operations`: Manages DMA operations by testing bits in hardware registers, calling multiple routines for data processing, and performing various arithmetic and memory operations.
- `copy_bytes_from_bitstream_2`: Copies d2 bytes one at a time from the bitstream buffer pointed to by a3 (pre-decrementing) into the output buffer pointed to by a4 (pre-decrementing), using a backward-counting loop.
- `decode_bitstream_header_codes`: Reads five variable-length codes sequentially from a bitstream via a3, shifting d3 left and pulling new bytes as needed for each code.
- `decode_bitstream_segment_1`: Reads three variable-length codes from a bitstream via a3, shifting bits left and pulling new bytes as needed, accumulating them into d4 with an additional constant offset of 5 after the third code.
- `frag_moveq_bra_5`: Short code fragment that loads 4 into d4, then loads 3 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 3 into d4, then loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 2 into d4, then loads 1 into d0, then jumps to another point in the code.
- `decode_bitstream_segment_2`: Decodes one segment from a bitstream by reading variable-length codes through a lookup table at offset 4 of a structure in a1, shifting bits out of a word register and refilling from bytes pulled off the stack via a3.
- `decode_bitstream_segment`: Decodes a segment from a bitstream by reading variable-length codes through a lookup table at offset 4 of a structure in a1, shifting bits out of a multi-byte accumulator in d3 with carry propagation from the source buffer pointed to by a3.
- `copy_bytes_from_bitstream`: Reads a bit count from offset 16 of a table indexed by a word value, shifts that many bits out of a multi-byte big-endian accumulator in d3 and d5 to form an offset, then copies that many bytes backwards from the computed source position into a destination buffer pointed to by a4, decrementing a loop counter each iteration.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `write_sector_sync_marks`: Writes a fixed filler pattern followed by the standard sync word into a track buffer for each of four sector positions, calling helpers between writes.
- `retry_disk_dma_read`: Makes up to four attempts to read a disk by setting the DMA length register to 16384, loading the disk pointer from a global variable at offset -24 of the structure in a3, toggling the audio down-mix control register, and enabling disk DMA through DMACON. It checks bit 3 of CIAA_PRA before each attempt and stops early when a helper routine reports success or after all attempts are exhausted.
- `initialize_dma_parameters`: Sets up DMA transfer parameters by loading a hardware register address into a1, writing various values to specific offsets of the register space, and shifting d0.
- `validate_and_set_track_bounds`: Calls a helper to load word values, then verifies that d1 matches the word at offset -18 of the structure in a3, that d2 is less than 11, and that d3 is at most 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_game_object`: Processes a game object by calculating offsets, performing bit tests, and calling routines to update object state or handle collisions.
- `xor_check_then_dma_transfer`: XORs 1024 bytes at offset 64 of the structure in a5 against a reference buffer at offset 56, returning early if they differ.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a3 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `load_and_process_word_values`: Loads a memory address from a5 plus 8 into a0, calls another routine, copies the result to d0 and processes it through multiple register operations including masking, shifting, swapping, and comparisons before returning.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with a location in the code, then masks d1 with a location in the code, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `perform_data_xor_operation`: Saves register d2 to stack, shifts register d1 right by 2 bits, decrements d1, initializes d0 to zero, reads long words from memory pointed to by a0 and XORs them with d0, loops back if d1 is not zero, restores d2 from stack, performs AND operation with a constant, and returns.
- `fill_longwords_with_alternating_pattern`: Fills 256 consecutive longwords from a base pointer with a fixed alternating-bit pattern, writing eight per loop pass.
- `configure_dma_transfer`: Saves a2 to stack, writes 32 to a hardware register at offset 154, tests bit 5 of another hardware register at offset 29, increments a value at offset 6338 in memory, calls another routine, updates memory locations with calculated addresses, sets various DMA parameters, and returns.
- `update_dma_transfer`: Configures DMA transfer settings by manipulating interrupt enable registers, calling other routines to process data, and updating memory locations with calculated values.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies a location in the code to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `modify_and_store_data`: Performs bitwise operations on register d0 including AND with a constant, XOR with a modified value, adds the modified value to itself, shifts right by one bit, sets bit 31, and combines results through AND and OR operations.
- `setup_disk_dma_parameters`: Loads a hardware register address into a1, writes various values to offsets 36, 150, 158, 126, 32, and 156 of the register space, shifts d0 right by one bit, sets bit 15, and writes the result twice to offset 36 before returning.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a3 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_game_state_2`: Updates game state by performing arithmetic operations, calling other routines to modify input handling, and updating memory locations with calculated values.
- `handle_input_events`: Handles input events by testing bits in a CIA register, calling another routine multiple times, and clearing specific memory locations based on loop iterations.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `modify_cia_port_bits`: Modifies bits in a CIA port register by clearing specific bits, writing the modified value to a memory location, setting a bit, and writing again.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `update_cia_port_bits`: Saves registers d1 and d2 to stack, reads a byte from memory at offset a fixed address, sets bits 0-6, adds 3 to register d0, clears bit d0 of the read value, subtracts 3 from d0, uses d0 as an index into a table, tests bit 0 of the table value, and clears bit 2 of the original byte before returning.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `calculate_and_process_values`: Writes specific values to CIA registers at various addresses, performs arithmetic operations on registers d0, d1, d2, and d3, tests bits in register d0, compares values with register d0, performs shifts and additions, accesses a table using register d2 as index, and returns.
- `lookup_bitfield_with_sign_flags_2`: Computes two signed differences from input registers d1, d2, d3, takes absolute values while recording sign flags in bits 16 and 17 of d0, then repeatedly shifts both values right by one until each is at most 31.
- `lookup_bitfield_with_sign_flags`: Repeatedly shifts d1 and d2 right by one until both are below the unsigned value in d0, then uses their sum as an index into a table scaled by 32 to read a byte.
