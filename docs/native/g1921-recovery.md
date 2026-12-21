# Game 1921 (indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01921). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2707824 top-level bytes in 76 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 15 of 15 named (0 author symbols), 15 of 15 described (3 by rule, 6 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 237 of 237 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 51641 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 441 of 441 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1609970 |
| code | 1894 |
| data | 692853 |
| padding | 17571 |
| unused | 385536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf:bootblock | 1 | 63 | 2 |
| logged disk load from Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf boot-block load | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 83 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 121 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 161 | 4 |
| 23.LFL (raw code file, load address unknown) | 1 | 0 | 0 |
| 24.LFL (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: custom-format (non-DOS) disk, 1061 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 72 64 KB pages each with >= 29491 distinct PCs executed, 1172126 of its 1172366 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 18)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: the boot block reads 35328 bytes from disk offset 865792 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f1000 ignored: it logged 1172127 PCs the canonical run never executed (not a prefix of it)
- prefix run f2000 ignored: it logged 1172127 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 78 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 92 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf:Rooms/23.LFL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf:Rooms/24.LFL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: 1 logged loads cover 35328 bytes of the image
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 286-286 (bytes 146432-146944) outside the filesystem hold data, not code (opcode density 0.031, entropy 3.88)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 288-330 (bytes 147456-169472) outside the filesystem hold data, not code (opcode density 0.027, entropy 6.29)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 341-348 (bytes 174592-178688) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.92)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 352-358 (bytes 180224-183808) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 363-363 (bytes 185856-186368) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 374-374 (bytes 191488-192000) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.60)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 385-385 (bytes 197120-197632) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 396-402 (bytes 202752-206336) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 407-412 (bytes 208384-211456) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.73)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 418-424 (bytes 214016-217600) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.13)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 429-435 (bytes 219648-223232) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 440-445 (bytes 225280-228352) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.92)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 451-455 (bytes 230912-233472) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.82)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 462-467 (bytes 236544-239616) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 473-478 (bytes 242176-245248) outside the filesystem hold data, not code (opcode density 0.015, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 484-491 (bytes 247808-251904) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.20)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 495-502 (bytes 253440-257536) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 517-525 (bytes 264704-269312) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.17)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 561-564 (bytes 287232-289280) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.32)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 572-574 (bytes 292864-294400) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 583-586 (bytes 298496-300544) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.40)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 594-596 (bytes 304128-305664) outside the filesystem hold data, not code (opcode density 0.012, entropy 5.80)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 605-606 (bytes 309760-310784) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.80)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 616-616 (bytes 315392-315904) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 671-675 (bytes 343552-346112) outside the filesystem hold data, not code (opcode density 0.015, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 682-683 (bytes 349184-350208) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.50)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 693-698 (bytes 354816-357888) outside the filesystem hold data, not code (opcode density 0.012, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 726-734 (bytes 371712-376320) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 737-743 (bytes 377344-380928) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 759-760 (bytes 388608-389632) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.70)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 770-775 (bytes 394240-397312) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 847-852 (bytes 433664-436736) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 858-862 (bytes 439296-441856) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.16)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 869-871 (bytes 444928-446464) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.94)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 990-993 (bytes 506880-508928) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.74)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1056-1061 (bytes 540672-543744) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1067-1070 (bytes 546304-548352) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.99)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1078-1082 (bytes 551936-554496) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.68)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1089-1093 (bytes 557568-560128) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.89)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1100-1102 (bytes 563200-564736) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1111-1118 (bytes 568832-572928) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1122-1128 (bytes 574464-578048) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1144-1151 (bytes 585728-589824) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.96)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1155-1161 (bytes 591360-594944) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.85)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1166-1173 (bytes 596992-601088) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.91)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1188-1192 (bytes 608256-610816) outside the filesystem hold data, not code (opcode density 0.014, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1199-1201 (bytes 613888-615424) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.99)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1221-1223 (bytes 625152-626688) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.91)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1298-1301 (bytes 664576-666624) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.13)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1309-1312 (bytes 670208-672256) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.63)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1320-1322 (bytes 675840-677376) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.95)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1342-1344 (bytes 687104-688640) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1353-1357 (bytes 692736-695296) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1364-1367 (bytes 698368-700416) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.62)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1375-1380 (bytes 704000-707072) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.78)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1386-1391 (bytes 709632-712704) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.44)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1397-1401 (bytes 715264-717824) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.74)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1408-1410 (bytes 720896-722432) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.93)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1430-1432 (bytes 732160-733696) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.97)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1441-1443 (bytes 737792-739328) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.17)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1452-1453 (bytes 743424-744448) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.78)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1529-1531 (bytes 782848-784384) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.40)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1540-1542 (bytes 788480-790016) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.86)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1551-1552 (bytes 794112-795136) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.77)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1562-1564 (bytes 799744-801280) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.03)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1584-1592 (bytes 811008-815616) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1595-1602 (bytes 816640-820736) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1606-1608 (bytes 822272-823808) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.10)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1617-1617 (bytes 827904-828416) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1628-1629 (bytes 833536-834560) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.33)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1650-1653 (bytes 844800-846848) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.95)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1661-1663 (bytes 850432-851968) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1672-1672 (bytes 856064-856576) outside the filesystem hold data, not code (opcode density 0.020, entropy 6.55)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][h team-x][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf: blocks 1683-1684 (bytes 861696-862720) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 3 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 3 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 2 never-loaded region(s), 51641 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 53 packed track region(s), 314880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf:bootblock

- `set_display_window_registers`: Boot block that writes the display window, data fetch and bitplane modulo registers and the bitplane control registers, and touches the DMA control register and the vertical position register.
- `configure_two_structures_with_call`: Writes configuration words and long values into two structures at fixed offsets, with one library call at offset minus 456 between the two sets of writes.

### logged disk load from Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][h Team-X][t +1 FLT].adf boot-block load

- `frag_move_roxr_ori_rts`: Short code fragment that copies 133 to the condition codes, then rotates d0 right through the extend flag by 1, then merges 65 into the memory at a0, then returns.
- `frag_lsr_clr_move_bne_roxr_ori_roxl_rts`: Short code fragment that shifts d0 right by 1, then clears d2, then copies the memory just below a0 (moving a0 down) to d0, then branches if the last result was not zero, then copies 133 to the condition codes, then rotates d0 right through the extend flag by 1, then merges 201 into the memory at a0, then rotates d2 left through the extend flag by 1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_chip_and_open_library`: Fills a table of 87 entries with incrementing word values and fixed marker words, opens the graphics library via exec.OldOpenLibrary, then disables DMA and interrupts by writing to DMACON and INTENA. It saves and replaces a vector at offset 50 of the library structure, polls CIAA_PRA bit 6 in a loop until clear, restores all saved state, closes the library with exec.CloseLibrary, calls exec.Permit, and resets DMACON.
- `frag_movem_bsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then jumps to another point in the code.
- `advance_timer_and_trigger_at_thresholds`: Increments a global 16-bit counter by one, then compares it against a series of thresholds (71, 144, 354, 466, 703, 1040, 1296, 1552) using binary search; if the counter falls within certain ranges it subtracts 40 from four global word variables.
- `copy_text_expanding_carriage_returns`: Copies 86 bytes from a source buffer pointed to by a global pointer into a destination table at offset 7 of an output structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_io_request_and_call`: Clears a global, fills in the fields of an I/O request structure including a pointer to a fixed address, calls the exec library through the DoIO entry, and then calls code at a fixed address.
- `initialize_dma_transfer_2`: Sets up DMA transfer parameters including a control word, source address, and transfer length, then calls the OS library function to initiate the transfer.
- `initialize_dma_transfer`: Sets up DMA transfer parameters including a control word, source address, and transfer length, then calls the OS library function to initiate the transfer.
- `setup_and_swap_words`: Configures DMA parameters similar to the first routine but with different values, then performs a word-swapping operation on a memory block by iterating through 256 words and swapping their byte order.
