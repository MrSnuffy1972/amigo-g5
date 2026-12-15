# Game 5088 (Xenophobe (1989)(MicroStyle)[cr Defjam - CCS][h SGT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05088). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1804348 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 43 of 43 named (0 author symbols), 43 of 43 described (18 by rule, 18 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 359 of 359 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 716 of 716 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 19482 |
| code | 2456 |
| data | 1337582 |
| padding | 924 |
| unused | 443904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf:bootblock | 1 | 17 | 2 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 186 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 81 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 70 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 77 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 93 | 8 |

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
- 330 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 5 first-run image unit(s) in 1 version group(s); 708 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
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

- `unpack_bitstream_to_chip_memory`: Reads a packed bit stream via a refillable bit reader, decoding literal bytes (8 bits each) and back-references (a 2-bit offset selecting from two to three preceding bytes plus a variable-length count), writing the decoded output downward into chip memory starting at address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_code_and_init_hardware`: Copies 2048 bytes of longwords from chip memory at a fixed address to fast memory at a fixed address, then copies 52 words from chip memory at a fixed address to the work RAM area starting at offset 140.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `invoke_system_trap`: Saves all general-purpose and address registers onto the stack, writes the value 60014 to the fast memory region, then triggers a hardware trap to hand control to the operating system before restoring the saved registers and returning.
- `frag_move_bsr_rte`: Short code fragment that copies 8192 to the status register, then calls another routine, then returns from the exception.
- `initialize_chip_memory_and_cop`: Initializes chip memory by filling a word table with sequential values scaled by 42, copying word and byte data from ROM into chip RAM at multiple destinations, and zeroing two longword regions.
- `frag_lea_clr_cmpa_blt_moveq_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `read_bytes_and_call_parameter_setter`: Loops reading bytes from a table at address 60504, subtracts 32 from each byte, doubles the result, adds an address to form an argument in d0, and calls another routine with that value and a running pointer in d1 starting at an address.
- `test_bit_and_store_parameters`: Tests bit 14 of a byte at offset 2 of the structure in a6 and branches away if set.
- `initialize_data_tables`: Writes several longwords and words to a memory range starting at a fixed address, updates two global pointers, and then enters a loop that writes a sequence of longwords and words to memory based on a value from a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_lea_clr_dbra_move_jsr`: Short code fragment that loads 31 into d0, then loads the address of a fixed memory address into a3, then clears the memory at a3 (advancing a3), then loops back while counting down d0, then copies 384 to a fixed memory address, then calls the routine whose address is in a6.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `update_counter_and_call_handler`: Reads a new count from d0 and compares it to a global word variable.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_with_dma_polling`: Clears bit 2 of CIAB_PRB and conditionally sets bit 2 based on bit 0 of a global variable.
- `frag_move_cmp_beq_bsr`: Short code fragment that copies a0 to the stack, then compares d0 with a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row).
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
