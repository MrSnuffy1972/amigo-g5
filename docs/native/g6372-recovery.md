# Game 6372 (operation firestorm (1993)(p. ruston - f1 licenceware)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06372). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922368 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 86 of 86 named (0 author symbols), 86 of 86 described (27 by rule, 59 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3506 of 3506 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4608 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5888 of 5888 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 40554 |
| data | 814742 |
| unused | 67072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf:bootblock | 1 | 99 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5789 | 83 |
| Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf bytes 216576-221184 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: custom-format (non-DOS) disk, 1627 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 3506 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: bytes 216576-221184 look like code no run loaded: recovered position-independently (load address unknown)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: 1 logged loads cover 4608 bytes of the image
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: 38 track-loaded blocks found in recovered runtime segments and classified through them
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 2-340 (bytes 1024-174592) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.16)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 342-360 (bytes 175104-184832) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.79)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 366-382 (bytes 187392-196096) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.72)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 401-401 (bytes 205312-205824) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.91)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 403-403 (bytes 206336-206848) outside the filesystem hold data, not code (opcode density 0.043, entropy 4.32)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 440-484 (bytes 225280-248320) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.77)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 486-506 (bytes 248832-259584) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.08)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 510-617 (bytes 261120-316416) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.80)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 638-829 (bytes 326656-424960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.21)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 832-835 (bytes 425984-428032) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.63)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 840-843 (bytes 430080-432128) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.63)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 846-848 (bytes 433152-434688) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.86)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 853-856 (bytes 436736-438784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 858-858 (bytes 439296-439808) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 860-860 (bytes 440320-440832) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 862-862 (bytes 441344-441856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 864-864 (bytes 442368-442880) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 866-866 (bytes 443392-443904) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 868-868 (bytes 444416-444928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 870-879 (bytes 445440-450560) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.63)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 881-919 (bytes 451072-471040) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.33)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 934-956 (bytes 478208-489984) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.17)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 958-963 (bytes 490496-493568) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.52)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 966-971 (bytes 494592-497664) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.52)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 974-974 (bytes 498688-499200) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.32)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 981-984 (bytes 502272-504320) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 986-986 (bytes 504832-505344) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 988-988 (bytes 505856-506368) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 990-990 (bytes 506880-507392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 992-992 (bytes 507904-508416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 994-994 (bytes 508928-509440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 996-996 (bytes 509952-510464) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 998-1083 (bytes 510976-555008) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.15)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1087-1091 (bytes 556544-559104) outside the filesystem hold data, not code (opcode density 0.002, entropy 0.45)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1095-1099 (bytes 560640-563200) outside the filesystem hold data, not code (opcode density 0.002, entropy 0.51)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1102-1103 (bytes 564224-565248) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.44)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1105-1106 (bytes 565760-566784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1108-1112 (bytes 567296-569856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.90)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1114-1114 (bytes 570368-570880) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1116-1116 (bytes 571392-571904) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1118-1118 (bytes 572416-572928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1120-1120 (bytes 573440-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1122-1122 (bytes 574464-574976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1124-1124 (bytes 575488-576000) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1126-1211 (bytes 576512-620544) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.44)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1213-1219 (bytes 621056-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.45)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1221-1227 (bytes 625152-628736) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.45)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1229-1231 (bytes 629248-630784) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.36)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1233-1240 (bytes 631296-635392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.50)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1242-1242 (bytes 635904-636416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1244-1244 (bytes 636928-637440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1246-1246 (bytes 637952-638464) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1248-1248 (bytes 638976-639488) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1250-1250 (bytes 640000-640512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1252-1252 (bytes 641024-641536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1254-1339 (bytes 642048-686080) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.00)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1341-1347 (bytes 686592-690176) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.50)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1350-1355 (bytes 691200-694272) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.56)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1358-1362 (bytes 695296-697856) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.17)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1364-1368 (bytes 698368-700928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1370-1370 (bytes 701440-701952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1372-1372 (bytes 702464-702976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1374-1374 (bytes 703488-704000) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1376-1376 (bytes 704512-705024) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1378-1378 (bytes 705536-706048) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1380-1380 (bytes 706560-707072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 1382-1759 (bytes 707584-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.75)
- 1 never-loaded region(s), 4608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf:bootblock

- `decode_compressed_data_stream`: Decodes a compressed data stream by reading control bits from a packed longword via bit-fetch subroutines, then either copies literal bytes backward or expands run-length encoded bytes into an output buffer at offset a fixed address in chip RAM. After decoding each block it checks for a run marker byte and fills repeated values when found.
- `pop_bit_from_stack_word`: Pops a longword from the stack pointed to by a0, stores its low byte into d7 and writes that word through the pointer in a5, then rotates d0 right by one bit with extend set via CCR value 16 (setting the extend flag from bit 1 of the popped value) and returns.
- `read_serial_bits_from_stream`: Decrements a bit counter in d1, then loops shifting d0 right one bit at a time; when d0 becomes zero it calls another routine to fetch the next byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_and_main_loop`: Clears chip RAM regions, sets up COP1LCH/COP2LCH pointers, DMACON, INTENA vector table entries, blitter control registers, and audio channel parameters, then parses two null-terminated data tables to build sprite or tile descriptors.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `copy_sprite_tile_data`: Looks up a source pointer from two global tables at a fixed address and a fixed address using an index in d2, computes a destination address from a base pointer in a6 plus row/column offsets (d1 multiplied by 320, plus d0), then copies 7 blocks of 40 bytes each from source to destination, also copying a second byte at offset -40 from each source block to offset 10120 into the corresponding destination block.
- `update_firework_launch_sequence`: Manages a multi-phase firework display state machine using a global phase counter at offset 2 of a control structure.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 65535 to d7, then pauses for one no-operation step, then loops back while counting down d7, then returns.
- `update_counters_and_toggle_flag`: Increments three word counters at offsets 54, 58, and 62 of a structure by 273 each if they are below thresholds 3822 and 1638, copies them to offsets 86, 90, and 94, then toggles a global flag word; based on the flag state it writes either three large values or two small values of 8 into offsets 70, 74, and 78, sets bit 5 of the custom interrupt request register, and calls another routine.
- `frag_move_bsr_movem_rte`: Short code fragment that copies 4095 to the memory at an offset from a0, then copies 1911 to the memory at an offset from a0 (2 times in a row), then copies 32 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `copy_chip_data_to_bitplane`: Reads a source offset, byte count, and destination pointer from a table at a fixed address indexed by d0, then copies longwords from chip memory (at either a fixed address or a fixed address depending on a mode flag) to the destination in two loops.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `update_sprite_animation_frame`: Decrements a global countdown word and when it reaches negative, resets it to 6.
- `copy_sprite_data_rows`: Copies six rows of 40 bytes each from a source table indexed by a byte offset into a destination buffer computed from two word values at offsets 4 and 6 of the structure in a1 multiplied by 320 plus 256, then increments both index words at offsets 2 and 4.
- `compute_positions_and_check_bounds`: Computes a base address from a value in d2 multiplied by 936 plus an offset, stores it at offset 80 of the structure in a0, then loops four times storing screen pointers at offset 84 and a constant 2531 at offset 88 while testing bit 14 of a byte at offset 2; after the loop it compares d2 against a global word at offset 4004 of a chip memory structure and overwrites the stored values if within bounds.
- `frag_movem_move_bsr_rte_2`: Short code fragment that saves registers on the stack, then copies 16 to a fixed memory address, then calls another routine (3 times in a row), then restores saved registers from the stack, then returns from the exception.
- `update_blt_scroll_and_sprite_positions`: Toggles a double-buffer flag, advances a scroll offset modulo 32, then blits 90 rows of background data using the Amiga blitter with DMA wait between each row.
- `clamp_scaled_coordinate_value`: Reads a word from memory indexed by a0 plus d1, multiplies it by d0, shifts left by 1, swaps to extract the high word, and adds 152.
- `compute_blitter_display_coordinates`: Multiplies d2 by 40 (decimal) and adds a scaled value derived from d3 to produce a linear offset, stores it at an output pointer and also into fields at offsets 84, 76, 80, 64, and 88 of the structure in a6.
- `frag_movea_lea_subq_bmi_rts`: Short code fragment that copies an address to a0, then loads the address of the memory at an offset from a0 into a1, then copies an address to a2, then loads the address of the memory at an offset from a1 into a3, then copies 20736 to a4, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `read_animation_command_byte`: Stores 4 at offset 496 of the structure in a0, reads a word from offset 498 into d0, then loads a byte from a table indexed by that value into d1.
- `copy_dual_plane_data_rows`: Copies six rows of 40 bytes each from a source table indexed by a byte offset into two destination buffers, one computed from word values at offsets 500 and 502 of the structure in a0 plus 5, and a second located 20568 bytes before the first; then increments both index words at offsets 498 and 500.
- `poll_joystick_with_flash`: Saves all registers, polls joystick input via a subroutine call, and if the result in d7 is negative (bit 15 set), sets the background color register to dark blue (value 3840), calls two subroutines (one of which toggles joystick port masks), then clears the background color back to black.
- `poll_joystick_port_buttons`: Writes six successive byte patterns to the CIA parallel register to scan a joystick, then tests bit 4 of the keyboard row at offset 3841 from the CIA base; if set it calls another routine in a loop until the bit clears, otherwise it clears a global word at address 7a6ea and returns.
- `frag_bsr_move_subq_rts`: Short code fragment that calls another routine, then copies 114 to the memory at a1, then calls another routine, then copies 115 to the memory at a1, then subtracts 1 from the memory at a2, then returns.
- `frag_bsr_move_addq_rts`: Short code fragment that calls another routine, then copies 112 to the memory at a1, then calls another routine, then copies 113 to the memory at a1, then adds 1 to the memory at a2, then returns.
- `wait_for_vertical_blank_range`: Enables interrupts by writing 32767 to the interrupt enable register, then reads bits 8 through 16 of a longword at offset 4 of the structure in a0 twice, computes their difference, and if negative adds 312; it loops while the result is 31 or less, then writes 49184 to the interrupt enable register to disable interrupts before returning.
- `frag_bsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `scan_memory_for_sentinel_value`: Scans upward through memory pointed to by a3 looking for the 16-bit value 17545; if not found and a byte counter in d2 reaches 11, it resets the counter to zero and restarts scanning from address 65536, continuing until the sentinel is found.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at an offset from a3 to d1, then copies the memory at an offset from a3 to d4, then masks d1 with d7, then masks d4 with d7, then adds d1 to d1, then merges d4 into d1, then returns.
- `interleave_two_longword_arrays`: Reads pairs of longwords from two source arrays offset by 58 bytes within the structure in a3, masks each with a value in d7, doubles the first masked value, ORs it with the second masked value, and writes the result to a destination buffer pointed to by a6; loops until either 128 iterations complete or the byte count in d6 reaches zero.
- `toggle_joystick_port_masks`: Writes 127 then 119 to the CIA-A parallel register B at a fixed address, enables DMA by writing 32784 to DMACON at a fixed address, calls another routine, then disables DMA by writing 16 to DMACON and sequentially writes 255, 247, 191, 223, 239, and 127 to the same CIA-A parallel register B to restore joystick port read masks.
- `configure_display_and_poll_input`: Initializes a mask in d7, computes an index from a counter in d5 by repeatedly subtracting 11, then calls several subroutines to select a mode byte stored at offset 0 of the structure in a1.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `handle_vertical_blank_interrupt`: Saves all registers, tests bit 5 of the custom chip INTREQ register at a fixed address; if set, stores 1 to a global word and clears the interrupt by writing 32 to the INTENA register.
- `handle_cia_timer_interrupt`: Checks bit 3 of the CIA A interrupt control register and if set, sets bit 6 of the CIA A control register, then polls the vertical beam position until the high byte of the position word changes and the low byte passes a threshold; it then clears bit 6 of the control register, writes 8 to the custom interrupt request register to acknowledge the timer interrupt, and returns from exception.
- `update_blt_animation_frames`: Manages two independent animation sequences stored in a control structure at chip RAM offset 7F000, advancing frame counters and resetting them to zero or eight when they reach their maximum.
- `update_cop1_scroll_coordinates`: Reads scroll parameters from a global structure at a fixed address, computes COP1 display coordinates with 46-pixel row spacing, selects one of two COP1 jump lists by writing the appropriate address to COP1LCH, writes the computed word values into both COP1 data blocks, and then updates a secondary state structure at a fixed address with scroll offsets and flags.
- `update_scroll_and_blt`: Copies six rows of 40-byte tiles from a source table at a fixed address into three separate regions of the display buffer starting at a fixed address, using indexed offsets and cycling through four frames via counters at offsets 10 and 12 of the control structure.
- `init_bitplane_map_and_copper`: Reads map dimensions and source pointer from a global structure at a fixed address, then for each of 16 rows and 20 columns performs three copper-move BLT waits (polling DMACONR bit 6) to copy tile data from chip RAM at a fixed address into the destination buffer starting at 3202.
- `update_audio3_channel_state`: Manages Amiga audio channel 3 by reading a pending event index, loading sample parameters (period, length, volume ramp, repeat count) from a 16-byte descriptor table at chip RAM offset 256 into a local state block, and writing AUD3LCH, AUD3LEN, AUD3PER, AUD3VOL, and DMACON to start playback.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `initialize_audio_channels_and_volumes`: Saves all registers, calls another routine, then iterates over three channel descriptors at a fixed address building linked structures with handler function pointers stored from a table.
- `reset_audio_channels_and_dma`: Writes the value 67f00 to the AUD0LCH through AUD3LCH registers and 20 to each AUD0LEN through AUD3LEN register, then mirrors the same pairs into a table in chip RAM. Finally clears all four AUDxVOL registers to zero and writes 15 to DMACON to enable DMA channels.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_moveq_move_bset_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads 0 into d1, then copies a fixed memory address to d0, then sets bit d0 of d1, then copies d1 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `process_audio_channel_commands`: Processes audio channel commands by iterating over up to 8 entries, decoding each command's type, volume, and pan from packed bytes in a source buffer indexed through a pointer table.
- `dispatch_via_indirect_jump`: Begins with an indirect jump through register a3 to a handler routine.
- `frag_cmp_ble_move_bra`: Short code fragment that compares d4 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d4, then copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d6 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d6 to the memory at an offset from a6, then copies 0 to d4, then copies a fixed memory address to d4, then copies a location in the code to d4, then copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `process_audio_channel_commands_2`: Iterates up to four audio channel command entries from a table, decoding each entry's flags and parameters from packed bytes at offsets 0 through 2 of a six-byte record.
- `clamp_audio_position_to_maximum`: Reads a byte from offset 3 of the structure in a0, subtracts it from the 16-bit value at offset 24, and if the result is negative clamps that value to 113 (decimal).
- `frag_moveq_move_add_cmpi_bmi_bra`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a0 to d2, then adds d2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `dispatch_audio_command_type`: Reads two bytes from the pointer in a6, computes their negated difference as an index into a small lookup table, and branches based on the looked-up value: if zero it falls through to copy data, if two it subtracts 2 and continues, otherwise it extracts bits from byte 3 of a0 shifted right by 3 and masked to produce an index for further processing.
- `lookup_table_entry_by_index`: Computes an index from a byte at offset 3 of a0 masked to 4 bits, doubled and added to the byte at offset 0, then clamps it to a maximum of 72.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq`: Short code fragment that copies the memory at an offset from a0 to d3, then branches if the last result was zero, then copies d3 to the memory at an offset from a0.
- `apply_pitch_offset_to_position`: Computes a signed pitch offset by looking up a value from a small table indexed by bits of byte 49, multiplying by the low nibble of byte 48, and shifting right by 7.
- `increment_volume_with_clamp`: Adds the signed byte at offset 3 of a0 to the volume byte at offset 5.
- `frag_move_beq_2`: Short code fragment that copies the memory at an offset from a0 to d2, then branches if the last result was zero, then copies d2 to the memory at an offset from a0.
- `advance_position_toward_target`: Reads a target value from offset 26 and a step size from offset 28 of the structure in a0.
- `load_audio_channel_parameters`: Writes a global word value to DMACON, then busy-waits for 80 iterations using a dbra loop.
- `add_bcd_value_with_carry`: Takes the low nibble of d7 and adds it to a two-digit BCD counter at address 7fb94, propagating carry across up to three digit positions by subtracting 10 and incrementing the next byte when a digit exceeds 9.
- `add_bcd_with_clamp_at_nine`: Adds the low nibble of d7 to a BCD digit at address 7fb96 and propagates carry into the tens byte at 7fb95 if the result exceeds 9.
- `decrement_bcd_counter_to_zero`: Checks that two words at offsets -567 and -565 from address 7fb97 are zero and nonzero respectively before proceeding.
- `frag_move_addi_add_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a0 to d3, then adds 34 to d3, then adds the memory at an offset from a1 to d3, then masks d3 with 15, then branches if the last result was zero, then clears d3, then returns.
- `compute_chip_memory_address`: Combines fields from two structures pointed to by a1 and a0 into a single address: it shifts and ORs words at offsets 18 and 14 of a1, adds the word at offset 8 of a0, subtracts 237, then shifts right by 4.
- `initialize_vehicle_from_entity_data`: Reads an entity index from a pointer, clears it, and uses bit flags to adjust two values before storing one into a structure pointed to by a1.
- `advance_scroll_position_from_map`: Reads a byte from a map table indexed by a position counter stored at offset 4 of the structure pointed to by a5, splits it into high and low nibbles, sign-extends each nibble if bit 3 is set, and adds them as signed deltas to the x and y scroll offsets at offsets 6 and 8 of the same structure.
- `update_projectile_positions_check`: Loops over four projectile structures at a fixed address, updating each active projectile's X/Y position using velocity from a tile collision table or lookup deltas, and deactivates projectiles that leave screen bounds (240-576 horizontal, 240-480 vertical).
- `frag_movea_moveq_tst_beq_dbra_rts`: Short code fragment that copies an address to a5, then copies an address to a6, then loads 4 into d7, then tests the memory at a5 (advancing a5), then branches if the last result was zero, then loops back while counting down d7, then returns.
- `push_frame_and_load_sprite_data`: Pushes a stack frame, conditionally stores the low nibble of d6 at offset 12 of the frame and the upper nibble of d5 at offset 171, then reads four bytes from a table indexed by the lower nibble of d5 into offsets 207, negative 1787, 219, and 243 of the frame.
- `check_viewport_bounds_for_object`: Reads two word coordinates from the structure in a0, adjusts them by subtracting 8 and 4 respectively, then looks up two byte offsets from a table at a fixed address to compute additional coordinate values.
- `frag_clr_rts`: Short code fragment that clears the memory at a5, then clears the memory at an offset from a5, then returns.
- `frag_addq_dbra_rts`: Short code fragment that adds 2 to a5, then loops back while counting down d7, then returns.
- `decrement_object_vertical_positions`: Loops over 10 entries starting at a global array, decrementing the word at offset 80 and a byte counter for each entry whose type byte at offset 161 is nonzero.
- `initialize_sprite_coordinate_arrays`: Checks whether a global word at offset 690 of a structure is zero; if so, stores 18 at offset 704 and then loops 15 times writing the value 4095 to two interleaved word arrays starting at a global address, spaced 4 bytes apart with a 512-byte offset between the two arrays.
- `compare_and_decrement_sprite_coordinates`: If a global word exceeds 49 (decimal), clears a counter at offset 704; then if that counter is nonzero, loops 15 times comparing each byte in a local array against corresponding bytes from chip memory at a fixed address.
- `check_sprite_boundary_collision`: Tests whether a word at offset 508 of the structure at a fixed address is nonzero and exits if so.
- `populate_sprite_coordinate_arrays`: Loops 10 times, reading byte offsets from a source table at address a fixed address and adding base coordinates from the structure in a1 to compute screen positions stored into a coordinate array at a fixed address with stride 80 bytes.
- `initialize_player_sprite_state`: Checks whether a global word at offset 690 of the structure at a fixed address is zero; if so, writes 21 to the CIA register at a fixed address, calls another routine, then populates coordinate fields in the array at a fixed address from values at offsets 6 and 8 of the structure.
- `process_level_intro_sequence`: Advances through a multi-stage level intro sequence by stepping through phase counters, reading sprite or tile data from chip memory at a fixed address to compute camera scroll offsets stored in the player structure, decrementing enemy timers across 30 entries, and resetting all entity structures when transitioning between stages.
- `update_game_frame_state`: A large routine that reads joystick data, updates BCD counters with carry propagation, iterates over projectile position structures, initializes sprite coordinate arrays by writing constants into a global table, compares and decrements those coordinates, and advances a multi-stage level intro sequence using chip memory tile data.
