# Game 6372 (operation firestorm (1993)(p. ruston - f1 licenceware)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06372). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911504 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (21 by rule, 45 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 316 of 316 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 14848 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2841 of 2841 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 19416 |
| data | 825016 |
| unused | 67072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf:bootblock | 1 | 99 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2742 | 63 |
| Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf bytes 206336-221184 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: custom-format (non-DOS) disk, 1627 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 316 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: bytes 206336-221184 look like code no run loaded: recovered position-independently (load address unknown)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: 1 logged loads cover 14848 bytes of the image
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: 18 track-loaded blocks found in recovered runtime segments and classified through them
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 2-340 (bytes 1024-174592) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.16)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 342-360 (bytes 175104-184832) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.79)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 366-383 (bytes 187392-196608) outside the filesystem hold data, not code (opcode density 0.009, entropy 3.91)
- operation firestorm (1993)(p. ruston - f1 licenceware)/Operation Firestorm (1993)(P. Ruston - F1 Licenceware).adf: blocks 401-401 (bytes 205312-205824) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.91)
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
- 1 never-loaded region(s), 14848 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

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

- `run_main_game_loop`: Polls the CIAA serial port for joystick or mouse input, dispatching key codes to toggle pause state, mute audio by zeroing channel 3 volume, and set flags in a global structure at offsets 726 and 739.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `copy_tile_block_pair`: Uses d2 as an index into a lookup table at a fixed address to offset a source pointer starting at a fixed address, then computes a destination address from d0 and d1 (scaled by 320) added to the existing a6 base.
- `run_countdown_sequence_state_machine`: Implements a state machine controlled by a word at offset 2 of a structure in a2, with four states selected by that value.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 65535 to d7, then pauses for one no-operation step, then loops back while counting down d7, then returns.
- `update_counters_and_toggle_flag`: Increments three word fields at offsets 54, 58, and 62 of a global structure by 273 each if they are below thresholds 3822 and 1638 respectively, copies them to offsets 86, 90, and 94, then toggles bit 0 of a word at an absolute address; based on the toggle result it writes either one set of three values or another (1103/8/8 versus 4095/1911/1911) to offsets 70, 74, and 78.
- `frag_move_bsr_movem_rte`: Short code fragment that copies 4095 to the memory at an offset from a0, then copies 1911 to the memory at an offset from a0 (2 times in a row), then copies 32 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `copy_chip_memory_blocks`: Reads a descriptor from a table at offset 7296 of a base address, then copies longwords from chip RAM (at a fixed address or a fixed address depending on a mode flag) to a destination pointer in two separate loops, using a word value multiplied by 512 as the source offset.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `advance_sprite_frame_counter`: Decrements a word counter at a global address and reloads it with 6 when it goes negative.
- `copy_sprite_rows_from_source`: Copies six rows of 40 bytes each from a source address computed via a byte-indexed lookup into a destination address calculated from two word fields at offsets 4 and 6 of the structure in a1, advancing both pointers by 40 bytes per iteration; then increments the two word counters at offsets 2 and 4 of that structure.
- `compute_object_screen_position`: Computes screen coordinates using multiplication by constants 936 and 40, stores them at offsets 80 and 84 of the structure in a0, sets offset 88 to 2531, and loops four times adding 8192 to the coordinate.
- `frag_movem_move_bsr_rte_2`: Short code fragment that saves registers on the stack, then copies 16 to a fixed memory address, then calls another routine (3 times in a row), then restores saved registers from the stack, then returns from the exception.
- `update_scrolling_background_layers`: Toggles a double-buffer flag, advances a layer index modulo 32, then blits 90 horizontal strips of one background layer using copper-style DMA waits between each strip.
- `clamp_sprite_vertical_position`: Reads a 16-bit value at offset 44 from a0 indexed by d1, multiplies it by d0, shifts left by one, adds 152, then branches to skip or clear a word at a2 depending on whether the result is negative or exceeds 304.
- `compute_sprite_screen_coordinates`: Multiplies a value in d2 by 40, adds a scaled offset derived from d3 shifted right by 4 and left by 1, stores the result through a1, then writes it along with a base address from d7 into fields at offsets 84, 76, and 80 of the structure in a6.
- `frag_movea_lea_subq_bmi_rts`: Short code fragment that copies an address to a0, then loads the address of the memory at an offset from a0 into a1, then copies an address to a2, then loads the address of the memory at an offset from a1 into a3, then copies 20736 to a4, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `check_sprite_type_byte`: Stores 4 into a word at offset 504 of the structure in a0, reads a word from offset 506, and uses it as an index to load a byte from the table pointed to by a1.
- `copy_dual_plane_sprite_data`: Copies six rows of 40 bytes each from a source address indexed through a byte lookup into two destinations simultaneously: one at a computed offset from a base pointer and another 20560 bytes below it, advancing both by 40 per row; then increments two word counters at offsets 500 and 498 of the structure in a0.
- `flash_background_color_loop`: Saves all registers, then enters a loop that repeatedly calls another routine while testing whether a global variable in d7 is negative.
- `poll_cia_port_and_wait`: Writes six successive byte values to the CIA partner data register to select which bits are readable, then tests bit 4 of the corresponding data at offset 3841; while that bit is set it calls another routine in a loop, and once clear it zeroes a word at an absolute address before returning.
- `frag_bsr_move_subq_rts`: Short code fragment that calls another routine, then copies 114 to the memory at a1, then calls another routine, then copies 115 to the memory at a1, then subtracts 1 from the memory at a2, then returns.
- `frag_bsr_move_addq_rts`: Short code fragment that calls another routine, then copies 112 to the memory at a1, then calls another routine, then copies 113 to the memory at a1, then adds 1 to the memory at a2, then returns.
- `wait_for_vertical_blank_range`: Enables interrupts by writing to the interrupt-enable register, then reads a longword at offset 4 of the structure in a0 twice, extracts bits 8 through 16 from each, subtracts them, and if the result is negative adds 312; it loops while that value is below 32, then writes a new value to the interrupt-enable register disabling interrupts before returning.
- `frag_bsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `scan_memory_for_sentinel_word`: Scans forward through memory pointed to by a3 looking for a word equal to 17545; if the byte counter in d2 reaches 11 it resets d2 to zero and restarts the scan from address 65536, otherwise it decrements a3 by 2 and increments d2 each iteration until the sentinel is found.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at an offset from a3 to d1, then copies the memory at an offset from a3 to d4, then masks d1 with d7, then masks d4 with d7, then adds d1 to d1, then merges d4 into d1, then returns.
- `interleave_two_longword_arrays`: Reads pairs of longwords from two source arrays offset 58 and 554 bytes from a3, masks each with a value in d7, shifts the first left by one bit, ORs them together, and stores the result into consecutive longwords at the address in a6; loops up to 128 times or until a counter at a6 reaches zero.
- `reset_chip_and_restore_ports`: Disables DMA by writing 32784 to DMACON at offset 150 of the custom chip base, sets CIA-B port B to 127 then 119, calls a display configuration routine that waits for vertical sync, then restores DMACON to 16 and writes a sequence of values (255, 247, 191, 223, 239, 127) to CIA-B port B before returning.
- `configure_display_and_wait_vsync`: Computes a display mode byte from a counter in d5 by dividing it by 11 and using the parity to select between two values, then waits until a global word value is reached via repeated calls.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `handle_blitter_interrupt_request`: An interrupt handler that saves all registers, then checks bit 5 of the custom chip INTREQR register at offset 31; if set, it stores 1 into a global variable and acknowledges the interrupt by writing 32 to INTREQ.
- `handle_cia_timer_interrupt`: Tests bit 3 of the CIAA interrupt control register; if set it sets bit 6 of the CIAA control register, then polls the vertical beam position register waiting for the high byte of the beam counter to change and for the low byte to exceed the previous value, after which it clears bit 6 of the control register and writes 8 to the interrupt-request register before returning from exception.
- `blit_sprite_frame_to_vram`: Reads sprite tile indices from a chip-RAM source table, computes the corresponding CopperLink bitmap address in chip RAM at offset a fixed address, and issues three sequential Blitter copy operations of 1 pixel-wide by 4096 lines each per tile, polling DMACONR bit 6 between each to wait for completion.
- `update_copper_display_list`: Computes display positions from global coordinates at a fixed address, builds copper move instructions for sprite channels in bitplane DMA windows at a fixed address or a fixed address (selected by a vertical position range check), writes the resulting COP1LC address to the coprocessor start register, and then updates sprite Y-position fields in a global table at a fixed address with boundary clamping logic.
- `copy_sprite_rows_and_trigger_blt`: Copies six rows of 1 byte each from a source table at a fixed address (indexed by a lookup byte) into three separate destination areas in a sprite buffer at a fixed address, using row strides of 152 and 40 bytes.
- `blit_map_and_init_level`: Reads map dimensions and source pointer from a global data structure, then performs three copper-synchronized blits per row across 16 rows of 20 columns to copy tile-map data into chip RAM at a fixed address.
- `update_audio_channel_state`: Reads a spawn counter at offset 2 of a global structure; if nonzero, clears it, indexes into a template table at chip RAM base plus 256 using the counter shifted left by 4, and compares a priority byte at offset 14 of the template against a stored priority at offset 13, updating both when the new value is higher or equal and no countdown or timer fields are active.
- `set_sprite_audio_position`: Stores 2 into the first word of the structure in a1, then checks a word at offset 14; if nonzero it computes an audio address by adding the value at offset 26 to a1 and stores it at offset 208 of the structure in a0, and calculates a length from offsets 28, 26, and 30 stored at offset 212.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a1, then copies an address to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `initialize_sprite_from_template`: When the spawn counter at offset 32 of the structure in a1 is nonzero, clears that counter and the timer at offset 24, then locates a template entry by adding the counter value to a table base at offset 256 of the structure.
- `update_sprite_position_state`: Decrements a countdown at offset 16 of the structure in a1, adds the velocity word at offset 6 to the position at offset 4, and stores half that position into offset 214 of the structure in a0.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `initialize_audio_command_table`: Saves all registers, calls a setup routine, then iterates three times building command handler entries in a table at a fixed address by reading offsets from that region and storing function pointers; finally clears four audio volume registers at a fixed address through a fixed address and initializes a global state byte.
- `initialize_audio_channels_mute`: Writes audio length value an address into AUD0LCH through AUD3LCH and length 32 into AUD0LEN through AUD3LEN, then stores the same pairs of values into a table in chip RAM starting at a PC-relative address.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_moveq_move_bset_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads 0 into d1, then copies a fixed memory address to d0, then sets bit d0 of d1, then copies d1 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `process_audio_channel_commands`: Iterates through audio channel command structures, updating frequency values at custom chip offsets for channels 2 and 3 based on command types.
- `dispatch_via_jump_table`: Performs an indirect jump through register a3 to dispatch control flow to another routine, with no further processing of its own.
- `frag_cmp_ble_move_bra`: Short code fragment that compares d4 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d4, then copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d6 to the memory at an offset from a6, then jumps to another point in the code.
- `process_audio_channel_commands_2`: Processes audio channel commands by storing a parameter word at offset 2 of the structure in a6, looking up a value from a global variable through a byte-indexed lookup table and writing it to offset 7, then branching to shared command-processing logic that updates fields at offsets 24, 26, and 50 of the channel structure in a2.
- `decrement_and_clamp_position`: Subtracts a byte from offset 3 of the structure in a0 from the word at offset 24, clamps the result to a maximum of 113 if it is non-negative, and stores the final value at offset 6 of the structure in a4.
- `frag_moveq_move_add_cmpi_bmi_bra`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a0 to d2, then adds d2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `dispatch_command_via_table`: Computes a difference between two bytes pointed to by a6, uses it as an index into a small lookup table to branch to one of several command handlers based on the byte value retrieved.
- `lookup_and_store_command_word`: Masks the byte at offset 3 with 15, doubles it, adds the low byte at offset 0, clamps to 72 if greater, then reads a word from a table indexed by that value and stores it at offset 6 of the structure in a4.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `accumulate_and_clamp_volume`: Adds the byte at offset 3 to the byte at offset 5 of the structure in a0, clamps the result to 64 if non-negative or resets it from d6 if negative, then stores the word at offset 4 into offset 8 of the structure in a4.
- `frag_move_beq`: Short code fragment that copies the memory at an offset from a0 to d2, then branches if the last result was zero, then copies d2 to the memory at an offset from a0.
- `update_position_with_direction`: Reads a target from offset 26 and a step from offset 28 of the structure in a0; if a flag at offset 50 is set it subtracts the step from offset 24, otherwise adds it, clamps to the target, stores d6 at offset 26, writes position to offset 6 of a4, and branches on whether d1 equals 16.
- `decrement_position_and_check_type`: Subtracts d3 from the word at offset 24 of the structure in a0, clamps it to d2 if the result is less than d2, stores d6 at offset 26, writes the position to offset 6 of a4, then branches based on whether d1 equals 16.
- `activate_audio_dma_from_table`: Writes a global word value to the DMACON register, then busy-waits in a loop of 80 iterations.
