# Game 4600 (OperationFirestorm v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04600). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2023051 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (41 by rule, 25 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 343 of 343 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 695 of 695 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 11910 |
| code | 2006 |
| data | 1941807 |
| unused | 67328 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 74 | 10 |
| Disk.1:bootblock | 1 | 99 | 3 |
| logged disk load from Disk.1 | 1 | 99 | 8 |
| logged disk load from Disk.1 | 1 | 99 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 277 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 13 |

## Cases handled

- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: custom-format (non-DOS) disk, 1627 non-empty blocks: matched against track-loaded segments
- OperationFirestorm_v1.0/OperationFirestorm_v1.0.hdf: hard-disk image (AmigaDOS OFS, 2176 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree OperationFirestorm_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 2 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 22 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 85 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: 2 logged loads cover 11008 bytes of the image
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 8-21 (bytes 4096-11264) hold ASCII text
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 36-340 (bytes 18432-174592) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.83)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 342-360 (bytes 175104-184832) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.79)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 366-431 (bytes 187392-221184) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.85)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 440-484 (bytes 225280-248320) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.77)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 486-506 (bytes 248832-259584) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.08)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 510-617 (bytes 261120-316416) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.80)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 638-829 (bytes 326656-424960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.21)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 832-835 (bytes 425984-428032) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.63)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 840-843 (bytes 430080-432128) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.63)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 846-848 (bytes 433152-434688) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.86)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 853-856 (bytes 436736-438784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 858-858 (bytes 439296-439808) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 860-860 (bytes 440320-440832) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 862-862 (bytes 441344-441856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 864-864 (bytes 442368-442880) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 866-866 (bytes 443392-443904) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 868-868 (bytes 444416-444928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 870-879 (bytes 445440-450560) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.63)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 881-919 (bytes 451072-471040) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.33)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 934-956 (bytes 478208-489984) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.17)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 958-963 (bytes 490496-493568) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.52)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 966-971 (bytes 494592-497664) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.52)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 974-974 (bytes 498688-499200) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.32)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 981-984 (bytes 502272-504320) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 986-986 (bytes 504832-505344) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 988-988 (bytes 505856-506368) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 990-990 (bytes 506880-507392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 992-992 (bytes 507904-508416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 994-994 (bytes 508928-509440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 996-996 (bytes 509952-510464) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 998-1083 (bytes 510976-555008) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.15)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1087-1091 (bytes 556544-559104) outside the filesystem hold data, not code (opcode density 0.002, entropy 0.45)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1095-1099 (bytes 560640-563200) outside the filesystem hold data, not code (opcode density 0.002, entropy 0.51)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1102-1103 (bytes 564224-565248) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.44)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1105-1106 (bytes 565760-566784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1108-1112 (bytes 567296-569856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.90)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1114-1114 (bytes 570368-570880) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1116-1116 (bytes 571392-571904) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1118-1118 (bytes 572416-572928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1120-1120 (bytes 573440-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1122-1122 (bytes 574464-574976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1124-1124 (bytes 575488-576000) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1126-1211 (bytes 576512-620544) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.44)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1213-1219 (bytes 621056-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.45)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1221-1227 (bytes 625152-628736) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.45)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1229-1231 (bytes 629248-630784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.36)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1233-1240 (bytes 631296-635392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.50)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1242-1242 (bytes 635904-636416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1244-1244 (bytes 636928-637440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1246-1246 (bytes 637952-638464) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1248-1248 (bytes 638976-639488) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1250-1250 (bytes 640000-640512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1252-1252 (bytes 641024-641536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1254-1339 (bytes 642048-686080) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.00)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1341-1347 (bytes 686592-690176) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.50)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1350-1355 (bytes 691200-694272) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.56)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1358-1362 (bytes 695296-697856) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.17)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1364-1368 (bytes 698368-700928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1370-1370 (bytes 701440-701952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1372-1372 (bytes 702464-702976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1374-1374 (bytes 703488-704000) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1376-1376 (bytes 704512-705024) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1378-1378 (bytes 705536-706048) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1380-1380 (bytes 706560-707072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- OperationFirestorm_v1.0/OperationFirestorm_v1.0_hdf/OperationFirestorm/Disk.1: blocks 1382-1759 (bytes 707584-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.75)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `setup_execution_context`: Loads address pointers, stores register values to memory, initializes registers with specific constants, calls another routine, and performs jumps to fixed addresses in the code.
- `initialize_vectors`: Writes specific word values to multiple memory locations at fixed offsets, then performs a series of jumps and stack operations to set up execution vectors.
- `frag_move_pea_jmp`: Short code fragment that copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `frag_move_pea_jmp_2`: Short code fragment that copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `frag_move_pea_jmp_3`: Short code fragment that copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies 20085 to a fixed memory address, then copies 24646 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_movea_mulu_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then copies a6 to a0, then multiplies d0 by 512 (unsigned), then loads 1 into d2, then calls frag_movem_movea_jsr_rts, then restores saved registers from the stack, then returns.
- `process_data_chunk`: Saves all general-purpose and address registers on the stack, copies a6 to a0, multiplies d0 by 512, loads 1 into d2, then calls another routine before restoring registers.
- `load_and_multiply`: Loads data from multiple registers, performs a multiplication operation using a fixed multiplier, and prepares parameters for another routine before returning.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.

### Disk.1:bootblock

- `initialize_and_process`: Initializes registers and memory pointers, then processes data through multiple conditional branches and subroutine calls based on bit operations and counter values.
- `load_and_shift`: Loads a long word from memory, extracts a byte, stores it in a global variable, and performs a right rotate operation on the loaded value.
- `rotate_and_count`: Performs bit rotation operations on a value while decrementing a counter, and calls another routine when the counter reaches zero.

### logged disk load from Disk.1

- `initialize_color_table`: Sets up a color table by loading addresses from specific locations and performing comparisons to determine which address to use for subsequent operations, then branches based on the comparison result.
- `process_data_sequence`: Copies bytes between memory locations, compares addresses, performs logical operations on data, handles conditional branches, and contains multiple loops with decrementing counters.
- `frag_moveq_bra`: Short code fragment that loads 7 into d1, then loads 8 into d4, then jumps to another point in the code.
- `store_and_transform_word`: The routine stores a word into a memory location using a combination of a register and a high byte from another register, then returns a bitwise shifted version of the loaded word.
- `frag_moveq_move_add_addq_bsr_dbra_cmpa`: Short code fragment that loads 9 into d1, then copies d2 to d3, then adds d2 to d1, then adds 2 to d3, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_roxl_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `loop_with_conditions`: Loads a constant value into d1, calls another routine, compares a byte with a constant, branches based on comparison results, and contains a loop that decrements d1 until zero.
- `copy_and_process_bytes`: Initializes registers with specific values, copies bytes from one memory location to another, processes data in a loop using dbra instruction, and jumps to a fixed address.

### logged disk load from Disk.1

- `setup_interrupt_handlers`: Configures interrupt vector handlers by copying data between memory locations, performing logical operations on registers, and executing conditional jumps based on comparison results and bit tests.
- `setup_interrupt_vectors`: Writes specific word values to multiple memory locations at fixed offsets, then performs a series of jumps and stack operations to set up exception handling.
- `process_data_loop`: Processes data by shifting a value right, decrementing a counter, and calling another routine when the shifted value is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_system_registers`: Sets up stack pointers, initializes system registers, calls multiple routines with specific parameters, and performs a final jump to a fixed address.
- `setup_system_state`: Sets up stack pointers, initializes system registers, calls multiple routines with specific parameters, and performs a final jump to a fixed memory address.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_interrupts`: Enables DMA and interrupts by setting specific bits in hardware control registers, then jumps to another routine.
- `initialize_hardware_registers`: Configures multiple hardware registers including COP1LCH, sets up various memory locations with predefined values, and calls routines to perform additional initialization tasks.
- `frag_movem_movea_bsr_bclr_rts`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies an address to a2, then calls another routine, then clears bit 3 of the memory at an offset from a1, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_movem_movea_clr_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies an address to a2, then clears the memory at an offset from a2, then copies 255 to the memory at an offset from a1, then copies 135 to the memory at an offset from a1, then calls another routine, then copies 255 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_cmp_bls_move_bra`: Short code fragment that compares d0 with 1759, then branches if the comparison was lower or same (unsigned), then copies 7 to the memory at an offset from a2, then jumps to another point in the code.
- `update_status_byte`: Updates a status byte at offset 3 of a structure based on comparison results and performs conditional data processing, then stores a constant value at the same offset.
- `validate_and_update`: Compares data values and updates a status byte when conditions are met, then performs additional data processing and conditional updates based on comparison results.
- `frag_lsr_cmp_beq_adda_bra`: Short code fragment that shifts d5 right by 8, then compares d1 with d5, then branches if the last result was zero, then adds 1072 to a3, then jumps to another point in the code.
- `process_data_chunks`: Processes data chunks by performing bitwise operations on pairs of values, storing results sequentially, and updating a counter until it reaches zero.
- `frag_move_addq_bmi_rol_dbra_bra`: Short code fragment that copies d6 to d4, then adds 4 to d4, then branches if the last result was negative, then rotates d5 left by 8, then copies d5 to the memory at a6 (advancing a6), then loops back while counting down d4, then jumps to another point in the code.
- `decrement_and_check`: Decrements two bytes starting at a pointer and checks their values, then stores a constant byte at an offset from the pointer.
- `clear_and_test_bits`: Clears a byte value at offset 3 of a memory location, tests a byte at offset 4 of the same location, and branches to an address if the test result is not zero.
- `initialize_display_settings`: Tests a bit in a global variable, branches if set, calls another routine, stores a byte value to a global structure, clears a bit in another global structure, and sets additional bits based on conditions before returning.
- `frag_btst_bne_move_bra`: Short code fragment that tests bit 2 of the memory at an offset from a1, then branches if the last result was not zero, then copies 3 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lsr_bcc_bclr_bra`: Short code fragment that copies d1 to d3, then shifts d3 right by 1, then branches if the carry flag is clear, then clears bit 2 of the memory at an offset from a1, then jumps to another point in the code.
- `frag_bset_move_lsr_cmp_beq_bls_bsr_bra`: Short code fragment that sets bit 2 of the memory at an offset from a1, then copies the memory at an offset from a2 to d2, then shifts d2 right by 1, then compares d3 with d2, then branches if the last result was zero, then branches if the comparison was lower or same (unsigned), then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `configure_display_settings`: Stores byte and word values to specific memory locations, calls a routine multiple times with different parameters, performs bit tests and conditional branches, and returns after processing.
- `frag_move_and_add_or_rts`: Short code fragment that copies an address to d7, then copies the memory at a4 to d5, then copies the memory at an offset from a4 to d4, then masks d5 with d7, then masks d4 with d7, then adds d5 to d5, then merges d4 into d5, then returns.
- `frag_subq_bset_bra`: Short code fragment that subtracts 2 from the memory at an offset from a2, then sets bit 1 of the memory at an offset from a1, then jumps to another point in the code.
- `frag_addq_bclr_bsr_bset_moveq_rts`: Short code fragment that adds 2 to the memory at an offset from a2, then clears bit 1 of the memory at an offset from a1, then calls another routine, then clears bit 0 of the memory at an offset from a1, then calls another routine, then sets bit 0 of the memory at an offset from a1, then loads 4 into d7, then calls another routine, then returns.
- `nop_padding`: Padding: four no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_btst_beq_bsr_bra_clr_move_rts`: Short code fragment that tests bit 4 of the memory at an offset from a1, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a2, then copies 20 to d7, then calls another routine, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_btst_bne_subq_rts`: Short code fragment that copies 8 to the memory at an offset from a1, then copies 204 to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was not zero, then subtracts 1 from d7, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
