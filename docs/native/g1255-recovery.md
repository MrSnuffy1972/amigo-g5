# Game 1255 (power drift (1989)(activision)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01255). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1814724 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 37 of 37 units identical (bytes and relocations), 74 raw-word lines |
| Functions named and described | pass, 119 of 119 named (0 author symbols), 119 of 119 described (24 by rule, 60 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1465 of 1465 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3368 of 3368 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4526 |
| code | 16274 |
| data | 1274752 |
| padding | 4 |
| unused | 519168 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Power Drift (1989)(Activision)(Disk 1 of 2).adf:bootblock | 1 | 44 | 2 |
| logged disk load from Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load | 1 | 746 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 46 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1782 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 92 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 114 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 78 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 934 non-empty blocks: matched against track-loaded segments
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1566 non-empty blocks: matched against track-loaded segments
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 26 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1135 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: 13 track-loaded blocks found in recovered runtime segments and classified through them
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 33-97 (bytes 16896-50176) outside the filesystem hold data, not code (opcode density 0.048, entropy 5.90)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 99-109 (bytes 50688-56320) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.61)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.08)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 133-524 (bytes 68096-268800) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.01)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 528-538 (bytes 270336-275968) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.67)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 550-560 (bytes 281600-287232) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.65)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 572-582 (bytes 292864-298496) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.08)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 594-604 (bytes 304128-309760) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.15)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 616-626 (bytes 315392-321024) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.50)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 638-648 (bytes 326656-332288) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.67)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 660-670 (bytes 337920-343552) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.91)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 682-692 (bytes 349184-354816) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.77)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 704-714 (bytes 360448-366080) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.88)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 726-736 (bytes 371712-377344) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.11)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 748-758 (bytes 382976-388608) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.93)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 770-780 (bytes 394240-399872) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.68)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 792-802 (bytes 405504-411136) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.99)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 814-824 (bytes 416768-422400) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.54)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 836-846 (bytes 428032-433664) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.61)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 858-868 (bytes 439296-444928) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.66)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 880-890 (bytes 450560-456192) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.79)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 902-912 (bytes 461824-467456) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.81)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 924-934 (bytes 473088-478720) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.30)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 946-956 (bytes 484352-489984) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.55)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 968-978 (bytes 495616-501248) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.66)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 990-1000 (bytes 506880-512512) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.08)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1012-1022 (bytes 518144-523776) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.70)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1034-1044 (bytes 529408-535040) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.70)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1056-1066 (bytes 540672-546304) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.21)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1078-1088 (bytes 551936-557568) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.29)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1122-1132 (bytes 574464-580096) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.99)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1144-1154 (bytes 585728-591360) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.83)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1210-1220 (bytes 619520-625152) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.08)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1232-1242 (bytes 630784-636416) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.73)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1254-1264 (bytes 642048-647680) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.07)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1298-1308 (bytes 664576-670208) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.00)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1320-1330 (bytes 675840-681472) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.30)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1342-1352 (bytes 687104-692736) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.10)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1364-1374 (bytes 698368-704000) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.80)
- power drift (1989)(activision)(disk 1 of 2)/Power Drift (1989)(Activision)(Disk 1 of 2).adf: blocks 1386-1391 (bytes 709632-712704) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.22)
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: blocks 11-328 (bytes 5632-168448) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.78)
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: blocks 333-531 (bytes 170496-272384) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.30)
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: blocks 533-561 (bytes 272896-287744) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.70)
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: blocks 715-865 (bytes 366080-443392) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.14)
- power drift (1989)(activision)(disk 2 of 2)/Power Drift (1989)(Activision)(Disk 2 of 2).adf: blocks 880-1748 (bytes 450560-895488) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.81)
- RAMSCAN: 18 confirmed routine segment(s) from the run-end RAM image, 4132 bytes, added as run-time units
- 4 packed track region(s), 22528 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_dma_channels` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and multiple hardware registers including ADKCON, DMACON, and INTREQ. Kind: disk track sync check. Pass path: The routine sets up DMA for disk reading with specific ADKCON and DSKSYNC values, likely checking for a valid track sync pattern. If the check passes (i.e., the expected sync pattern is detected), the code continues execution normally; if n.
- `setup_disk_dma` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and DMA control register to enable channels. Kind: disk track check. Pass path: The routine sets up DMA for disk loading and checks if d0_0D68 >= 0. If so, it configures CIAB_PRB and DSKLEN registers to initiate a disk read operation, likely checking for a specific track or sector pattern on the disk to verify authenti.
- `setup_disk_transfer` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Sets up disk transfer parameters by writing specific values to hardware registers, initializes a global variable, performs conditional operations based on interrupt flags, and enters an infinite loop. Kind: disk track sync check. Pass path: The routine sets up disk transfer parameters (ADKCON, DSKPTH, DSKSYNC) and waits for a specific condition on CIAA_PRA (bit 5, indicating drive status), then enters an infinite loop. A successful check would proceed past the initial setup an.
- `initialize_dma_transfer` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Sets up DMA transfer parameters by writing specific values to hardware registers, initializes a global variable, and performs a loop of data processing operations involving bit manipulation and memory writes. Kind: disk track check. Pass path: the routine completes without triggering an error condition, and the data is loaded successfully into memory at an address.
- `toggle_ciab_bit` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk track check. Pass path: bra.b an address.
- `toggle_ciab_bits_1` (Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load +an address to an address (4608 bytes)): Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk track check. Pass path: bra.b an address.

## Functions


### Power Drift (1989)(Activision)(Disk 1 of 2).adf:bootblock

- `initialize_system`: Sets up the stack pointer, initializes memory areas with control words, copies data from one location to another, and configures various hardware registers including interrupt enable, display, and DMA settings.
- `initialize_stack_and_interrupts`: Sets up the stack pointer to a specific location, initializes a memory area with a control word, and then performs a loop that copies data from one location to another while decrementing a counter.

### logged disk load from Power Drift (1989)(Activision)(Disk 1 of 2).adf boot-block load

- `initialize_game_data`: Initializes global variables and DMA parameters, sets up hardware registers including interrupt and DMA control, and performs a series of memory operations to prepare game data structures before execution begins.
- `check_multiple_conditions`: Tests multiple global variables for non-zero values and branches if any are true, otherwise it loads zero into a register and returns, or loads -1 into the register and returns.
- `update_global_variable`: Stores a byte value from a register into a global variable, then calls another routine and branches based on the result of that call before returning.
- `update_dma_parameters`: Updates a table of values by adding each value to itself, copies data from one memory location to another using byte count, and returns after processing all bytes.
- `tiny_move_rte`: Small routine of 2 instructions that copies d0 to d0, then returns from the exception.
- `clear_interrupt_flags_2`: Clears bit 4 of a custom hardware register, tests bit 5 of the same register and branches if set, then tests bit 6 and branches if set, finally returns from the routine.
- `wait_for_interrupt_flag`: Writes a specific value to an interrupt request register, then polls an interrupt request register until a particular bit is set, clears the same interrupt request register, and returns.
- `clear_and_set_potgo`: Clears a global variable and sets a hardware register to a specific value.
- `read_keyboard_and_modify`: Reads from a hardware register, clears that register, writes a specific value to another hardware register, inverts the read value, stores it in a global variable, and modifies a memory location based on bits of the inverted value.
- `process_joystick_and_buttons`: Processes joystick data from multiple sources, combines various bit states to form a result, stores that result in a global variable, and sets or clears specific bits in other global variables based on input conditions.
- `initialize_graphics_registers`: Initializes several graphics hardware registers with specific values, clears memory locations, sets up color registers, configures display parameters, and enables DMA and interrupt channels.
- `toggle_copper_list_and_trap`: Triggers a trap instruction, modifies a global variable by toggling a specific bit, updates a hardware register with different values based on the bit state, and sets another global variable to a specific value.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (st.b) and then falls through into the code that follows, with no return of its own.
- `copy_memory_and_check_dma`: Checks a global variable for zero and branches if not, otherwise copies data from one memory area to another, saves a register value on the stack, reads a hardware register, checks a bit in that register, and sets up DMA control registers.
- `halt_cpu_execution`: Sets a global variable to one, tests that same variable for non-zero value and branches if true, clears a memory location, and sets a hardware register to a specific value before entering an infinite loop.
- `process_color_data`: Processes 16 pairs of bytes from a source pointer through multiplication, bit shifting, and masking operations, storing results in a local array before calling another routine.
- `halt_with_interrupts`: Traps to the operating system, sets the processor status register to enable interrupts, tests a global variable and branches if zero, then stops execution with a specific value and branches back to an earlier address.
- `handle_joystick_input`: Sets the processor status register to enable interrupts, clears a global variable, writes specific values to the interrupt request register, and returns with a reset vector.
- `initialize_hardware_timers`: Clears two global variables, sets multiple hardware registers to specific values, writes function addresses to interrupt vector table entries, configures custom interrupt enable register with a specific value, and returns.
- `check_global_flag`: Reads a byte from a memory location and branches if the value is non-zero, otherwise it returns immediately.
- `clear_interrupt_flags`: Checks specific bits in the CIAB interrupt control register and clears global variables when those bits are set, then sets a memory flag in the interrupt request register.
- `read_keyboard_and_modify_2`: Clears a hardware register, reads from another register, checks specific bits and branches if they're clear, calls another routine, then modifies global variables based on bit states before returning with an interrupt.
- `retry_on_error`: Repeatedly calls another routine until it returns a non-negative value, then jumps to a function pointer stored in a register.
- `copy_block_data`: Copies several longwords and bytes from a source pointer to global variables, including a calculated value derived from a byte in the source block.
- `verify_data_block_integrity`: Checks if a data pointer is null; if so, it initializes a global variable and calls helper routines.
- `process_dma_data`: Processes DMA data by copying structured information from a source table to a destination buffer, updating pointers and performing calculations based on table entries.
- `configure_dma_channels`: Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and multiple hardware registers including ADKCON, DMACON, and INTREQ.
- `setup_disk_dma`: Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and DMA control register to enable channels.
- `copy_dma_data`: Compares a word value with memory location 3420, branches if equal, saves registers to stack, calls another routine, restores registers from stack, and performs data copying operations in a loop.
- `setup_disk_transfer`: Sets up disk transfer parameters by writing specific values to hardware registers, initializes a global variable, performs conditional operations based on interrupt flags, and enters an infinite loop.
- `initialize_dma_transfer`: Sets up DMA transfer parameters by writing specific values to hardware registers, initializes a global variable, and performs a loop of data processing operations involving bit manipulation and memory writes.
- `process_cia_port_data`: Reads a word from memory location pointed by a1, checks if it's positive and performs bitwise operations on the CIAA_PRA register, then calls another routine based on conditions, and returns with different values depending on execution path.
- `check_joystick_fire_2`: Tests bit 4 of CIAA_PRA to determine if a joystick fire button is pressed, then calls two routines with different parameter sequences based on that test result.
- `check_joystick_fire`: Tests bit 2 of the CIAA_PRA register and branches to a specific address if the bit is clear, otherwise it returns.
- `toggle_ciab_bit`: Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine.
- `check_mouse_button`: Tests bit 2 of the CIAA_PRA register and branches to a specific address if the bit is clear, otherwise it returns.
- `toggle_ciab_bits_1`: Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine.
- `compare_and_store_byte`: Compares a byte value with memory location a fixed address, branches if equal, stores the byte to that memory location, then performs unconditional branches to specific addresses.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_fill_pointer_table`: If a global flag equals 319, it calls two indirect function pointers from a structure in a6, sets custom chip registers for interrupts, DMA, and display mode to specific values, writes several globals, then unconditionally stores the 16-bit value 20083 (an NOP instruction) at address 256.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_chipset_memory_and_set_colors`: Calls a library function to allocate chip memory of size a fixed address with the address in a1 as a hint.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reinitialize_display_and_load_planes`: Disables all custom chip DMA and interrupts, sets display control to 320-pixel-wide mode with no bitplane data fetches enabled, then calls two function-pointer entries from a structure in a6 to obtain values used as display parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_chip_memory_and_configure`: Swaps d0, zeroes d1, and calls a library function at offset -198 from a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_display_list`: Rebuilds a display list by writing chip control registers, then loops over sprite entries reading from a lookup table and calling a helper routine to append each entry, advancing through the list in chunks of twenty bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_chip_memory_and_configure`: Swaps d0, zeroes d1, and calls a library function at offset -198 from a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_display_list`: Rebuilds a display list by writing chip control registers, then loops over sprite entries reading from a lookup table and calling a helper routine to append each entry, advancing through the list in chunks of twenty bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_set_supervisor`: Calls a library routine via offset -150 from a6, raises the processor to supervisor mode, then loads the custom chip base into a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_animation_frame`: Loops indefinitely, reading a global flag and skipping processing when it equals negative 32768.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_lea_moveq`: Short code fragment that copies 511 to the memory at an offset from a5, then copies 512 to the memory at an offset from a5, then clears the memory at an offset from a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 26624 to a fixed memory address, then loads 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_sprite_action_single_frame`: Tests a signed byte in D6 and if negative calls another routine with an address computed from a table entry at offset 8 of the structure pointed to by A0, indexed by bits 4-7 of D1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_moveq`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 26624 to a fixed memory address, then loads 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_sprite_action_minimal_check`: Calls another routine unconditionally, then doubles a signed byte in D6 and calls that same routine again if the doubled value overflows signed 8-bit range.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_moveq_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a1, then copies 20083 to the memory at a1, then loads the address of a fixed memory address into a0, then loads 61 into d0, then copies a1 to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_bra`: Short code fragment that adds 1 to a6, then jumps to another point in the code.
- `initialize_hardware_and_set_bit`: If a comparison matches, zeroes eight longs at offset 8, enables interrupts, waits for vertical blank, configures DMA, sets up CIAA and CIAB registers, initializes graphics and timers via helper calls, then enters an infinite loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_moveq_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads 61 into d0, then copies a1 to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_track_segment_commands`: Iterates over a sequence of track segment command entries pointed to by a5, decoding each entry's type byte and operand fields.
- `clear_global_variables`: Clears several bytes and words at various offsets in a global memory area, stores the value 255 at offset 38 of that area, calls two other routines, and then stores the value 1000 at offset 41326.
- `update_audio_dma`: Configures audio DMA channels and updates global variables controlling audio playback state, then performs a series of subroutine calls with specific data values before returning.
- `update_physics_and_velocity`: Updates a global value by applying scaling, clamping, and arithmetic based on several input flags and a table lookup, then stores the resulting word into a global variable and returns.
- `calculate_physics_and_update_state`: Performs complex arithmetic involving multiplication and division to update several global variables, including a value at offset 124 of a global structure.
- `update_speed_values`: Copies a word value from a register to a memory location, performs arithmetic operations on the register including multiplication, negation, and addition, then stores the result in another global variable while checking conditions.
- `calculate_movement_values`: Performs complex arithmetic calculations involving multiplication, division, bit shifting, and conditional operations on values from a table, updates several memory locations with computed results, and stores final calculated values into specific global variables.
- `initialize_routine`: Initializes a data structure by copying values from a table, updating counters and flags based on conditions, and setting specific byte values.
- `update_racing_data`: Processes racing vehicle positions and velocities, calculates adjustments based on proximity checks, and updates movement parameters for multiple vehicles in a racing simulation.
- `frag_andi_move_add_rts`: Short code fragment that masks d2 with 254, then copies d2 to d0, then adds d2 to d0 (2 times in a row), then copies an indexed entry from a0 to d0, then returns.
- `update_collision_buffers`: Updates collision data buffers by copying specific byte values from a source structure, clearing certain entries, and managing counters based on comparison results.
- `process_collision_data_3`: Processes collision-related data from a source buffer, copying specific bytes to a destination and updating counters based on comparison results.
- `validate_game_state`: Validates game state parameters against specific ranges and performs indirect jumps based on calculated table indices when conditions are met.
- `update_global_flags`: Updates global flags by incrementing a counter when specific conditions are met, then returns the modified value with high bits set.
- `update_speed_values_2`: Calculates and stores speed-related values by performing arithmetic operations on word-sized data and writing results to memory locations.
- `perform_collision_check`: Executes collision detection logic by comparing values from multiple memory locations against thresholds and setting global flags when matches occur.
- `validate_vehicle_data`: Processes vehicle position and speed data from a table, performing comparisons against thresholds and updating global variables based on conditions.
- `check_and_increment_bytes_2`: Calls another routine four times, checking the result in d0 each time, then increments bytes at a memory location pointed to by a pointer register.
- `check_and_increment_bytes`: Calls another routine four times, checking the result and a value in d0 each time, then increments bytes at a memory location pointed to by a0 and clears a byte if the value reaches ten, provided a0 is not below a specific limit.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (divu.w, swap) and then falls through into the code that follows, with no return of its own.
- `update_byte_with_limit`: Subtracts d1 from d0, adds a byte from the memory pointed to by a0, and if the result is greater than 10, subtracts 10 before storing the byte back at the address pointed to by a0 minus 1.
- `process_data_and_call_subroutines`: Compares a value from a table against a constant, updates several global pointers, calls another routine, performs division and swap operations on d2, and calls another routine three times with different parameters.
- `update_racing_graphics`: Processes racing-related graphics data by reading tile dimensions, calculating row pointers, and performing byte-wise transformations on tile data.
- `process_numeric_conversion`: Converts numeric values through division and bit manipulation operations, then copies data from a table to a destination using calculated offsets.
- `copy_texture_data`: Copies texture data from a source table to multiple memory locations with specific offset calculations, processing 13 iterations of 4-byte chunks.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_movea_moveq_move_addq_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to a2, then loads 33 into d2, then copies the memory at a1 (advancing a1) to the memory at a2, then copies the memory at a1 (advancing a1) to the memory at an offset from a2, then adds 4 to a2, then loops back while counting down d2, then loops back while counting down d1, then returns.
- `update_global_state`: Compares values from two memory locations and a global variable, calling other routines if certain conditions are met, and updates a global variable with a value from a memory location.
- `frag_divu_move_swap_bsr`: Short code fragment that divides d0 by 10 (unsigned), then copies d0 to d1, then swaps the halves of d0, then calls another routine, then copies d1 to d0.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_tile_data_5`: Reads tile dimensions from a table, calculates pointer offsets, and processes tile data through multiple routine calls based on conditional checks.
- `frag_move_add_beq_lea_2`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then adds a5 to d1, then copies the memory at a3 (advancing a3) to d0, then adds a4 to d0, then copies the memory at a3 (advancing a3) to d2, then branches if the last result was zero, then loads the address of an indexed entry from a6 into a0.
- `frag_cmp_bne_bsr_bra_rts`: Short code fragment that compares d6 with the memory at a0 (advancing a0), then branches if the last result was not zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_move_add_beq_lea_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then adds a5 to d1, then copies the memory at a3 (advancing a3) to d0, then adds a4 to d0, then copies the memory at a3 (advancing a3) to d2, then branches if the last result was zero, then loads the address of an indexed entry from a6 into a0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_screen_coordinates_from_grid`: If d3 is not negative (below -180), adds 360 to it for wrapping, then adjusts d4 using a value from offset 4 of the structure in a0 multiplied by d5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds d0 to a1, then copies the memory at a0 (advancing a0) to an indexed entry from a1, then copies a0 to the memory at a1, then returns.
- `reinitialize_display_and_load_planes_2`: Tests a condition on d0 and branches away if not met, then shifts d0 right by 2 bits and branches again.
- `update_sprite_pointers`: Updates sprite pointer addresses for four different sprite entries by calling a shared routine with varying parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_bne_move_rts`: Short code fragment that adds 1 to the memory at a0, then branches if the last result was not zero, then copies 156 to the memory at a0, then adds 1 to the memory just below a0 (moving a0 down), then branches if the last result was not zero, then copies 196 to the memory at a0, then adds 1 to the memory just below a0 (moving a0 down), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_word`: Reads a signed byte from memory address in a0, clears bit 7 and sets bit 15 if the byte was negative, then multiplies the next byte by 160 and adds it to the processed byte before storing the result at offset 34068 of a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_move_addq_dbra_rts_3`: Short code fragment that loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_adda_rts`: Short code fragment that copies d2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then adds d0 to a1, then loops back while counting down d3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `transform_bytes_via_lookup_table`: Reads a block size (up to 80) and a repeat count (up to 139) from the buffer in a0, then for each repetition swaps bytes between four interleaved streams within the block using a 256-entry lookup table at offset 26357 from the program counter, with the swap direction and pairing determined by whether the block size is odd or even.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then copies a3 to a fixed memory address, then copies a1 to a fixed memory address (2 times in a row), then sets a fixed memory address to all ones, then copies d0 to a fixed memory address, then returns.
- `apply_bitrotated_masks_to_chip_memory`: For each of d4 rows, reads a 16-bit mask word from the source table in a0, right-shifts it by the bit offset in d1 (or left-rotates via a 32-bit path when the offset is eight or more), inverts it, and ANDs the result into four consecutive 16-bit words at the destination pointed to by a1.
- `apply_byte_mask_to_chip_memory`: Loops d4 times, reading four bytes per iteration from the source in a0 and applying them as bit-rotated masks to 32-bit words at the destination in a1.
- `apply_word_mask_to_chip_memory`: Loops d4 times, reading four 16-bit words per iteration from the source in a0 and applying them as bit-rotated masks to 32-bit destination words at a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_rts`: Short code fragment that copies 4 to a fixed memory address, then copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_channels`: Sets the DMA control register to 15, configures four audio channels with lengths, volumes, and periods using values from a global pointer, and clears several global word and longword variables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_ori_move_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then merges 128 into the memory at a0 (advancing a0), then copies 119 to the memory at a0, then copies a location in the code to d0, then branches if the last result was not zero, then returns.
- `write_and_test_byte`: Writes the value 206 to a global variable and returns if the value is not 206; otherwise it returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a5 (advancing a5) to the memory at a2, then copies the memory at a5 (advancing a5) to the memory at an offset from a2 (3 times in a row), then adds 160 to a2, then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_bounding_box_coordinates`: Reads coordinate pairs from global variables, multiplies them by fixed-point constants (336, 2496, 1687) with shifts to compute scaled positions, and stores the resulting min/max X and Y values into consecutive chip RAM locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_fragment_allocation_map`: Clears 160 longwords in a table, then iterates over entries pointed to by a4, incrementing allocation counters for non-negative indices.
- `frag_addq_bra_2`: Short code fragment that adds 8 to a4, then jumps to another point in the code.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
