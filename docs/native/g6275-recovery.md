# Game 6275 (indy heat (1992)(sales curve)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06275). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906912 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 44 of 44 named (0 author symbols), 44 of 44 described (22 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 322 of 322 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 73834 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 915 of 915 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15226 |
| code | 3466 |
| data | 884636 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Indy Heat (1992)(Sales Curve)[cr CSL].adf:bootblock | 1 | 21 | 1 |
| logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load | 1 | 53 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 747 | 36 |
| Indy Heat (1992)(Sales Curve)[cr CSL].adf:blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: the boot block reads 10752 bytes from disk offset 512 to an address (found statically); recovered as a unit
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: the boot block reads 2048 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: the boot block reads 512 bytes from disk offset 893952 to an address (found statically); recovered as a unit
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: the boot block reads 1024 bytes from disk offset 894464 to an address (found statically); recovered as a unit
- runtime segment an address: 322 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: 4 logged loads cover 14336 bytes of the image
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: blocks 22-92 (bytes 11264-47616) hold a IMP: File Imploder stream (36352 -> 73834 bytes)
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf:blocks 22-92 (bytes 11264-47616)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: blocks 1742-1745 (bytes 891904-893952) hold a IMP: File Imploder stream (2048 -> 1276 bytes)
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: blocks 1749-1753 (bytes 895488-898048) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.71)
- indy heat (1992)(sales curve)[cr csl]/Indy Heat (1992)(Sales Curve)[cr CSL].adf: blocks 1755-1759 (bytes 898560-901120) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.91)
- 1 never-loaded region(s), 73834 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 839168 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Indy Heat (1992)(Sales Curve)[cr CSL].adf:bootblock

- `load_and_decompress_bootblock`: Sets up four memory segments via ExtIO using offsets 36, 40, and 44 of the IO structure in a1, then calls into code loaded at address a fixed address with all registers saved on the stack.

### logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Indy Heat (1992)(Sales Curve)[cr CSL].adf boot-block load

- `reset_and_jump_to_address`: Loads the address stored in a global variable into a0, issues a hardware reset via the trap instruction, then jumps to the address now held in a0.
- `frag_moveq_bra`: Short code fragment that loads 16 into d7, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_movem_bsr_addq_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 1 to d0, then loops back while counting down d7, then returns.
- `extract_nibbles_call_library`: Extracts three successive 4-bit nibbles from d1 by masking with 15 into d3 and d2 and shifting right by 4 each time, leaving the remaining low nibble in d1.
- `copy_block_and_load_chip_segments`: Copies 20480 longwords from the source in a4 to chip RAM at address 4096, issues a trap instruction, then loops over segments of 5632 bytes each, setting up fields in a structure pointed to by a5 (base address at offset 40, segment size at offset 36, current pointer at offset 44, and value 2 at offset 28) and calling through the library at offset -456 from the base in a6 for each segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_state_and_configure_audio`: Decrements a global timer counter and when it expires increments two audio period globals by 8192 (wrapping at a threshold), then increments four byte counters in parallel; calls another routine to update state, waits for a status bit, sets a global flag to 2, calls another routine again, then spins calling that routine five times while decrementing a delay counter.
- `frag_move_jmp`: Short code fragment that copies 20037 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies an address to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies a0 to the memory at an offset from a7, then returns from the exception.
- `initialize_intro_animation_state`: Initializes display registers via a structure pointed to by a6, including setting a base address and control words at offsets 84, 88, 96, 102, 114, and 150.
- `advance_intro_frame_and_fill_sprite`: Checks whether a global animation state byte equals one; if so, increments two word counters by two each, advances the state to two when the first counter reaches forty, then loads four words from three coordinate tables indexed by those counters into a sprite structure at offset 1326 and calls another routine before returning.
- `advance_coordinate_and_populate_2`: Checks a global state byte for the value 2; if matched, increments four global word counters by 2 each, sets the state to 3 when one counter reaches 78, then reads eight 16-bit values from indexed tables using those counters as offsets and stores them into a 16-byte structure at a fixed address before calling another routine.
- `advance_coordinate_and_populate_structure`: Checks a global state byte for the value 3, then increments two global word counters by 2 each.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `initialize_structure_parameters`: Sets a 32-bit value at offset 64 of a structure in a6, copies a pointer to a6 offset 84, clears a 16-bit word at offset 102, and writes 276 and 33248 to offsets 88 and 150 respectively.
- `batch_calculate_coordinate_offsets`: Repeatedly loads four 16-bit values from a source list into registers and calls another routine to process them into a destination structure pointed to by a1.
- `frag_ext_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that sign-extends d0, then subtracts d0 from d2, then branches if the last result was negative, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 17 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra`: Short code fragment that exchanges d2 and d3, then loads 1 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 25 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_2`: Short code fragment that exchanges d2 and d3, then loads 5 into d4, then jumps to another point in the code.
- `frag_neg_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that negates d2, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 21 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_3`: Short code fragment that exchanges d2 and d3, then loads 9 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra_2`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 29 into d4, then jumps to another point in the code.
- `calculate_coordinate_offset_values`: Processes coordinate data from registers d0, d1, d2, and d3 using bit shifts, rotations, and arithmetic to compute several derived values, then stores them into a structure pointed to by a6 at fixed offsets including 64, 66, 68, 72, 80, 84, 88, 98, and 150.
- `update_bitfield_from_tables`: Updates a global variable by XORing it with a constant, then enters a loop that reads values from four tables to set bits in a bitfield at a memory location pointed to by a2.
- `initialize_audio_and_sample_data`: Sets audio hardware registers to specific period and volume values, configures a DMA-driven structure with sample pointers and metadata, and calls another routine four times to process individual sample data entries.
- `initialize_structure_fields`: Clears multiple fields in a structure pointed to by a0, sets a byte at offset 29 to 63, and populates several other fields using values from a table indexed by a calculated offset.
- `update_dma_and_return`: Modifies a global byte and a counter, calls four routines with different pointer offsets, writes a word to the DMA controller register, and returns via an exception return.
- `update_dma_entity_state`: Updates an entity's DMA-linked list pointer by resolving a sprite index through global tables, reads animation frame data from a per-entity frame table advancing a frame offset with wraparound, writes a word to the DMACON register at a fixed address when a trigger byte is nonzero, and dispatches to one of several sub-handlers via an indirect jump table based on a command byte from the frame data.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_bne_bset_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_state_and_counters`: Updates an entity state by iterating through a linked table to find a valid entry, resolves a pointer from global tables, then adjusts multiple counters within the structure at a0 including a direction toggle via bitwise inversion, clamping values to maxima of twelve or fifteen, and advancing indices with wrap-around.
