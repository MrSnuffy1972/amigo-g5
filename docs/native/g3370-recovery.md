# Game 3370 (diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03370). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (994496 top-level bytes in 329 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 70 of 70 units identical (bytes and relocations), 251 raw-word lines |
| Functions named and described | pass, 606 of 606 named (0 author symbols), 606 of 606 described (134 by rule, 315 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2763 of 2763 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 65992 bytes, 37 functions |
| Independent decoder cross-check (Ghidra against capstone) | 19501 of 19501 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 28128 |
| code | 38220 |
| data | 868907 |
| padding | 37225 |
| unused | 22016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| AD | 2 | 26 | 1 |
| Di | 2 | 267 | 8 |
| Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:CMX-DIAB3 | 2 | 267 | 8 |
| CMX-DIAB3+ | 2 | 267 | 8 |
| Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 564 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 169 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 94 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 125 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1426 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 42 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 65 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 192 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 493 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 116 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 518 | 19 |
| Di#unpacked | 2 | 5544 | 169 |
| Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:CMX-DIAB3#unpacked | 1 | 617 | 15 |
| Di#unpacked | 2 | 5544 | 169 |
| CMX-DIAB3+#unpacked | 1 | 169 | 5 |
| PL#unpacked (raw code file, load address unknown) | 1 | 1850 | 31 |
| SC#unpacked (raw code file, load address unknown) | 1 | 423 | 6 |
| ANB#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| intro#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| AN5#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:COD/PL: PowerPacker Data (xfd)-packed, unpacked with ancient (4312 -> 18180 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:COD/SC: PowerPacker Data (xfd)-packed, unpacked with ancient (9244 -> 35152 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ARR/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (9868 -> 20944 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ARR/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (19440 -> 38964 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:FNT/Intro: PowerPacker Data (xfd)-packed, unpacked with ancient (3832 -> 7592 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:FNT/Gene: PowerPacker Data (xfd)-packed, unpacked with ancient (968 -> 2784 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:FIN/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (14168 -> 22244 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:FIN/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (8644 -> 20384 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/02: PowerPacker Data (xfd)-packed, unpacked with ancient (2472 -> 4812 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/03: PowerPacker Data (xfd)-packed, unpacked with ancient (128 -> 136 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/04: PowerPacker Data (xfd)-packed, unpacked with ancient (2136 -> 4804 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/05: PowerPacker Data (xfd)-packed, unpacked with ancient (4992 -> 5488 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/06: PowerPacker Data (xfd)-packed, unpacked with ancient (7496 -> 13404 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/10: PowerPacker Data (xfd)-packed, unpacked with ancient (2416 -> 8348 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/11: PowerPacker Data (xfd)-packed, unpacked with ancient (4620 -> 7330 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/12: PowerPacker Data (xfd)-packed, unpacked with ancient (3624 -> 6012 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/13: PowerPacker Data (xfd)-packed, unpacked with ancient (3028 -> 8882 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/14: PowerPacker Data (xfd)-packed, unpacked with ancient (4976 -> 11542 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/0A: PowerPacker Data (xfd)-packed, unpacked with ancient (868 -> 2238 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/0B: PowerPacker Data (xfd)-packed, unpacked with ancient (2212 -> 7684 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/0C: PowerPacker Data (xfd)-packed, unpacked with ancient (3900 -> 6926 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/0F: PowerPacker Data (xfd)-packed, unpacked with ancient (11264 -> 18552 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:FUG/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (20660 -> 52736 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:POL/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (13844 -> 27488 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:DIA/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (13764 -> 23660 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (11332 -> 36020 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (10696 -> 20280 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (4132 -> 8704 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani4: PowerPacker Data (xfd)-packed, unpacked with ancient (10632 -> 43732 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (7880 -> 17320 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:SPA/ani6: PowerPacker Data (xfd)-packed, unpacked with ancient (4928 -> 20096 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:GNL/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (8848 -> 17488 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:GNL/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (8812 -> 19812 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:GNL/ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (7828 -> 27784 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:GNL/ani4: PowerPacker Data (xfd)-packed, unpacked with ancient (11932 -> 24496 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:GNL/ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (10804 -> 36144 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/eva's_death: PowerPacker Data (xfd)-packed, unpacked with ancient (680 -> 6204 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/kill_Larque: PowerPacker Data (xfd)-packed, unpacked with ancient (676 -> 4156 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/tampinamento: PowerPacker Data (xfd)-packed, unpacked with ancient (1440 -> 11324 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/ginko_nasa: PowerPacker Data (xfd)-packed, unpacked with ancient (752 -> 6204 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/see_you_soon: PowerPacker Data (xfd)-packed, unpacked with ancient (2304 -> 15420 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/kiss: PowerPacker Data (xfd)-packed, unpacked with ancient (296 -> 3132 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st1: PowerPacker Data (xfd)-packed, unpacked with ancient (952 -> 8252 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st2: PowerPacker Data (xfd)-packed, unpacked with ancient (1532 -> 12348 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st3: PowerPacker Data (xfd)-packed, unpacked with ancient (600 -> 5180 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st4: PowerPacker Data (xfd)-packed, unpacked with ancient (1108 -> 8252 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st5: PowerPacker Data (xfd)-packed, unpacked with ancient (1932 -> 11324 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/st6: PowerPacker Data (xfd)-packed, unpacked with ancient (936 -> 5180 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MUS/diab_spia: PowerPacker Data (xfd)-packed, unpacked with ancient (1584 -> 11324 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PEL/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (16336 -> 39764 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PEL/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (15284 -> 38056 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/GameOver: PowerPacker Data (xfd)-packed, unpacked with ancient (292 -> 484 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/ANA: PowerPacker Data (xfd)-packed, unpacked with ancient (736 -> 1500 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/ANB: PowerPacker Data (xfd)-packed, unpacked with ancient (1316 -> 3904 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/logo: PowerPacker Data (xfd)-packed, unpacked with ancient (20 -> 4 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/ANC: PowerPacker Data (xfd)-packed, unpacked with ancient (684 -> 1460 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AND: PowerPacker Data (xfd)-packed, unpacked with ancient (684 -> 1448 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/ANE: PowerPacker Data (xfd)-packed, unpacked with ancient (996 -> 2452 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/intro: PowerPacker Data (xfd)-packed, unpacked with ancient (3608 -> 8380 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN0: PowerPacker Data (xfd)-packed, unpacked with ancient (856 -> 1628 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN1: PowerPacker Data (xfd)-packed, unpacked with ancient (1452 -> 3200 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN2: PowerPacker Data (xfd)-packed, unpacked with ancient (2404 -> 6080 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN3: PowerPacker Data (xfd)-packed, unpacked with ancient (3028 -> 8588 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN4: PowerPacker Data (xfd)-packed, unpacked with ancient (148 -> 200 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN5: PowerPacker Data (xfd)-packed, unpacked with ancient (280 -> 376 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN6: PowerPacker Data (xfd)-packed, unpacked with ancient (504 -> 908 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN7: PowerPacker Data (xfd)-packed, unpacked with ancient (164 -> 240 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN8: PowerPacker Data (xfd)-packed, unpacked with ancient (892 -> 2004 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN9: PowerPacker Data (xfd)-packed, unpacked with ancient (596 -> 1152 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:DEA/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (5500 -> 11148 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:DEA/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (8064 -> 16176 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:UCC/Ucc0: PowerPacker Data (xfd)-packed, unpacked with ancient (16116 -> 30496 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/00: PowerPacker Data (xfd)-packed, unpacked with ancient (440 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/01: PowerPacker Data (xfd)-packed, unpacked with ancient (348 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/02: PowerPacker Data (xfd)-packed, unpacked with ancient (444 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/03: PowerPacker Data (xfd)-packed, unpacked with ancient (516 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/04: PowerPacker Data (xfd)-packed, unpacked with ancient (488 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/05: PowerPacker Data (xfd)-packed, unpacked with ancient (416 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/06: PowerPacker Data (xfd)-packed, unpacked with ancient (452 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/07: PowerPacker Data (xfd)-packed, unpacked with ancient (576 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/08: PowerPacker Data (xfd)-packed, unpacked with ancient (404 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/09: PowerPacker Data (xfd)-packed, unpacked with ancient (540 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/10: PowerPacker Data (xfd)-packed, unpacked with ancient (592 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/11: PowerPacker Data (xfd)-packed, unpacked with ancient (596 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/12: PowerPacker Data (xfd)-packed, unpacked with ancient (512 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/13: PowerPacker Data (xfd)-packed, unpacked with ancient (536 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0a: PowerPacker Data (xfd)-packed, unpacked with ancient (408 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/14: PowerPacker Data (xfd)-packed, unpacked with ancient (380 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0b: PowerPacker Data (xfd)-packed, unpacked with ancient (388 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/15: PowerPacker Data (xfd)-packed, unpacked with ancient (552 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0c: PowerPacker Data (xfd)-packed, unpacked with ancient (560 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/16: PowerPacker Data (xfd)-packed, unpacked with ancient (440 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0d: PowerPacker Data (xfd)-packed, unpacked with ancient (496 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/17: PowerPacker Data (xfd)-packed, unpacked with ancient (460 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0e: PowerPacker Data (xfd)-packed, unpacked with ancient (480 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/18: PowerPacker Data (xfd)-packed, unpacked with ancient (456 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/0f: PowerPacker Data (xfd)-packed, unpacked with ancient (596 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/19: PowerPacker Data (xfd)-packed, unpacked with ancient (528 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/20: PowerPacker Data (xfd)-packed, unpacked with ancient (376 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1a: PowerPacker Data (xfd)-packed, unpacked with ancient (516 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1b: PowerPacker Data (xfd)-packed, unpacked with ancient (588 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1c: PowerPacker Data (xfd)-packed, unpacked with ancient (464 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1d: PowerPacker Data (xfd)-packed, unpacked with ancient (500 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1e: PowerPacker Data (xfd)-packed, unpacked with ancient (592 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:MAP/1f: PowerPacker Data (xfd)-packed, unpacked with ancient (388 -> 1268 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IMG/Cuore.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (572 -> 1328 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IMG/Status.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (956 -> 3144 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IMG/Clock.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (1464 -> 3248 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IMG/Frames.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (40816 -> 95684 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (14092 -> 47664 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (15716 -> 47024 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (15412 -> 32320 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani4: PowerPacker Data (xfd)-packed, unpacked with ancient (22900 -> 48808 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (24976 -> 66456 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:ISG/ani6: PowerPacker Data (xfd)-packed, unpacked with ancient (9868 -> 20944 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:TER/ANI1: PowerPacker Data (xfd)-packed, unpacked with ancient (13904 -> 42568 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:TER/ANI2: PowerPacker Data (xfd)-packed, unpacked with ancient (11796 -> 25680 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IND/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (13428 -> 30792 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IND/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (6432 -> 11160 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IND/ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (5460 -> 19224 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IND/ani4: PowerPacker Data (xfd)-packed, unpacked with ancient (3696 -> 6688 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:IND/ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (1996 -> 2952 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:STA/1: PowerPacker Data (xfd)-packed, unpacked with ancient (17884 -> 32032 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:STA/2: PowerPacker Data (xfd)-packed, unpacked with ancient (16260 -> 32032 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:STA/3: PowerPacker Data (xfd)-packed, unpacked with ancient (16392 -> 32032 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:STA/4: PowerPacker Data (xfd)-packed, unpacked with ancient (12552 -> 32032 bytes)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:STA/5: PowerPacker Data (xfd)-packed, unpacked with ancient (17108 -> 32032 bytes)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 382 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 53 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 137 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 39 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 91 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 264 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 38 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 51 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 168 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 245 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 92 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 276 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:COD/Di: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 20360 -> 51084 bytes), 12 of 14 windows confirmed in reference RAM: recovered as a hunk executable
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:CMX-DIAB3: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 24268 -> 74564 bytes), 14 of 15 windows confirmed in reference RAM: recovered as a hunk executable
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:s/CMX-DIAB3+: PowerPacker 4.0 (xfd) stream found by ancient scan (3040 -> 15988 bytes) but only 1 of 2 sampled windows are in reference RAM: not used
- COD/Di: code lead from fmtread (51084 bytes, hunk exe), 12 of 14 windows confirmed in reference RAM at an address: recovered
- s/CMX-DIAB3+: code lead from fmtread (15988 bytes, hunk exe), 1 of 2 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:COD/PL#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:COD/SC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/ANB#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/intro#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/AN5#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (53 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 call target
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:INS/15: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment
- diabolik 03 - la fuga (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:PLA/logo#unpacked: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment
- 4 never-loaded region(s), 47812 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- intro#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### AD

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### Di

- `load_hunk_relocation_table`: Parses Amiga hunk headers (types 1004, 1010, 1003) to build a relocation table, allocating memory via AllocMem for each executable hunk and copying longword data from the loaded file image.
- `free_memory_and_check_library`: Decrements a word counter in d1, branching to a stack-unwind path if the result is negative or equals 1010 decimal.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_run_length_bitstream`: Reads a bit count from the stack via a0, then loops reading variable-length codes through helper routines that fetch bits from a bit buffer in d5.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_bit_buffer_right`: Performs a multi-word right shift of a bit buffer: for each iteration it shifts the low word in d5 right by the count in d4, capturing the bit shifted out via roxl into d1, and when d5 becomes zero it fetches the next longword from the stack pointed to by a0 and continues shifting.
- `read_blitter_and_trap`: Reads a word from the hardware register at offset 2827 of the address in a2 into d4, sets bits in d0 using an OR immediate with value 140 decimal, executes a supervisor-mode trap instruction number 6, and ORs the result into d1.

### Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:CMX-DIAB3

- `parse_hunk_relocation_table`: Parses an Amiga executable hunk table by scanning for tag words (decimal 1004, 1003, 1010) to identify hunks of code and data, then allocates memory via AllocMem for each hunk, copies the hunk contents from the loaded image into the new allocation, and processes relocation entries by adjusting long-word addresses in place.
- `decrement_counter_and_cleanup`: Decrements a word counter in d1 until it reaches zero, then compares it to 1010 and branches if equal.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_run_length_data`: Reads a length word from the stack pointed to by a0 and uses it to drive a decompression loop.
- `frag_lsr_beq_rts_move_roxr_2`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `extract_bits_from_buffer`: Extracts d0 bits one at a time from a 32-bit bit buffer in d5, shifting right by the count in d4 each iteration and accumulating the extracted bit into d1 via rotate-left.
- `read_register_and_trap`: Reads a 16-bit value from hardware register at address 3085 through a2 into d4, sets bits in d1 by OR-ing with 68, executes a supervisor trap, and then OR-s the result in d0 into d1.

### CMX-DIAB3+

- `load_hunk_relocation_data`: Walks through hunk data checking for AmigaDOS hunk type codes (996, 1002, 1003), allocates memory via AllocMem for code segments, copies longword data from the source buffer into allocated blocks, and frees excess memory via FreeMem when a segment exceeds 4096 bytes.
- `decrement_counter_and_cleanup_2`: Decrements a word counter in d1 until it reaches zero, then compares it to 1010 and branches if equal.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_run_length_data_2`: Reads a length word from the stack pointed to by a0 and uses it to drive a decompression loop.
- `frag_lsr_beq_rts_move_roxr_3`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `extract_bits_from_buffer_2`: Loops d0 times, extracting one bit per iteration from a 32-bit bit buffer in d5 into d1 via rotate-left-through-extend; when d5 becomes zero after shifting, it refills d5 by popping the next longword from the stack pointer in a0 and rotating it into place.
- `read_register_and_trap_2`: Reads a 16-bit value from hardware register at address 3085 through a2 into d4, sets bits in d0 by OR-ing with 116, executes a supervisor trap, and then OR-s the result in d0 into d1.

### Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_4`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_audio_sample_table`: Searches a byte table for the smallest value among up to 127 entries, then builds a pointer table of 30 zeroed longword entries linked to sample start addresses indexed from a second table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channel_positions`: Increments a global frame counter, wraps it against a limit, then selects one of four audio channels by dividing the counter by three and extracts a nibble from a command structure to look up a position value in a 37-entry threshold table.
- `process_entity_command_dispatch_2`: Reads a command type nibble from offset 2 of the structure in a6 and dispatches through five modes: mode 0 looks up a position value by scanning a table, mode 3 calls a sub-routine, and other modes set DMA control or copy entity data into hardware registers.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `process_entity_command_dispatch`: Reads a command type nibble from offset 2 of the structure in a6 and dispatches through five modes: mode 0 looks up a position value by scanning a global table, mode 1 decrements the word at offset 16 with a lower-bound clamp to 113, mode 3 applies a signed velocity delta from offsets 23 and 24 to the position at offset 16, and mode 4 indexes into a global lookup table using a value from offset 27.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_display_with_vsync_wait`: Opens libraries via function pointers from a6, sets up display parameters including dimensions of 320 by 276 and color depth, then loops waiting for the vertical retrace bit in the VHPOSR hardware register at address a fixed address to reach a specific value before calling subroutines.
- `open_libraries_init_graphics`: Opens several system libraries via Forbid, Permit and CloseLibrary, then opens two files by name from string tables.
- `frag_cmpi_bne_bsr_btst_beq_dbra_rts`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_and_open_library`: Saves all registers to the stack, writes 32 to the DMA control register at a fixed address, calls a subroutine via bsr, then calls another routine by absolute address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_single_bitmap_resource`: Sets DMACON to 32, calls two subroutines, then uses exec.Forbid and graphics.library OpenLibrary to load a bitmap by name from a PC-relative table; it stores the returned pointer in a global variable, patches the bitmap header fields with saved dimensions, resets COPJMP1, calls a helper routine, restores the original header values, then calls exec.Permit and CloseLibrary before returning.
- `frag_cmpi_bne_jsr_btst_rts`: Short code fragment that compares a fixed memory address with 240, then branches if the last result was not zero, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `fill_address_entry_table`: Writes four pairs of 16-bit values into consecutive 8-byte entries of a global table starting at a PC-relative address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_handler_address_and_configure`: Saves all data and address registers onto the supervisor stack, loads the absolute address a fixed address into a0 and then into d0, stores the low word of d0 at absolute address a fixed address and the high word at a fixed address.
- `patch_trap_handlers_and_configure_display`: Writes short jump or return stubs into two code buffers at absolute addresses depending on flag bits in a global byte.
- `copy_font_glyphs_to_buffer_2`: Reads two character codes from the string in a0, subtracts 32 from each to index into a font table at address an address, and copies 7 bytes per glyph into the destination buffer in a1 with a stride of 40 bytes between rows, advancing the destination pointer by one byte after each glyph.
- `initialize_custom_registers_and_clear`: Calls a system routine to forbid tasks, reads DMACONR into a global variable ORed with 8100, then writes 16383 followed by 48064 to DMACON. It calls a text-rendering subroutine, sets the coprocessor jump address to a code buffer and zeroes COPJMP1, then loops 7 times clearing pairs of longwords starting at offset 324 of the custom register block to zero out sprite data.
- `render_text_string_to_screen`: Loads a text string from a local table and renders it by iterating 39 characters per line across 23 lines, reading each character code from the string, subtracting 32 to index into a font glyph table at address an address, and copying 7 bytes per glyph row into the screen buffer starting at address an address with a stride of 40 bytes between rows and an additional offset of 280 bytes between lines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_function_pointer`: Saves registers to the stack, loads a pointer from offset 288 of the structure in a4, adjusts it back by 64 bytes, then calls a function pointer stored at offset 260 of that structure.
- `process_dynamic_dispatch`: Reads a word value from a table using an index from a buffer, calculates an address offset, and executes a function pointer through a jump table before returning.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_function_pointer_2`: Saves registers, loads a pointer from offset 288 of the structure in a4, adjusts it back by 64 bytes, calls a function pointer at offset 260, advances the pointer by one, then calls a second function pointer at offset 264 before branching to a local subroutine and restoring registers.
- `dispatch_via_jump_table`: Reads a word index from the buffer pointed to by offset 288 of the structure in a4, doubles it twice for a longword table entry, and computes a function address from a local jump table.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_install_interrupts`: Runs a nested delay loop, then opens the dos.library and graphics.library via exec.OpenLibrary, closing the first if the second fails.
- `initialize_struct_and_clear_block`: Loads an address into a4, clears the word at offset 15c and sets the word at offset 15e to 1.
- `frag_lea_move_ori_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then does the same 3 steps again, then returns.
- `frag_move_rte`: Short code fragment that copies d0 to d2, then copies 7 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 1920 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 6144 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns from the exception.
- `read_joystick_and_configure_timer`: Saves all registers, reads the CIAA serial data register, inverts and rotates it right by 1, then stores the result at offset 106 of the structure in a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_3`: Short code fragment that copies 21356 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_movem_moveq_rts`: Short code fragment that masks the memory at an offset from a0 with 191, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `decrement_timers_and_update_counters`: Increments a word counter at offset 158 of the structure in a1, decrements several byte timers if nonzero, resets a cyclic counter at offset 118 to 8 and advances a masked frame index when it reaches zero, then loops through eight byte timers starting at offset 108 decrementing each.
- `allocate_game_memory_buffers`: Allocates multiple chip memory blocks of varying sizes (an address, 70000, 40000, 32160 bytes) and fast memory blocks (32160 bytes each for four buffers, plus smaller blocks of 3200, 3300, and 27500 bytes), storing the resulting pointers into global variables and a structure at offset a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `disable_dma_and_set_bitplane`: Calls exec.Forbid, then disables DMA by writing zero to the DMACON register at custom offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_memory_buffers_sequentially`: Calls exec.AllocMem five times in sequence, allocating blocks of sizes 32160, 3200, 3268, and 27500 bytes with various memory type flags.
- `free_all_allocated_memory_blocks`: Checks eleven global pointer variables and, for each non-null one, frees the corresponding chip or fast memory block via exec.FreeMem with sizes ranging from 3200 to an address bytes, adjusting some pointers by subtracting a small header offset before freeing, then zeroes each pointer after freeing.
- `clear_and_fill_pointer_arrays`: Clears sixteen longwords at offset 320 of the structure in a6 by writing zeros, then loads two pointers from offsets 132 and 128 of the structure in a4 and fills 200 entries through each pointer with the value -1.
- `clear_arrays_copy_table_entries`: Clears two 34-byte global arrays by writing zero bytes in a loop, then reads a word at offset 160 of the structure in a4 and multiplies it by 56 to index into a source table.
- `initialize_structure_fields_from_table_2`: Reads a longword from offset 12 of a global table and stores it at offsets 0, 20, and 24 of the structure in a4.
- `copy_word_arrays`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `reset_scene_and_sync_state`: Clears sprite word entries at a global table, copies scene parameters from the structure into a global state block, calls a routine via a function pointer at offset 20756 of a loaded module, then reads back updated fields including position and direction.
- `format_character_digit`: Formats a digit from a source value into ASCII character representation with special handling for values exceeding a threshold, then writes the result to a memory location.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lea_clr_bsr_adda_rts`: Short code fragment that copies 38746 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then adds d1 to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts`: Short code fragment that copies 41410 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_2`: Short code fragment that copies 41410 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_3`: Short code fragment that copies an address to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_4`: Short code fragment that copies an address to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_5`: Short code fragment that copies an address to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_7`: Short code fragment that copies an address to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `copy_data_to_linked_node`: Loads a pointer from a global variable and exits if it is null.
- `frag_move_movea_lea_clr_bsr_adda_rts`: Short code fragment that copies 41308 to d0, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then clears d1, then calls another routine, then adds d1 to a0, then copies a location in the code to a1, then calls another routine, then returns.
- `validate_two_sprite_coordinate_slots`: Validates two sprite coordinate slots by checking each slot's byte at offset 24 against boundary conditions (negative global, zero flag at offset 14, range limits between 384 and 65471).
- `load_pointer_with_offset`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a global table at either offset 24 or offset 84 depending on whether a byte at offset 14 is zero, adds the global base address to form an absolute pointer, then clears the byte field at offset 8.
- `init_pointer_from_second_table_2`: Checks if the pointer field at offset 16 of the structure in a5 is zero, and if so selects an offset from either byte 24 or byte 88 of a global table depending on whether the byte at offset 14 of the structure is zero.
- `convert_coordinate_to_ascii`: Converts coordinate values into ASCII characters by applying bit shifts, adding constants, and handling overflow conditions for both high and low nibbles.
- `copy_data_to_structure_field_node`: Reads a pointer from a global variable, adds 64 to it, and stores the result at offset 102 of the structure in a4.
- `compare_and_update_character`: Compares source values with current character data, updates the character when differences are detected, and performs bitstream decoding operations for multiple data sets.
- `initialize_display_hardware_registers`: Clears bit 0 of a byte at a computed offset from a1 using a mask derived from d4, decrements a word two bytes before a stack pointer in a6 by one (effectively subtracting 1), sets a corresponding bit in the next byte using a mask from d7, then calls another routine.
- `frag_tst_bne_cmpi_eori_bsr_move_subq_rt`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then compares the memory at an offset from a4 with 64, then branches if the last result was not zero, then exclusive-ors 1 into the memory at an offset from a4, then calls another routine, then copies 2 to the memory at an offset from a4, then subtracts 1 from the memory at an offset from a4, then returns.
- `initialize_scene_state_and_tables`: Clears 347 bytes at the structure in a4, copies 65 bytes from a ROM table to offset 36, populates function pointer and data pointers at offsets 120-292, then calls several subroutines through a dispatch mechanism while writing sentinel values into a buffer before a4.
- `initialize_game_data_fields`: Calls several subroutines with constants set in word fields at offsets 350 and 186 of the structure in a4, then clears multiple longword and word fields at offsets 202, 198, 206, 166, and 168.
- `frag_moveq_move_ext_add_lea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then sign-extends d0, then adds d0 to d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a4, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a4, then returns.
- `process_pixel_data`: Loops over 16-bit pixel values reading from a source array and writing to a destination array, extracting three nibbles from each word, summing them and dividing by 3 to compute an average, then applying different bit-shift and mask operations based on a mode value in d7 before storing the combined result.
- `initialize_display_and_process_entries`: If the word at offset 184 of the structure in a4 is nonzero, sets offset 140 to 65534, calls another routine, and clears a 400-byte table starting at a fixed address; then scans an entry table for a match with the word at offset 160, clamps a value to 63, computes a tile layout parameter stored at offset 218, selects a data block via a lookup table, sets offsets 140 and 142, and calls another routine.
- `frag_btst_andi_subi_addi`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then adds 7 to d6.
- `decrement_counter_and_refresh_display`: If the countdown byte at offset 194 of the structure in a4 is nonzero, decrements it, saves display fields from offsets 140 and 142, sets them to temporary values, then loops dividing a value at offset 166 by 10 and calling another routine once per digit with adjusted screen coordinates based on whether a word at offset 2 is below 110, before restoring the saved display fields.
- `decrement_counter_and_compute_display`: If a countdown byte at offset 193 of the structure in a4 is nonzero, decrements it, saves display fields from offsets 140 and 142, sets them to temporary values of 15 and 65535, then selects a constant (60 or 192) based on whether a word at offset 2 is below 110.
- `run_repeated_sub_calls_with_countdown`: Checks that a byte at offset 178 in the structure pointed to by a4 is zero, saves two words at offsets 140 and 142, sets them to 15 and -1, calls another routine once, then reads a short from offset 170, clamps it between 0 and 9, adjusts screen coordinates when the count reaches 10, and loops calling another routine that many times before restoring the saved words.
- `display_countdown_timer_digits`: Decrements a byte at offset 192 in the structure pointed to by a4, then if a global value is nonzero, saves two words at offsets 142 and 140, sets them to -1 and 15, calls another routine with that value, computes a time remaining as an address minus a longword at offset 198, divides by 6000 to extract tens and units digits, and calls another routine multiple times to render each digit pair at computed screen positions.
- `scan_table_and_activate_entry`: Iterates through a table of 8-byte entries starting at a global array until finding an entry whose first word matches the value at offset 160 in the structure pointed to by a4, whose fourth word matches the value at offset 22, and whose position falls within a range computed from offsets 0 and 4 of that structure.
- `frag_move_lea_st_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a4 into a0, then sets an indexed entry from a0 to all ones, then copies the top of the stack to a0, then returns.
- `find_active_slot_and_dispatch_2`: Saves registers d0-d7 and a0-a3/a5 on the stack.
- `initialize_linked_entry_pointer_table`: Calls another routine, then clears 16 longword entries in a global table to zero.
- `clear_and_populate_pointer_table`: Calls another routine, then clears 16 longword entries in a global table to zero.
- `process_type_one_entries`: Iterates over a table of 16 pointers starting from index 15 down to 0, and for each non-null entry whose first word equals 1, reads the next word into d1 and calls a validation routine that checks whether it is non-negative and its low byte does not exceed a value indexed by the loop counter at offset 296 of the structure in a4.
- `validate_and_swap_entry_fields`: Reads a signed word from offset 4 of the entry in a0 and returns early if it is non-negative and its low byte does not exceed a threshold indexed by d7 at offset 296 of the structure in a4.
- `process_type_two_entries`: Iterates over a table of 16 pointers starting from index 15 down to 0, and for each non-null entry whose first word equals 2, reads the next word into d1 and calls a routine that validates a range against a value at offset 198 of a structure and copies arrays accordingly.
- `validate_range_and_copy_arrays`: Reads an unsigned word from the entry in a0 and checks whether it is no greater than the value at offset 198 of the structure in a4 and whether that value plus three times the unsigned word at offset 208 is at least as large as the field at offset 198.
- `process_type_three_entries`: Iterates over a table of 16 pointers starting from index 15 down to 0, and for each non-null entry whose first word equals 3, reads the next word into d1 and calls a routine that checks five conditions including a byte at offset 5 being zero and multiple words matching fields in the structure.
- `check_bounds_and_validate_entry`: Checks five conditions: a byte at offset 5 of the structure in a4 is zero, a word in the entry matches the field at offset 160, and four additional words from the entry fall within bounds defined by fields at offsets 0 and 2.
- `initialize_sprite_parameters`: Initializes sprite parameters by reading values from a structure, calling routines to process animation data, and setting specific byte values in the structure to configure sprite behavior.
- `clear_color_lookup_table`: Calls another routine with source, destination, and stride registers set, then clears 32 consecutive words at a fixed global address by writing zero to each entry in a loop counting down from 31.
- `frag_movem_movea_move_moveq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to a1, then copies 199 to d0, then loads 255 into d1, then copies d1 to the memory at a0 (advancing a0), then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_bset_beq_move_cmpi`: Short code fragment that sets bit 0 of the memory at an offset from a4, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then compares the memory at an offset from a4 with 64, then branches if the last result was zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_rts`: Short code fragment that masks the condition codes with 251, then returns.
- `clear_display_buffers_2`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_libraries_install_interrupts`: Performs a nested delay loop counting down from 10 by 10, then finds the current task, opens two libraries by name (returning early if either fails), calls an initialization routine, installs two interrupt server handlers at interrupt priority levels 5 and 3, zeroes a table of 31 words starting near the library list in the executive base structure, and writes custom chip register values for display configuration.
- `clear_table_set_flags`: Clears a 16-bit word at offset 350 in a global structure pointed to by a4 and sets the following 16-bit word at offset 352 to one, then writes 160 into a 16-bit field at offset 150 of the structure in a6.
- `frag_lea_move_ori_rts_3`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then does the same 3 steps again, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_bit_and_store_word`: Tests bit at position (value at offset minus 4 masked to 0-63) of the longword at offset minus 8 from a0; if that bit is clear, stores the low word of d0 into a global variable and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_ori_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_bit_and_store_word`: Tests bit at position (value at offset minus 4 masked to 0-63) of the longword at offset minus 8 from a0; if that bit is clear, stores the low word of d0 into a global variable and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_ori_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_bit_and_store_word`: Tests bit at position (value at offset minus 4 masked to 0-63) of the longword at offset minus 8 from a0; if that bit is clear, stores the low word of d0 into a global variable and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_4`: Short code fragment that copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_bit_and_store_word_alt`: Performs the same conditional test-and-store as another routine: checks whether a specific bit (derived from a shift count at offset minus 4 masked to 6 bits) of the longword at offset minus 8 from a0 is clear, and if so writes the low word of d0 to a global variable before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_4`: Short code fragment that copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_arithmetic_bitstream`: Reads bits from a bitstream pointed to by a0 using a 32-bit refill window, decoding Elias-style unary codes to determine lengths or values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_input_and_serial`: Saves registers, reads the keyboard data line from CIAA PRA, inverts and rotates it by one bit, stores the result at offset 106 of the structure in a4, sets bit 6 of the custom control register, then writes decimal 60 to an offset in the serial-DMA area and clears the byte at offset 1792.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_cmpa_bcs_movem_rts`: Short code fragment that copies an indexed entry from a1 to the memory just below a1 (moving a1 down), then loops back while counting down d2, then compares a2 with a1, then branches if the carry flag is set, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_input_and_serial`: Saves registers, reads the keyboard data line from CIAA PRA, inverts and rotates it by one bit, stores the result at offset 106 of the structure in a4, sets bit 6 of the custom control register, then writes decimal 60 to an offset in the serial-DMA area and clears the byte at offset 1792.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bcs_movem_rts`: Short code fragment that compares a2 with a1, then branches if the carry flag is set, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_cia_keyboard_disk`: Reads CIAA serial data register, inverts and rotates it into a global variable at offset 106 of a4, sets bit 6 of CIAA CRA, then configures CIAB timer low to 60, clears timer high, sets interrupt control to 2 and command register to 25, and polls the interrupt flag until clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bcs_movem_rts`: Short code fragment that compares a2 with a1, then branches if the carry flag is set, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_cia_keyboard_disk`: Reads CIAA serial data register, inverts and rotates it into a global variable at offset 106 of a4, sets bit 6 of CIAA CRA, then configures CIAB timer low to 60, clears timer high, sets interrupt control to 2 and command register to 25, and polls the interrupt flag until clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bcs_movem_rts`: Short code fragment that compares a2 with a1, then branches if the carry flag is set, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_serial_poll_interrupt_restore`: Complements and rotates right by one bit a value in d0, stores it at offset 106 of the structure in a4, sets bit 6 of the custom control register at offset 3584, writes 60 to CIAB timer low and clears CIAB timer high, enables interrupt bit 1 via CIAA control, sets CIAB control B to 25, then tests bit 1 of the CIAA interrupt control register and branches if set.
- `decrement_timers_and_update_counters_2`: Increments a 16-bit frame counter at offset 158 of the structure in a1, decrements a byte timer at offset 107 if nonzero, decrements a 16-bit countdown at offset 118 and when it reaches zero reloads it with 8 and advances a masked cyclic index at offset 116 (masked to 3).
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `allocate_game_data_buffers`: Allocates ten memory blocks via AllocMem with varying sizes (an address, 70000, 40000 twice, 32160 four times, 3200, 3268, and 27500 bytes) using chip or fast memory flags, storing each returned pointer into a global variable or table entry after offsetting it by 32 or 64 bytes past the raw allocation.
- `free_all_allocated_memory`: Frees eleven previously allocated memory blocks by calling ExecLibrary FreeMem on each global pointer, adjusting the address backward by 64 bytes (or 32 bytes for the last two) before freeing.
- `initialize_game_context_and_subsystems`: Clears 347 bytes at offset 0 of the structure in a4, copies 65 bytes from a global table to offset 36, populates pointer and function-pointer fields across the structure, conditionally allocates game data buffers when a global counter is zero, then calls a long sequence of subsystem initialization routines before storing a value into offset 136 of the structure in a6 and setting final counters at offsets 140 and 142.
- `clear_and_fill_pointer_arrays_2`: Clears sixteen longwords at offset 320 of the structure in a6 by writing zeros, then loads two pointers from offsets 132 and 128 of the structure in a4 and fills 200 entries through each pointer with the value -1.
- `clear_arrays_copy_table_entries_2`: Clears two 34-byte global arrays by writing zero bytes in a loop, then reads a word at offset 160 of the structure in a4 and multiplies it by 56 to index into a source table.
- `initialize_structure_fields`: Reads a longword value from offset 12 of a table pointed to by a1 and stores it into offsets 0, 20, and 24 of the structure in a4, then sets multiple byte and word fields with constants (8, 10, 12, 200, 65535, 15, 1) or copies values from the table at offsets 0, 2, 4, 8, 16, and 18 into structure fields at various offsets.
- `copy_word_arrays_3`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `reset_state_and_update_counters`: Clears a 32-word table at a fixed address, resets two bytes in the context structure, copies entity data from a global buffer into offsets of the structure pointed to by a4, conditionally increments byte counters at offset 296, then loops decrementing a counter and calling subroutines until it reaches negative one.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `iterate_and_call_helper`: Checks a negative flag and zero flag from the condition codes; if the flag is clear and the zero flag is set, it skips to decrementing a counter in d6.
- `frag_movem_move`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d0, then copies d0 to d1, then copies d0 to d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `increment_table_entry_and_check_flag`: Stores a long from offset 20 of a0 into offset 198 of the structure in a4, pops a word from the stack into d0, and compares it against 16.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_mulu_move_dbra_bsr_movem_rts`: Short code fragment that multiplies d5 by 4096 (unsigned), then copies d5 to d4, then loops back while counting down d4, then calls another routine (2 times in a row), then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_movem_rts`: Short code fragment that calls another routine, then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_state_and_run_nested_loops`: Tests whether a stack byte is below 16 and a word at offset 168 of the structure in a4 is below 2048; if both hold, it increments a byte at offset 296 plus that index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_bsr_movem_rts`: Short code fragment that copies d5 to d4, then loops back while counting down d4, then calls another routine (2 times in a row), then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_movem_rts_2`: Short code fragment that calls another routine, then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `compare_nibble_fields_with_wrapping`: Saves registers d0-d7 and a0-a3/a5 on the stack, then loads a word from (a0) into d0/d1/d2 and a word from (a1) into d3/d4/d5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_flag_and_update_globals`: Tests a byte at offset 221 of the structure in a4; if zero, it calls a function, stores a constant long into offset 128 of a6 and the result word into offset 136 of a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compare_nibbles_with_wrap_adjustment`: Loads a word from (a0) into d0/d1/d2 and a word from (a1) into d3/d4/d5, then masks each into three nibble fields using masks 3840, 240, and 15.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_and_update_structure_fields`: Stores d0 into offset 136 of a6, loads a global long and compares it against a long at offset 352 of a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `loop_adjust_nibbles_toward_target`: Loops d7 times, each iteration loading a word from (a1) and extracting three nibble fields masked with 3840, 240, and 15.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_fields_and_loop_nibble_adjustment`: Compares a global long against a long at offset 176 of the structure in a4; if different, it updates that field, clears a word at offset 174, and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `loop_adjust_nibbles_toward_target`: Loops d7 times, each iteration loading a word from (a1) and extracting three nibble fields masked with 3840, 240, and 15.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_fields_and_loop_nibble_adjustment`: Compares a global long against a long at offset 176 of the structure in a4; if different, it updates that field, clears a word at offset 174, and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `interpolate_nibble_coordinates`: Loops a number of times set by a counter in d7, stepping three nibble fields (bits 0-3, bits 4-7, and bits 8-11) toward their respective targets by one unit each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_bsr_clr_movem_rts`: Short code fragment that copies 15 to the memory at an offset from a4, then copies 65535 to the memory at an offset from a4, then copies 65535 to a fixed memory address, then loads 1 into d7, then calls another routine, then clears the memory at an offset from a4, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_blt_subi_bra`: Short code fragment that branches if the last result was zero, then branches if the comparison was less, then subtracts 256 from d3, then jumps to another point in the code.
- `step_nibbles_toward_targets`: Loops a number of times set by a counter in d7, incrementing a high-nibble field by 256 each outer pass while stepping two lower nibble fields toward their targets by one unit.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_bsr_clr_movem_rts_2`: Short code fragment that copies 65535 to a fixed memory address, then loads 1 into d7, then calls another routine, then clears the memory at an offset from a4, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `adjust_nibbles_with_flag_control`: Loops a number of times set by a counter in d7, adjusting a mid-nibble field up or down based on whether the V and N flags match after OR-ing d0 with 12 and shifting left.
- `frag_move_tst_bne_rts`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_bsr_clr_movem_rts_2`: Short code fragment that copies 65535 to a fixed memory address, then loads 1 into d7, then calls another routine, then clears the memory at an offset from a4, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `interpolate_dual_nibble_streams`: Loops a number of times set by a counter in d7, reading 16-bit values from two source pointers (a0 and a1), extracting three nibble fields from each, and stepping the current values toward the targets.
- `frag_move_tst_bne_rts_3`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_nibbles_with_flag_check`: Loops a number of times set by a counter in d7, skipping a low-nibble adjustment when ZF is set or stepping it based on V and N flags otherwise.
- `frag_move_tst_bne_rts_4`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_two_sprite_coordinate_slots_2`: Checks two pairs of coordinate values stored at offsets in a structure; each pair is validated against boundary conditions including a negative global threshold, a zero flag, and range limits between 384 and 65471.
- `load_pointer_with_offset_3`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a global table at either offset 24 or offset 84 depending on whether a byte at offset 14 is zero, adds the global base address to form an absolute pointer, then clears the byte field at offset 8.
- `initialize_pointer_from_table_offset`: Checks if the longword at offset 16 of the structure in a5 is zero, and if so selects an offset from either byte 24 or byte 88 of a global table depending on whether the byte at offset 14 is zero.
- `patch_bit_and_fill_pointers`: Clears a specific bit in the byte at a1 using a shift from d4, decrements a word two bytes before a6 by 4095, sets a bit in the next byte using d7, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_color_lookup_table_3`: Calls another routine with source, destination, and stride registers set, then clears 32 consecutive words at a fixed global address by writing zero to each entry in a loop counting down from 31.
- `fill_two_buffers_with_ones_2`: Saves all registers on the stack, loads pointers from offsets 132 and 128 of a4, then loops 199 times writing the value -1 (all bits set) as a longword to each pointer, advancing both by 4 each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_rts_2`: Short code fragment that masks the condition codes with 251, then returns.
- `clear_display_buffers_3`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.
- `decode_huffman_bitstream_backward`: Decodes a variable-length Huffman-coded bitstream read backward from a source pointer in a0, using a PC-relative lookup table at offset 2002 and an offset constant of 9 for index computation.
- `run_nested_delayed_subroutine_passes_2`: Saves registers d0-d7, a0-a3, and a5, then tests a counter in d5; if zero or negative it skips the inner loop and runs an outer loop driven by d6 that calls one subroutine per pass.
- `step_color_fields_toward_target_2`: Loops over pairs of 16-bit values pointed to by a0 (source) and a1 (target), advancing through memory using strides in a2 and a3, for d7 iterations.
- `frag_move_tst_bne_rts_5`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts_3`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `fill_buffer_with_interpolated_byte`: Scans a byte buffer starting at one past the pointer in a0 for d0 bytes, counting consecutive identical bytes; when a run of equal bytes ends, it calls interpolate_byte_values_across_range to linearly fill the intervening positions between the two boundary values over the run length, then continues scanning until the end address (a0 plus d0) is reached.
- `frag_addq_bra`: Short code fragment that adds 1 to d0, then jumps to another point in the code.
- `interpolate_byte_values_across_range`: Reads two signed bytes from consecutive positions pointed to by a1, subtracting 128 from each to obtain signed values, then computes the number of steps between them divided by a divisor in d0 with rounding.
- `frag_swap_subq_move_addi_cmp_bcc_add_db`: Short code fragment that swaps the halves of d3, then subtracts 1 from d0, then copies d1 to the memory at a0, then adds 128 to the memory at a0 (advancing a0), then compares d1 with d2, then branches if the carry flag is clear, then adds d3 to d1, then loops back while counting down d0, then jumps to another point in the code.
- `compute_rounded_division_quotient`: Copies d1 into d3, subtracts d2 from d3, then performs an unsigned division of d3 by d0.
- `fill_buffer_with_repeated_byte_pattern`: Loops over a count in d0, swapping d3 into itself, decrementing the counter, storing byte d1 at address a0, adding 128 to that byte and post-incrementing a0, then comparing d2 against d1; if d1 is less than or equal to d2 it subtracts d3 from d1 before looping.
- `toggle_flag_mute_audio_channels`: Toggles bit d0 of the byte pointed to by a0; if the bit was previously set, it runs a nested delay loop (outer counter 64, inner counter 8192) that stores the decreasing outer counter into a word at offset 356 of the structure in a4, then clears all four Amiga audio channel volume registers to zero before restoring d0-d1 from the stack and returning.
- `increment_audio_volume_counter`: Checks whether the long value at offset 352 of the structure in a4 is nonzero; if so, it runs a loop from 0 to 64 with an inner delay of 8192 nop cycles per iteration, storing the incrementing counter into offset 348 of the same structure.
- `frag_movem_move_bne_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `scan_max_byte_render_30_entries`: Scans 128 bytes at offset 952 of the structure in d0 to find the maximum value, then uses that index to compute a pointer into a data table and loops 30 times rendering entries: converting a two-digit nibble value from each entry into ASCII digits stored at a global buffer, calling subroutines to decode and fill interpolated data, and advancing through the structure.
- `reset_audio_and_clear_pointers`: Computes a pointer into a data table by scaling d2 and adding an offset of 1084 to a0, then loops 30 times clearing a long at each entry and storing the pointer into a list via a1.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.

### Di#unpacked

- `open_libraries_init_task`: Saves the stack pointer, finds the current task and sets its priority to -1, then opens dos.library and graphics.library, returning early if either fails.
- `clear_word_table_and_set_flags`: Clears the 16-bit words at offsets 396 and 398 of a global data structure pointed to by a4, then stores decimal value 160 into offset 150 of the structure in a6.
- `frag_lea_move_ori_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then does the same 3 steps again, then returns.
- `cleanup_and_exit`: Performs system cleanup operations including closing libraries, removing interrupt servers, clearing global variables, and executing several library calls to free resources before returning.
- `frag_bsr_move_moveq_movea_bra`: Short code fragment that calls another routine, then copies 3840 to d0, then loads 2 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_2`: Short code fragment that calls another routine, then copies 240 to d0, then loads 3 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_moveq_movea_bra`: Short code fragment that calls another routine, then loads 15 into d0, then loads 4 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_3`: Short code fragment that calls another routine, then copies 3855 to d0, then loads 5 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_4`: Short code fragment that calls another routine, then copies 4080 to d0, then loads 8 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_move_lea`: Short code fragment that copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then loads the address of the memory at an offset from a6 into a0, then loads the address of a location in the code into a1.
- `frag_move_clr_jmp`: Short code fragment that copies d0 to the memory at a0, then clears the memory at a0, then jumps to the address in a1.
- `frag_movem_rts`: Short code fragment that copies several registers to or from memory, then returns.
- `frag_move_rte_5`: Short code fragment that copies 7 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_6`: Short code fragment that copies 1920 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_7`: Short code fragment that copies 6144 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_8`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns from the exception.
- `read_joystick_and_configure_timer_2`: Saves all registers, reads the CIAA serial data register, inverts and rotates it right by 1, then stores the result at offset 106 of the structure in a1.
- `tick_frame_timers_and_dispatch`: Saves all registers, loads the custom base into a6 and copies a1 into a4, then increments a frame counter at offset 158, decrements a byte at offset 107 if nonzero, and manages a sub-tick counter at offset 118 that reloads to 8 and cycles a phase counter at offset 116 modulo 4.
- `tick_timers_and_advance_frame_counter`: Calls another routine, then if a word at offset 196 of the structure in a4 is zero, adds the unsigned word at offset 208 to three position fields at offsets 198, 202, and 206.
- `allocate_chip_memory_buffers`: Allocates ten chip memory blocks of varying sizes (an address, 70000, 40000, 40000, 32608 repeated four times, 3200, 3292, and 27500 bytes) using AllocMem with MEMF_CHIP flags, storing each returned pointer offset by the header size into global variables or a table at a global address.
- `free_memory_and_initialize_structure`: Frees up to eleven previously allocated memory blocks via exec.FreeMem, adjusting pointers back by 32 or 64 bytes where needed, then clears a 346-byte structure in a4, copies character data and bitmap pointers into it, installs six function pointers at offsets 260 through 280, and calls numerous subroutines to complete initialization including sprite setup, frame rendering, and screen configuration.
- `clear_and_fill_struct_2`: Clears a 16-element array of longwords at offset 208 of the structure in a6, then fills a 200-element array of longwords at offsets 132 and 128 of the same structure with a fixed address values.
- `clear_and_copy_entry_data`: Clears two 34-byte arrays starting at global addresses by writing zero bytes in a loop.
- `initialize_structure_fields_from_table`: Reads a longword from offset 12 of a global table and stores it at offsets 0, 20, and 24 of the structure in a4, then sets multiple byte and word fields with constants (8, 10, 12, 200, 65535, 15, 1) and copies additional words and longwords from the table into fields at offsets 170, 180, 186, 208, 210, 212, 216, and 218.
- `copy_word_arrays_2`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `initialize_frame_and_render`: Clears a 32-entry word table, loads pointers from globals into offsets 124 and 120 of the structure in a4, sets up a parameter block, calls a rendering routine via pointer at offset 120 plus 20500, writes returned fields back to offsets 12, 168, 10, 166, 195, and 198.
- `format_character_digit_2`: Formats a digit from a source value into ASCII character representation with special handling for values exceeding a threshold, then writes the result to a memory location.
- `decode_bitstream_with_swap_fallback`: Begins with an rts making it unreachable by fall-through; when jumped into, loads a pointer from offset 120 of the structure in a4, calls a decompression routine with d1 cleared, advances the pointer by the returned size, then loads another pointer from offset 120 plus 64 bytes and calls through it as a function pointer, finally copying two global words to offsets 124 and 120 of the structure in a4.
- `frag_move_lea_clr_bsr_adda_rts_2`: Short code fragment that copies 38746 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then adds d1 to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_6`: Short code fragment that copies 41672 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_8`: Short code fragment that copies 41648 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_9`: Short code fragment that copies 41656 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_10`: Short code fragment that copies 41664 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_11`: Short code fragment that copies 41680 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_12`: Short code fragment that copies 41696 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `decode_bitstream_from_global_pointer`: Loads a pointer from a PC-relative global location and branches to rts if it is zero; otherwise adjusts the pointer back by 32 bytes, calls a decompression routine with d1 cleared, advances the pointer by the returned size, loads another pointer from the same global, and calls a second routine with both pointers.
- `frag_move_movea_lea_clr_bsr_adda_rts_2`: Short code fragment that copies 41570 to d0, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then clears d1, then calls another routine, then adds d1 to a0, then copies a location in the code to a1, then calls another routine, then returns.
- `validate_sprite_coordinate_data_2`: Checks two sprite structures for negative values, zero flags, and range limits between 384 and 65471; when a coordinate fails validation and differs from its global variable, updates the variable and calls two helper routines to load pointer offsets.
- `load_pointer_with_offset_2`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a global table at either offset 24 or offset 84 depending on whether a byte at offset 14 is zero, adds the global base address to form an absolute pointer, then clears the byte field at offset 8.
- `init_pointer_from_second_table`: Checks if the pointer field at offset 16 of the structure in a5 is zero, and if so selects an offset from either byte 24 or byte 88 of a global table depending on whether the byte at offset 14 of the structure is zero, reads that offset value, adds the global table base address to form an absolute pointer stored back at offset 16, then clears the byte at offset 8 of the structure.
- `convert_coordinate_to_ascii_2`: Converts coordinate values into ASCII characters by applying bit shifts, adding constants, and handling overflow conditions for both high and low nibbles.
- `update_frame_pointer_and_decode`: Reads a global pointer, adds 64 to it, and stores the result at offset 102 of the structure in a4; then loads the original global pointer into a0, calls a decompression routine with d1 cleared, advances a0 by the returned size, loads the updated pointer from offset 102 into a1, and calls a second routine.
- `compare_and_update_character_2`: Compares source values with current character data, updates the character when differences are detected, and performs bitstream decoding operations for multiple data sets.
- `frag_bclr_addi_bset_bchg_btst`: Short code fragment that clears bit d4 of the memory at a1 (advancing a1), then adds 4095 to the memory just below a6 (moving a6 down), then sets bit d7 of the memory at a1 (advancing a1), then clears bit d6 of d4, then flips bit d4 of d2, then tests bit d2 of the memory at a2.
- `initialize_level_and_check_state`: Calls two routines to load sprite or tile data from tables, stores pointers into the structure at a6 offsets 128 and 136, then checks fields at offsets 106, 168, 198, 206, 193, and 194 of the structure in a4 to decide whether to reset a countdown byte at offset 192 and call a series of update subroutines.
- `toggle_and_countdown_flag`: Tests the byte at offset 179 of the structure in a4; if zero and the byte at offset 106 equals 64, it toggles bit 0 of the byte at offset 178 via XOR with 1, calls another routine, then stores 2 into offset 179.
- `initialize_game_data_2`: Calls several subroutines to set up audio and animation state, then clears multiple fields in the structure at a4 (offsets 202, 198, 206, 166, 168, 172, 173) and sets flags at offsets 350, 186, and 196 to 1.
- `load_word_pair_from_tables`: Reads a signed byte from offset 178 of the structure in a4, sign-extends and doubles it for indexing, then loads two words from two separate global tables using that index into offsets 32 and 34 of the structure.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then calls another routine, then returns.
- `process_pixel_data_2`: Loops over 16-bit pixel values reading from a source array and writing to a destination array, extracting three nibbles from each word, summing them and dividing by 3 to compute an average, then applying different bit-shift and mask operations based on a mode value in d7 before storing the combined result.
- `check_table_and_update_display_state_2`: If the flag at offset 184 of the structure in a4 is nonzero, sets offset 140 to -2 and calls another routine, then clears a 400-byte table starting at a fixed address.
- `frag_btst_andi_subi_addi_2`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then adds 7 to d6.
- `decrement_counter_and_refresh_display_2`: If the countdown byte at offset 194 of the structure in a4 is nonzero, decrements it, saves display fields at offsets 140 and 142, sets them to temporary values, then loops dividing a value at offset 166 by 10 and calling another routine once per digit, before restoring the saved display fields.
- `decrement_counter_and_draw_sprites`: Decrements a byte at offset 193 in the structure pointed to by a4 if nonzero, saves words at offsets 140 and 142 setting them to 15 and -1, then calls the sprite layout routine twice with different pixel offsets (d6=284, d7=60 or 192 depending on whether offset 2 is below 110).
- `run_repeated_sub_calls_with_countdown_2`: Checks that a byte at offset 178 in the structure pointed to by a4 is zero, saves two words at offsets 140 and 142, sets them to 15 and -1, calls the sprite layout routine once with d6=20 and d7=24 (or 168), then reads a short from offset 170, clamps it between 0 and 9, and loops calling the sprite layout routine that many times with adjusted offsets before restoring the saved words.
- `display_countdown_timer_digits_2`: Decrements a byte at offset 192 in the structure pointed to by a4, then if a global value is nonzero, sets words at offsets 142 and 140 to -1 and 15, computes a remaining time from a constant minus a longword at offset 198 divided by 6000, extracts tens and units digits, and calls the sprite-drawing routine multiple times to render each digit pair.
- `check_collision_and_update_2`: Iterates through a table of 4-word entries starting at a global array until finding an entry whose first word matches a value at offset 160 in the structure pointed to by a4, whose fourth word matches a value at offset 22, and whose third word falls within a range centered on a computed position.
- `frag_move_lea_st_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a4 into a0, then sets an indexed entry from a0 to all ones, then copies the top of the stack to a0, then returns.
- `find_active_slot_and_dispatch`: Saves registers, then scans up to 16 entries starting from a given index in d0 or from zero if d0 is negative, checking a byte flag array at offset 312 of the structure in a4 for a nonzero entry.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `fill_byte_value_in_flag_array`: Reads a count from the first word pointed to by a0, then loops that many times checking whether a byte at offset 2 of each entry matches a word at offset 160 in the structure in a4; when it matches, writes the value 8 into consecutive bytes of a global array starting at an index from offset 3 of the entry, repeating for a count from that same field.
- `write_two_byte_values_per_entry`: Reads a count from the first word pointed to by a0, then loops checking whether a byte at offset 2 of each entry matches a word at offset 160 in a4; on match it writes value 253 into consecutive bytes of a global array at an index from offset 3, and also writes a second byte from offset 2 of the entry into the same array shifted back by 20 positions.
- `set_flag_and_store_word_value`: Reads a count from the first word pointed to by a0, then loops checking whether a word at offset 2 of each entry matches a word at offset 160 in a4; on match it writes value 8 into a byte of a global array indexed by the word at offset 3, and if a word at offset 4 is not -1, stores that word into a second global table at twice the index.
- `process_entries_and_dispatch_handler`: Reads a count from the buffer in a0 and decrements it, then loops over entries comparing each entry's first word against offset 160 of the structure in a4.
- `frag_cmpi_bne_move_dbra_lea_bra`: Short code fragment that compares an indexed entry from a1 with 146, then branches if the last result was not zero, then copies d2 to an indexed entry from a1, then loops back while counting down d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d6, then jumps to another point in the code.
- `store_computed_byte_at_two_offsets`: Reads a count from the first word pointed to by a0, then loops checking whether a byte at offset 3 of each entry matches a word at offset 160 in a4; on match it reads a byte from offset 2, adds 192 to it, and stores the result into two consecutive bytes of a global array indexed by the word at offset 3.
- `store_bytes_then_fill_word_table`: Reads a count from the first word pointed to by a0, then for each entry checks whether a byte at offset 3 matches a word at offset 160 in a4; on match it stores a computed byte (offset 2 plus 192) into two consecutive positions of a global array, then processes a sub-count from the next word to fill entries in a second global word table.
- `frag_lea_move_asl_adda_dbra_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 2, then adds d0 to a0, then loops back while counting down d6, then jumps to another point in the code.
- `dispatch_event_handler`: Saves registers d7 and a5 along with words at offsets 140 and 142 of the structure in a4, reads two bytes from the buffer in a0 into d0 and d7, calls a dispatch routine, then restores the saved words.
- `update_word_table_then_byte_array`: Processes two sequential sections from the data in a0: first, for each entry whose word at offset 2 matches a word at offset 160 in a4, stores a word from offset 4 into a global word table indexed by twice the value at offset 3; then for each entry in the second section whose byte at offset 2 matches that same word, stores a byte from offset 3 into a global byte array.
- `initialize_first_lookup_table`: Calls a helper routine with a data pointer and source address, then clears 16 longword entries in a local lookup table to zero.
- `initialize_second_lookup_table`: Calls a helper routine with a different data pointer and source address than the first table variant, then clears 16 longword entries in a separate local lookup table to zero.
- `dispatch_type_one_entries`: Loops over 16 entries in a pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_and_process_entry`: Validates entry data by checking whether the word at offset 4 of the entry in a0 is non-negative and within bounds from a byte table at offset 296 of the structure in a4, returning early if so.
- `dispatch_type_two_entries`: Loops over 16 entries in the same pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_range_and_copy_arrays_2`: Reads a long from the entry in a0 and checks whether it plus three times the word at offset 208 of the structure in a4 falls within bounds defined by the field at offset 198, returning if out of range.
- `dispatch_type_three_entries`: Loops over 16 entries in the same pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_and_execute_entry_2`: Checks that the flag at offset 10 of the structure in a4 is zero, then validates five words from the entry in a0 against fields at offsets 160, 0, 2, and 4 of the structure, returning early on any mismatch.
- `initialize_sprite_parameters_2`: Initializes sprite parameters by reading values from a structure, calling routines to process animation data, and setting specific byte values in the structure to configure sprite behavior.
- `clear_color_lookup_table_2`: Calls another routine to process data using parameters loaded into registers d5 through d7, then clears a table of 32 words at a fixed global address by writing zero to each entry in a loop counting down from 31.
- `fill_two_buffers_with_ones`: Saves registers on the stack, then loads two pointers from offsets 132 and 128 of the structure in a4.
- `set_clear_flags_and_counters`: Sets a bit flag in a structure, initializes a counter field, and performs conditional checks on another field to either set or clear flags and counters based on specific byte values.
- `resolve_entity_screen_position`: Checks two entity structures for collision via a helper; if no collision, increments a counter at offset 10 of the structure in a4 and upon reaching four, selects a random value and applies position offsets from lookup tables to the X and Y coordinates at offsets 0 and 2.
- `compare_two_structures_and_set_flag`: For each of two structures pointed to by PC-relative addresses, checks validity conditions including a flag at offset 14, a type field against values 8 and 9, and a byte at offset 12 being at most 95; computes vertical distance from words at offsets 0 and 2 of the structure in a4 versus each candidate, requires it below 20, calls another routine to get a direction value, then computes horizontal distance.
- `check_pickup_conditions`: Checks that the type field at offset 8 of the structure in a5 equals 5, verifies position overlap between a4 and a5 within a distance from a lookup table indexed by a5 offset 24, confirms the flag at offset 177 of a4 is clear, then calls two subroutines to reject certain return values before adding scaled points from a5 offset 10 to a4 offset 168 and setting flags at offsets 193, 192, and 194.
- `update_sprite_position_from_table`: Checks conditions on the sprite structure in a5, increments a counter at offset 8, then reads indexed word values from tables pointed to by offset 20 and adds them to position fields at offsets 0 and 2.
- `frag_move_lsr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then returns.
- `find_sentinel_in_list`: Searches forward through a linked list starting at offset 20 of the structure in a5, comparing each node's first long word against the difference between offsets 16 and 20.
- `read_table_byte_by_index`: Computes an offset from d2 and d3, adds it to a base table pointer in a1, reads a byte into d2, and if the offset is at or beyond 384 reads a byte from offset 20 past the computed address into d3, otherwise clears d3.
- `resolve_entity_position_and_apply_offsets`: If d7 is nonzero, calls a helper to get a value and selects a base address of either decimal 112 or 440 depending on whether it is below 82.
- `process_entity_interaction_state`: Checks state flags at offsets 31, 28, 29, 30 of the structure in a4 to manage entity interactions and timers.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `lookup_sprite_id_from_coordinates`: Reads two 16-bit coordinate values from the structure pointed to by a4, converts one into a table index via a helper routine, then searches up to three byte-sequence tables for a matching entry and returns the corresponding sprite identifier (256, 260, or 264) in a1; if no match is found after also trying with an offset of 32 added to the first coordinate, it returns 232 in a1.
- `lookup_string_table_entry`: Reads two 16-bit values from the structure pointed to by a4, computes an index via a helper call, then sequentially searches up to three null-terminated string tables for a matching entry; if found, returns the address of the corresponding result slot.
- `frag_tst_bne_movea_move_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies 12 to a1, then copies 1 to the memory at an offset from a4, then calls another routine, then returns.
- `process_room_transition_input`: Checks if the room transition flag at offset 178 of the structure in a4 is clear and the counter at offset 170 is zero, setting the flag and loading a new room if so; otherwise processes directional input to scroll or move between rooms by adjusting coordinates at offsets 20 and 160, calling routines to load room graphics and data on a valid transition.
- `compute_table_offset_update_flags`: Reads two 16-bit values from offset 20 of the global structure, calls a validation routine, and loops subtracting 16 while the returned value equals -3.
- `copy_matched_record_data`: Searches a linked list pointed to by a1 for an entry whose first word matches the word at a0.
- `compute_table_index_and_copy_record`: Reads two 16-bit values from offset 20 of the structure in a4, calls a validation routine, and retries by subtracting 16 from the first value while the result equals -3; then computes a record index using the same shift-and-divide arithmetic as a sibling routine but passes different table base pointers (one at offset 0 and one at offset 2 of a global pointer) to the copy routine.
- `check_entity_collision_bounds`: Searches a table for an entry matching the value in d7, adjusts coordinate ranges based on a threshold comparison with offset 20 of a4, and iterates through potential collisions by calling a collision check routine.
- `update_entity_position_with_bounds`: Calls two subroutines, stores 200 at offset 164, decrements a counter at offset 180 and if it reaches zero sets offset 168 to 2048 then returns.
- `scan_forward_for_valid_entry`: Reads a word index from offset 0 and a second word from offset 2 of the structure in a4, then loops forward by 16 per iteration up to 320.
- `scan_backward_for_valid_entry`: Reads a word index from offset 0 and a search value from offset 2 of the structure in a4, then loops backward by subtracting 16 per iteration until the index is negative.
- `update_position_from_table`: Updates position coordinates based on velocity and boundary checks, modifying movement parameters and handling collision states through conditional logic and table lookups.
- `compare_and_update_values`: Compares word values from a structure with values from two tables, performs exchanges and comparisons between these values, and based on the results calls another routine multiple times while setting specific values to -1.
- `update_sprite_data_from_table`: Loads sprite-related data from a table using index values from a structure in a5, compares a byte value with a stored word at offset 4 of the target entry, and updates the word when different.
- `update_sprite_data_alternate`: Computes a pointer through a base at offset 102 of the structure in a4, reads a word from offset 2 of the target entry, shifts it left by 3 bits and stores the result at offset 182.
- `reset_and_process_color`: Checks a byte value at offset 175 of the structure in a4, resets it to zero if it is nonzero and less than 5, calls another routine, processes color data by calling yet another routine with specific parameters, then clears a table of 32 words via a dbra loop.
- `process_and_clear_color_table`: Calls another routine to process color data, then calls a second routine with counters in d5 and d6 set to 2.
- `swap_registers_fill_hardware`: Sets a flag byte at offset 107 of the structure in a4 to 1, then swaps pairs of long values stored at offsets 120 through 127 of that structure.
- `search_byte_sequence`: Scans a byte sequence pointed to by a0 for the target value in d1, incrementing an index each iteration.
- `clear_display_buffers`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.
- `handle_input_state`: Calls another routine with a pointer to offset 146 of the structure in a4, then reads bit 7 of the CIAA_PRA hardware register.
- `accumulate_bitmask_from_register`: Loops twice, each time reading a 16-bit word from offset 12 of the structure in a6 and masking it with 771, then ORs a specific constant into an accumulator d1 based on which of eight possible masked values is matched.
- `decode_bitstream_to_buffer`: Decodes a variable-length Huffman-coded bitstream read backwards from a source pointer, using a lookup table at a PC-relative address, and stores decoded bytes into an output buffer growing downward.
- `process_hunk_entry`: Processes a hunk entry by validating its type, updating its value, and copying data from a lookup table based on the processed value.
- `decrypt_data_block`: Processes a block of data by performing byte substitutions using a lookup table, then advances pointers through multiple iterations of this operation.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `shuffle_bytes`: Reads pairs of bytes from a buffer and swaps their positions using values from a lookup table, processing a specified number of iterations.
- `initialize_graphics_data`: Sets up graphics-related parameters in a data structure pointed to by a6, including offsets, dimensions, and flags based on input values from a0, then updates pointers and calculates derived values for rendering.
- `initialize_alternate_graphics_data`: Initializes a graphics data structure pointed to by a6 using a descriptor in a0, computing a stride value at offset 88 as width times 192 plus height (multiplier of 3 shifted left by 6) and storing it alongside dimensions copied from the descriptor.
- `compute_sprite_tile_layout`: Computes tile-grid offsets and sub-tile remainders from a sprite descriptor in a0, stores horizontal/vertical pixel offsets and tile counts into fields of the structure in a4, then loops four times writing per-row source pointers, destination pointers, dimensions, and control words into entries of the display structure in a6.
- `run_nested_delayed_subroutine_passes`: Saves registers, then tests a counter in d5; if positive and nonzero it multiplies by 4096 into d4 and runs an inner loop decrementing d4 while calling two subroutines each iteration.
- `step_color_fields_toward_target`: Loops over pairs of 16-bit values pointed to by a0 (source) and a1 (target), advancing through memory using strides in a2 and a3, for d7 iterations.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `reset_level_and_reinitialize_state`: Clears a 32-word table at a global address, resets multiple counters and flags within the structure pointed to by a4 (including offsets 184, 186, 202, 350), and conditionally branches based on timer values at offset 168 to either reinitialize sprite pointers or reset level state variables like coordinates at offset 20.
- `copy_tile_data_between_buffers`: Copies 27 bytes of data from two source tables into a destination indexed by a word at offset 162 of a structure in a4 (multiplied by 56), then copies 27 bytes back from that same destination into two other tables indexed by a word at offset 160.
- `update_position_values`: Updates position-related values in a structure by comparing against lookup table entries and modifying based on comparison results, with different paths for conditional checks on a flag at offset 173.
- `program_cia_b_timer_registers`: Writes the low and high bytes of its input to the CIA B timer registers and sets two further CIA B control registers.
- `update_buffer_pointers`: Updates two global pointers by adding calculated offsets and performs bitstream decoding operations on data from specific memory locations.
- `interpolate_byte_array_with_smoothing`: Walks through a byte array pointed to by a0 for a given length, and when consecutive bytes differ, computes a smoothed interpolation between them using unsigned subtraction with 128 bias.
- `fade_audio_volume_down_and_clear`: When a flag at offset 352 of a structure in a4 is nonzero, runs two nested delay loops (64 outer iterations of 8192 inner iterations each), decrementing a counter from 64 down to 0 and storing it at offset 348 of the same structure on each outer iteration.
- `fade_audio_volume_up_with_delay`: When a flag at offset 352 of a structure in a4 is nonzero, runs two nested delay loops (65 outer iterations of 8192 inner iterations each), incrementing a counter from 0 up to 64 and storing it at offset 348 of the same structure on each outer iteration.
- `decode_and_render_frame_block`: Scans a 128-byte table at offset 952 of a structure pointed to by a4 to find the next block index, then decodes 30 entries from a packed data area using Huffman decoding and interpolation helpers, converting two 16-bit values into ASCII digits stored in a buffer.
- `mute_audio_and_enable_dma`: Clears all four audio channel volume registers (AUD0VOL through AUD3VOL) to zero, then writes the value 15 to the DMACON register to enable audio and disk DMA channels.
- `advance_audio_pattern_index`: Saves all registers, loads a pointer from offset 160 of the structure in a4 into a0, increments a byte counter at offset 476 and compares it against a limit at offset 468; if below the limit it branches onward, otherwise it clears the counter to zero and jumps to a later section.
- `initialize_audio_channels`: Loads four pairs of pointers—each pair consisting of a structure offset (596, 624, 652, and 680 from a4) and one of the four Amiga audio channel register bases starting at a fixed address—and calls a setup subroutine for each pair.
- `dispatch_action_by_low_nibble`: Reads the low nibble of a byte at offset 3 of the structure in a6 and branches to one of five handler fragments based on whether the value is 14, 13, 11, 12, or 15; if none match it returns.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_table_entry_against_value`: Doubles a word in d0 to form an index, loads a 16-bit value from offset 16 of a structure in a6 into d1, then loops up to 36 times reading words from a table at offset 184 of a structure in a4.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_audio_channels_from_pattern`: Computes a pattern offset by reading a byte index from the structure in a4 at offset 465 into a table pointer, shifts it left by 10 and adds a word from offset 466, then clears the word at offset 470.
- `process_command_entry_dispatch_2`: Reads a command entry from a table indexed by d1, decodes a type nibble pair from its first two bytes, and if nonzero looks up a descriptor in a table at offset 472 of the structure in a4 and a data record indexed by type times 30 from the table in a3, storing a pointer, speed (computed by multiplying a signed value by a factor at offset 348 of a4 and shifting right by 6), position, and size fields into the entry.
- `process_command_entry_dispatch`: Updates a pointer field at offset 10 of the structure in a6 by adding d3, copies a word from a table indexed by d4 into offset 14, and stores the word at offset 18 into the output structure in a5.
- `configure_dma_and_dispatch_command`: Masks a word at offset 16 of the structure in a6 with 4095, writes the word from offset 20 into the DMACON register, and copies data fields to the target structure pointed to by a5.
- `update_audio_dma_and_pattern_index`: Runs two delay loops of 300 iterations each, then writes a word from offset 470 of a structure in a4 with bit 15 set to the DMACON register.
- `mask_and_compare_counter_value`: Reads a word from the address in a6, masks it with 4095, and stores the result back to offset 24 of the same structure.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `update_position_with_direction`: Reads a direction byte from offset 3 of the structure in a6, stores it at offset 23 and clears offset 3.
- `clamp_value_to_minimum`: Subtracts a word in d0 from the word at offset 16 of the structure in a6, then compares the word at offset 24 against that result; if the value at offset 24 is smaller it stores it into offset 16 and clears offset 24, otherwise it writes the word at offset 16 to offset 6 of the structure in a5.
- `compute_phase_offset_from_table`: Reads a byte from offset 3 of a structure in a6 and stores it at offset 26 if nonzero.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_entity_action_nibble`: Reads the low nibble of a command byte at offset 2 of the structure in a6 and branches to one of five action handlers (idle, position decrement with clamping, direction update, movement with phase offset, or table lookup).
- `update_speed_from_nibble_field`: Reads the high nibble of a byte at offset 3 of the structure in a6; if nonzero, adds it to a 16-bit counter at offset 18, clamps it at 64, then multiplies by a word at offset 348 of the structure in a4 and shifts right by 6, storing the result back into both the counter and a word at offset 8 of the structure in a5.
- `decrement_counter_clamped_zero`: Subtracts the low nibble of a parameter byte from a 16-bit counter, clamps the counter at zero, and copies it to an output field.
- `subtract_and_clamp_word`: Subtracts a byte from a word, clamps the result to a minimum threshold, and stores the lower twelve bits of the result into a global variable.
- `add_and_clamp_word`: Adds a byte to a word, clamps the result to a maximum threshold, and stores the lower twelve bits of the result into a global variable.
- `dispatch_command_by_nibble`: Reads the low nibble of a byte at offset 2 of the structure in a6 and branches to one of five handler fragments based on whether the value is 14, 13, 11, 12, or 15; if none match it returns.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts the memory at an offset from a4, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a4, then inverts the memory at an offset from a4, then returns.
- `clamp_byte_and_scale_output`: Compares the byte at offset 3 of the structure in a6 with 64; if greater, clamps it to 64.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then returns.

### Diabolik 03 - La Fuga (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:CMX-DIAB3#unpacked

- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `init_music_sample_table`: Searches a byte table of up to 128 entries for the smallest value, then builds a pointer table by linking zeroed entries to sample start addresses indexed from a second table.
- `clear_audio_volumes_enable_dma`: Clears the four Amiga audio channel volume registers (AUD0VOL through AUD3VOL) to zero, then writes 15 to DMACON to enable DMA channels, and returns.
- `update_audio_channels_and_sprites`: Increments a global frame counter, wraps it to zero at a limit, then for each of four entity slots calls a sub-routine to process sprite descriptors stored in chip memory at addresses starting from the audio DMA channel base.
- `process_display_list_entity`: Reads a four-byte entity entry from a command list indexed by d1, looks up its graphics type in a 30-byte-per-entry table via a pointer table, and computes sprite dimensions and data address.
- `apply_audio_period_slide_vibrato`: Compares target and current periods, applies upward or downward slides, computes table-based vibrato, and writes the resulting period through a5.
- `dispatch_entity_command`: Dispatches entity commands via a type nibble at offset 2 of the structure in a6, handling movement with wrapping (offset 16 clamped between 113 and 856), velocity-based scrolling (offset 18 clamped to 64), CIAA_PRA bit manipulation, and speed or timer parameter storage into offsets 3 through 27.
- `open_graphics_lib_and_init`: Saves all registers, calls another routine, then opens two libraries via the system base in a6 and loads resource data into memory using offsets stored in a table at a4.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `initialize_display_bitplane_layout`: Opens a graphics library via the system base, loads two resource files into memory, then configures display bitplanes by setting dimensions (320x280) and iterating through plane data with vertical blank synchronization.
- `initialize_display_and_wait_vblank`: Opens graphics and intuition libraries, creates a screen and window, loads RGB color palette via LoadRGB4, sets up bitplane pointers, then enters a loop of 60 iterations that waits for vertical blank by polling VHPOSR at address a fixed address until the value equals -2 (fe), calling an audio update routine and a graphics library function each frame.
- `frag_cmpi_bne_bsr_btst_beq_dbra_rts_2`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d7, then returns.
- `open_graphics_library_and_init`: Saves all registers, writes 32 to COPJMP1, calls two subroutines, then uses exec Forbid, OpenLibrary for graphics.library, and Permit; it patches a library node by saving the original next pointer at offset 50 of the library structure and replacing it with a local address, resets DMACON to zero, calls another subroutine, restores the saved library pointer, closes the library, and restores registers.
- `frag_cmpi_bne_jsr_btst_rts_2`: Short code fragment that compares a fixed memory address with 240, then branches if the last result was not zero, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `fill_audio_period_table`: Writes a starting value of 2072 into four consecutive 8-byte entries in a global table at offsets 2 and 6 of each entry, incrementing the value by 10240 between successive entries, producing four pitch or period values for audio playback.

### Di#unpacked

- `open_libraries_init_task`: Saves the stack pointer, finds the current task and sets its priority to -1, then opens dos.library and graphics.library, returning early if either fails.
- `clear_word_table_and_set_flags`: Clears the 16-bit words at offsets 396 and 398 of a global data structure pointed to by a4, then stores decimal value 160 into offset 150 of the structure in a6.
- `frag_lea_move_ori_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then does the same 3 steps again, then returns.
- `cleanup_and_exit`: Performs system cleanup operations including closing libraries, removing interrupt servers, clearing global variables, and executing several library calls to free resources before returning.
- `frag_bsr_move_moveq_movea_bra`: Short code fragment that calls another routine, then copies 3840 to d0, then loads 2 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_2`: Short code fragment that calls another routine, then copies 240 to d0, then loads 3 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_moveq_movea_bra`: Short code fragment that calls another routine, then loads 15 into d0, then loads 4 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_3`: Short code fragment that calls another routine, then copies 3855 to d0, then loads 5 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_bsr_move_moveq_movea_bra_4`: Short code fragment that calls another routine, then copies 4080 to d0, then loads 8 into d1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_move_lea`: Short code fragment that copies d1 to a fixed memory address, then copies a0 to a fixed memory address, then loads the address of the memory at an offset from a6 into a0, then loads the address of a location in the code into a1.
- `frag_move_clr_jmp`: Short code fragment that copies d0 to the memory at a0, then clears the memory at a0, then jumps to the address in a1.
- `frag_movem_rts`: Short code fragment that copies several registers to or from memory, then returns.
- `frag_move_rte_5`: Short code fragment that copies 7 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_6`: Short code fragment that copies 1920 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_7`: Short code fragment that copies 6144 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_8`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns from the exception.
- `read_joystick_and_configure_timer_2`: Saves all registers, reads the CIAA serial data register, inverts and rotates it right by 1, then stores the result at offset 106 of the structure in a1.
- `tick_frame_timers_and_dispatch`: Saves all registers, loads the custom base into a6 and copies a1 into a4, then increments a frame counter at offset 158, decrements a byte at offset 107 if nonzero, and manages a sub-tick counter at offset 118 that reloads to 8 and cycles a phase counter at offset 116 modulo 4.
- `tick_timers_and_advance_frame_counter`: Calls another routine, then if a word at offset 196 of the structure in a4 is zero, adds the unsigned word at offset 208 to three position fields at offsets 198, 202, and 206.
- `allocate_chip_memory_buffers`: Allocates ten chip memory blocks of varying sizes (an address, 70000, 40000, 40000, 32608 repeated four times, 3200, 3292, and 27500 bytes) using AllocMem with MEMF_CHIP flags, storing each returned pointer offset by the header size into global variables or a table at a global address.
- `free_memory_and_initialize_structure`: Frees up to eleven previously allocated memory blocks via exec.FreeMem, adjusting pointers back by 32 or 64 bytes where needed, then clears a 346-byte structure in a4, copies character data and bitmap pointers into it, installs six function pointers at offsets 260 through 280, and calls numerous subroutines to complete initialization including sprite setup, frame rendering, and screen configuration.
- `clear_and_fill_struct_2`: Clears a 16-element array of longwords at offset 208 of the structure in a6, then fills a 200-element array of longwords at offsets 132 and 128 of the same structure with a fixed address values.
- `clear_and_copy_entry_data`: Clears two 34-byte arrays starting at global addresses by writing zero bytes in a loop.
- `initialize_structure_fields_from_table`: Reads a longword from offset 12 of a global table and stores it at offsets 0, 20, and 24 of the structure in a4, then sets multiple byte and word fields with constants (8, 10, 12, 200, 65535, 15, 1) and copies additional words and longwords from the table into fields at offsets 170, 180, 186, 208, 210, 212, 216, and 218.
- `copy_word_arrays_2`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `initialize_frame_and_render`: Clears a 32-entry word table, loads pointers from globals into offsets 124 and 120 of the structure in a4, sets up a parameter block, calls a rendering routine via pointer at offset 120 plus 20500, writes returned fields back to offsets 12, 168, 10, 166, 195, and 198.
- `format_character_digit_2`: Formats a digit from a source value into ASCII character representation with special handling for values exceeding a threshold, then writes the result to a memory location.
- `decode_bitstream_with_swap_fallback`: Begins with an rts making it unreachable by fall-through; when jumped into, loads a pointer from offset 120 of the structure in a4, calls a decompression routine with d1 cleared, advances the pointer by the returned size, then loads another pointer from offset 120 plus 64 bytes and calls through it as a function pointer, finally copying two global words to offsets 124 and 120 of the structure in a4.
- `frag_move_lea_clr_bsr_adda_rts_2`: Short code fragment that copies 38746 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then adds d1 to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_6`: Short code fragment that copies 41672 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_8`: Short code fragment that copies 41648 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_9`: Short code fragment that copies 41656 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_10`: Short code fragment that copies 41664 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_11`: Short code fragment that copies 41680 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_12`: Short code fragment that copies 41696 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `decode_bitstream_from_global_pointer`: Loads a pointer from a PC-relative global location and branches to rts if it is zero; otherwise adjusts the pointer back by 32 bytes, calls a decompression routine with d1 cleared, advances the pointer by the returned size, loads another pointer from the same global, and calls a second routine with both pointers.
- `frag_move_movea_lea_clr_bsr_adda_rts_2`: Short code fragment that copies 41570 to d0, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then clears d1, then calls another routine, then adds d1 to a0, then copies a location in the code to a1, then calls another routine, then returns.
- `validate_sprite_coordinate_data_2`: Checks two sprite structures for negative values, zero flags, and range limits between 384 and 65471; when a coordinate fails validation and differs from its global variable, updates the variable and calls two helper routines to load pointer offsets.
- `load_pointer_with_offset_2`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a global table at either offset 24 or offset 84 depending on whether a byte at offset 14 is zero, adds the global base address to form an absolute pointer, then clears the byte field at offset 8.
- `init_pointer_from_second_table`: Checks if the pointer field at offset 16 of the structure in a5 is zero, and if so selects an offset from either byte 24 or byte 88 of a global table depending on whether the byte at offset 14 of the structure is zero, reads that offset value, adds the global table base address to form an absolute pointer stored back at offset 16, then clears the byte at offset 8 of the structure.
- `convert_coordinate_to_ascii_2`: Converts coordinate values into ASCII characters by applying bit shifts, adding constants, and handling overflow conditions for both high and low nibbles.
- `update_frame_pointer_and_decode`: Reads a global pointer, adds 64 to it, and stores the result at offset 102 of the structure in a4; then loads the original global pointer into a0, calls a decompression routine with d1 cleared, advances a0 by the returned size, loads the updated pointer from offset 102 into a1, and calls a second routine.
- `compare_and_update_character_2`: Compares source values with current character data, updates the character when differences are detected, and performs bitstream decoding operations for multiple data sets.
- `frag_bclr_addi_bset_bchg_btst`: Short code fragment that clears bit d4 of the memory at a1 (advancing a1), then adds 4095 to the memory just below a6 (moving a6 down), then sets bit d7 of the memory at a1 (advancing a1), then clears bit d6 of d4, then flips bit d4 of d2, then tests bit d2 of the memory at a2.
- `initialize_level_and_check_state`: Calls two routines to load sprite or tile data from tables, stores pointers into the structure at a6 offsets 128 and 136, then checks fields at offsets 106, 168, 198, 206, 193, and 194 of the structure in a4 to decide whether to reset a countdown byte at offset 192 and call a series of update subroutines.
- `toggle_and_countdown_flag`: Tests the byte at offset 179 of the structure in a4; if zero and the byte at offset 106 equals 64, it toggles bit 0 of the byte at offset 178 via XOR with 1, calls another routine, then stores 2 into offset 179.
- `initialize_game_data_2`: Calls several subroutines to set up audio and animation state, then clears multiple fields in the structure at a4 (offsets 202, 198, 206, 166, 168, 172, 173) and sets flags at offsets 350, 186, and 196 to 1.
- `load_word_pair_from_tables`: Reads a signed byte from offset 178 of the structure in a4, sign-extends and doubles it for indexing, then loads two words from two separate global tables using that index into offsets 32 and 34 of the structure.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then calls another routine, then returns.
- `process_pixel_data_2`: Loops over 16-bit pixel values reading from a source array and writing to a destination array, extracting three nibbles from each word, summing them and dividing by 3 to compute an average, then applying different bit-shift and mask operations based on a mode value in d7 before storing the combined result.
- `check_table_and_update_display_state_2`: If the flag at offset 184 of the structure in a4 is nonzero, sets offset 140 to -2 and calls another routine, then clears a 400-byte table starting at a fixed address.
- `frag_btst_andi_subi_addi_2`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then adds 7 to d6.
- `decrement_counter_and_refresh_display_2`: If the countdown byte at offset 194 of the structure in a4 is nonzero, decrements it, saves display fields at offsets 140 and 142, sets them to temporary values, then loops dividing a value at offset 166 by 10 and calling another routine once per digit, before restoring the saved display fields.
- `decrement_counter_and_draw_sprites`: Decrements a byte at offset 193 in the structure pointed to by a4 if nonzero, saves words at offsets 140 and 142 setting them to 15 and -1, then calls the sprite layout routine twice with different pixel offsets (d6=284, d7=60 or 192 depending on whether offset 2 is below 110).
- `run_repeated_sub_calls_with_countdown_2`: Checks that a byte at offset 178 in the structure pointed to by a4 is zero, saves two words at offsets 140 and 142, sets them to 15 and -1, calls the sprite layout routine once with d6=20 and d7=24 (or 168), then reads a short from offset 170, clamps it between 0 and 9, and loops calling the sprite layout routine that many times with adjusted offsets before restoring the saved words.
- `display_countdown_timer_digits_2`: Decrements a byte at offset 192 in the structure pointed to by a4, then if a global value is nonzero, sets words at offsets 142 and 140 to -1 and 15, computes a remaining time from a constant minus a longword at offset 198 divided by 6000, extracts tens and units digits, and calls the sprite-drawing routine multiple times to render each digit pair.
- `check_collision_and_update_2`: Iterates through a table of 4-word entries starting at a global array until finding an entry whose first word matches a value at offset 160 in the structure pointed to by a4, whose fourth word matches a value at offset 22, and whose third word falls within a range centered on a computed position.
- `frag_move_lea_st_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a4 into a0, then sets an indexed entry from a0 to all ones, then copies the top of the stack to a0, then returns.
- `find_active_slot_and_dispatch`: Saves registers, then scans up to 16 entries starting from a given index in d0 or from zero if d0 is negative, checking a byte flag array at offset 312 of the structure in a4 for a nonzero entry.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `fill_byte_value_in_flag_array`: Reads a count from the first word pointed to by a0, then loops that many times checking whether a byte at offset 2 of each entry matches a word at offset 160 in the structure in a4; when it matches, writes the value 8 into consecutive bytes of a global array starting at an index from offset 3 of the entry, repeating for a count from that same field.
- `write_two_byte_values_per_entry`: Reads a count from the first word pointed to by a0, then loops checking whether a byte at offset 2 of each entry matches a word at offset 160 in a4; on match it writes value 253 into consecutive bytes of a global array at an index from offset 3, and also writes a second byte from offset 2 of the entry into the same array shifted back by 20 positions.
- `set_flag_and_store_word_value`: Reads a count from the first word pointed to by a0, then loops checking whether a word at offset 2 of each entry matches a word at offset 160 in a4; on match it writes value 8 into a byte of a global array indexed by the word at offset 3, and if a word at offset 4 is not -1, stores that word into a second global table at twice the index.
- `process_entries_and_dispatch_handler`: Reads a count from the buffer in a0 and decrements it, then loops over entries comparing each entry's first word against offset 160 of the structure in a4.
- `frag_cmpi_bne_move_dbra_lea_bra`: Short code fragment that compares an indexed entry from a1 with 146, then branches if the last result was not zero, then copies d2 to an indexed entry from a1, then loops back while counting down d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d6, then jumps to another point in the code.
- `store_computed_byte_at_two_offsets`: Reads a count from the first word pointed to by a0, then loops checking whether a byte at offset 3 of each entry matches a word at offset 160 in a4; on match it reads a byte from offset 2, adds 192 to it, and stores the result into two consecutive bytes of a global array indexed by the word at offset 3.
- `store_bytes_then_fill_word_table`: Reads a count from the first word pointed to by a0, then for each entry checks whether a byte at offset 3 matches a word at offset 160 in a4; on match it stores a computed byte (offset 2 plus 192) into two consecutive positions of a global array, then processes a sub-count from the next word to fill entries in a second global word table.
- `frag_lea_move_asl_adda_dbra_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 2, then adds d0 to a0, then loops back while counting down d6, then jumps to another point in the code.
- `dispatch_event_handler`: Saves registers d7 and a5 along with words at offsets 140 and 142 of the structure in a4, reads two bytes from the buffer in a0 into d0 and d7, calls a dispatch routine, then restores the saved words.
- `update_word_table_then_byte_array`: Processes two sequential sections from the data in a0: first, for each entry whose word at offset 2 matches a word at offset 160 in a4, stores a word from offset 4 into a global word table indexed by twice the value at offset 3; then for each entry in the second section whose byte at offset 2 matches that same word, stores a byte from offset 3 into a global byte array.
- `initialize_first_lookup_table`: Calls a helper routine with a data pointer and source address, then clears 16 longword entries in a local lookup table to zero.
- `initialize_second_lookup_table`: Calls a helper routine with a different data pointer and source address than the first table variant, then clears 16 longword entries in a separate local lookup table to zero.
- `dispatch_type_one_entries`: Loops over 16 entries in a pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_and_process_entry`: Validates entry data by checking whether the word at offset 4 of the entry in a0 is non-negative and within bounds from a byte table at offset 296 of the structure in a4, returning early if so.
- `dispatch_type_two_entries`: Loops over 16 entries in the same pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_range_and_copy_arrays_2`: Reads a long from the entry in a0 and checks whether it plus three times the word at offset 208 of the structure in a4 falls within bounds defined by the field at offset 198, returning if out of range.
- `dispatch_type_three_entries`: Loops over 16 entries in the same pointer table indexed by four times the loop counter, skipping null pointers.
- `validate_and_execute_entry_2`: Checks that the flag at offset 10 of the structure in a4 is zero, then validates five words from the entry in a0 against fields at offsets 160, 0, 2, and 4 of the structure, returning early on any mismatch.
- `initialize_sprite_parameters_2`: Initializes sprite parameters by reading values from a structure, calling routines to process animation data, and setting specific byte values in the structure to configure sprite behavior.
- `clear_color_lookup_table_2`: Calls another routine to process data using parameters loaded into registers d5 through d7, then clears a table of 32 words at a fixed global address by writing zero to each entry in a loop counting down from 31.
- `fill_two_buffers_with_ones`: Saves registers on the stack, then loads two pointers from offsets 132 and 128 of the structure in a4.
- `set_clear_flags_and_counters`: Sets a bit flag in a structure, initializes a counter field, and performs conditional checks on another field to either set or clear flags and counters based on specific byte values.
- `resolve_entity_screen_position`: Checks two entity structures for collision via a helper; if no collision, increments a counter at offset 10 of the structure in a4 and upon reaching four, selects a random value and applies position offsets from lookup tables to the X and Y coordinates at offsets 0 and 2.
- `compare_two_structures_and_set_flag`: For each of two structures pointed to by PC-relative addresses, checks validity conditions including a flag at offset 14, a type field against values 8 and 9, and a byte at offset 12 being at most 95; computes vertical distance from words at offsets 0 and 2 of the structure in a4 versus each candidate, requires it below 20, calls another routine to get a direction value, then computes horizontal distance.
- `check_pickup_conditions`: Checks that the type field at offset 8 of the structure in a5 equals 5, verifies position overlap between a4 and a5 within a distance from a lookup table indexed by a5 offset 24, confirms the flag at offset 177 of a4 is clear, then calls two subroutines to reject certain return values before adding scaled points from a5 offset 10 to a4 offset 168 and setting flags at offsets 193, 192, and 194.
- `update_sprite_position_from_table`: Checks conditions on the sprite structure in a5, increments a counter at offset 8, then reads indexed word values from tables pointed to by offset 20 and adds them to position fields at offsets 0 and 2.
- `frag_move_lsr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then returns.
- `find_sentinel_in_list`: Searches forward through a linked list starting at offset 20 of the structure in a5, comparing each node's first long word against the difference between offsets 16 and 20.
- `read_table_byte_by_index`: Computes an offset from d2 and d3, adds it to a base table pointer in a1, reads a byte into d2, and if the offset is at or beyond 384 reads a byte from offset 20 past the computed address into d3, otherwise clears d3.
- `resolve_entity_position_and_apply_offsets`: If d7 is nonzero, calls a helper to get a value and selects a base address of either decimal 112 or 440 depending on whether it is below 82.
- `process_entity_interaction_state`: Checks state flags at offsets 31, 28, 29, 30 of the structure in a4 to manage entity interactions and timers.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `lookup_sprite_id_from_coordinates`: Reads two 16-bit coordinate values from the structure pointed to by a4, converts one into a table index via a helper routine, then searches up to three byte-sequence tables for a matching entry and returns the corresponding sprite identifier (256, 260, or 264) in a1; if no match is found after also trying with an offset of 32 added to the first coordinate, it returns 232 in a1.
- `lookup_string_table_entry`: Reads two 16-bit values from the structure pointed to by a4, computes an index via a helper call, then sequentially searches up to three null-terminated string tables for a matching entry; if found, returns the address of the corresponding result slot.
- `frag_tst_bne_movea_move_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies 12 to a1, then copies 1 to the memory at an offset from a4, then calls another routine, then returns.
- `process_room_transition_input`: Checks if the room transition flag at offset 178 of the structure in a4 is clear and the counter at offset 170 is zero, setting the flag and loading a new room if so; otherwise processes directional input to scroll or move between rooms by adjusting coordinates at offsets 20 and 160, calling routines to load room graphics and data on a valid transition.
- `compute_table_offset_update_flags`: Reads two 16-bit values from offset 20 of the global structure, calls a validation routine, and loops subtracting 16 while the returned value equals -3.
- `copy_matched_record_data`: Searches a linked list pointed to by a1 for an entry whose first word matches the word at a0.
- `compute_table_index_and_copy_record`: Reads two 16-bit values from offset 20 of the structure in a4, calls a validation routine, and retries by subtracting 16 from the first value while the result equals -3; then computes a record index using the same shift-and-divide arithmetic as a sibling routine but passes different table base pointers (one at offset 0 and one at offset 2 of a global pointer) to the copy routine.
- `check_entity_collision_bounds`: Searches a table for an entry matching the value in d7, adjusts coordinate ranges based on a threshold comparison with offset 20 of a4, and iterates through potential collisions by calling a collision check routine.
- `update_entity_position_with_bounds`: Calls two subroutines, stores 200 at offset 164, decrements a counter at offset 180 and if it reaches zero sets offset 168 to 2048 then returns.
- `scan_forward_for_valid_entry`: Reads a word index from offset 0 and a second word from offset 2 of the structure in a4, then loops forward by 16 per iteration up to 320.
- `scan_backward_for_valid_entry`: Reads a word index from offset 0 and a search value from offset 2 of the structure in a4, then loops backward by subtracting 16 per iteration until the index is negative.
- `update_position_from_table`: Updates position coordinates based on velocity and boundary checks, modifying movement parameters and handling collision states through conditional logic and table lookups.
- `compare_and_update_values`: Compares word values from a structure with values from two tables, performs exchanges and comparisons between these values, and based on the results calls another routine multiple times while setting specific values to -1.
- `update_sprite_data_from_table`: Loads sprite-related data from a table using index values from a structure in a5, compares a byte value with a stored word at offset 4 of the target entry, and updates the word when different.
- `update_sprite_data_alternate`: Computes a pointer through a base at offset 102 of the structure in a4, reads a word from offset 2 of the target entry, shifts it left by 3 bits and stores the result at offset 182.
- `reset_and_process_color`: Checks a byte value at offset 175 of the structure in a4, resets it to zero if it is nonzero and less than 5, calls another routine, processes color data by calling yet another routine with specific parameters, then clears a table of 32 words via a dbra loop.
- `process_and_clear_color_table`: Calls another routine to process color data, then calls a second routine with counters in d5 and d6 set to 2.
- `swap_registers_fill_hardware`: Sets a flag byte at offset 107 of the structure in a4 to 1, then swaps pairs of long values stored at offsets 120 through 127 of that structure.
- `search_byte_sequence`: Scans a byte sequence pointed to by a0 for the target value in d1, incrementing an index each iteration.
- `clear_display_buffers`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.
- `handle_input_state`: Calls another routine with a pointer to offset 146 of the structure in a4, then reads bit 7 of the CIAA_PRA hardware register.
- `accumulate_bitmask_from_register`: Loops twice, each time reading a 16-bit word from offset 12 of the structure in a6 and masking it with 771, then ORs a specific constant into an accumulator d1 based on which of eight possible masked values is matched.
- `decode_bitstream_to_buffer`: Decodes a variable-length Huffman-coded bitstream read backwards from a source pointer, using a lookup table at a PC-relative address, and stores decoded bytes into an output buffer growing downward.
- `process_hunk_entry`: Processes a hunk entry by validating its type, updating its value, and copying data from a lookup table based on the processed value.
- `decrypt_data_block`: Processes a block of data by performing byte substitutions using a lookup table, then advances pointers through multiple iterations of this operation.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `shuffle_bytes`: Reads pairs of bytes from a buffer and swaps their positions using values from a lookup table, processing a specified number of iterations.
- `initialize_graphics_data`: Sets up graphics-related parameters in a data structure pointed to by a6, including offsets, dimensions, and flags based on input values from a0, then updates pointers and calculates derived values for rendering.
- `initialize_alternate_graphics_data`: Initializes a graphics data structure pointed to by a6 using a descriptor in a0, computing a stride value at offset 88 as width times 192 plus height (multiplier of 3 shifted left by 6) and storing it alongside dimensions copied from the descriptor.
- `compute_sprite_tile_layout`: Computes tile-grid offsets and sub-tile remainders from a sprite descriptor in a0, stores horizontal/vertical pixel offsets and tile counts into fields of the structure in a4, then loops four times writing per-row source pointers, destination pointers, dimensions, and control words into entries of the display structure in a6.
- `run_nested_delayed_subroutine_passes`: Saves registers, then tests a counter in d5; if positive and nonzero it multiplies by 4096 into d4 and runs an inner loop decrementing d4 while calling two subroutines each iteration.
- `step_color_fields_toward_target`: Loops over pairs of 16-bit values pointed to by a0 (source) and a1 (target), advancing through memory using strides in a2 and a3, for d7 iterations.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `reset_level_and_reinitialize_state`: Clears a 32-word table at a global address, resets multiple counters and flags within the structure pointed to by a4 (including offsets 184, 186, 202, 350), and conditionally branches based on timer values at offset 168 to either reinitialize sprite pointers or reset level state variables like coordinates at offset 20.
- `copy_tile_data_between_buffers`: Copies 27 bytes of data from two source tables into a destination indexed by a word at offset 162 of a structure in a4 (multiplied by 56), then copies 27 bytes back from that same destination into two other tables indexed by a word at offset 160.
- `update_position_values`: Updates position-related values in a structure by comparing against lookup table entries and modifying based on comparison results, with different paths for conditional checks on a flag at offset 173.
- `program_cia_b_timer_registers`: Writes the low and high bytes of its input to the CIA B timer registers and sets two further CIA B control registers.
- `update_buffer_pointers`: Updates two global pointers by adding calculated offsets and performs bitstream decoding operations on data from specific memory locations.
- `interpolate_byte_array_with_smoothing`: Walks through a byte array pointed to by a0 for a given length, and when consecutive bytes differ, computes a smoothed interpolation between them using unsigned subtraction with 128 bias.
- `fade_audio_volume_down_and_clear`: When a flag at offset 352 of a structure in a4 is nonzero, runs two nested delay loops (64 outer iterations of 8192 inner iterations each), decrementing a counter from 64 down to 0 and storing it at offset 348 of the same structure on each outer iteration.
- `fade_audio_volume_up_with_delay`: When a flag at offset 352 of a structure in a4 is nonzero, runs two nested delay loops (65 outer iterations of 8192 inner iterations each), incrementing a counter from 0 up to 64 and storing it at offset 348 of the same structure on each outer iteration.
- `decode_and_render_frame_block`: Scans a 128-byte table at offset 952 of a structure pointed to by a4 to find the next block index, then decodes 30 entries from a packed data area using Huffman decoding and interpolation helpers, converting two 16-bit values into ASCII digits stored in a buffer.
- `mute_audio_and_enable_dma`: Clears all four audio channel volume registers (AUD0VOL through AUD3VOL) to zero, then writes the value 15 to the DMACON register to enable audio and disk DMA channels.
- `advance_audio_pattern_index`: Saves all registers, loads a pointer from offset 160 of the structure in a4 into a0, increments a byte counter at offset 476 and compares it against a limit at offset 468; if below the limit it branches onward, otherwise it clears the counter to zero and jumps to a later section.
- `initialize_audio_channels`: Loads four pairs of pointers—each pair consisting of a structure offset (596, 624, 652, and 680 from a4) and one of the four Amiga audio channel register bases starting at a fixed address—and calls a setup subroutine for each pair.
- `dispatch_action_by_low_nibble`: Reads the low nibble of a byte at offset 3 of the structure in a6 and branches to one of five handler fragments based on whether the value is 14, 13, 11, 12, or 15; if none match it returns.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_table_entry_against_value`: Doubles a word in d0 to form an index, loads a 16-bit value from offset 16 of a structure in a6 into d1, then loops up to 36 times reading words from a table at offset 184 of a structure in a4.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_audio_channels_from_pattern`: Computes a pattern offset by reading a byte index from the structure in a4 at offset 465 into a table pointer, shifts it left by 10 and adds a word from offset 466, then clears the word at offset 470.
- `process_command_entry_dispatch_2`: Reads a command entry from a table indexed by d1, decodes a type nibble pair from its first two bytes, and if nonzero looks up a descriptor in a table at offset 472 of the structure in a4 and a data record indexed by type times 30 from the table in a3, storing a pointer, speed (computed by multiplying a signed value by a factor at offset 348 of a4 and shifting right by 6), position, and size fields into the entry.
- `process_command_entry_dispatch`: Updates a pointer field at offset 10 of the structure in a6 by adding d3, copies a word from a table indexed by d4 into offset 14, and stores the word at offset 18 into the output structure in a5.
- `configure_dma_and_dispatch_command`: Masks a word at offset 16 of the structure in a6 with 4095, writes the word from offset 20 into the DMACON register, and copies data fields to the target structure pointed to by a5.
- `update_audio_dma_and_pattern_index`: Runs two delay loops of 300 iterations each, then writes a word from offset 470 of a structure in a4 with bit 15 set to the DMACON register.
- `mask_and_compare_counter_value`: Reads a word from the address in a6, masks it with 4095, and stores the result back to offset 24 of the same structure.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `update_position_with_direction`: Reads a direction byte from offset 3 of the structure in a6, stores it at offset 23 and clears offset 3.
- `clamp_value_to_minimum`: Subtracts a word in d0 from the word at offset 16 of the structure in a6, then compares the word at offset 24 against that result; if the value at offset 24 is smaller it stores it into offset 16 and clears offset 24, otherwise it writes the word at offset 16 to offset 6 of the structure in a5.
- `compute_phase_offset_from_table`: Reads a byte from offset 3 of a structure in a6 and stores it at offset 26 if nonzero.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_entity_action_nibble`: Reads the low nibble of a command byte at offset 2 of the structure in a6 and branches to one of five action handlers (idle, position decrement with clamping, direction update, movement with phase offset, or table lookup).
- `update_speed_from_nibble_field`: Reads the high nibble of a byte at offset 3 of the structure in a6; if nonzero, adds it to a 16-bit counter at offset 18, clamps it at 64, then multiplies by a word at offset 348 of the structure in a4 and shifts right by 6, storing the result back into both the counter and a word at offset 8 of the structure in a5.
- `decrement_counter_clamped_zero`: Subtracts the low nibble of a parameter byte from a 16-bit counter, clamps the counter at zero, and copies it to an output field.
- `subtract_and_clamp_word`: Subtracts a byte from a word, clamps the result to a minimum threshold, and stores the lower twelve bits of the result into a global variable.
- `add_and_clamp_word`: Adds a byte to a word, clamps the result to a maximum threshold, and stores the lower twelve bits of the result into a global variable.
- `dispatch_command_by_nibble`: Reads the low nibble of a byte at offset 2 of the structure in a6 and branches to one of five handler fragments based on whether the value is 14, 13, 11, 12, or 15; if none match it returns.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts the memory at an offset from a4, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a4, then inverts the memory at an offset from a4, then returns.
- `clamp_byte_and_scale_output`: Compares the byte at offset 3 of the structure in a6 with 64; if greater, clamps it to 64.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then returns.

### CMX-DIAB3+#unpacked

- `frag_movem_lea_move_swap_bsr_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a0 to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `patch_trapdoor_vectors_and_joystick`: Patches two trapdoor handler slots with either a plain RTS or a jump-to-ROM trampoline based on bits 0 and 1 of a global flag, then reads the high byte of a joystick value from offset 10 of the structure in a6 to select one of five zones by range comparison, writing a sentinel into a table at offset 2136.
- `copy_font_glyphs_to_buffer`: Reads two character codes from the buffer in a0, subtracts 32 from each to index into an 8-byte-per-entry font table at a fixed PC-relative address, and copies 7 bytes per glyph into the destination buffer in a1 with a stride of 40 bytes between rows.
- `setup_coprocessor_and_clear_sprites`: Calls exec.Forbid, reads DMACONR into a global variable ORed with 33024, disables DMA by writing 16383 then 48064 to DMACON, calls a font-copying subroutine, sets the coprocessor instruction fetch address from a fixed table, zeroes BPLCON0, and clears seven sprite data entries in a loop.
- `copy_font_block_to_screen`: Reads a character code from a fixed PC-relative table, subtracts 32 to index into an 8-byte-per-entry font table, and copies 7 bytes per glyph into a destination buffer with a stride of 40 bytes.

### PL#unpacked (raw code file, load address unknown)

- `invoke_blitter_and_dispatch`: Saves registers d0-d7, a0-a3, and a5 on the stack, then loads a pointer from offset 288 of the structure in a4 and offsets it by negative 64.
- `process_dynamic_dispatch_2`: Reads a word value from a table using an index from a buffer, calculates an address offset, and executes a function pointer through a jump table before returning.
- `dispatch_with_pointer_offset`: Adds twelve to its argument pointer in a0 and tail-calls another routine, acting as a thin dispatch wrapper that shifts the structure pointer before delegating to the next handler.
- `process_conditional_data_entries`: Calls a helper routine, then checks the sign bit of a word at offset 6 of the structure in a1.
- `render_sprite_batch_entries`: Checks that a byte at offset 6 of the structure in a6 equals 255; otherwise returns immediately.
- `frag_move_movea_swap_rts`: Short code fragment that copies a0 to d0, then copies the memory at an offset from a4 to a2, then copies d0 to the memory at an offset from a2, then swaps the halves of d0, then copies d0 to the memory at a2, then returns.
- `check_point_in_zone_table`: Computes two screen coordinates by halving values at offsets 222 and 224 of the structure in a4, subtracting them from constants 160 and 73 respectively, and subtracting those results from the values at offsets 252 and 254.
- `lookup_and_test_map_byte`: Reads an index byte from the buffer in a0, uses it to look up a byte at offset 312 of the structure in a4, then reads the next byte from a0.
- `frag_lea_moveq_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads 0 into d0, then returns.
- `frag_st_moveq_rts`: Short code fragment that sets the memory at an offset from a4 to all ones, then loads 0 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `convert_number_to_string`: Saves registers, then converts a word value in d0 to decimal digits by repeatedly dividing by 10.
- `update_position_and_velocity`: Saves registers, copies the word at offset 256 of the structure in a4 to offset 258, then loads a new word from offset 10 of the structure in a6 into offset 256.
- `clamp_coordinates_to_bounds`: Compares current coordinates with calculated boundary values and updates the coordinates to stay within specified limits.
- `pack_coordinates_into_bitmaps`: Reads coordinate words from offsets 252 and 254 of the structure in a4, adds constants 8 and 16 respectively, and stores the low bytes into two four-byte tables at fixed PC-relative addresses.
- `compute_tile_coordinate_offsets`: Loops over a count read from offset 226 of the structure in a4, calling a helper routine four times per iteration with different pairs of coordinates and a stride value from offset 228.
- `calculate_direction_and_position`: Calculates directional and positional data based on coordinate differences, performs bit operations, and stores results in a structure.
- `update_status_byte`: Reads a word value from a memory location and stores it at offset 136 of a structure in a6, then stores a pointer value at offset 128 of the same structure.
- `manage_collision_states`: Saves eight data registers and address registers to the stack, initializes a counter register to zero, checks if a word value at a specific offset is zero and branches if so, tests a byte value in a structure with the counter as an offset and branches if not zero, reads values from a table using pointer arithmetic, and processes collision-related data through a loop.
- `test_input_and_loop_sprite_calls`: Tests whether the word in d2 is zero and exits if so, otherwise stores its low byte into a global variable at offset 107 of the structure pointed to by a4.
- `process_collision_with_delay_loop`: Saves a5, tests bit 6 of a flag byte at offset 2 of the structure in a6 and exits immediately if set.
- `execute_delayed_multi_call_loop`: Saves registers d0-d7 and a0-a3/a5, then tests the word in d5: if negative or zero it skips to a simpler path that repeatedly calls another routine while decrementing d6; otherwise it multiplies d5 by 4096 and runs nested loops calling two routines per iteration before also calling a third routine for each remaining d6 count.
- `adjust_color_values_toward_target`: Loops d7+1 times over paired 16-bit words pointed to by a0 (source) and a1 (target), advancing each pointer by a2 and a3 respectively.
- `check_and_set_flag`: Checks a byte value at offset 107 of a structure in a4, sets it to 1 if zero, then repeatedly checks if the same byte equals itself until it becomes zero.
- `process_string_with_callback`: Processes a string by executing callback functions for each character, with conditional logic based on string length and character values.
- `compute_sprite_tile_parameters`: Decomposes input values into tile indices and offsets, stores computed parameters at offsets 136 and 138 of the structure in a4, then loops over sprite rows writing display attributes, source pointers, and position data into a sprite entry pointed to by a6.
- `update_position_data`: Processes position and movement parameters from input registers and updates several global variables with computed values.
- `initialize_render_data`: Sets up rendering coordinates and data structures based on input parameters, including boundary calculations and bit flag manipulations.
- `handle_input_state_2`: Calls a helper routine with a pointer to offset 146 of the structure in a4, then reads bit 7 of CIAA_PRA; if that bit is set it clears the byte at offset 146 and returns zero in d1, otherwise if bit 0 of offset 149 is clear or the byte at offset 146 is already nonzero it sets that byte to minus one, and returns a status code in d1.
- `translate_event_add_offset`: Masks the 16-bit value at offset 12 of the structure in a6 with 771, maps the result through a lookup table to an index (1–8), then adds two word-sized offsets from a second table to the fields at offsets 252 and 254 of the structure in a4, and calls another routine.
- `update_position_data_2`: Processes coordinate differences and updates position-related data in a structure, including boundary checks and bit flag manipulations.

### SC#unpacked (raw code file, load address unknown)

- `initialize_game_state`: Sets up initial game state by configuring two data tables at offsets 124 and 128 of structures in a4 and a6, then enters a main loop that reads collision data via a subroutine call, checks input codes at offset 106 of the structure in a4 against specific values, and updates position counters d4 and d5 with wrapping arithmetic.
- `initialize_collision_data`: Sets a global word variable at offset 140 of the structure in a4 to 7, clears the adjacent word at offset 142, then loops four times reading two words from a table via pointer arithmetic and calling another routine for each entry before returning.
- `frag_bsr_moveq_btst_bne_rts`: Short code fragment that calls another routine, then loads 0 into d1, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then loads 1 into d1, then returns.
- `map_input_to_value`: Maps input values to specific return values through a series of comparisons, returning different constants based on matching conditions in a lookup table.
- `process_collision_data`: Processes collision-related coordinates and updates global variables with computed values based on input parameters and bitwise operations.
- `frag_move_add_bcs_eori_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is set, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
