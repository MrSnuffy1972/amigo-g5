# Game 2903 (BlackLamp v1.0 0826): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02903). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1010596 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 73 of 73 named (0 author symbols), 73 of 73 described (47 by rule, 24 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 392 of 392 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 15104 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 738 of 738 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 12295 |
| code | 4186 |
| data | 972068 |
| padding | 31 |
| unused | 22016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 210 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 424 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 19 |
| Disk.1 bytes 19456-34560 (code never loaded by a reference run) | 1 | 45 | 1 |

## Cases handled

- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: raw disk image (417280 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826.hdf: hard-disk image (AmigaDOS OFS, 1088 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BlackLamp_v1.0_0826_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 244 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: bytes 19456-34560 look like code no run loaded: recovered position-independently (load address unknown)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: 1 logged loads cover 15104 bytes of the image
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: 6 track-loaded chunks found in recovered runtime segments and classified through them
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 0-3 (bytes 0-1024) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.11)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 17-66 (bytes 4352-17152) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.95)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 136-136 (bytes 34816-35072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.13)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 146-166 (bytes 37376-42752) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.09)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 173-270 (bytes 44288-69376) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.41)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 284-1398 (bytes 72704-358144) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.06)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 1404-1592 (bytes 359424-407808) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.43)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 1606-1606 (bytes 411136-411392) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.35)
- 1 never-loaded region(s), 15104 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_state`: Initializes game state variables and sets up memory structures, then performs a series of register operations and memory writes to configure system registers and data tables before returning.
- `frag_movem_lea_move_clr_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 134 to d0, then clears d1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 134 to d0, then clears d1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then copies an address to a1, then returns.
- `frag_movem_move_andi_movea_adda_rts`: Short code fragment that saves registers on the stack, then copies a2 to d2, then masks d2 with an address, then copies d2 to a2, then restores saved registers from the stack, then adds d2 to a2, then copies the memory at a2 to a2, then copies the memory at a2 (advancing a2) to d2, then returns.
- `frag_movem_move_andi_movea_adda_rts_2`: Short code fragment that saves registers on the stack, then copies a1 to d2, then masks d2 with an address, then copies d2 to a1, then restores saved registers from the stack, then adds d1 to a1, then copies the memory at a1 to a1, then copies the memory at a1 (advancing a1) to d0, then returns.
- `call_indirect_with_masking`: Loads a pointer from a structure, masks it with a fixed address, and calls the function at that address.
- `frag_move_movea_movem_andi_rts`: Short code fragment that copies 65535 to a fixed memory address, then copies the memory at an offset from a1 to a2, then saves registers on the stack, then copies a2 to d2, then masks d2 with an address, then copies d2 to a2, then restores saved registers from the stack, then returns.
- `frag_move_movem_andi_movea_rts`: Short code fragment that copies a3 to the memory at an offset from a1, then saves registers on the stack, then copies a3 to d2, then masks d2 with an address, then copies d2 to a3, then restores saved registers from the stack, then copies the memory at a2 to the memory at a3, then returns.
- `frag_movem_lea_cmpi_bne_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then compares the memory at a1 with 4153, then branches if the last result was not zero, then copies 20153 to the memory at a1 (advancing a1), then copies a0 to the memory at a1, then restores saved registers from the stack, then returns.
- `frag_movem_move_not_ror_cmp_bne_pea_add`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_bne_pea_move_addi_rts`: Short code fragment that branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_cmpi_bne_move_movem_rts`: Short code fragment that compares d0 with 88, then branches if the last result was not zero, then copies 240 to a fixed memory address, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_global_counter`: Reads a global variable, performs several arithmetic operations including bit rotation and subtraction, then stores the result back to the same global variable.
- `frag_move_btst_beq_eori_ror_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 9 of d0, then branches if the last result was zero, then exclusive-ors 1 into d0, then rotates d0 right by 1, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `loop_with_multiple_calls`: Contains a loop that calls another routine three times with different parameters, then branches to a final routine call and an unconditional branch.
- `frag_bsr_bra`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `process_state_machine`: Loads a byte from a fixed address, conditionally updates another byte, calls a routine, and then processes a jump table based on the third byte value.
- `initialize_and_process`: Sets up initial values, calls several routines with different parameters, and updates a global counter based on comparisons between memory values and the counter.
- `conditional_render_setup`: Configures rendering parameters based on bit tests of a value, calls initialization routines, and branches to different code paths depending on the results of those bit tests.
- `render_condition_check`: Performs bit testing operations on a value, calls initialization routines, and conditionally jumps to different code sections based on the results of those tests.
- `frag_lea_moveq_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 36 into d2, then calls another routine, then jumps to another point in the code.
- `setup_and_render`: Configures rendering parameters, calls initialization routines, and performs conditional jumps based on bit testing of a value before continuing execution.
- `frag_lea_moveq_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 24 into d2, then calls another routine, then jumps to another point in the code.
- `process_render_sequence`: Executes a sequence of rendering setup operations, calls multiple initialization routines, and then branches to the end of the routine.
- `setup_and_jump_condition`: Configures rendering parameters, calls initialization routines, performs bit testing on a value, and conditionally jumps to different code sections based on those tests.
- `frag_lea_moveq_bsr_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads 24 into d2, then calls another routine, then jumps to another point in the code.
- `execute_render_sequence`: Executes a sequence of rendering setup operations, calls multiple initialization routines, and then branches to the end of the routine.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `update_and_copy_values_2_2`: Loads a byte from memory, increments it with another value, clears bit 7 of the result, stores the modified byte at an offset in a structure.
- `setup_and_continue`: Initializes rendering parameters, calls multiple routines, and then branches to the end of the routine after executing setup operations.
- `initialize_and_process_2`: Loads a long value from a fixed address into d0, calls another routine, then loads a byte value into d1 and calls another routine.
- `frag_move_rts_2`: Short code fragment that copies 14 to a fixed memory address, then returns.
- `setup_and_execute`: Loads a long value from a fixed address into d0, calls another routine, then loads a byte value into d1 and calls another routine.
- `update_flags_and_counters`: Checks several global flags and copies values to specific offsets in a structure when flags are non-zero, then clears those flags.
- `frag_move_or_and_rts`: Short code fragment that copies a fixed memory address to d0, then merges an indexed entry from a6 into d0, then masks d0 with d1, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6 (3 times in a row), then returns.
- `frag_move_addq_cmp_bne_clr_subq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d1 with d0, then branches if the last result was not zero, then clears d0, then subtracts 4 from a7, then copies d0 to a fixed memory address, then adds 4 to a7, then copies a fixed memory address to d7, then returns.
- `update_and_lookup_table`: Increments a counter in a structure, performs a bitwise OR operation with another value, looks up a word in a table using the result, and stores it back to the structure.
- `frag_movea_cmpa_beq_suba_bhi_adda_move`: Short code fragment that copies an indexed entry from a6 to a0, then compares a0 with an indexed entry from a6, then branches if the last result was zero, then subtracts an indexed entry from a6 from a0, then branches if the comparison was higher (unsigned), then adds an indexed entry from a6 to a0 (2 times in a row), then copies a0 to an indexed entry from a6, then returns.
- `frag_addq_move_sub_bne_clr`: Short code fragment that adds 1 to an indexed entry from a6, then copies an indexed entry from a6 to d1, then subtracts an indexed entry from a6 from d1, then branches if the last result was not zero, then clears an indexed entry from a6.
- `update_and_copy_values`: Decrements a counter in a structure, uses the counter value as an index to copy data from a global table, and stores the result at two different offsets in the structure.
- `frag_clr_bsr_lsr_move_swap`: Short code fragment that clears d6, then calls another routine, then shifts d0 right by 8, then copies 32 to d6, then calls another routine, then swaps the halves of d0, then copies 64 to d6.
- `frag_move_lea_andi_rts`: Short code fragment that copies d0 to d1, then loads the address of a fixed memory address into a0, then masks d1 with 255, then copies an indexed entry from a0 to d1, then copies d1 to an indexed entry from a6, then returns.
- `update_and_copy_data`: Clears a register, loads a byte from a structure at an offset, checks if it's zero, and branches if so.
- `increment_and_compare`: Loads a value from a table using a global variable as an index, increments another global variable, compares the values, and updates a global flag based on the comparison result.
- `frag_clr_move_and_bne_rts`: Short code fragment that clears d6, then clears d4, then copies an indexed entry from a0 to d4, then copies d4 to d1, then masks d4 with 15, then branches if the last result was not zero, then returns.
- `frag_and_move_bra`: Short code fragment that masks d1 with 240, then copies d1 to an indexed entry from a6, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 32 into d6, then jumps to another point in the code.
- `update_and_copy_values_2`: Loads a byte from memory, increments it with another value, clears bit 7 of the result, stores the modified byte at an offset in a structure, then performs bit shifts and stores the result at two other offsets in the same structure.
- `divide_and_shift_lookup`: Performs arithmetic operations including addition, division, and bit shifting, then uses the result to look up a value in a table and stores it back to a structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Disk.1 bytes 19456-34560 (code never loaded by a reference run)

- `clear_accumulator`: Repeatedly clears the low-order bits of a data register using ori.b instructions, then loads a large constant value into the same register and branches unconditionally to a later location in the code.
