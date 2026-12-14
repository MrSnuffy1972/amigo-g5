# Game 4305 (m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04305). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1804612 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 92 of 92 named (0 author symbols), 92 of 92 described (52 by rule, 33 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 152 of 152 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1330 of 1330 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1790 |
| code | 4898 |
| data | 1788708 |
| unused | 9216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf:bootblock | 1 | 8 | 1 |
| logged disk load from M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf boot-block load | 1 | 707 | 60 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 596 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 2 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 28 64 KB pages each with >= 29491 distinct PCs executed, 440587 of its 451510 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run cut at its runaway (SLIDECUT): the canonical and the extended run slide over the same pages an address after the game ran; the 10923 PCs outside the slide, all re-executed by the extended run, stand as executed game code, the slide PCs are excluded
- reference crashes at wild return (HLE exec.library GetCC (-an address) not emulated (D0=an address D1=an address D2=an address A0=an address A1=an address ret an address) [wild: no ): 9760 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 142 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: blocks 11-1578 (bytes 5632-808448) outside the filesystem hold data, not code (opcode density 0.024, entropy 7.17)
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: blocks 1582-1750 (bytes 809984-896512) outside the filesystem hold data, not code (opcode density 0.016, entropy 7.08)
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 1 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf: blocks 1754-1759 (bytes 898048-901120) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.04)
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 2 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 2 of 2).adf: blocks 2-9 (bytes 1024-5120) outside the filesystem hold data, not code (opcode density 0.034, entropy 4.40)
- m.u.d.s. - mean ugly dirty sport (1990)(rainbow arts)(m3)(disk 2 of 2)/M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 2 of 2).adf: blocks 11-1748 (bytes 5632-895488) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.16)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware_and_data` (M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Sets several custom chip registers and a global variable, performs three loops to fill memory areas with specific values, calls two other routines, calls two routines via pointers, and finally checks a byte from a memory location to decide whether to call another routine and update a pointer in a structure in a4. Kind: checksum/integrity trap. Pass path: u1__sub_0A66.
- `update_sprite_data_and_dma` (M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Checks a table for a matching identifier to copy memory from a source to a destination, otherwise it configures DMA and updates sprite properties by reading from a table based on an index, then calls another routine to perform a memory copy and modifies a bit in the CIA status register. Kind: disk hardware/sync check. Pass path: the branch where cVar6 == cRam00000b79 (the code continues execution after the sub_0152 calls).
- `update_dma_and_io_status` (M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Configures DMA and performs a series of conditional checks and updates to a structure in a4, including bitwise operations on a value derived from a return value. Kind: disk hardware/track verification. Pass path: the loop continues and eventually reaches u1__sub_065C via the iRam00000b54 loop condition.

## Functions


### M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf:bootblock

- `frag_movea_lea_move_jsr_jmp`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a5, then copies 2 to the memory at an offset from a1, then copies a5 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies 4608 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from M.U.D.S. - Mean Ugly Dirty Sport (1990)(Rainbow Arts)(M3)(Disk 1 of 2).adf boot-block load

- `frag_move_lea_dbra_jmp`: Short code fragment that copies 32767 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a7, then copies 999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_data`: Sets several custom chip registers and a global variable, performs three loops to fill memory areas with specific values, calls two other routines, calls two routines via pointers, and finally checks a byte from a memory location to decide whether to call another routine and update a pointer in a structure in a4.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies 10000 to a fixed memory address, then copies an address to a fixed memory address, then loads 34 into d0, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `check_magic_identifier`: Calls another routine and then compares a longword at an offset from a pointer against two specific constant values, incrementing a register for each match found.
- `frag_movem_move_moveq_bra`: Short code fragment that restores saved registers from the stack, then copies the memory at an offset from a4 to the memory at an offset from a4, then loads 0 into d1, then copies the memory at an offset from a4 to d1, then loads 255 into d0, then jumps to another point in the code.
- `update_sprite_data_and_dma`: Checks a table for a matching identifier to copy memory from a source to a destination, otherwise it configures DMA and updates sprite properties by reading from a table based on an index, then calls another routine to perform a memory copy and modifies a bit in the CIA status register.
- `calculate_and_store_division`: Writes a value to offset 150 of a structure in a6, calls two other routines, and if a byte at offset 66 of a structure in a4 is zero, performs a division to store a quotient and remainder in a structure, then optionally clears bit 2 of a byte in a5.
- `frag_bset_bsr_move_bra`: Short code fragment that sets bit 2 of the memory at a5, then calls another routine (2 times in a row), then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `update_dma_and_io_status`: Configures DMA and performs a series of conditional checks and updates to a structure in a4, including bitwise operations on a value derived from a return value.
- `process_bit_patterns_2`: Sets a bit in a byte, performs several memory writes to a structure, and enters a loop that modifies a value in a structure and calls another routine based on a bit test and a counter.
- `check_and_adjust_d5`: Checks if a 32-bit value in d5 is negative or zero, otherwise it calls another routine, checks a word at a pointer in a4, compares d5 to a constant, and if d5 is greater than or equal to that constant, subtracts the constant from d5 and adds it to a3.
- `copy_and_xor_data`: Copies a block of data from a source to a destination using a loop, then enters a loop that performs a bitwise XOR on a byte in a5 and calls another routine.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_data_structure_and_verify`: Initializes a structure in a6 with several constant values and pointers from a4, then enters a loop that searches a data stream for a specific marker, performs a bitwise transformation on a block of data, and verifies the result against a checksum.
- `parse_and_checksum_data_block`: Searches for a specific marker in a data stream, extracts a value to compare against a structure field, and then performs a loop that calculates a checksum using XOR and bitwise operations to verify the integrity of a block of data before writing the result to a structure.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then masks d0 with d6, then adds d0 to d0, then copies the memory at a1 (advancing a1) to d1, then masks d1 with d6, then merges d1 into d0, then returns.
- `initialize_and_branch`: Writes two words to a structure in a6, loads a longword and a pointer from a structure in a4, increments a word at offset 12 of that structure, and calls another routine if the word at offset 12 is not 3.
- `toggle_bits_and_check`: Clears a byte at offset 54 of a structure in a4, performs a series of bitwise operations on bits 4 and 7 of a structure in a5 by calling another routine, and returns two bytes from a structure in a5 if a specific bit is set in the result of a bitwise AND operation.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_ori_andi_tst_bne_rts`: Short code fragment that merges 120 into the memory at a5, then masks the memory at a5 with 127, then tests the memory at an offset from a4, then branches if the last result was not zero, then masks the memory at a5 with 247, then returns.
- `tiny_andi_rts`: Small routine of 2 instructions that masks (a5) with 239, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_ori_tst_bne_andi_bra`: Short code fragment that merges 120 into the memory at a5, then merges 128 into the memory at a5, then tests the memory at an offset from a4, then branches if the last result was not zero, then masks the memory at a5 with 247, then jumps to another point in the code.
- `tiny_andi_ori_rts`: Small routine of 3 instructions that masks (a5) with 239, then merges 8 into (a5), then returns.
- `frag_move_rts`: Short code fragment that copies 16 to the memory at an offset from a6, then returns.
- `frag_andi_bra`: Short code fragment that masks the memory at a5 with 253, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (andi.b, nop, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_bset_btst_beq_rts`: Short code fragment that copies 100 to the memory at an offset from a5, then copies 8 to the memory at an offset from a5, then sets bit 0 of the memory at an offset from a5, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a5 to d7, then masks d7 with 192, then merges 8 into d7, then copies d7 to the memory at an offset from a5, then copies 127 to the memory at an offset from a5, then returns.
- `loop_on_bit_status`: Checks bit 4 of a value at offset 3841 of a structure in a5 and, if not set, executes two loops that call other routines based on the status of that bit and a loop counter, then clears a 16-bit value at offset 8 of a structure in a4 and executes a third loop calling another routine.
- `frag_move_sub_beq_bpl_neg_ori_bra`: Short code fragment that copies d0 to the memory at an offset from a4, then subtracts the memory at an offset from a4 from d0, then branches if the last result was zero, then branches if the last result was not negative, then negates d0, then merges 2 into the memory at a5, then jumps to another point in the code.
- `frag_andi_move_subq_bsr_dbra_rts`: Short code fragment that masks the memory at a5 with 253, then copies d0 to d1, then subtracts 1 from d1, then calls another routine, then loops back while counting down d1, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_move_tst_rte`: Short code fragment that copies 32767 to a fixed memory address, then tests a fixed memory address, then returns from the exception.
- `process_bit_patterns`: Fills a memory block with a repeating pattern, then enters a loop that performs several bitwise operations and calls another routine multiple times, including loops that XOR data with a constant and clear specific bits.
- `frag_move_lsr_bsr_rts`: Short code fragment that copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine, then returns.
- `process_longword_bits`: Stores a longword from d0 into d3, shifts d0 right by one bit, calls another routine, restores d0 from d3, calls another routine, and returns.
- `encode_clock_bits_longword`: Merges the data bits of one longword with clock bits computed from its neighbouring bits using an alternating-bit mask, clearing the top bit when a flag in the preceding byte is set.
- `bit_manipulate_and_store`: Performs bit manipulation operations on a value including AND, XOR, shift, OR, and conditional clearing before storing the result to memory.
- `update_structure_from_pointer`: Loads an address into a4, clears a longword at offset 68 of that structure, calls another routine, calculates a difference between a pointer in a0 and a fixed address, and if the difference is not zero, stores a fixed address at offset 68 and the difference at offset 72 of the structure in a4.
- `frag_lea_moveq_bsr_move_subi_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d1, then calls another routine, then copies a0 to d1, then subtracts an address from d1, then branches if the last result was zero, then copies an address to the memory at an offset from a4, then copies d1 to the memory at an offset from a4, then returns.
- `search_memory_block`: Stores d0 at a memory location, then loops up to two times to compare d0 with values at increments of a fixed address starting from a fixed address; if a match is not found, it stores a fixed address and a calculated offset into a structure in a4.
- `frag_move_nop_cmp_bne_adda_dbra_rts`: Short code fragment that copies d0 to the memory at a0, then pauses for one no-operation step (3 times in a row), then compares d0 with the memory at a0, then branches if the last result was not zero, then adds an address to a0, then loops back while counting down d1, then returns.
- `frag_addi_move_subi_clr_rts`: Short code fragment that adds 100 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then adds 1000 to d0, then copies d0 to the memory at an offset from a4, then subtracts 1100 from the memory at an offset from a4, then clears the memory at an offset from a4, then returns.
- `update_table_entry`: Checks a 32-bit value at offset 104 of a structure in a4 against a value in a table, and if it is not higher, calls another routine, then if d0 is not negative, calculates an offset into a structure in a4 using a word from offset 128 of the structure multiplied by ten, stores d2 at that offset, and updates several values in the structure in a4.
- `frag_moveq_bra`: Short code fragment that loads 253 into d1, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 255 into d1, then jumps to another point in the code.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 254 into d1, then loads 255 into d0, then returns.
- `frag_bsr_beq_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then returns.
- `compare_and_loop`: Saves registers to the stack, loads a pointer and a count from a structure in a4, and if the count is not zero, enters a loop that compares a word in d0 to a word at the pointer location before branching.
- `calculate_and_copy_range`: Calculates a value by subtracting a global variable from a value at offset 2 of a structure in a1, clamps this value using a global variable, stores it in a global variable, and if a byte at offset 55 of a structure in a4 is zero, it copies a range of memory from a structure in a1 to a structure in a0.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d5, then branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then returns.
- `process_byte_and_branch`: Loads a byte from a memory location pointed to by a0, and if the byte is not negative, stores it at offset 86 of a structure in a4, calls another routine, and if d0 is not negative, sets a0 to a value from offset 86 of the structure in a4.
- `frag_move_rts_2`: Short code fragment that copies 255 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a0, then returns.
- `initialize_state_from_input`: The routine stores constants and the low word of an input value into global variables, computes an address using a table indexed by the high byte of the input and stores the result into a global variable, and clears two other global variables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_asr_rts`: Small routine of 2 instructions that shifts d1 right by 8, then returns.
- `check_disk_status_and_write`: Checks bit 3 of a register at offset 3328, and if set, performs a loop to clear bit 6 of a register at offset 3584, processes a byte from offset 3072, and if the resulting byte meets specific criteria, writes 1001 to a global variable and 8 to a location at offset 156 of a structure in a6.
- `frag_move_bsr_bra_movem_rte`: Short code fragment that copies an address to a fixed memory address, then calls another routine, then jumps to another point in the code, then copies 16 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_bsr_cmpi_blt_bra`: Short code fragment that saves registers on the stack, then calls another routine, then compares the memory at an offset from a5 with 180, then branches if the comparison was less, then calls another routine, then jumps to another point in the code.
- `apply_mask_to_table`: Decrements a global variable and, if it reaches zero, enters a nested loop that performs bitwise AND and OR operations using values from a table and stores the results back into the table, finally writing 1001 to a global variable if no changes were made.
- `modify_bitfield_loop`: Calculates a pointer to a bitfield based on values from a table, then enters a loop that performs bitwise XOR operations on bytes at that location while updating a bit index and a counter.
- `modify_bitfield_and_counters`: Modifies a bitfield at a location determined by a0 and d1, increments a0 by 40, subtracts d6 from d7, and performs conditional branches and updates to d0 and d1 based on the results of comparisons and tests.
- `frag_addq_andi_bne_subq_add_dbra_rts`: Short code fragment that adds 1 to d0, then masks d0 with 7, then branches if the last result was not zero, then subtracts 1 from d1, then adds a4 to d7, then loops back while counting down d3, then returns.
- `frag_move_lea_moveq_rts`: Short code fragment that copies 1001 to the memory at an offset from a5, then loads the address of a location in the code into a0, then loads 0 into d0, then copies d0 to the memory at an offset from a0 (2 times in a row), then copies d0 to the memory at an offset from a6 (4 times in a row), then returns.
- `frag_addq_move_rts`: Short code fragment that adds 6 to a0, then copies a0 to the memory at an offset from a5, then returns.
- `execute_blitter_sequence`: If a flag in a structure is set, it configures several hardware registers and calls another routine to perform a series of four blitter operations using a loop, then clears the flag.
- `perform_complex_blitter_ops`: Calculates memory offsets based on a structure, then executes three distinct sequences of blitter operations, including a loop of four operations and a final sequence of four operations with modified register parameters.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_moveq_subq_bmi_bpl_rts`: Short code fragment that loads 12 into d0, then subtracts 1 from an indexed entry from a5, then branches if the last result was negative, then subtracts 2 from d0, then branches if the last result was not negative, then returns.
- `process_indexed_table`: Checks a value at an indexed offset in a structure, and if it is not 35, updates a second indexed offset and calls another routine four times within a loop.
- `frag_moveq_tst_beq_move_add_dbra_rts`: Short code fragment that loads 0 into d3, then loads 40 into d4, then tests d2, then branches if the last result was zero, then copies the memory at a2 (advancing a2) to an indexed entry from a1, then adds d4 to d3, then loops back while counting down d1, then returns.
- `frag_move_add_dbra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to an indexed entry from a1, then adds d4 to d3, then loops back while counting down d1, then returns.
- `copy_nested_blocks`: Performs a nested loop to copy bytes and certain words from a source block to a destination block.
- `update_sprite_data`: Iterates through a list of sprite structures to update their position and attribute data, including bit-shifting attribute bytes for priority or transparency and copying data from a source table.
- `configure_audio_channels`: Sets up two audio channels with specific period, length, and volume values in the custom registers, enables DMA, and calls other routines based on a comparison of a value in a structure.
- `update_counters_and_registers`: Compares a word at offset 6 of a structure, and if it is less than 128, calls another routine twice; otherwise it increments a word at offset 8 and potentially clears offset 6, then calls two other routines and updates a word at offset 8 of a structure in a6.
- `initialize_audio_hardware`: Clears a memory location, configures two audio channels with specific period and length values, and calls other routines to perform data transfers or updates based on a value in a structure.
- `frag_add_move_rts`: Short code fragment that adds d1 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a4, then returns.
- `copy_byte_to_struct`: Copies a byte from offset 1 of a source structure to offsets 18 and 19 of a destination structure, copies a byte from offset 3 of the source to offset 16 of the destination, copies a word from offset 34 of the destination to offset 6 of a third structure, and clears a word at offset 32 of the destination.
- `update_position_and_counter`: If a byte at offset 18 of a structure is non-zero, it adds a signed byte from offset 16 to a word at offset 32, calculates a new word by adding the value at offset 32 to the value at offset 34 and stores it at offset 6 of another structure, decrements the byte at offset 19, and if that byte reaches zero, it sets it to the value at offset 18 and negates the byte at offset 16.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a5 (2 times in a row), then returns.
- `frag_tst_beq_move_add_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a4, then returns.
- `calculate_squared_value`: Calculates a value by adding a constant to the contents of a hardware register, performs two word multiplications, swaps the high and low words of the result, and stores the result in a structure at offset 10.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
