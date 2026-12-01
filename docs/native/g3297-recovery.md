# Game 3297 (cytadela (1995)(ariola soft)(aga)(pl)[cr ryl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03297). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4522080 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 222 of 222 named (0 author symbols), 222 of 222 described (107 by rule, 93 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1239 of 1239 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4368 of 4368 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4661 |
| code | 12920 |
| data | 3518994 |
| padding | 417 |
| unused | 985088 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf:CYTADELA | 3 | 141 | 9 |
| Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf:bootblock | 1 | 12 | 1 |
| logged disk load from Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf boot-block load | 1 | 161 | 4 |
| logged disk load from Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf boot-block load | 1 | 808 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1166 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2110 | 110 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |

## Cases handled

- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 2 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 2 of 5).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 3 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 3 of 5).adf: custom-format (non-DOS) disk, 1692 non-empty blocks: matched against track-loaded segments
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 4 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 4 of 5).adf: custom-format (non-DOS) disk, 1700 non-empty blocks: matched against track-loaded segments
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 5 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 5 of 5).adf: custom-format (non-DOS) disk, 1707 non-empty blocks: matched against track-loaded segments
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 1 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf: the boot block reads 24064 bytes from disk offset 409600 to an address (found statically); recovered as a unit
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 1 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf: the boot block reads 10240 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 710 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 521 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: runtime segment an address (play-rs-m1500) +2A52, runtime segment an address (play-rs-m1500) +298A, runtime segment an address (play-rs-m1500) +2994
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: runtime segment an address (play-rs-m1500) +2A52, runtime segment an address (play-rs-m1500) +298A, runtime segment an address (play-rs-m1500) +2994
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 1 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf: 2 logged loads cover 0 bytes of the image
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 2 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 2 of 5).adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.10)
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 3 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 3 of 5).adf: blocks 2-1693 (bytes 1024-867328) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.13)
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 4 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 4 of 5).adf: blocks 2-7 (bytes 1024-4096) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.41)
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 5 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 5 of 5).adf: blocks 799-837 (bytes 409088-429056) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.08)
- cytadela (1995)(ariola soft)(aga)(pl)[cr ryl](disk 5 of 5)/Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 5 of 5).adf: blocks 880-1759 (bytes 450560-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.14)
- 3 packed track region(s), 1270784 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_hardware_and_loop` (CYTADELA): Sets INTENA and DMACON, clears a 32-bit value in a global variable, and enters a nested loop that calls several routines and modifies CIAB_PRB and a structure in a5 based on values in a table. Kind: disk hardware timing/sync check. Pass path: the loop continues and eventually executes the cleanup/exit sequence after the loop condition fails.
- `process_structured_input` (Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf boot-block load +an address to an address (10240 bytes)): Sets INTENA and DMACON, exchanges d2 and d3, and executes a loop that calls several routines and modifies CIAB_PRB using a bitmask derived from a value at an offset of a structure in a5. Kind: disk hardware/timing check. Pass path: the loop continues and eventually returns 0.
- `poll_input_and_update_port_b` (runtime segment an address (play-rs-m1500)): Polls an input value and updates bit 2 of the CIA B Port B register based on the least significant bit of that value. Kind: manual/code-wheel/color-card lookup. Pass path: the loop continues and eventually reaches the break condition where _u5__d0_2A48 == 0 and _u5__d0_0AA4 != 0.
- `frag_lea_bclr_or_bset_move_bra` (runtime segment an address (play-rs-m1500)): Short code fragment that loads the address of a fixed memory address into a5, then clears bit 1 of the memory at a5, then merges d0 into the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies 3 to d0, then jumps to another point in the code. Kind: disk hardware/status check. Pass path: the branch following the call that continues normal execution (likely the 'beq' or the fall-through depending on the specific bit check).
- `update_port_b` (runtime segment an address (play-rs-m1500)): Performs bitwise operations on a byte from a global variable and writes the result to CIAB_PRB, then checks bit 5 of CIAA_PRA and returns or branches. Kind: hardware state/timing check. Pass path: the code continues to the instruction immediately following the call (subq.w #an address, d1).
- `poll_input_state` (runtime segment an address (play-rs-m1500)): Updates CIAB_PRB using a value from a global variable and enters a loop that checks a byte in a structure and bits in CIAA_PRA to return either 0 or 1. Kind: manual/code-wheel/color-card lookup. Pass path: the branch at an address (tst.w d5; bne.b an address) where d5 is non-zero.
- `frag_lea_ori_andi_rts` (runtime segment an address (play-rs-m1500)): Short code fragment that loads the address of a fixed memory address into a5, then merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns. Kind: bitmask-based hardware status check. Pass path: the routine modifies the CIAB_PRB register to a specific state; the caller continues execution normally if the resulting bitmask matches the expected hardware state/configuration..
- `frag_lea_ori_andi_rts_2` (runtime segment an address (play-rs-m1500)): Short code fragment that loads the address of a fixed memory address into a5, then merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns. Kind: bitmask manipulation/register obfuscation. Pass path: not determined.

## Functions


### Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf:CYTADELA

- `frag_movem_lea_moveq_move_bsr_jmp`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 2 into d1, then copies 16384 to a fixed memory address, then calls another routine, then copies 49152 to a fixed memory address, then restores saved registers from the stack, then jumps to another point in the code.
- `configure_hardware_and_loop`: Sets INTENA and DMACON, clears a 32-bit value in a global variable, and enters a nested loop that calls several routines and modifies CIAB_PRB and a structure in a5 based on values in a table.
- `process_data_table`: Searches a table for a specific word, then performs bitwise operations and arithmetic to write calculated values into a destination buffer pointed to by a0.
- `initialize_graphics_structure`: Initializes various fields of a graphics structure with predefined values, reads a status word from the structure, checks a bit condition, and updates the structure based on that condition.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d7, then loops back while counting down d7, then tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_bra`: Short code fragment that sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then jumps to another point in the code.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at a4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code, then clears a fixed memory address, then returns.
- `update_status_bits`: Modifies bits in a memory location pointed to by a5 based on a value in d0, and calls two other routines within a loop controlled by a counter derived from d0.
- `frag_bclr_nop_bset_rts`: Short code fragment that clears bit 0 of the memory at a5, then pauses for one no-operation step (3 times in a row), then sets bit 0 of the memory at a5, then returns.

### Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf:bootblock

- `boot_sequence_handler`: Writes parameters to a structure in a1, calls a routine at an offset from a6, jumps to a new address, and eventually performs a software interrupt.

### logged disk load from Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf boot-block load

- `shift_bit_stream`: Shifts bits from a register and updates a value using a bitmask or a value from a table.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `fill_two_tables`: The routine calls another routine to obtain a count, then fills a short table with that many values returned by the same routine, accumulating the values.
- `generate_sequence_table`: Calculates a sequence of values using multiplication and addition, then stores the results into a destination buffer pointed to by a4 in a loop.

### logged disk load from Cytadela (1995)(Ariola Soft)(AGA)(Pl)[cr RYL](Disk 1 of 5).adf boot-block load

- `initialize_hardware_and_setup_memory`: Initializes audio, DMA, and interrupt hardware, calculates a value based on the difference between two vertical position readings, and clears a large block of memory.
- `initialize_hardware_and_wait_for_vblank`: Calls two routines to initialize data structures, then enters a loop that waits for a vertical blanking period by polling the vertical position register.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `set_structure_flags`: Sets the highest bit of several specific byte offsets within a structure pointed to by a3.
- `allocate_memory_with_fallback`: Attempts to allocate a block of memory using a library call, and if unsuccessful, checks various memory availability conditions to determine a fallback memory address and type.
- `frag_lea_tst_bmi_subi_rts`: Short code fragment that loads the address of a location in the code into a1, then tests the memory at an offset from a1, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a1, then branches if the last result was negative, then returns.
- `frag_move_tst_beq_subq_bmi_rts`: Short code fragment that copies 2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d0, then copies an indexed entry from a1 to d1, then tests the memory at a1, then branches if the last result was zero, then subtracts 1 from d1, then branches if the last result was negative, then copies d1 to an indexed entry from a1, then returns.
- `frag_not_addq_move_bpl_moveq_rts`: Short code fragment that inverts the memory at a1, then adds 4 to d0, then copies an indexed entry from a1 to d1, then branches if the last result was not negative, then loads 255 into d0, then copies d0 to the memory at an offset from a1, then returns.
- `load_indexed_data`: Reads a byte from a pointer in a1, uses it to calculate an offset into a table, and copies several bytes from that table into a destination buffer pointed to by a4.
- `compare_and_update_offsets`: Compares nibbles of values in a table with another table, increments offsets in a loop, and writes calculated values to offsets 168 and 184 of a structure in a0.
- `decrement_and_update_offsets`: Decrements values in a table based on nibble comparisons, waits for a byte at an offset of a0 to change, and writes calculated values to offsets 168 and 184 of a0.
- `process_structured_input`: Sets INTENA and DMACON, exchanges d2 and d3, and executes a loop that calls several routines and modifies CIAB_PRB using a bitmask derived from a value at an offset of a structure in a5.
- `frag_move_bset_bclr_moveq_rts`: Short code fragment that copies a location in the code to d0, then sets bit d0 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit d0 of the memory at a5, then loads 255 into d0, then returns.
- `process_data_table_2`: Searches a table for a specific 16-bit marker, then performs bitwise operations and XORs to write 128 words into a destination buffer calculated from a pointer in a0.
- `initialize_graphics_structure_2`: Sets several fields within a structure pointed to by a6, including a 32-bit value at offset 32 and various 16-bit values at offsets 36, 78, 94, and 158.
- `frag_move_nop_dbra_btst_bne_rts`: Short code fragment that copies a location in the code to d7, then pauses for one no-operation step, then loops back while counting down d7, then tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_beq_subq_bmi_btst_moveq_r`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then compares a fixed memory address with 255, then branches if the last result was zero, then subtracts 1 from d3, then branches if the last result was negative, then tests bit 5 of the memory at a4, then branches if the last result was not zero, then loads 0 into d3, then returns.
- `frag_andi_addq_lea_move_bset_bclr_moveq`: Short code fragment that masks d3 with 3, then adds 3 to d3, then loads the address of a location in the code into a3, then copies d3 to the memory at a3, then sets bit d3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit d3 of the memory at a5, then loads 40 into d3, then jumps to another point in the code.
- `frag_bset_btst_beq_bsr_bra`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at a4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_lsr_bcc_bclr_bra`: Short code fragment that copies d0 to d3, then shifts d3 right by 1, then branches if the carry flag is clear, then clears bit 2 of the memory at a5, then jumps to another point in the code.
- `update_counter_and_status`: Sets bit 1 of a byte at a5, then checks if d3 is zero; if not, it updates a global word with the value of d3, subtracts the old value from d3, and either sets bit 1 of the byte at a5 or negates d3 based on the result.
- `frag_bclr_subq_bsr_dbra_rts`: Short code fragment that clears bit 1 of the memory at a5, then subtracts 1 from d3, then calls another routine (2 times in a row), then loops back while counting down d3, then returns.
- `frag_bclr_nop_bset_rts_2`: Short code fragment that clears bit 0 of the memory at a5, then pauses for one no-operation step (3 times in a row), then sets bit 0 of the memory at a5, then returns.
- `decompress_bitstream_to_buffer`: Reads a bitstream from a source buffer in a0, performs bitwise shifts and uses a lookup table to transform the bits, and writes the resulting bytes to a destination buffer in a1.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_2`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_3`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_4`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_5`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_6`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `decode_bitstream_data`: Reads a byte from a table using an index derived from a register, then performs bitwise manipulations and shifts on a value from a memory pointer to update a destination word and a bitmask.
- `decode_bitstream_and_update_pointer`: Reads a byte from a table using a6 and d4, then performs bitwise manipulations on d4 and d3 involving shifts and bit changes.
- `frag_move_roxr_bra_7`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_8`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_9`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `extract_bits_and_dispatch_via_table`: Extracts a sequence of bits from a bitstream in a0, uses the resulting value to index into a table in a5, and performs a jump to a calculated address based on a value retrieved from a table in a2.
- `frag_move_roxr_bra_10`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_11`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_12`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `extract_bitstream_and_copy_bytes`: Extracts a sequence of bits from a source buffer in a0 by shifting and rotating through the carry flag, uses the resulting value as an index to copy bytes from a source to a destination, and decrements a counter in d2.
- `frag_move_roxr_bra_13`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_14`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_15`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_moveq_sub_move_add_jmp`: Short code fragment that loads 13 into d0, then subtracts an indexed entry from a2 from d0, then copies d0 to d1, then adds d0 to d0, then adds d1 to d0, then adds d0 to d0, then jumps to another point in the code.
- `extract_bits_and_copy_bytes`: Extracts a sequence of bits from a source buffer in a0 using a bit-shifting loop and uses the resulting value as an index to copy bytes from a table in a1 to a destination buffer in a1.
- `frag_move_roxr_bra_16`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_17`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_18`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_19`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_roxr_bra_20`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges an address into d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `synchronize_hardware_and_copy_memory`: Waits for a specific byte value in a memory location and a custom register status to change, disables interrupts by clearing bit 15 of the interrupt enable register, and then performs a block memory copy from one location to another using a loop.
- `frag_movem_bsr_movea_jsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to a1, then calls the routine whose address is in a1, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_move_movem_rts`: Short code fragment that copies 375 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_lea_moveq_move_bra_rts`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then loads the address of a fixed memory address into a4, then loads 3 into d4, then copies an address to a fixed memory address, then jumps to another point in the code, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_move_bra`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_movem_rts_2`: Short code fragment that copies 20 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `initialize_hardware_state`: Restores registers from a stack frame, writes several constant values to fixed memory locations, calls another routine, and then performs a branch to a different part of the code.
- `frag_move_movem_rts_3`: Short code fragment that copies 120 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_move_bra_2`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_movem_rts_4`: Short code fragment that copies 20 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_lea_move_bra`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies an address to d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies an address to d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies an address to d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies an address to d0, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_movem_rts_5`: Short code fragment that copies 50 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_move_rts`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies 1 to a fixed memory address, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_rts`: Short code fragment that copies several registers to or from memory, then returns.
- `update_structure_values`: Loops five times to add 8000 to a 32-bit value in d0, then stores the low word and high word of the result into a structure pointed to by a1 at offsets 6 and 2 respectively.
- `increment_and_store_values`: Increments three words from a table by 273 if they do not match specific constants, stores the results into a structure pointed to by a1, and loops through a counter before updating a global pointer with the address of another routine.
- `calculate_and_store_scaled_value`: Restores registers from a table, calculates a value by left-shifting a word from a table and dividing it by 320, stores the result in another table, calls another routine, and then updates a table with specific constants and a new function pointer.
- `frag_movem_move_rts`: Short code fragment that copies several registers to or from memory (2 times in a row), then copies an address to a fixed memory address, then returns.
- `decrement_and_store_values`: Decrements three words from a table by 273 if they are non-zero, stores the results into a structure pointed to by a1, loops through a counter, and then performs an indirect jump using an address from a table.
- `update_blt_hardware`: Swaps two 32-bit values in a structure, checks bit 14 of a hardware register, and if clear, configures Blitter registers and enters a loop that calls another routine 20 times while modifying values in a table.
- `update_structure_fields`: Calculates absolute differences between two values, uses a global table to select a value, and writes several calculated 16-bit and 32-bit integers to a structure pointed to by a0.
- `frag_movem_dbra_movea_jmp`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies a location in the code to a1, then jumps to the address in a1.
- `process_table_elements`: Loops through a table using a counter in d5, performing bitwise masking, multiplication, and shifting on values fetched from a second table to reconstruct a word, which is then stored in a third table.
- `process_table_values`: Increments a value in a global variable and, if it reaches 17, performs an indirect jump; otherwise, it loops through a table to perform bitwise operations and arithmetic on values before storing the results back to a table and updating several global variables.
- `frag_movem_move_rts_2`: Short code fragment that copies several registers to or from memory (2 times in a row), then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_movea_jmp_2`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies a location in the code to a1, then jumps to the address in a1.
- `disable_dma_channels`: The routine writes to a global variable five times, the last write storing a value that sets bit 15.
- `update_display_state`: Saves registers to the stack, increments a byte at a global address, compares two bytes from a table, and then either clears a global byte and calls another routine before branching to another routine, or calls another routine twice and branches to another routine.
- `update_display_parameters`: Calls another routine four times to initialize state, then loads a structure into registers to update display settings, clears a memory location, and calls another routine twice before branching to a final routine.
- `process_bitstream_command_and_update`: Parses a bitstream command from a structure in a6 to update various fields in structures in a5 and a6, including performing table lookups and bitwise manipulations.
- `update_structure_field_from_nibble`: Calls another routine to fetch data, then uses a nibble from a byte at offset 47 of the structure in a6 to select a branch that either copies a 16-bit word from offset 60 of the structure in a6 to offset 6 of the structure in a5, or performs specific arithmetic and table-based updates to the value at offset 60 of the structure in a6.
- `copy_value_to_structure`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5 and returns.
- `search_table_and_update_structure`: Searches a table for a value that is greater than or equal to a 16-bit value at offset 16 of a structure in a6.
- `update_structure_values_2`: Modifies a 16-bit value at offset 16 of a structure in a6 based on a byte at offset 23, and performs a loop to fetch a value from a table into offset 6 of a structure in a5.
- `process_bitstream_data`: Performs complex arithmetic and bitwise operations using values from a structure in a6 to calculate a result, which is then stored in a structure in a5 at offset 6 or 8, and updates various bytes in a structure in a6 or global memory.
- `dispatch_bitstream_command`: Reads a command identifier from a structure in a6 and branches to various subroutines to perform data manipulation, such as updating structure nibbles, copying values, or modifying hardware register bits.
- `update_structure_nibble`: Extracts the lower four bits from a byte at offset 3 of a structure in a6 and stores the result into offset 18 of the same structure before returning.
- `negate_and_advance_string`: The routine updates a signed byte field using a nibble from a byte at offset 1F and a table of values, then clears the field if its high bit is set.
- `other_routine`: The routine contains an infinite loop with no operations.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_load_game_assets`: Configures hardware registers, copies multiple data blocks from memory to various destinations using loops, and calls several routines to initialize system subsystems, load asset metadata, and patch relocation data.
- `initialize_system_subsystems`: Clears several memory locations, performs multiple conditional checks on hardware registers, and calls several different routines to initialize data structures and memory buffers.
- `call_multiplied_values`: Multiplies d0 and d1 by eleven, loads a word from a global variable into d0, and calls a routine at a fixed address using a0 as a pointer.
- `load_and_configure_asset_metadata`: Reads a pointer from a global variable to access a data structure, extracts several values to update global variables and a pointer, and calls another routine.
- `process_input_stream`: Loops through a stream of bytes from a pointer in a1, checks for specific values, and writes 32-bit constants to two different memory locations based on the byte values.
- `decrement_global_counters`: Saves registers to the stack, checks a 16-bit value at a global address, decrements it if it is positive, and then repeats a similar check and decrement for a second 16-bit global value.
- `decrement_and_call_handler`: Decrements two global 16-bit counters, calls a routine via a pointer in a global variable if a condition is met, and sets bit 7 of a hardware register if specific bits are set.
- `check_keyboard_input`: Saves registers to the stack, reads a byte from a hardware register, writes a value to a hardware register, and if the byte is not zero or 117, it sets a 16-bit global variable to 1.
- `modify_memory_with_xor`: Compares d0 against three specific values, and if none match, enters a loop that performs an eor operation on bytes at a memory location pointed to by a1.
- `frag_move_nop_movem_rte`: Short code fragment that copies 65 to a fixed memory address, then pauses for one no-operation step (3 times in a row), then copies 0 to a fixed memory address (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then returns.
- `frag_lea_moveq_move_bra`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a4, then loads 15 into d4, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_movem_rts_6`: Short code fragment that copies 40 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_move_rts_2`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_bsr_cmpi_bne_move_rts`: Short code fragment that copies several registers to or from memory, then calls another routine, then compares a fixed memory address with 13, then branches if the last result was not zero, then copies 550 to d0, then copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_move_lea_moveq_bra`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies 0 to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a fixed memory address into a3, then loads 15 into d4, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_movem_move_rts_3`: Short code fragment that copies several registers to or from memory, then copies an address to a fixed memory address, then returns.
- `frag_movem_move_rts_4`: Short code fragment that copies several registers to or from memory, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `unpack_and_copy_asset_data`: Generates a 256-entry lookup table by combining nibbles from a source table, then performs a series of data decompression and copying loops from a buffer into a destination memory area.
- `swap_and_fill_table`: Swaps two 32-bit values from a global location, then enters a loop that writes the high word and a modified version of the low word into a table at a fixed address.
- `extract_nibbles_and_store`: Extracts nibbles from a word, performs multiplications and shifts on them, and stores the combined result into a table pointed to by a1 within a loop.
- `frag_movem_move_rts_5`: Short code fragment that copies several registers to or from memory (2 times in a row), then copies an address to a fixed memory address, then returns.
- `frag_movem_addq_cmpi_bne_movea_jmp`: Short code fragment that copies several registers to or from memory, then adds 1 to d0, then compares d0 with 17, then branches if the last result was not zero, then copies a location in the code to a1, then jumps to the address in a1.
- `decrement_nibble_values`: Loops through a table, checking and decrementing specific nibbles within 16-bit words, and finally stores several registers and a pointer into a global structure.
- `frag_movem_move_rts_6`: Short code fragment that copies several registers to or from memory (2 times in a row), then copies an address to a fixed memory address, then returns.
- `frag_movem_dbra_movea_jmp_3`: Short code fragment that copies several registers to or from memory, then loops back while counting down d0, then copies a location in the code to a1, then jumps to the address in a1.
- `update_buffer_index_and_pointer`: Reads a byte from a buffer pointed to by a global variable and, if the byte is not ten, increments a word at an offset of eight from that global variable; otherwise, it calculates a new pointer value by multiplying a word from the instruction stream by three hundred twenty and adding seventy-eight thousand three hundred ten, then stores this new pointer and the incremented buffer pointer back into global variables.
- `apply_bitmask_to_buffer`: Copies a pointer to a global variable, then loops through a buffer to perform bitwise OR and AND operations on specific byte offsets within a structure.
- `expand_compressed_bitstream_data`: Reads a variable-length bitstream from a source buffer to extract indices, which are then used to fetch values from a lookup table and write them to a destination buffer.
- `expand_bitstream_data`: Extracts a variable-length bit sequence from a bitstream in a0 to calculate an index, then uses that index to copy a specified number of bytes from a table in a1 to a destination buffer in a2.
- `decode_bitstream_and_expand_data`: Extracts a sequence of bits from a buffer in a0 to form a value, then uses that value as an index to copy bytes from a table in a1 to a destination buffer, decrementing the destination pointer for each byte.
- `extract_bitstream_and_decode_data`: Reads a sequence of bits from a memory buffer pointed to by a0, using bitwise shifts and rotations to reconstruct values, and uses these values to perform lookups and write data to a destination buffer pointed to by a1.
- `frag_ori_bra_2`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `search_and_populate_table`: Searches through a list of words for a value greater than a threshold, then calculates addresses and populates a global array with values derived from a table and multiplications.
- `disable_dma_channels_2`: The routine writes to a global variable five times, the last write storing a value that sets bit 15.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a location in the code into a6, then calls another routine (3 times in a row), then jumps to another point in the code.
- `initialize_audio_dma`: Clears a 32-bit global variable, calls another routine four times, sets bit 15 of a global variable and writes it to the DMA controller, configures four audio channel addresses and lengths, and then branches to another routine.
- `process_command_and_update_dma`: Fetches a command from a structure in a6, updates a pointer in that structure from a table, and if a nibble-based flag is set, copies data from a table in a3 into the structure.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_dma_and_dispatch_command`: Searches a table to update a value in a structure, writes a value to the DMA controller, and performs bitwise operations on a global variable before branching to another routine.
- `update_audio_and_dma`: Sets bit 15 of a global variable to enable DMA, updates the DMA controller with this value, configures four audio channel addresses and lengths, and performs complex arithmetic on a structure to update its counters and a byte value.
- `dispatch_structure_command_value`: Updates a structure by reading a command byte from offset 2 of a structure in a6 and branching to various handlers based on its value.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `calculate_division_result`: Reads a byte from a global variable, divides it by 3, swaps the high and low bytes of the result, and then either returns, clears d0, or performs a bitwise shift on a byte from a structure in a6.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `search_and_copy_entry`: Iterates through a table to find an entry where a value is less than or equal to a threshold, then copies a word from that entry to a destination offset in a structure.
- `frag_move_rts_3`: Short code fragment that copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `update_structure_value_2`: Checks a global byte, and if it is zero, sets it to 255, subtracts a masked byte from offset 3 of a structure in a6 from a 16-bit value at offset 16 of the structure, and if the resulting value masked with 4095 is less than 177, modifies offset 16 of the structure to be 4928 plus 177, finally storing the masked 16-bit value into offset 6 of a5.
- `update_structure_value`: Checks a global variable; if it is zero, it sets it to 255, adds a masked byte from a6 to a 16-bit value at offset 16 of the structure in a6, potentially clamps that value to 1368, and stores the lower 12 bits in a5 at offset 6; otherwise it returns.
- `search_table_and_update`: Calculates an index into a table based on a byte at offset 18 of a structure in a6, iterates through the table to find a value less than or equal to the 16-bit value at offset 16 of the structure, and if a match is found, updates offset 24 of the structure with the table entry, clears offset 22 of the structure, and sets offset 22 to 1 if the entry is less than the value at offset 16.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `clamp_structure_member`: If offset 24 of a structure in a6 is not zero, it adds a byte from offset 23 to the 16-bit value at offset 16 of the structure or subtracts it depending on the value at offset 22, then performs a table search to update offset 16 with a value from the table based on the result.
- `clamp_and_update_value_2`: Subtracts a value from a structure member, resets it if it falls below a threshold, and then performs a search through a table to update a structure member with a value found at a calculated index.
- `merge_nibbles_into_byte`: If a byte at offset 3 of the structure in a6 is non-zero, it merges the lower nibble and upper nibble of that byte into a byte at offset 26 of the structure in a6 using bitwise operations and calls another routine.
- `process_mask_and_byte`: Shifts and masks a byte from a structure, then conditionally sets a byte in d2 to either a specific value or 255 based on a comparison.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_scaled_value`: If a byte at offset 3 of the structure in a6 is non-zero, it merges its nibbles into a byte at offset 28 of the structure in a6, then calculates a value by multiplying a byte from offset 29 by a scaled value, clamps the result between 0 and 64, and stores it in a5 at offset 8.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `multiply_and_shift_byte`: Multiplies a byte from a structure by a masked byte from another structure, shifts the result right by 6, and conditionally adds this to another byte.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `adjust_structure_value`: If a byte in a structure is non-zero, it updates a different byte in the same structure and then adds a calculated value to a long integer at a specific offset.
- `frag_move_rts_4`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `clamp_byte_value`: Shifts a byte from a structure, adds it to another byte in the structure, and clamps that byte to a maximum of 64 before storing it in a structure member.
- `frag_move_andi_sub_bpl_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_move_cmpi_bls_moveq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `calculate_index_and_store`: Calculates a value based on the high and low nibbles of a byte from a structure and, if the result is less than 64, stores it in a global variable.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `dispatch_nibble_command_table`: Extracts a nibble from a byte at offset 2 of a structure in a6 and branches to specific logic based on its value.
- `dispatch_structure_nibble_commands`: Extracts the high nibble from a byte at offset 3 of a structure in a6 and uses it as an index to perform one of several operations: updating CIAA port A, modifying 16-bit values at offsets 8 or 16, masking and merging nibbles into offsets 15, 31, or 30, or updating a byte at offset 9.
- `merge_bit_to_port_a`: Extracts bit 0 of a byte at offset 3 of a structure in a6, doubles it, and merges it into bit 1 of the CIAA port A register while clearing bit 1 of that register.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `modify_global_byte`: Checks a global byte, and if it is zero, masks a byte from offset 3 of a structure in a6, and if the result is non-zero and the byte at offset 22 of the structure is non-zero, decrements offset 22 and stores a byte from offset 21 of the structure into a global variable.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 2, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `conditional_dma_write_and_call`: Pushes d1 onto the stack, then, only when the low nibble of the byte at offset 3 is nonzero, the referenced global is nonzero or the word at offset 0 is zero, and that global is divisible by the nibble, it writes a word to DMACON, sets up two 32-bit values in a5, calls another routine twice with the high bit of the offset 20 word toggled on, and finally restores d1 from the stack before returning.
- `frag_tst_bne_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_andi_cmp_bne_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then clears the memory at an offset from a5, then returns.
- `frag_move_andi_cmp_bne_beq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `negate_and_advance_string_2`: The routine updates a signed byte field using a nibble from a byte at offset 1F and a table of values, then clears the field if its high bit is set.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 3 into d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `search_and_patch_relocation_data`: Iteratively calls another routine to search for a specific value, and if not found after three attempts, copies data from one memory table to another using two separate loops.
- `poll_input_and_update_port_b`: Polls an input value and updates bit 2 of the CIA B Port B register based on the least significant bit of that value.
- `frag_moveq_lea_move_rts`: Short code fragment that loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then loads the address of a fixed memory address into a6, then copies 4098 to the memory at an offset from a6, then copies 32784 to the memory at an offset from a6, then returns.
- `execute_subroutines_sequentially`: Calls two subroutines, checks if a 16-bit register is non-zero, and then either calls a sequence of four subroutines with various 16-bit values in d0 or calls a sequence of three subroutines before returning.
- `wait_for_input_loop`: Sets several values in a structure in a6, then enters a loop that polls the CIAA_PRA register for specific bit states, calls another routine, and decrements a counter in a table until it reaches zero or a specific input condition is met.
- `merge_and_copy_tables`: Searches for specific markers in a table, then performs bitwise operations to merge data from one table into another using a loop.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d2, then returns.
- `frag_move_addi_cmp_bne_subq_rts`: Short code fragment that copies d1 to the stack, then copies the memory at an offset from a6 to d1, then adds 44 to d1, then compares d1 with the memory at an offset from a6, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d1, then returns.
- `frag_lea_bclr_or_bset_move_bra`: Short code fragment that loads the address of a fixed memory address into a5, then clears bit 1 of the memory at a5, then merges d0 into the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies 3 to d0, then jumps to another point in the code.
- `sync_structure_with_input`: Checks a hardware register for specific bits, calculates the difference between a value in a structure and a new value, and then uses a loop to update the structure value incrementally.
- `update_port_b`: Performs bitwise operations on a byte from a global variable and writes the result to CIAB_PRB, then checks bit 5 of CIAA_PRA and returns or branches.
- `poll_input_state`: Updates CIAB_PRB using a value from a global variable and enters a loop that checks a byte in a structure and bits in CIAA_PRA to return either 0 or 1.
- `frag_lea_ori_andi_rts`: Short code fragment that loads the address of a fixed memory address into a5, then merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 1 into d5, then returns.
- `frag_lea_ori_andi_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns.
