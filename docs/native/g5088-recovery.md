# Game 5088 (Xenophobe (1989)(MicroStyle)[cr Defjam - CCS][h SGT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05088). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1804888 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 54 of 54 named (0 author symbols), 54 of 54 described (18 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 480 of 480 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 976 of 976 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 19482 |
| code | 3468 |
| data | 1337062 |
| padding | 972 |
| unused | 443904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf:bootblock | 1 | 17 | 2 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 186 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 272 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 224 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 85 | 3 |

## Cases handled

- xenophobe (1989)(microstyle)(disk 1 of 2)[cr defjam - ccs]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: custom-format (non-DOS) disk, 905 non-empty blocks: matched against track-loaded segments
- xenophobe (1989)(microstyle)(disk 2 of 2)/Xenophobe (1989)(MicroStyle)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 302 of the 514 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- xenophobe (1989)(microstyle)(disk 1 of 2)[cr defjam - ccs]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: the boot block reads 16384 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- xenophobe (1989)(microstyle)(disk 1 of 2)[cr defjam - ccs]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: the boot block reads 4096 bytes from disk offset 17408 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121082 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121082 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 268 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 93 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 77 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 20 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- xenophobe (1989)(microstyle)(disk 1 of 2)[cr defjam - ccs]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: 2 logged loads cover 20480 bytes of the image
- xenophobe (1989)(microstyle)(disk 1 of 2)[cr defjam - ccs]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: blocks 880-1748 (bytes 450560-895488) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.99)
- xenophobe (1989)(microstyle)(disk 2 of 2)/Xenophobe (1989)(MicroStyle)(Disk 2 of 2).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.72)
- 1 packed track region(s), 889856 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf:bootblock

- `initialize_io_request_and_load_code`: Calls a setup routine, then fills an IORequest structure pointed to by a1 with type 2, length 1024, amount 16384, and IO address 98304, and submits it via DoIO. After the first call completes, it jumps to the loaded code at chip memory address 98304.
- `frag_move_movea_rts`: Short code fragment that copies 33536 to a fixed memory address, then copies a fixed memory address to a6, then returns.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load

- `decompress_lz_bitstream_block`: Copies bytes from the source pointer in a1 into the output area pointed to by a4 until it reaches the boundary in a0, then decodes a compressed block by reading a three-bit token via decompress_bitstream_into_buffer and branching on its value.
- `fetch_bit_and_set_token_parameters`: Reads a word from memory below the pointer in a0 into d0, copies the low byte to d7 and stores it back through a5, then rotates d0 right by one.
- `decompress_bitstream_into_buffer`: Contains two code paths.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load

- `reset_custom_chips_and_copy_boot_block`: Disables all DMA channels, interrupts, disk drive motors, and CIA timer by writing 32767 to DMACON, INTENA, INTREQ, ADKCON, and 135 to CIAB parallel register B. Then copies 643 bytes from a decompression routine's data to memory at address 256, stores two chip-set configuration values (chip revision and OCS flags) into a global variable in chipset RAM, and jumps to the copied code at 320.
- `copy_initialization_stub_and_jump`: Raises the interrupt priority to level 7, sets the stack pointer to chip memory address an address, then copies 645 bytes from a code stub into low memory starting at address 256 using a DBRA loop.
- `decompress_run_length_encoded_data`: Reads bytes from a source buffer in a1 into a destination at chip memory address an address.
- `frag_adda_cmpa_bgt_movea_bra`: Short code fragment that adds 1324 to a0, then compares a1 with a4, then branches if the comparison was greater, then copies a1 to a0, then adds a location in the code to a0, then jumps to another point in the code.
- `decode_arithmetic_compressed_tokens_2`: Decodes arithmetic-coded data by reading bits one at a time from a bitstream, using a sub-routine to fetch the next probability context byte.
- `frag_moveq_bsr_tst_beq_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 10 to d2, then jumps to another point in the code.
- `frag_moveq_bsr_tst_beq_addi_bra_2`: Short code fragment that loads 12 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 265 to d2, then jumps to another point in the code.
- `decode_token_with_bit_shift`: Sets d1 to 15 and calls a subroutine, then computes d2 as the constant 4363 minus one plus the returned value.
- `frag_lsr_bne_bsr_bcs_moveq_bra`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 0 into d5, then loads 3 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_2`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 72 into d5, then loads 6 into d1, then jumps to another point in the code.
- `decode_arithmetic_compressed_tokens`: Decodes arithmetic-coded data by reading bits one at a time from a bitstream, using a sub-routine to fetch the next probability context byte when the bit register d0 is exhausted.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then copies d0 to d7, then copies d7 to the memory at a5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `frag_moveq_bsr_add_bra`: Short code fragment that loads 4 into d3, then loads 1 into d1, then calls another routine, then adds d2 to d3, then loads 10 into d1, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_roxl_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_moveq_bsr_move_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then adds 14 to d3, then loads 11 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_3`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 2 into d3, then loads 9 into d1, then jumps to another point in the code.
- `frag_moveq_bsr_move_dbra_cmpa_blt_bra`: Short code fragment that loads 1 into d3, then loads 11 into d1, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_data_region`: Contains sixteen no-op word values that decode as ori.b with immediate zero to each data register, changing nothing; this region is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_clear_hardware_registers`: Copies a block of longwords from chip RAM at a fixed address to a fixed address in a loop, then copies words from a fixed address to chip RAM offset 140.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `invoke_system_trap`: Saves all general-purpose and address registers onto the stack, writes the value 60014 to the fast memory region, then triggers a hardware trap to hand control to the operating system before restoring the saved registers and returning.
- `frag_move_bsr_rte`: Short code fragment that copies 8192 to the status register, then calls another routine, then returns from the exception.
- `initialize_chip_memory_and_coppper`: Calls a helper routine, then fills a chip memory region starting at address a fixed address with a sequence of 16-bit values (each being an incrementing counter multiplied by 42) up to address a fixed address.
- `frag_lea_clr_cmpa_blt_moveq_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then loads 0 into d0, then returns.
- `toggle_copy_from_table`: Checks a bit in a structure and if clear, saves registers, waits for a counter to reach 200, calls a handler, toggles bits in a global variable to select source and destination pointers, copies a word from source to destination, restores registers, writes a value into a structure, and returns via exception.
- `write_structure_fields_and_dispatch_on`: Calls another routine, then writes constants into the structure in a6: longwords at offsets 80, 84, 64, 68, a zero longword at offset 100, and a word at offset 88.
- `write_structure_fields`: Writes five fields into the structure in a6: a longword at offset 80 from a global variable, the constants an address at offset 84, 2544 at offset 64, an address at offset 100, and 961 at offset 88, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `fill_structure_from_table`: Toggles bit 1 of a global variable and loads a pointer and a constant depending on its previous value, then fills a structure in a6 with several fields.
- `render_text_characters_from_table`: Loops reading bytes from a string table starting at a global address, subtracts 32 to index into a character-width table at offset a fixed address, multiplies by 2, and calls another routine with the computed offset in d0 and an incrementing pointer in d1.
- `test_bit_and_write_structure_fields`: Tests bit 14 of the word at offset 2 from a6 and branches to another routine if set.
- `initialize_data_tables`: Writes several longwords and words to a memory range starting at a fixed address, updates two global pointers, and then enters a loop that writes a sequence of longwords and words to memory based on a value from a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_color_registers_and_zero_memory`: Clears 32 color registers starting at the custom color register block using a dbra loop, writes 384 to DMACON, calls a routine through a pointer in a6, then zeroes words from offset 36 to 256 and words from a fixed address onward in loops.
- `frag_clr_cmpa_bne`: Short code fragment that clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero.
- `frag_move_lea_bsr_addq_jmp`: Short code fragment that copies 384 to a fixed memory address, then loads the address of a fixed memory address into a7, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then jumps to the address in a0.
- `frag_moveq_lea_move_add_dbra_movea_rts`: Short code fragment that loads 0 into d1, then loads the address of a location in the code into a1, then copies 357 to d0, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d0, then copies d1 to a0, then returns.
- `frag_lea_move_rol_not_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 507 to d0, then copies the memory at a6 to d1, then rotates d1 left by 2, then inverts d1, then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `initialize_disk_and_store_result`: Sets the CIA B data direction register to all outputs, calls a sub-routine, clears a global variable, then calls another routine in a loop that retries while its result is non-negative.
- `search_string_table_match`: Searches a table of 32-byte entries starting at chip RAM address a fixed address for a null-terminated string match against the buffer pointed to by a1, using byte-by-byte comparison with cmpm.
- `frag_moveq_st_bclr_rts`: Short code fragment that loads 3 into d0, then sets a fixed memory address to all ones, then clears bit d0 of a fixed memory address, then returns.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `step_disk_motor_to_target_track`: Saves d0-d2, then if the track argument in d0 is nonzero clears bit 1 of CIA B PRB (motor off), reads the current track from a global word, stores the new track, computes the difference by shifting both values right by one.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_sector_with_dma_and_retry`: Clears bit 2 of CIA B PRB, checks a flag at offset 137 to decide whether to set the motor bit.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_bitstream_to_chip_memory`: Reads a packed bit stream via a refillable bit reader, decoding literal bytes (8 bits each) and back-references (a 2-bit offset selecting from two to three preceding bytes plus a variable-length count), writing the decoded output downward into chip memory starting at address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
