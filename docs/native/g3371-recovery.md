# Game 3371 (diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03371). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (980418 top-level bytes in 335 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 48 of 48 units identical (bytes and relocations), 227 raw-word lines |
| Functions named and described | pass, 501 of 501 named (0 author symbols), 501 of 501 described (134 by rule, 300 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2061 of 2074 (99.37%) |
| Recovered without load address (counted in proof 1, flagged) | 103380 bytes, 38 functions |
| Independent decoder cross-check (Ghidra against capstone) | 17288 of 17296 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 78867 |
| code | 28768 |
| data | 828267 |
| padding | 34788 |
| unused | 9728 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:cd | 2 | 494 | 12 |
| AD | 2 | 26 | 1 |
| CMXD4 | 4 | 273 | 10 |
| Di | 2 | 267 | 8 |
| IX | 12 | 806 | 37 |
| Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 770 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 455 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 62 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 59 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2080 | 67 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1734 | 49 |
| Di#unpacked | 2 | 6677 | 181 |
| CMXD4#unpacked | 1 | 770 | 20 |
| Pl#unpacked (raw code file, load address unknown) | 1 | 1850 | 31 |
| SC#unpacked (raw code file, load address unknown) | 1 | 456 | 7 |
| Intro#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| fintroppo#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| 4#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |

## Cases handled

- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COD/Pl: PowerPacker Data (xfd)-packed, unpacked with ancient (4316 -> 18196 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COD/SC: PowerPacker Data (xfd)-packed, unpacked with ancient (9248 -> 35152 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FIL/HLP: PowerPacker Data (xfd)-packed, unpacked with ancient (56 -> 64 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FIL/FRS: PowerPacker Data (xfd)-packed, unpacked with ancient (964 -> 1528 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FNT/TXT: PowerPacker Data (xfd)-packed, unpacked with ancient (1204 -> 3036 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FNT/Intro: PowerPacker Data (xfd)-packed, unpacked with ancient (3832 -> 7592 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FNT/Gene: PowerPacker Data (xfd)-packed, unpacked with ancient (968 -> 2784 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FIN/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (15992 -> 51480 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/FIN/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (9504 -> 35992 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/01: PowerPacker Data (xfd)-packed, unpacked with ancient (6528 -> 9684 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/03: PowerPacker Data (xfd)-packed, unpacked with ancient (8536 -> 10000 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/06: PowerPacker Data (xfd)-packed, unpacked with ancient (7220 -> 9682 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/07: PowerPacker Data (xfd)-packed, unpacked with ancient (2300 -> 8148 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/08: PowerPacker Data (xfd)-packed, unpacked with ancient (2588 -> 3694 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/10: PowerPacker Data (xfd)-packed, unpacked with ancient (2936 -> 8882 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/0B: PowerPacker Data (xfd)-packed, unpacked with ancient (8780 -> 10746 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/0C: PowerPacker Data (xfd)-packed, unpacked with ancient (4296 -> 6252 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/0E: PowerPacker Data (xfd)-packed, unpacked with ancient (4556 -> 8012 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INS/0F: PowerPacker Data (xfd)-packed, unpacked with ancient (15548 -> 15806 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INT/Ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (18488 -> 31880 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INT/vid1: PowerPacker Data (xfd)-packed, unpacked with ancient (5724 -> 22960 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INT/vid2: PowerPacker Data (xfd)-packed, unpacked with ancient (5472 -> 22960 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INT/vid3: PowerPacker Data (xfd)-packed, unpacked with ancient (8600 -> 34408 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STN/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (16756 -> 62540 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STN/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (27668 -> 66304 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COR/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (11052 -> 33760 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/usa_corda: PowerPacker Data (xfd)-packed, unpacked with ancient (732 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/Diabolik: PowerPacker Data (xfd)-packed, unpacked with ancient (696 -> 6204 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/to_be_co: PowerPacker Data (xfd)-packed, unpacked with ancient (2112 -> 17468 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/trova_corda: PowerPacker Data (xfd)-packed, unpacked with ancient (352 -> 3132 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/st1: PowerPacker Data (xfd)-packed, unpacked with ancient (520 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/st2: PowerPacker Data (xfd)-packed, unpacked with ancient (600 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/st3: PowerPacker Data (xfd)-packed, unpacked with ancient (600 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/iniziale: PowerPacker Data (xfd)-packed, unpacked with ancient (696 -> 6204 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/ruba_3_seq: PowerPacker Data (xfd)-packed, unpacked with ancient (920 -> 8252 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/st4: PowerPacker Data (xfd)-packed, unpacked with ancient (552 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/entra museo: PowerPacker Data (xfd)-packed, unpacked with ancient (652 -> 6204 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MUS/st5: PowerPacker Data (xfd)-packed, unpacked with ancient (676 -> 5180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/ORO/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (14164 -> 32536 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/ORO/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (14376 -> 28176 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/QUA/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (22428 -> 69152 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/QUA/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (9052 -> 21344 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/USA/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (14460 -> 41194 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN09: PowerPacker Data (xfd)-packed, unpacked with ancient (264 -> 460 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/GameOver: PowerPacker Data (xfd)-packed, unpacked with ancient (488 -> 764 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN0A: PowerPacker Data (xfd)-packed, unpacked with ancient (672 -> 1308 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/logo: PowerPacker Data (xfd)-packed, unpacked with ancient (640 -> 3392 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/Intro: PowerPacker Data (xfd)-packed, unpacked with ancient (3688 -> 9000 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/fintroppo: PowerPacker Data (xfd)-packed, unpacked with ancient (3688 -> 9000 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN00: PowerPacker Data (xfd)-packed, unpacked with ancient (2176 -> 6660 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN01: PowerPacker Data (xfd)-packed, unpacked with ancient (1692 -> 3900 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN02: PowerPacker Data (xfd)-packed, unpacked with ancient (1012 -> 2012 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN03: PowerPacker Data (xfd)-packed, unpacked with ancient (1424 -> 3180 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN04: PowerPacker Data (xfd)-packed, unpacked with ancient (472 -> 816 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN05: PowerPacker Data (xfd)-packed, unpacked with ancient (124 -> 168 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN06: PowerPacker Data (xfd)-packed, unpacked with ancient (692 -> 1204 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN07: PowerPacker Data (xfd)-packed, unpacked with ancient (1780 -> 4332 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/AN08: PowerPacker Data (xfd)-packed, unpacked with ancient (124 -> 160 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/DEA/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (5500 -> 11148 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/DEA/ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (8064 -> 16176 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/UCC/Ucc0: PowerPacker Data (xfd)-packed, unpacked with ancient (2972 -> 11444 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/UCC/Ucc1: PowerPacker Data (xfd)-packed, unpacked with ancient (6612 -> 21572 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/01: PowerPacker Data (xfd)-packed, unpacked with ancient (468 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/02: PowerPacker Data (xfd)-packed, unpacked with ancient (496 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/03: PowerPacker Data (xfd)-packed, unpacked with ancient (492 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/04: PowerPacker Data (xfd)-packed, unpacked with ancient (444 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/05: PowerPacker Data (xfd)-packed, unpacked with ancient (508 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/06: PowerPacker Data (xfd)-packed, unpacked with ancient (520 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/07: PowerPacker Data (xfd)-packed, unpacked with ancient (396 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/08: PowerPacker Data (xfd)-packed, unpacked with ancient (528 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/09: PowerPacker Data (xfd)-packed, unpacked with ancient (448 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/10: PowerPacker Data (xfd)-packed, unpacked with ancient (508 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/11: PowerPacker Data (xfd)-packed, unpacked with ancient (480 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/12: PowerPacker Data (xfd)-packed, unpacked with ancient (512 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/13: PowerPacker Data (xfd)-packed, unpacked with ancient (468 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0A: PowerPacker Data (xfd)-packed, unpacked with ancient (496 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/14: PowerPacker Data (xfd)-packed, unpacked with ancient (312 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0b: PowerPacker Data (xfd)-packed, unpacked with ancient (468 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/15: PowerPacker Data (xfd)-packed, unpacked with ancient (408 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0c: PowerPacker Data (xfd)-packed, unpacked with ancient (468 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/16: PowerPacker Data (xfd)-packed, unpacked with ancient (360 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0d: PowerPacker Data (xfd)-packed, unpacked with ancient (436 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/17: PowerPacker Data (xfd)-packed, unpacked with ancient (372 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0e: PowerPacker Data (xfd)-packed, unpacked with ancient (520 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/18: PowerPacker Data (xfd)-packed, unpacked with ancient (416 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/0f: PowerPacker Data (xfd)-packed, unpacked with ancient (424 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/19: PowerPacker Data (xfd)-packed, unpacked with ancient (444 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/20: PowerPacker Data (xfd)-packed, unpacked with ancient (368 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/21: PowerPacker Data (xfd)-packed, unpacked with ancient (372 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/22: PowerPacker Data (xfd)-packed, unpacked with ancient (364 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/23: PowerPacker Data (xfd)-packed, unpacked with ancient (404 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1a: PowerPacker Data (xfd)-packed, unpacked with ancient (416 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/24: PowerPacker Data (xfd)-packed, unpacked with ancient (460 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1b: PowerPacker Data (xfd)-packed, unpacked with ancient (456 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/25: PowerPacker Data (xfd)-packed, unpacked with ancient (456 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/26: PowerPacker Data (xfd)-packed, unpacked with ancient (448 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1c: PowerPacker Data (xfd)-packed, unpacked with ancient (496 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/27: PowerPacker Data (xfd)-packed, unpacked with ancient (344 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1d: PowerPacker Data (xfd)-packed, unpacked with ancient (552 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/28: PowerPacker Data (xfd)-packed, unpacked with ancient (404 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1e: PowerPacker Data (xfd)-packed, unpacked with ancient (552 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/1f: PowerPacker Data (xfd)-packed, unpacked with ancient (552 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/29: PowerPacker Data (xfd)-packed, unpacked with ancient (472 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/30: PowerPacker Data (xfd)-packed, unpacked with ancient (468 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/31: PowerPacker Data (xfd)-packed, unpacked with ancient (424 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/32: PowerPacker Data (xfd)-packed, unpacked with ancient (440 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2a: PowerPacker Data (xfd)-packed, unpacked with ancient (444 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2B: PowerPacker Data (xfd)-packed, unpacked with ancient (416 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2C: PowerPacker Data (xfd)-packed, unpacked with ancient (380 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2D: PowerPacker Data (xfd)-packed, unpacked with ancient (500 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2E: PowerPacker Data (xfd)-packed, unpacked with ancient (548 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/MAP/2F: PowerPacker Data (xfd)-packed, unpacked with ancient (364 -> 1268 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/LOG/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (23784 -> 55680 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/ENT/Ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (16552 -> 60016 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/ENT/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (16332 -> 46376 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/ENT/Ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (21048 -> 49874 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/IMG/Cuore.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (572 -> 1328 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/IMG/Status.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (956 -> 3144 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/IMG/Clock.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (1464 -> 3248 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/IMG/Frames.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (40816 -> 95684 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/RON/ANI1: PowerPacker Data (xfd)-packed, unpacked with ancient (20652 -> 65100 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/RON/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (18168 -> 29184 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/RON/Ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (16052 -> 50582 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STA/1: PowerPacker Data (xfd)-packed, unpacked with ancient (19920 -> 32032 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STA/2: PowerPacker Data (xfd)-packed, unpacked with ancient (14956 -> 32032 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STA/3: PowerPacker Data (xfd)-packed, unpacked with ancient (15392 -> 32032 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STA/4: PowerPacker Data (xfd)-packed, unpacked with ancient (12048 -> 32032 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/ani1: PowerPacker Data (xfd)-packed, unpacked with ancient (10068 -> 32072 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani2: PowerPacker Data (xfd)-packed, unpacked with ancient (8160 -> 29296 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani3: PowerPacker Data (xfd)-packed, unpacked with ancient (4372 -> 13460 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani4: PowerPacker Data (xfd)-packed, unpacked with ancient (9928 -> 24648 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani5: PowerPacker Data (xfd)-packed, unpacked with ancient (7120 -> 18472 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani6: PowerPacker Data (xfd)-packed, unpacked with ancient (2904 -> 30792 bytes)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/INI/Ani7: PowerPacker Data (xfd)-packed, unpacked with ancient (12856 -> 27856 bytes)
- runtime segment an address: 515 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 31 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 37 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 25 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 390 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 270 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COD/Di: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 22312 -> 56324 bytes), 12 of 16 windows confirmed in reference RAM: recovered as a hunk executable
- Diabo4/COD/CMXD4: code lead from fmtread (52672 bytes, hunk exe), 11 of 12 windows confirmed in reference RAM at an address: recovered
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COD/Pl#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/COD/SC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/Intro#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/PLA/fintroppo#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- diabolik 04 - trappola d'acciaio (1993)(simulmondo)(it)[cr comax][t +1 comax]/Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:Diabo4/STA/4#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk04)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address, 1 call target
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 50 bytes, added as run-time units
- 4 never-loaded region(s), 85184 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Intro#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:cd

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_sprites_for_entity`: Computes sprite data pointers by adding fixed offsets (4, 216, 448) to the entity structure in a1 and stores them as word-encoded long values.
- `dispatch_sprite_commands_via_handler_2`: Calls a handler function through a5 multiple times with command code 720, passing parameters derived from offsets within the structure in a2 and addresses computed from tables.
- `dispatch_sprite_commands_via_handler`: Calls a function pointer in a5 with command code 720 and various parameters from the structure at a2, branching based on whether the returned value is zero or negative.
- `clear_byte_and_dispatch_callback`: If d4 is zero, computes an index from d2 shifted left by 2 and stores a zero byte at that offset in the buffer pointed to by a0.
- `load_tile_data_and_terminate`: Copies the value at (a1) into offset 12 of the structure in a1, then branches if nonzero.
- `initialize_object_fields_from_queries`: Calls a routine via a5 four times with different query codes (28, 32, 40) and pointer offsets from a2 to populate fields at offsets 16, 20, 24, and 28 of the structure in a1.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `query_tile_and_compare_heights`: Calls a routine via a5 with query code 48 using an adjusted pointer from a4.
- `scan_and_copy_tile_row_data`: Reads bytes from a tile buffer indexed through fields in a1, checking for the value 58 and writing 47 as a terminator when found.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### AD

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### CMXD4

- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `parse_hunk_segments_allocate_memory`: Parses Amiga hunk segment headers (type codes 996, 1002, 1003) from a data stream, allocating memory via AllocMem for each data segment and copying relocated longword values into the allocated blocks.
- `free_memory_and_check_version`: Decrements a counter in d1, using it as an index into a pointer table to compute a byte count.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `unpack_bitstream_into_buffer`: Pops a 32-bit value from the stack, extracts a shift count and byte count, then calls helper routines to read variable-length coded symbols from a bit source.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_multiword_value_right`: Performs a multi-word right shift: clears d1, shifts d5 right by d4 bits in a loop of d0+1 iterations, using roxl to propagate carry into d1.
- `read_hardware_register_trap`: Reads a 16-bit value from the hardware custom chip register at address c0d into d4, sets the upper two bits of d0 to one, executes a supervisor trap number six, then ORs the result in d0 into d1.
- `frag_bra_rts`: Short code fragment that jumps to another point in the code, then returns.

### Di

- `load_hunk_relocation_data`: Parses Amiga hunk headers by comparing tag values against 1004, 1003, and 1010 decimal, allocating memory via AllocMem for code hunks, copying longword data from the executable into allocated blocks, and freeing excess memory with FreeMem.
- `decrement_counter_and_restore_stack`: Decrements the 16-bit word in d1 by one in a loop until it reaches zero.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decode_rle_compressed_block`: Reads a length byte from the stack pointer in a0 and, if nonzero, calls a helper to decode a bit-packed offset; shifts a 32-bit value in d5 right by the decoded bit count and advances the output pointer in a3 by the high byte of that value.
- `frag_lsr_beq_rts_move_roxr_2`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_bits_right_accumulate`: Loops d0+1 times, shifting a 32-bit source in d5 right by the bit count in d4 and accumulating the extracted bits leftward into d1 via rotate-through-extend; when d5 becomes zero it pops a replacement long from the stack pointed to by a0.
- `read_hardware_register_and_trap`: Reads a 16-bit value from the custom chip register at address c0d into d4, sets bit 2 of d0 with an OR immediate, executes a software trap number 6, and then ORs the result in d0 into d1.

### IX

- `parse_command_line_and_init`: Allocates a 412-byte structure, opens dos.library (failing with an alert if unavailable), then parses command-line arguments by stripping trailing spaces, splitting on whitespace and tabs, handling double-quoted strings with escape sequences (*N for newline, *E for escape character 27), and building an argument vector.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start.
- `build_and_execute_dos_command`: Builds a command string by concatenating a template with a name argument, checks whether the name starts with a dot character, and if so constructs a longer command including a wait directive with timeout 1005 and an endcli redirected to NIL. It then executes the assembled command through DOS library calls, conditionally appending additional arguments based on flags from the input structure.
- `create_library_from_descriptor`: Takes a library descriptor pointer from the stack; if null it returns zero.
- `scan_ram_entries_for_names`: Allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above the control range into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Retrieves three 32-bit arguments from the stack.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `scan_string_then_forward_call`: Scans forward to the zero terminator of the first string argument, then passes that terminator pointer and the second argument to another routine.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_with_stack_argument_pointer`: Passes its two parameters on to another routine together with a pointer to a fixed offset in the caller's stack frame, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `format_string_and_checksum_buffer`: Calls exec.RawDoFmt with a format string and arguments from the stack to produce a formatted string into a 140-byte stack buffer.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Diabolik 04 - Trappola D'Acciaio (1993)(Simulmondo)(It)[cr Comax][t +1 Comax].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `forbid_tasks_and_initialize_display`: Calls exec.Forbid to block other tasks, writes 32 into the DMACON register to disable DMA channels, then calls a subroutine that patches trap vectors and updates display settings.
- `patch_trap_vectors_and_update_display`: Patches three trap-handler slots at chip RAM offsets 768, 800 and 832 with either RTS-only or custom handler bytes based on three flag bits in a global byte.
- `dispatch_display_mode_actions`: Tests several global word variables against the constant 3072 and branches to different action blocks based on which ones match.
- `copy_font_glyphs_to_destination`: Reads two character codes from the buffer in a0, subtracts 32 from each to index into a font table at absolute address an address, then copies 7 bytes per glyph to the destination in a1 with a stride of 42 bytes between rows.
- `open_graphics_library_setup`: Opens the graphics.library via exec.OpenLibrary using a PC-relative library name string, stores the returned handle into a global variable and also into a5.
- `copy_font_screen_to_vram_buffer`: Reads a table of character codes from a PC-relative source, subtracts 32 from each to index into the font data at absolute address an address, and copies 7 bytes per glyph to a destination buffer starting at absolute address an address with a stride of 42 bytes.
- `update_counters_and_cycle_values`: Saves all registers, calls another routine, then checks three sequential phase bytes in global variables; for each phase it toggles bit 1 of a direction flag and adjusts a word variable by a fixed step (17, 272, or 1) with boundary checks that reverse direction.
- `frag_subi_lsl_lea_adda_moveq_move_dbra`: Short code fragment that subtracts 32 from d0, then shifts d0 left by 3, then loads the address of a fixed memory address into a0, then adds d0 to a0, then loads the address of a fixed memory address into a1, then loads 7 into d1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 42 to a1, then loops back while counting down d1, then returns.
- `start_blt_bitmap_transfer`: Waits until bit 6 of the DMA control register is clear, then sets blitter A path to absolute address an address and destination path to an address, writes all-ones to the mask registers, clears the skip register, sets blitter control to mode 59888 with control1 at 0, and starts a transfer of 597 words by writing to the blitter size register.
- `frag_lea_move_tst_bne_clr_moveq_addq_rt`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to d0, then tests an indexed entry from a0, then branches if the last result was not zero, then clears a fixed memory address, then loads 0 into d0, then copies an indexed entry from a0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `advance_string_index_and_load_char`: Reads an index from a global word variable, checks if the byte at that index in a PC-relative table is zero; if so resets the index to 0.
- `fill_chip_memory_word_pairs`: Writes four pairs of 16-bit values into consecutive 8-byte entries starting at absolute address an address.
- `init_music_sample_table_2`: Searches a byte table at offset 952 from absolute address an address for the smallest value among 127 entries, then builds a pointer table by linking zeroed 30-byte entries to sample start addresses indexed from a second table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `advance_music_playback_tick`: Increments a global tick counter and compares it against a threshold; when below, it selects one of four entity command tables by dividing the tick by three, extracts a nibble from byte offset 3 of the current entry to index into a 36-entry word table at offset 16, and stores the result as a 16-bit value at offset 6 of an output structure.
- `process_entity_command_entry`: Reads a 32-bit command word from an indexed table, extracts a type index from the high nibbles of bytes zero and one, looks up sprite or animation data from a table indexed by that value, and computes position offsets stored into the entity structure in a6.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `dispatch_entity_action_type`: Reads the action type from the low nibble of offset 2 in the structure pointed to by a6 and branches to one of several handlers (types 0 through 4, plus types 11 through 15) that modify position fields at offsets 16 and 18 with wrapping bounds checks, write values to offset 6 of the structure in a5, or toggle bit 1 of the CIAA_PRA register at a fixed address.
- `initialize_sprite_tile_tables`: Writes two hardware register values at fixed addresses, then fills two parallel word arrays by copying from a source table and a reversed source table into them, inserting sentinel value 65534 between initial entries.
- `reverse_word_array_in_place`: Swaps 16-bit words at offset 2 of two interleaved arrays over 56 iterations using opposing pointer directions (one decrements by 4, the other increments by 4), then stores saved boundary values at the final positions to complete the reversal.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_object_pair_via_dispatch`: Saves registers d0-d7 and a0-a6, then loads a pointer from offset 296 of the structure in a4 and adjusts it back by 64 bytes.
- `dispatch_table_function_call`: Reads a 16-bit word from the address stored at offset 296 of the structure pointed to by a7, multiplies it by four, then uses that value as an index into a local table of function pointers starting at offset 84 in the program counter-relative area.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_bsr_movem_rts`: Short code fragment that copies the memory at an offset from a4 to a3, then calls the routine whose address is in a3, then calls another routine, then restores saved registers from the stack, then returns.
- `read_and_scale_word_value`: Loads a pointer from offset 184 of the structure in a4 into a0, reads a 16-bit word through it, then doubles that word twice (multiplying by 4).
- `frag_ori`: Short code fragment that merges 0 into d0 (3 times in a row), then does the same 3 steps again, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_function_from_table`: Computes an address by indexing into a table pointed to by a2 using d0 as an index and adding the offset in a1, then calls the resulting function pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_handler_on_offset_field`: Calls a routine at address a fixed address with the value in a0 plus offset 12 as its argument, then returns zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `count_null_terminated_string_length`: Calls another routine, then walks forward through memory starting at the pointer in a0 one byte at a time, incrementing the pointer until it encounters a null terminator byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `copy_fields_to_structure_offsets`: Copies two 16-bit words from offsets 4 and 6 of the input structure in a0 into offsets 140 and 142 of the structure pointed to by a4, then calls another routine with the address at offset 10 of the input structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_moveq_jsr_ori`: Short code fragment that copies the memory at an offset from a4 to a0, then loads 1 into d1, then copies the memory at an offset from a4 to a3, then calls the routine whose address is in a3, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_tile_data`: Processes sprite tile data by reading parameters from offsets in a4, performing multiplication and coordinate calculations, then writing computed values into a structure at offset 64 of a6 across multiple fields including position, dimensions, and tile references.
- `adjust_packed_bcd_nibble_wise`: Pushes all data and address registers, then reads two 16-bit words from pointers in a0 and a1.
- `decompose_packed_word_coordinates`: Saves registers d0-d7/a0-a3/a5 on the stack, extracts the low nibble of d0 into d3 and shifts d0 right by 4 to get a row index.
- `frag_neg_sub_ble_add_blt_move_bra`: Short code fragment that negates d0, then subtracts d0 from d6, then branches if the comparison was less or equal, then adds d0 to d4, then subtracts the memory at an offset from a4 from d2, then branches if the comparison was less, then subtracts d2 from d6, then branches if the comparison was less or equal, then copies an address to d2, then jumps to another point in the code.
- `frag_add_tst_blt_move_bra_2`: Short code fragment that adds d3 to d3, then tests d0, then branches if the comparison was less, then adds d0 to d5, then copies d7 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_neg_subq_sub_ble_add_move_bra`: Short code fragment that negates d0, then subtracts 1 from d0, then subtracts d0 from d6, then branches if the comparison was less or equal, then adds d0 to d4, then subtracts 1 from d5, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `frag_sub_bge_addq_clr_bra`: Short code fragment that subtracts the memory at an offset from a4 from d2, then branches if the comparison was greater or equal, then adds 1 to d6, then clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_sub_ble_move_bra_2`: Short code fragment that subtracts d2 from d6, then branches if the comparison was less or equal, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `rotate_color_and_adjust_offset_variant`: Rotates d3 right by 5 bits to form two control words (one ORed with constant 4042, the other swapped into the upper half of d2), then doubles registers d4, d5, and d6 for pixel addressing.
- `validate_and_branch_display_setup`: Multiplies d1 by a word at offset 232 of a4 to compute a byte offset added to d5, then adjusts d7 against a boundary at offset 224.
- `compute_display_list_pointers`: Advances a pointer in a1 by a stride from d4 in a loop controlled by a counter at offset 226 of a4.
- `frag_move_adda_dbra_movem_rts`: Short code fragment that copies d3 to the memory at an offset from a6, then copies the memory at an offset from a4 to the memory at an offset from a6, then copies d7 to the memory at an offset from a6, then adds d1 to a3, then loops back while counting down d5, then restores saved registers from the stack, then returns.
- `decompose_packed_word_coordinates_alt`: Saves registers d0-d7/a0-a3/a5 on the stack, extracts the low nibble of d0 into d3 and shifts d0 right by 4 for a row index.
- `frag_neg_sub_ble_add_blt_move_bra_2`: Short code fragment that negates d0, then subtracts d0 from d6, then branches if the comparison was less or equal, then adds d0 to d4, then subtracts the memory at an offset from a4 from d2, then branches if the comparison was less, then subtracts d2 from d6, then branches if the comparison was less or equal, then copies an address to d2, then jumps to another point in the code.
- `frag_add_tst_blt_move_bra_3`: Short code fragment that adds d3 to d3, then tests d0, then branches if the comparison was less, then adds d0 to d5, then copies d7 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_neg_subq_sub_ble_add_move_bra_2`: Short code fragment that negates d0, then subtracts 1 from d0, then subtracts d0 from d6, then branches if the comparison was less or equal, then adds d0 to d4, then subtracts 1 from d5, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `frag_sub_bge_addq_clr_bra_2`: Short code fragment that subtracts the memory at an offset from a4 from d2, then branches if the comparison was greater or equal, then adds 1 to d6, then clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_sub_ble_move_bra_3`: Short code fragment that subtracts d2 from d6, then branches if the comparison was less or equal, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `rotate_color_and_adjust_offset`: Rotates d3 right by 5 bits to form two control words (one ORed with constant 2544, the other swapped into the upper half of d2), then doubles registers d4, d5, and d6 for pixel addressing.
- `update_position_and_flags`: Multiplies d1 by a word at offset 232 of a4 to compute a byte offset added to d5, then adjusts d7 against a boundary at offset 224.
- `compute_sprite_tile_clip_bounds`: Computes clipped source and destination coordinates for a blit by combining a packed direction-and-step value in d0 with a current position from the structure pointed to by a0, clamping against boundary values stored at offsets 224, 228, and 230 of the structure in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_scaled_offset_value`: Computes a value in d3 by doubling it, subtracting d6, and combining with shifted d7 bits, then masks d3 with a constant to clear specific bit fields.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_sprite_data_loop`: Loops over sprite entries using a counter from offset 226 of a4, copying position and attribute words from source structures into a destination buffer at offsets 64 through 116 of the structure in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_data_table_words`: This range contains sixteen no-op ori.b instructions with zero immediate value that do not alter any register or memory, indicating it is a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_movem_rts`: Short code fragment that jumps to another point in the code, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_data_table_words_2`: This range contains eighteen no-op ori.b instructions with zero immediate value that do not alter any register or memory, indicating it is a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_data_table_words_3`: This range contains thirteen no-op ori.b instructions with zero immediate value that do not alter any register or memory, indicating it is a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_conditional_offset_value`: Tests whether the overflow flag equals the negative flag; if equal, stores d0 into a word at offset 150 of the structure in a4, otherwise stores zero there and conditionally returns a negated value with bit seven set when d6 is less than or equal to the negated d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_op_padding`: A block of forty-three identical no-op instructions that each OR zero into a data register, changing nothing; this range is most likely a data table referenced by address from other code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_sprite_dimensions`: Stores width, height, and depth parameters into a structure at offset 222 in a4, then computes derived values by shifting and multiplying them, storing results at offsets 228 through 234.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_sprite_layout_parameters`: Stores width, height, and derived dimension values into offsets 224 through 234 of the structure in a4, then builds a linked list of graphic descriptors starting at offset 242 by iterating over rows to calculate vertical positions and pointer links.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_blitter_display_list`: Writes a co-processor display list into a buffer pointed to by a0, starting with a load-mode word and storing the output pointer back at offset 242 of the structure in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_two_command_words_to_buffer`: Writes two 16-bit command words through the pointer in a0: the first is opcode 146 followed by a value derived from d4 (masked to clear the low three bits, then offset by 56), and the second is opcode 148 followed by that same base value adjusted by half of d0 (masked to clear the low four bits) minus 8.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_display_list_segment`: Writes blitter coprocessor command words into a display list buffer pointed to by a0, computing two coordinate pairs from a value in d1, then fills eight repeated four-word command blocks with incrementing addresses and fixed data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_pointer_and_compute_mask`: Pops a value from the stack into a1, stores a0 into offset 238 of the structure in a4, then computes a bitmask by loading 1 into d4, shifting left by d2, and masking with 63.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_expand_sprite_data`: Stores d4w at offset 246 of the structure in a4, then loops to copy word pairs from a source buffer into a destination, incrementing a counter by 2 each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unknown_routine_with_no_decompilation`: A 21-instruction routine whose pseudo-code was unavailable due to decompiler timeout.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_sprite_row_entries`: Reads a count from offset 226 of the structure in a4, computes a source address by multiplying d2 by the stride at offset 228 and adding it to a base pointer at offset 124.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_moveq_rts_2`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_bra_rts_2`: Short code fragment that jumps to another point in the code, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_libraries_install_interrupts`: Saves the stack pointer, finds the current task and sets its priority field at offset 184 to -1, then opens two libraries by name from string tables.
- `clear_blitter_register_block`: Loads a global data pointer into a4, clears two words at offsets 472 and 474 of that structure, then writes 160 to offset 150 of the structure in a6 as a blitter control value.
- `frag_lea_move_ori_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_rte`: Short code fragment that copies d0 to d2, then copies 7 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 1920 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 6144 to the memory at an offset from a6, then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 8192 to the memory at an offset from a6, then returns from the exception.
- `read_joystick_and_configure_timer`: Saves all registers, reads the CIAA serial data register, inverts and rotates it right by 1, then stores the result at offset 106 of the structure in a1.
- `update_per_frame_state_counters`: Increments a 16-bit counter at offset 158 of the structure in a1, decrements several byte countdown timers at offsets 107, 11 through 18 (a loop of 8 bytes), and offset 219.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (addq.w, moveq) and then falls through into the code that follows, with no return of its own.
- `allocate_game_memory_buffers_2`: Allocates multiple memory blocks via exec.AllocMem with various sizes (an address, 70000, 40000, 32352, 3200, 1700, 5064, 27364 bytes) and memory type flags, storing the resulting pointers into a series of global variables at offsets from 980 to 1028, with some pointers adjusted by adding small offsets (32, 64) to skip header space.
- `clear_and_fill_struct`: Clears a 16-element array of longwords at offset 208 of the structure in a6, then fills a 200-element array of longwords at offsets 132 and 128 of the same structure with a fixed address values.
- `clear_and_copy_level_data`: Clears two 34-byte arrays starting at global addresses by writing zero bytes in a loop.
- `initialize_structure_fields_from_table`: Reads a longword from offset 12 of a global table and stores it at offsets 0, 20, and 24 of the structure in a4.
- `copy_word_arrays`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `reset_state_and_refresh_display`: Clears a 32-word color lookup table at a fixed global address, converts an input value in d0 to a two-digit ASCII string or loads a word from a pointer table, copies sprite state fields from the structure in a4 to a global buffer and calls a function through a pointer stored at offset 60 of that structure, then updates position offsets when a returned flag is nonzero.
- `generate_random_hex_character`: Checks a global flag for nonzero; if set, calls another routine to get a value, stores 1 at offset 474 of the structure in a4, converts the low nibble of the returned byte to an ASCII hex digit (0-9 or A-F) and stores it in a global byte.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lea_clr_bsr_adda_rts`: Short code fragment that copies 38746 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then adds d1 to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_tst_beq_move_movea_clr_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies an address to d0, then copies a location in the code to a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts`: Short code fragment that copies 38876 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_2`: Short code fragment that copies 38876 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_3`: Short code fragment that copies 38860 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_4`: Short code fragment that copies 38860 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_5`: Short code fragment that copies 38860 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_6`: Short code fragment that copies 38876 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `decode_image_data_via_pointer`: Tests a global pointer at offset 1012 for nonzero; if valid, adjusts the source pointer backward by 32 bytes, sets d1 to 1, and calls another routine with a destination address.
- `process_bitstream_from_global_pointer`: Reads a global pointer and if it is nonzero, calls a routine with a hardcoded address and the pointer offset back by 64 bytes, then advances the pointer by the returned size and calls another routine to process the bitstream data.
- `xor_decrypt_data_block`: Reads a global pointer and if nonzero, iterates over a two-dimensional block of bytes using a row count derived from the pointed-to value and 100 columns per row, XORing each byte with the constant 93 (93) to decrypt or decode the data in place.
- `frag_move_beq_movea_clr_bsr_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a0, then copies an address to d0, then clears d1, then calls another routine, then returns.
- `process_bitstream_from_global_pointer_2`: Tests a global long variable for zero and if nonzero, calls a routine with a hardcoded address and a pointer offset back by 32 bytes from another global pointer, then advances the pointer by the returned size and calls another routine to process bitstream data.
- `validate_sprite_coordinate_data`: Checks two sets of coordinate fields against boundary conditions (negative values, zero flags, and range limits between 384 and 65471).
- `load_pointer_with_offset`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a global table at either offset 24 or offset 84 depending on whether a byte at offset 14 is zero, adds the global base address to form an absolute pointer, then clears the byte field at offset 8.
- `load_pointer_with_offset_second_table`: Checks if a pointer field at offset 16 of the structure in a5 is zero, and if so, loads it with an offset read from a second global table at either offset 24 or offset 88 depending on whether a byte at offset 14 is zero, adds that table's base address to form an absolute pointer, then clears the byte field at offset 8.
- `convert_coordinate_to_ascii`: Converts coordinate values into ASCII characters by applying bit shifts, adding constants, and handling overflow conditions for both high and low nibbles.
- `update_frame_pointer_and_process`: Adds 64 to a global value and stores the result into a pointer field at offset 102 of the structure in a4, then calls a routine with a hardcoded address and that updated pointer to process bitstream data.
- `convert_digit_values_to_ascii`: Checks four separate byte values for being nonzero and different from their previously stored counterparts; for each changed value it adds 48 (or 55 if the sum exceeds 57) to convert a digit into an ASCII character, stores the result in a global variable, updates the saved copy, and calls two routines.
- `clear_flags_and_fill_pointer_table`: Clears bit D4 in one flag byte and sets bit D7 in an adjacent byte, then fills three entries of a global pointer table with evenly spaced addresses incremented by 616 bytes each, stores a word result at offset 126 and another at offset 134 of the structure in a6, and calls two more routines.
- `frag_cmpi_bne_tst_beq_bsr_rts`: Short code fragment that compares the memory at an offset from a4 with 68, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then does the same 2 steps again (2 more times), then calls another routine, then returns.
- `dispatch_state_machine_handler`: Dispatches on a state byte at offset 106 of the structure in a4, executing different logic for each recognized state value.
- `frag_tst_bne_cmpi_eori_bsr_move_subq_rt`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then compares the memory at an offset from a4 with 64, then branches if the last result was not zero, then exclusive-ors 1 into the memory at an offset from a4, then calls another routine, then copies 2 to the memory at an offset from a4, then subtracts 1 from the memory at an offset from a4, then returns.
- `initialize_entity_state_block`: Clears a 471-byte block at the structure base, copies a 65-byte template from a fixed table into offset 36, initializes multiple pointer and data fields within the structure (including offsets 120-192 and 296-300), then calls a series of subroutines via function pointers stored in the structure while conditionally branching based on global variables.
- `reset_entity_state_flags`: Calls a random character generation routine, sets a flag at offset 474 of the structure in a4 to one, then makes two more calls.
- `frag_moveq_move_ext_add_lea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then sign-extends d0, then adds d0 to d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a4, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the memory at an offset from a4, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `process_pixel_data`: Loops over 16-bit pixel values reading from a source array and writing to a destination array, extracting three nibbles from each word, summing them and dividing by 3 to compute an average, then applying different bit-shift and mask operations based on a mode value in d7 before storing the combined result.
- `check_table_and_update_display_state`: If a flag at offset 184 of the structure in a4 is nonzero, resets fields at offsets 140 and 142 and clears a 400-byte table starting at a fixed address; then scans a lookup table for an entry matching a value at offset 160, and on match clamps the high nibble to 63, writes a computed byte to offset 218, sets display fields at offsets 140 and 142, and calls another routine.
- `frag_btst_andi_subi_addi`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then adds 7 to d6.
- `decrement_counter_and_refresh_display`: If a countdown byte at offset 194 of the structure in a4 is nonzero, decrements it, saves display fields from offsets 140 and 142, sets them to temporary values, then loops dividing a value at offset 166 by 10 and calling another routine once per digit, before restoring the saved display fields.
- `decrement_timer_and_render_digits`: Decrements a byte counter at offset 193 in the structure pointed to by a4, then saves two words at offsets 140 and 142, sets them to 15 and -1 respectively, calls another routine twice while computing a value from offset 168 divided by 48 minus 45 (or 192 if the word at offset 2 is below 110), writes the result to offset 164, then restores the saved words.
- `run_repeated_sub_calls_with_countdown`: Checks that a byte at offset 178 in the structure pointed to by a4 is zero, saves two words at offsets 140 and 142, sets them to 15 and -1, calls another routine once, then reads a short from offset 170, clamps it between 0 and 9, and loops calling another routine that many times before restoring the saved words.
- `display_countdown_timer_digits`: Decrements a byte at offset 192 in the structure pointed to by a4, then if a global value is nonzero, saves two words at offsets 142 and 140, sets them to -1 and 15, calls another routine with that value, computes a time remaining as an address minus a longword at offset 198, divides by 6000 to extract tens and units digits, and calls another routine multiple times to render each digit pair.
- `check_collision_and_update`: Iterates through a table of 4-word entries starting at a global array until finding an entry whose first word matches a value at offset 80 in the structure pointed to by a4, whose fourth word matches a value at offset 22, and whose third word falls within a range centered on a computed position from the structure.
- `frag_move_lea_st_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a4 into a0, then sets an indexed entry from a0 to all ones, then copies the top of the stack to a0, then returns.
- `dispatch_event_through_handler_table`: Saves registers d0-d7/a0-a3/a5, takes an index in d0, checks a byte flag at offset 388 plus the index from a4, and if set looks up a pointer in a jump table indexed by the doubled value, reads two words from the pointed structure to select a handler address from another table, then jumps indirectly to that handler; if the flag is clear or no handler is found it restores registers and returns.
- `build_linked_list_pointer_array`: Calls another routine, then clears a table of 64 longwords in a global variable by writing zero to each entry, then walks a linked structure starting from the pointer returned in a0, storing each node's address into the table and advancing via a signed offset stored as the second word of each node until it encounters a negative value or exhausts all 64 slots.
- `populate_pointer_array_from_chain`: Calls another routine, zeroes a global table of 64 longword entries in a loop counting down from 63, then iterates through a linked list starting at the pointer returned in a0, writing each node address into successive table slots and following a relative offset stored in the second word of each node until a negative value is found or all 64 entries are filled.
- `dispatch_type_one_entries`: Loops backward from index 63 through a global table of 64 long-word pointers; for each non-null entry it reads the first word and checks whether it equals one, and if so reads the next word into d1 and calls another routine to process that type-one entry before continuing to the next slot.
- `check_position_and_reset_view`: Reads a word from offset 4 of the entry in a0 and returns early if it is non-negative and within range of a byte indexed by d7 in the table at offset 296 of the structure in a4.
- `dispatch_type_two_entries`: Loops backward from index 63 through a global table of 64 long-word pointers; for each non-null entry it reads the first word and checks whether it equals two, and if so reads the next word into d1 and calls another routine to process that type-two entry before continuing to the next slot.
- `validate_range_and_copy_arrays`: Reads a word from the entry in a0 and checks whether it plus three times a value at offset 208 of the structure in a4 falls within bounds defined by the field at offset 198.
- `dispatch_type_three_entries`: Loops backward from index 63 through a global table of 64 long-word pointers; for each non-null entry it reads the first word and checks whether it equals three, and if so reads the next word into d1 and calls another routine to process that type-three entry before continuing to the next slot.
- `check_bounds_and_update_state`: Verifies that a flag byte at offset 5 of the structure in a4 is zero and that five consecutive words from the entry in a0 fall within bounds stored at offsets 160, 128, and 130 of the structure.
- `check_flag_and_update_state`: Reads a flag word from offset 0 of the structure in a4, calls a routine, then branches on whether that flag was zero.
- `clear_color_lookup_table`: Calls another routine to process data, then clears a table of 32 words at a fixed global address by writing zero to each entry in a loop counting down from 31, and returns with d0 and d1 unchanged.
- `frag_movem_movea_move_moveq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to a1, then copies 199 to d0, then loads 255 into d1, then copies d1 to the memory at a0 (advancing a0), then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_bset_beq_move_cmpi`: Short code fragment that sets bit 0 of the memory at an offset from a4, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then compares the memory at an offset from a4 with 64, then branches if the last result was zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_rts`: Short code fragment that masks the condition codes with 251, then returns.
- `clear_display_buffers`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.
- `allocate_chip_memory_and_copy_structures`: Allocates 1006 bytes of chip memory via Exec, then copies approximately 25 structures from ROM into that allocated buffer at various offsets within the structure pointed to by a4, including two 64-byte blocks and several small word-sized fields.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a4, then restores saved registers from the stack, then returns.
- `load_graphics_resources_init`: Sets a flag word at offset 196 in a4 to 1, writes 33296 to offset 150 of the custom chip base, then allocates a resource handle of size 1005 bytes via an open-library call.
- `frag_clr_movem_rts_2`: Short code fragment that clears the memory at an offset from a4, then restores saved registers from the stack, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_camera_viewport_offsets`: Computes camera viewport offsets from two 16-bit input coordinates, derives a base pointer into a tile map table via a row stride of forty and column shift, then stores four successive sets of scroll position, visibility flag, and tile offset into the structure at a6 for three layers (background, midground, foreground), with each layer's offsets spaced by multiples of 32768 bytes.
- `accumulate_indexed_table_offsets`: Loops over a byte list pointed to by a0, using each byte as an index into a global base table at offset 0 to read a secondary index, multiplies it by 4, and looks up a 16-bit word in a sub-table at offset 256 of the same global structure.
- `process_sprite_list_with_joystick`: Iterates over a null-terminated list of sprite entries pointed to by a0, looking up each entry's 4-byte record in a table at offset 256 of a global structure and accumulating horizontal offsets from the first word into d0.
- `map_joystick_directions_to_lookup_index`: Reads a 16-bit word at offset 12 of the structure in a6, masks it with 771, and compares the result against eight specific values.
- `decompress_arithmetic_coded_stream`: Decodes an arithmetic-coded bitstream by reading bits from a compressed stream pointed to by a0 (growing downward) and writing decompressed bytes into an output buffer pointed to by a1 (growing downward).
- `decrypt_data_block_2`: Processes a block of data by performing byte substitutions using a lookup table, then advances pointers through multiple iterations of this operation.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `swap_bytes_and_set_display_params`: Uses a lookup table pointed to by a5 to swap adjacent byte pairs across multiple rows in a loop controlled by a count derived from a0.
- `compute_scroll_offset_components`: Computes horizontal and vertical scroll offsets by subtracting a source coordinate (from the structure in a0) scaled by eight from d0, extracts the sub-tile remainder with a mask of 15 and the tile index via an arithmetic right shift by four, then stores clamped scroll values into fields at offsets 136, 150, 138, 140, 142, 144, 146, 148, 152, and 154 of the structure in a4.
- `compute_scroll_delta_and_clamp`: Clears a word at offset 150 of the structure in a4, negates d0, subtracts it from d6, and branches if the result is non-positive; otherwise adds d0 to d4, subtracts 20 from d2, and branches if that result is negative; then subtracts d2 from d6 and branches again if non-positive, finally loading a constant into d2 before branching onward.
- `frag_add_tst_blt_move_bra`: Short code fragment that adds d3 to d3, then tests d0, then branches if the comparison was less, then copies d0 to the memory at an offset from a4, then adds d0 to d5, then copies d7 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_neg_subq_sub_ble_add_move_bra`: Short code fragment that clears the memory at an offset from a4, then negates d0, then subtracts 1 from d0, then subtracts d0 from d6, then branches if the comparison was less or equal, then adds d0 to d4, then subtracts 1 from d5, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `frag_subi_bge_addq_clr_bra`: Short code fragment that subtracts 20 from d2, then branches if the comparison was greater or equal, then adds 1 to d6, then clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_sub_ble_move_bra`: Short code fragment that subtracts d2 from d6, then branches if the comparison was less or equal, then copies a location in the code to the memory at an offset from a4, then jumps to another point in the code.
- `compute_viewport_and_fill_grid_2`: Computes viewport coordinates and row offsets from a structure in a0 using a signed delta in d1, stores scroll-related values at offsets 152, 156, and 158 of the structure in a4, then loops four times filling grid entries through a pointer in a6 with computed screen positions, color masks derived from a bitmask in d3, and row-stride increments, calling fill_grid_with_sentinel for each row.
- `compute_viewport_and_fill_grid`: Stores a value at offset 152 of the structure in a4, computes a pointer into a row-based data table using a stride from d4 and a bitmask walk over four rows, then derives viewport dimensions by subtracting values and stores them at offsets 154 and 156.
- `initialize_level_row_pointers`: Walks four rows using a bitmask in d1 to advance pointer a1 by the row stride in d4, then computes viewport dimensions from d3 and d6 (subtracting from 40) and stores them into the structure at a4.
- `fill_grid_with_sentinel`: Loops over a count in d5, storing values into a structure at a6 (offsets 64, 114, 88) and advancing a pointer by a word from d1 each iteration.
- `run_delayed_subroutine_loop`: Saves registers, then tests a counter in d5: if positive and nonzero it multiplies the counter by 4096 into d4 and runs an inner loop calling two subroutines per iteration; if zero or negative it skips the inner loop.
- `adjust_color_components_toward_target`: Loops over pairs of 16-bit words pointed to by a0 and a1, extracting three nibble fields (bits 8-11, bits 4-7, and bits 0-3) from each word.
- `frag_move_tst_bne_rts`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `swap_byte_blocks_via_temporary_buffers`: Uses two 27-byte global temporary buffers to swap data between a row in a table indexed by a word at offset 162 of a4 and another row indexed by the word at offset 160 of a4.
- `search_table_and_update_position`: Computes a key from words at offsets 160 and 162 of the structure in a4, then searches a global table for an entry matching that key and a value derived from offset 20.
- `frag_addq_bra`: Short code fragment that adds 8 to a0, then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies d2 to the memory at an offset from a4, then copies d2 to the memory at a4, then restores saved registers from the stack, then returns.
- `load_pointer_and_compare_words`: Loads a global address into a0, reads the first word through it, and branches if that word is negative.
- `frag_addq_bra_2`: Short code fragment that adds 4 to a0, then jumps to another point in the code.
- `store_value_at_two_struct_offsets`: Stores the 16-bit value in d2 into the word at offset 2 and again at offset 22 of the structure pointed to by a4, then restores registers d1-d3 and a0 from the stack and returns.
- `interpolate_byte_array`: Iterates over a byte array starting at offset 1 of the structure in a0 for d0 elements, comparing each element with its predecessor.
- `frag_addq_bra_3`: Short code fragment that adds 1 to d0, then jumps to another point in the code.
- `compute_rounded_step_size`: Reads two signed bytes from offsets -1 and 0 of the structure pointed to by a1, subtracts 128 from each to recover their unsigned values, then computes the absolute difference divided by the unsigned 16-bit value in d0.
- `frag_swap_subq_move_addi_cmp_bcc_add_db`: Short code fragment that swaps the halves of d3, then subtracts 1 from d0, then copies d1 to the memory at a0, then adds 128 to the memory at a0 (advancing a0), then compares d1 with d2, then branches if the carry flag is clear, then adds d3 to d1, then loops back while counting down d0, then jumps to another point in the code.
- `compute_division_remainder_ratio`: Subtracts d2 from d1 into d3, divides d3 unsigned by d0, then compares the high word of the quotient against half of d0.
- `write_bytes_with_offset_increment`: Loops over a count in d0, storing byte d1 to memory at a0, adding 128 to that byte, and incrementing a0.
- `set_bit_and_fade_audio_volumes`: Sets bit d0 in the byte at a4; if that bit was already set it proceeds to fade audio.
- `ramp_volume_up_with_delay`: Checks whether the long at offset 476 of a4 is nonzero; if so, it runs a nested delay loop (65 outer iterations, each with 8192 inner iterations) and writes an incrementing value from 0 up to 64 into the word at offset 472 of a4 on each outer pass, ramping volume upward.
- `frag_movem_move_bne_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `find_max_byte_and_decompress_room_data`: Scans 128 bytes at offset 952 of the structure in d0 to find the maximum signed byte value, then uses that value as an index into a table at offset 1084 (stride 1024) to locate room data.
- `initialize_display_list_pointers_and`: Computes a base address by shifting d2 left by 8 then by 2, adding an offset and a0 to form a pointer.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.

### Di#unpacked

- `initialize_game_startup`: Saves the stack pointer, sets the current task's priority to -1, opens dos.library and graphics.library (closing and returning if either fails), then allocates game memory buffers and initializes display state in a global structure before installing an interrupt server and trapping to start the main program loop.
- `clears_display_buffer_and_branches`: Clears a 16-bit field at offset 298 of a global structure pointed to by a4, sets the next word to one, writes 160 into a word at offset 150 of the structure in a6, then clears 32 consecutive words starting at offset 384 of that same structure via a loop.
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
- `read_keyboard_and_configure_timers`: Reads the CIAA serial data register (CIAA_SDR), inverts and rotates it right by one bit, then stores the result at offset 106 of the structure in a1.
- `decrement_timers_and_update_physics`: Saves registers, increments a 16-bit counter at offset 158 of the structure in a4, decrements a byte timer at offset 107 and a word timer at offset 118 (reloading it to 8 and cycling a sub-counter at offset 116 modulo 4 when it reaches zero).
- `tick_timers_and_advance_frame_counter`: Calls another routine, then if a word at offset 196 of the structure in a4 is zero, adds the unsigned word at offset 208 to three position fields at offsets 198, 202, and 206.
- `allocate_game_memory_buffers`: Allocates multiple chip and fast memory blocks via exec.AllocMem, storing usable pointers (base plus header offset) into global variables for later use.
- `free_all_allocated_buffers`: Checks seventeen global pointer variables for non-zero values; for each one that is set, frees the corresponding memory block via exec.FreeMem (adjusting the pointer backward by 32 or 64 bytes where needed) and clears the global pointer to zero.
- `clear_and_fill_struct_2`: Clears a 16-element array of longwords at offset 208 of the structure in a6, then fills a 200-element array of longwords at offsets 132 and 128 of the same structure with a fixed address values.
- `copy_and_initialize_arrays`: Clears two 34-byte arrays starting at global variables, then copies 27 bytes from a source buffer indexed by a word at offset 160 of the structure in a4 to both arrays, and finally stores two longword values from PC-relative globals at offset 20 of each array.
- `initialize_structure_fields`: Copies a longword value from a table into offsets 0, 20, and 24 of the structure in a4, then sets multiple byte and word fields with constants such as 8, 10, 12, 200, and 65535, and copies additional words and bytes from the same table into offsets 170 through 218.
- `copy_word_arrays_2`: Copies 16 words from one memory location to another, then copies another 16 words from a second source location to the same destination array.
- `load_room_and_update_position`: Clears a 32-entry word table and a flag at offset 221 of the structure in a4, then formats the input value as a two-digit ASCII string or looks up a room data pointer from a jump table.
- `decode_and_display_hex_digit`: Tests a global pointer for nonzero; if valid it calls a decoding routine, sets a word flag at offset 474 of the structure in a4 to 1, converts the low nibble of d0 into an ASCII hex digit (offset 48 or 55 depending on whether it exceeds 9) and stores it to a global character buffer.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lea_clr_bsr_adda_rts_2`: Short code fragment that copies 38746 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then adds d1 to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_tst_beq_move_movea_clr_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 46682 to d0, then copies a location in the code to a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_7`: Short code fragment that copies 46778 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_8`: Short code fragment that copies 46754 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_9`: Short code fragment that copies 46762 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_10`: Short code fragment that copies 46770 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_11`: Short code fragment that copies 46786 to d0, then loads the address of a location in the code into a0, then clears d1, then calls another routine, then returns.
- `frag_move_lea_clr_bsr_rts_12`: Short code fragment that copies 46802 to d0, then loads the address of a fixed memory address into a0, then clears d1, then calls another routine, then returns.
- `decode_clock_image_data`: Tests a global pointer for nonzero; if valid it adjusts the source pointer backward by 32 bytes, calls a decompression routine with d1 set to 1, advances the pointer by the returned amount, then calls a finalization routine using the same global pointer as both source and destination.
- `decode_font_texture_data`: Tests a global pointer for nonzero; if valid it adjusts the source pointer backward by 64 bytes, calls a decompression routine with d1 cleared to zero, advances the pointer by the returned amount, then calls a finalization routine using the same global pointer as both source and destination.
- `decode_and_xor_decrypt_fragments`: Tests a global pointer for nonzero; if valid it adjusts the source pointer backward by 64 bytes, decompresses data, then reads a word header from the result to determine the number of fragments.
- `frag_move_beq_movea_clr_bsr_rts_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a0, then copies 46818 to d0, then clears d1, then calls another routine, then returns.
- `decode_status_image_data`: Tests a global pointer for nonzero; if valid it adjusts the source pointer backward by 32 bytes, calls a decompression routine with d1 cleared to zero, advances the pointer by the returned amount, then calls a finalization routine using the same global pointer as both source and destination.
- `refresh_two_display_entries`: For each of two structures, validates a byte at offset 24 against boundary conditions and a stored global value, updates the global when changed, adds 48 to produce a character code, then calls two subroutines to load a pointer from a table and decode bitstream data into a buffer.
- `load_pointer_from_first_table`: Checks if a longword field at offset 16 of the structure in a5 is zero, and if so selects an offset from a global table based on whether the byte at offset 14 is zero or nonzero, loads that value into offset 16, adds a second global base address to it, then clears the byte at offset 8.
- `load_pointer_from_second_table`: Checks if a longword field at offset 16 of the structure in a5 is zero, and if so selects an offset from a different global table based on whether the byte at offset 14 is zero or nonzero, loads that value into offset 16, adds a second global base address to it, then clears the byte at offset 8.
- `convert_coordinate_to_ascii_2`: Converts coordinate values into ASCII characters by applying bit shifts, adding constants, and handling overflow conditions for both high and low nibbles.
- `update_frame_pointer_and_decode`: Adds 64 to a global longword value and stores the result at offset 102 of the structure in a4, then calls a subroutine to load a pointer from a table using a fixed base address and another subroutine to decode bitstream data into the updated buffer.
- `process_four_display_entries`: Reads four word entries from a PC-relative table and a structure in a2, comparing each entry against a byte at successive offsets of a global buffer starting at an absolute address.
- `frag_bclr_addi_bset_bchg_btst`: Short code fragment that clears bit d4 of the memory at a1 (advancing a1), then adds 4095 to the memory just below a6 (moving a6 down), then sets bit d7 of the memory at a1 (advancing a1), then clears bit d6 of d4, then flips bit d4 of d2, then tests bit d2 of the memory at a2.
- `initialize_display_and_clear_buffers`: Loads two graphics data tables into display buffers via a copy routine with dimensions 15 by 32 and 15 by 8, then stores pointer and size values at offsets 128 and 136 of the structure in a6.
- `frag_cmpi_bne_tst_beq_bsr_rts_2`: Short code fragment that compares the memory at an offset from a4 with 68, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then does the same 2 steps again (2 more times), then calls another routine, then returns.
- `process_game_state_phases`: Checks the game-state byte at offset 106 of the structure in a4 and branches into different phase handlers for states 22, 33, and 40.
- `toggle_direction_and_countdown`: Tests the byte at offset 179 of the structure in a4; if nonzero, decrements it and returns.
- `initialize_entity_state_fields`: Calls several sub-routines, sets words at offsets 474 and 186 of the structure in a4 to 1, then clears offset 474 back to zero.
- `load_word_pair_from_tables`: Reads a signed byte from offset 178 of the structure in a4, sign-extends and doubles it for indexing, then loads two words from two separate global tables using that index into offsets 32 and 34 of the structure.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then calls another routine, then returns.
- `process_pixel_nibble_data`: Loops over 16-bit values pointed to by a0, extracting three nibbles from each word, summing them, dividing by 3, then applying bit shifts and masks based on a mode value in d7 before storing the combined result as a word to the output buffer at a1; both pointers are advanced by increments in d5 and d6 each iteration.
- `process_entity_spawns`: If the word at offset 184 of the a4 structure is nonzero, it sets offset 140 to -2, calls sprite update with fixed coordinates from a data table, then clears 400 bytes starting at a global buffer.
- `frag_btst_andi_subi_addi_2`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then adds 7 to d6.
- `render_digit_sequence_from_counter`: If a byte counter at offset 194 of the structure in a4 is nonzero, decrements it, saves registers, sets drawing mode fields to 3 and 65535, then repeatedly divides a word at offset 166 by 10 and calls a drawing routine for each quotient until it reaches zero, adjusting vertical position based on a comparison with 110; finally restores the saved fields and registers.
- `decrement_timer_update_position`: Decrements a byte counter at offset 193 in the a4 structure; if it was nonzero, saves two words at offsets 140 and 142, sets them to 15 and -1, computes a position value based on a word at offset 2 of the structure and a word at offset 168 divided by 48, calls a sprite positioning routine twice with different table pointers, then restores the saved values.
- `draw_sprite_grid`: If a flag at offset 178 of the structure in a4 is clear, saves two word values at offsets 140 and 142, sets them to 15 and -1, then loops up to ten times calling a sprite-position update routine with computed coordinates from a table.
- `draw_countdown_digits`: Decrements a byte counter at offset 192 of the structure in a4, then draws up to five decimal digits by calling a sprite-position routine for each digit.
- `find_entry_and_reset_color_table`: Iterates through a data array until finding a matching entry based on several conditions including word comparisons.
- `frag_move_lea_st_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a4 into a0, then sets an indexed entry from a0 to all ones, then copies the top of the stack to a0, then returns.
- `dispatch_event_handler`: Scans a table of 64 byte flags starting at offset 388 of the structure in a4 for a non-zero entry, then looks up a handler pointer from a jump table indexed by that entry and performs an indirect jump to it.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `fill_byte_table_with_eight`: Loops over entries pointed to by a0, each consisting of a word count, a type byte, a length byte, and a start index word.
- `fill_byte_table_with_sentinel`: Loops over 6-byte entries pointed to by a0, each containing a start index word, a type byte, a count word, and a fill value word.
- `set_flag_and_word_table_entry`: Loops over 6-byte entries pointed to by a0, each containing an index word, a type word, and a data word.
- `process_linked_data_entries`: Reads a count word from the structure pointed to by a0, then loops through entries comparing each entry's first word against a value at offset 160 of the structure in a4.
- `frag_cmpi_bne_move_dbra_lea_bra`: Short code fragment that compares an indexed entry from a1 with 146, then branches if the last result was not zero, then copies d2 to an indexed entry from a1, then loops back while counting down d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d6, then jumps to another point in the code.
- `write_complement_to_two_table_slots`: Loops over 4-byte entries pointed to by a0, each containing an index word, a value byte, and a type byte.
- `write_flags_and_word_table_with_reset`: Loops over variable-length entries pointed to by a0.
- `frag_lea_move_asl_adda_dbra_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 2, then adds d0 to a0, then loops back while counting down d6, then jumps to another point in the code.
- `dispatch_room_entry_event`: Saves words at offsets 140 and 142 of the structure in a4 on the stack, reads two bytes from the buffer in a0 into d0 and d7, calls another routine with those values, then restores the saved words.
- `apply_word_and_byte_table_updates`: Processes two sequential lists from the data at a0.
- `load_chunked_data_blocks`: Calls a decompression or loading routine with a source address and destination buffer, then clears 64 long-word entries in a local pointer table.
- `build_sprite_pointer_table`: Calls another routine with a hardware address, then clears 64 longwords in a global pointer table to zero.
- `process_type_one_table_entries`: Saves registers d0-d7 and a0-a5/a3, then loops from index 63 down to 0 over a table of 64 long-word pointers.
- `check_entry_and_swap_coordinates`: Loads a pointer to offset 324 of the structure in a4 into a1, reads a word from offset 4 of the entry in a0, and if non-negative compares it against a byte indexed by d7 in the table at a1, returning early if within range.
- `process_type_two_table_entries`: Saves registers d0-d7 and a0-a5/a3, then loops from index 63 down to 0 over the same table of 64 long-word pointers.
- `validate_range_and_load_entry`: Reads a long from offset 0 of the entry in a0 and compares it against the value at offset 198 of the structure in a4, then computes an end address by adding three times the word at offset 208 to that start value and checks it does not exceed the same limit.
- `process_type_three_table_entries`: Saves registers d0-d7 and a0-a5/a3, then loops from index 63 down to 0 over the same table of 64 long-word pointers.
- `check_bounds_and_load_area_entry`: Tests that the byte at offset 10 of the structure in a4 is zero, then verifies five coordinate words from the entry in a0 fall within bounds defined by offsets 160, 0, 2, and 4 of the structure.
- `handle_dialog_and_event`: Reads two words from the structure in a4, searches a string table for a match, and if found subtracts 208 from the byte and calls two sub-routines with the result and -1; if the word at offset 168 is below 2048 it stores a pointer and value into the structure in a6 then calls two more routines.
- `initialize_color_table_and_clear`: Calls another routine to process color data using parameters set in d5, d6, and d7, then clears a table of 32 words by setting each entry to zero via a dbra loop before restoring registers and returning.
- `fill_two_buffers_with_ones`: Saves all registers, then reads two pointers from offsets 128 and 132 of the structure in a4.
- `set_clear_flags_and_counters`: Sets a bit flag in a structure, initializes a counter field, and performs conditional checks on another field to either set or clear flags and counters based on specific byte values.
- `resolve_entity_screen_position`: Checks two entity structures for collision via a helper; if no collision, increments a counter at offset 10 of the structure in a4 and upon reaching four, selects a random value and applies position offsets from lookup tables to the X and Y coordinates at offsets 0 and 2.
- `compare_two_structures_and_set_flag`: For each of two structures, checks validity conditions including a flag at offset 14, a type field against values 8 and 9, and a byte at offset 12 being at most 95.
- `check_pickup_conditions`: Checks that a5's type field equals 5, verifies position overlap between a4 and a5 within a distance from a lookup table indexed by a5 offset 24, confirms a4 flag at offset 177 is clear, then calls two subroutines to reject certain values before adding scaled points from a5 offset 10 to a4 offset 168 and setting flags at offsets 193, 192, and 194.
- `update_sprite_position_from_table`: Checks conditions related to sprite state in the structure at a5, increments a counter at offset 8, then reads indexed word values from tables pointed to by offset 20 of the structure.
- `frag_move_lsr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then returns.
- `find_sentinel_in_list`: Searches forward through a linked list starting at offset 20 of the structure in a5, comparing each node's first long word against the difference between offsets 16 and 20.
- `read_table_byte_by_index`: Computes an offset from two input values in d2 and d3 by dividing d3 by 10, multiplying the quotient by 20, and adding the result of shifting d2 right by 4 bits, then adds that offset to a base table pointer in a1.
- `resolve_entity_position_and_apply_offsets`: If d7 is nonzero, calls a helper to get a value and selects a base address of either decimal 112 or 440 depending on whether it is below 82.
- `process_entity_state_machine`: Dispatches on a state byte at offset 16 of the structure in a4, running per-state logic that includes setting countdown timers at offsets 31, 29 and 30, computing a distance value stored at offset 164, scanning a lookup table for a matching entry to replace the result in a1, and branching to further handlers based on specific coordinate values loaded into a1.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `lookup_sprite_id_from_coordinates`: Reads two 16-bit coordinate values from the structure pointed to by a4, converts one into a table index via a helper routine, then searches up to three byte-sequence tables for a matching entry and returns the corresponding sprite identifier (256, 260, or 264) in a1.
- `lookup_string_table_entry`: Reads two 16-bit values from the structure pointed to by a4, computes an index via a helper call, then sequentially searches up to three null-terminated string tables (at offsets 14531, 14534, 14537) for a matching entry; if found, returns the address of the corresponding result slot (596, 600, or 604).
- `frag_tst_bne_movea_move_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies 12 to a1, then copies 1 to the memory at an offset from a4, then calls another routine, then returns.
- `process_room_transition_input`: Checks if the room transition flag at offset 178 of the structure in a4 is clear, setting it and loading a new room if so; otherwise, it processes directional input to scroll the view or move between rooms, updating coordinates at offsets 20 and 160.
- `compute_table_offset_update_flags`: Reads two 16-bit values from offset 20 of the global structure, calls a validation routine, and loops subtracting 16 while the returned value equals -3.
- `copy_matched_record_data`: Searches a linked list pointed to by a1 for an entry whose first word matches the word at a0.
- `compute_table_index_and_copy_record`: Reads two 16-bit values from offset 20 of the structure in a4, calls a validation routine, and retries by subtracting 16 while the result equals -3.
- `check_entity_collision_bounds`: Searches a table for an entry matching the value in d7, adjusts coordinates based on a threshold comparison with offset 20 of a4, and iterates through potential collisions.
- `update_entity_position_with_bounds`: Calls initialize_color_table_and_clear, decrements a counter at offset 180 of the structure in a4, and if it reaches zero sets offset 168 to 2048 and returns.
- `scan_forward_for_valid_entry`: Reads a word index from offset 0 and a second word from offset 2 of the structure in a4, then loops forward by 16 per iteration up to 320.
- `scan_backward_for_valid_entry`: Reads a word index from offset 0 and a second word from offset 2 of the structure in a4, then loops backward by subtracting 16 per iteration until the index becomes negative.
- `update_position`: Updates position coordinates based on velocity and boundary checks, modifying movement parameters and handling collision states through conditional logic and table lookups.
- `compare_and_update_values`: Compares word values from a structure with values from two tables, performs exchanges and comparisons between these values, and based on the results calls another routine multiple times while setting specific values to -1.
- `update_sprite_data_from_table`: Loads sprite-related data from a table using index values from a structure in a5, compares a byte value with a stored word at offset 4 of the target entry, and updates the word when different.
- `update_sprite_data_alternate`: Similar to another sprite update routine but uses a5-relative indexing through a pointer at offset 102 of a4, reads a word from offset 2 of the target entry, shifts it left by 3 bits and stores the result at offset 182.
- `reset_and_process_color`: Checks a byte value at offset 175 of the structure in a4, resets it to zero if it is nonzero and less than 5, calls another routine, processes color data by calling yet another routine with specific parameters, then clears a table of 32 words via a dbra loop.
- `process_and_clear_color_table`: Calls another routine to process color data, then calls a second routine with counters in d5 and d6 set to 2.
- `swap_registers_fill_hardware`: Sets a flag byte at offset 107 of the structure in a4 to 1, then swaps pairs of long values stored at offsets 120-127.
- `search_byte_sequence`: Scans a byte sequence pointed to by a0 for the target value in d1, incrementing an index each iteration.
- `clear_display_buffers_2`: Clears display buffers by writing 65535 to a series of memory locations, initializes a global variable to zero, and performs conditional operations based on a test value.
- `load_and_write_level_data`: Opens a file via the DOS library using a filename from d0, reads numerous blocks of data into various offsets within the structure in a4 (including offsets 0, 2, 12, 18, 20, 26, 144, 160, 162, 164, 184, 166, 168, 170, 172, 176, 178, 180, 182, 184, 186, 192, 194), copies two data blocks from fixed memory addresses, and closes the file.
- `open_and_read_data_file`: Opens a file by calling dos.Open with a filename pointer from d0 and a buffer of size 1006 (offset 1005), then repeatedly calls dos.Read to fill numerous fields at various offsets within the structure in a4, including two blocks of 64 bytes each and several smaller entries.
- `process_camera_trigger_zones`: Iterates over a table of rectangular trigger zones loaded from a global pointer, testing whether the camera position (words at offsets 0 and 2 of the structure in a4) falls within each zone's bounding box; on a match it selects one of up to five sub-entries by priority index, skipping entries whose associated flag at offset 388 plus an index is nonzero.
- `setup_camera_viewport`: Computes a camera position from two 16-bit tile coordinates passed in d0 and d1, then sets up three viewport layers (background, midground, foreground) by writing chip memory pointers at offsets 84, 76, and 88 of the structure pointed to by a6, along with scroll masks at offset 116 and clipping values at offsets 102 and 98.
- `sum_indexed_table_word_offsets`: Loops over a null-terminated byte-index list in a0 for d2 iterations, reading each index to look up a four-byte entry at offset 256 of the structure pointed to by a global pointer.
- `accumulate_offsets_and_invoke_callback`: If d0 equals -32768 it runs an initial loop over a null-terminated byte-index list to accumulate word values from four-byte table entries.
- `handle_input_state`: Reads joystick input from the CIAA_PRA hardware register, checks bit 7 of that register along with bit 0 at offset 149 of the structure in a4, and sets or clears a byte value at offset 146 based on these conditions.
- `map_masked_flags_to_table_value`: Reads a word at offset 12 of the structure in a6, masks it with decimal 771, and runs two nested loops (outer two iterations, inner 1024-iteration delay).
- `decode_bitstream_to_buffer`: Decodes a bitstream read backwards from a source pointer, using variable-length Huffman codes with a lookup table at a PC-relative address, and stores decoded bytes into an output buffer growing downward.
- `copy_sprite_frame_data`: Iterates over 20 columns and 20 rows of sprite data entries, reading a 16-bit type code from each entry to compute an offset into a graphics data table via a page-base lookup.
- `decrypt_data_block`: Processes a block of data by performing byte substitutions using a lookup table, then advances pointers through multiple iterations of this operation.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `shuffle_bytes`: Reads pairs of bytes from a buffer and swaps their positions using values from a lookup table, processing a specified number of iterations.
- `initialize_graphics_data`: Sets up graphics-related parameters in a data structure pointed to by a6, including offsets, dimensions, and flags based on input values from a0, then updates pointers and calculates derived values for rendering.
- `initialize_alternate_graphics_data`: Similar to another initialization routine but uses a multiplier of 3 instead of 4 when computing the stride value stored at offset 88 of the structure in a6, and has fewer conditional branches for pointer setup.
- `update_sprite_position`: Calculates and updates sprite position coordinates based on input values and stores the results in global variables.
- `loop_color_processing`: Processes color components in nested loops controlled by counters in d5 and d6, calling another routine to adjust each component.
- `process_color_components`: Processes color component differences by masking values with masks 3840, 240, and 15, then adjusting each component up or down based on comparison results before storing the combined result back to memory in a loop controlled by d7.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies 1 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_add_bcc_eori_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is clear, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `initialize_entity_and_screen`: Clears a 32-word table, initializes display buffers, then checks whether a timer at offset 202 of the structure in a4 has reached the threshold at offset 212; if so it sets a transition flag at offset 474, increments a counter at offset 186, calls display and color routines, resets the timer, and loops until the value returned from a lookup routine matches the word at offset 160.
- `copy_tile_data_between_buffers`: Copies blocks of 27 bytes between two tile buffers using indices from offsets 160 and 162 of the structure in a4, performing four separate copy operations with dbra loops and then storing two long values at offset 20 of each buffer.
- `update_position_values`: Updates position-related values in a structure by comparing against lookup table entries and modifying based on comparison results, with different paths for conditional checks on a flag at offset 173.
- `program_cia_b_timer_registers`: Writes the low and high bytes of its input to the CIA B timer registers and sets two further CIA B control registers, then polls the interrupt control register until bit 1 is set before returning.
- `update_buffer_pointers`: Updates two global pointers by adding calculated offsets and performs bitstream decoding operations on data from specific memory locations.
- `interpolate_byte_sequence`: Walks through a byte array computing linear interpolation steps between consecutive differing values, writing intermediate bytes with an offset of 128 added, using division and rounding to determine step sizes.
- `fade_out_audio_volume`: Checks a flag at offset 476 of the structure in a4, then performs a delay loop counting down from 8192 while decrementing a volume counter from 64 to 0, storing each value at offset 472, and finally clears all four audio channel volume registers.
- `fade_in_audio_volume`: Checks the same flag at offset 476 as another routine, then performs a delay loop counting down from 8192 while incrementing a volume counter from 0 up to 64, storing each value at offset 472 of the structure in a4.
- `render_sprite_frame_batch`: Finds the next frame index by scanning 128 entries for a value greater than the current, then iterates up to 30 sprite descriptors from the selected frame block.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_movea_addq_move_cmp_blt_clr`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then compares d0 with the memory at an offset from a4, then branches if the comparison was less, then clears the memory at an offset from a4, then jumps to another point in the code.
- `initialize_four_audio_channels`: Loads four source structure addresses at offsets 720, 748, 776, and 804 from a4 paired with four destination audio DMA register bases starting at chip address a fixed address in 16-byte steps, then calls a channel initialization subroutine for each pair before branching to another routine.
- `select_branch_by_division_remainder`: Reads a byte from offset 250 of the structure in a4, divides it by 3 using signed division, and branches based on the remainder: if zero it takes one path, if two another, otherwise it reads a byte from offset 3 of the structure in a6, shifts it right by 4 bits, and branches to a third location.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_and_find_minimum_value`: Loops 36 times reading words from memory at offset 512 of the structure in a4 with stride 2, comparing each against a value loaded from offset 16 of a6, and branches to another routine when a word is greater than or equal.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `configure_audio_dma_and_advance_index`: Reads a byte index from offset 589 of the structure in a4 and uses it to look up a value in a table at offset 952, multiplies by 32, adds a word from offset 590, and clears the word at offset 594; then calls a channel setup subroutine four times for audio DMA bases at a fixed address through a fixed address paired with structures at offsets 720 through 804 in a4, before branching to another routine.
- `process_command_structure_fields`: Reads a 4-byte command from a table indexed by d1 into a6, extracts a high-nibble type code from bytes 0 and 2, looks up a pointer from a table at offset 596 of the structure in a4 and data entries from a3 scaled by 30, then populates fields in the structure at a6 including a position pointer, velocity scaled by a factor at offset 472 of a4, and display coordinates.
- `dispatch_command_from_structure_2`: Updates fields in the structure at a6 by adding d3 to a long word at offset 4 and storing it at offset 10, copies a word from an indexed table into offset 14, then checks if the masked word at offset 0 is nonzero.
- `configure_dma_and_dispatch_command`: Masks a word from the structure in a6, writes it to DMACON, copies source and length fields into a target structure via a5, ORs the DMA value into a global flag at offset 594 of the base in a4, then branches to a command dispatcher that handles five sub-codes involving CIAA register access, counter updates, and speed calculations.
- `update_audio_dma_channels`: Waits twice using a counter of 300 iterations, then sets bit 15 in the DMA control register and copies audio sample pointers and lengths from four channel structures at offsets 804, 776, 748, and 720 into the corresponding AUD0 through AUD3 hardware registers.
- `compare_and_set_flag_byte`: Reads a word from the structure in a6, masks it with 4095, stores it at offset 24, then compares it to the original unmasked word at offset 16.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `clamp_value_to_minimum_bound_2`: Transfers a byte from offset 3 to offset 23 of the structure in a6 if nonzero, then checks whether the word at offset 24 is nonzero.
- `clamp_value_to_minimum_bound`: Subtracts d0 from the word at offset 16 of the structure in a6, compares the result against the word at offset 24, and if that value is less (signed), stores it into offset 16 and clears offset 24 to zero, then writes the final value of offset 16 into offset 6 of the structure pointed to by a5.
- `compute_velocity_from_table`: Reads a control byte from offset 3 of the structure in a6, uses bits from offset 27 to index into a table at offset 480 of the global base, multiplies the table entry by the low nibble of the control byte, shifts right by 6, and adds the result (negated if bit 7 of offset 27 is set) to a word at offset 16 of the structure in a6.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_entity_movement_mode`: Reads a 12-bit value at offset 2 of the structure in a6; if zero it copies the word at offset 16 to offset 6 of the structure in a5 and returns, otherwise extracts the low nibble as a mode selector and branches to one of five handlers.
- `adjust_speed_from_control_byte`: Reads the high nibble of the control byte at offset 3 of the structure in a6; if nonzero it adds that value to a word at offset 18, clamps it to 64, multiplies by a global speed factor and shifts right by 6.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `subtract_and_clamp_word`: Subtracts a byte from a word, clamps the result to a minimum threshold, and stores the lower twelve bits of the result into a global variable.
- `add_and_clamp_word`: Adds a byte to a word, clamps the result to a maximum threshold, and stores the lower twelve bits of the result into a global variable.
- `dispatch_command_from_structure`: Reads a command code from offset 2 of the structure in a6, masks it to the low four bits, and branches to one of five handlers based on whether the value is 11, 12, 13, 14, or 15; otherwise returns.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts the memory at an offset from a4, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a4, then inverts the memory at an offset from a4, then returns.
- `frag_cmpi_ble_move_ext_muls_asr_rts`: Short code fragment that compares the memory at an offset from a6 with 64, then branches if the comparison was less or equal, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then sign-extends d0, then multiplies d0 by the memory at an offset from a4 (signed), then shifts d0 right by 6, then copies d0 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then returns.

### CMXD4#unpacked

- `initialize_and_run_main_loop_2`: Saves all registers, forbids tasks via exec.Forbid, sets DMACON to 32 (bit 5 only), then calls several initialization subroutines including patching trap vectors, opening graphics.library, initializing a four-entry table, and building a music sample pointer table.
- `patch_trap_vectors_and_check_blitter`: Patches three trap-handler slots at offsets 768, 800 and 832 with either a plain RTS or a JSR to an address followed by RTS, depending on bits 0 through 2 of a global flags variable.
- `dispatch_library_and_resource_operations`: Tests several global variables against the value 3072 and branches accordingly: one path disables DMA, calls two subroutines, stores a pointer into a structure at offset 50, closes a library via an exec library call, permits another library, and restores registers; other paths load source and destination addresses into a0 and a1, clear individual bits in a global byte at offset 4D80, and branch to a copy routine.
- `copy_font_glyphs_to_buffer`: Reads two character codes from the buffer in a0, subtracts 32 from each to index into a font table at a fixed address, and copies 7 bytes per glyph into the destination in a1 with a stride of 42 bytes between rows.
- `open_graphics_library_and_init_font`: Opens the graphics.library via exec.OpenLibrary using a name string loaded from a PC-relative address, stores the returned library pointer into a global variable and also into a5, saves the original library entry at offset 32 into another global, replaces it with the address of a local table, then branches to a routine that copies font glyph rows from a character table into a screen buffer.
- `copy_font_rows_to_screen_buffer`: Reads 39 character codes from a table at a PC-relative address, subtracts 32 from each to index into a font glyph table, and copies 7 bytes per glyph into the destination buffer with a stride of 42 bytes.
- `update_bouncing_position_phases`: Calls a helper routine, then updates three phase counters using bounce logic with direction toggles at boundary values (4010/3857 for step 17, 4080/1360 for step 272, and 10/1 for step 1).
- `copy_single_glyph_to_buffer`: Takes a character code in d0, subtracts 32, multiplies by 8 to index into a font table at a fixed address, then copies 7 bytes from that glyph into the destination pointed to by a1 with a stride of 42 bytes between each byte written.
- `wait_and_start_blt_copy`: Polls bit 6 of the DMA control register until it clears, then sets BLTAPTH and BLTDPTH to two chip memory addresses, writes all-ones to BLTCON0 for a fill pattern, zeroes BLFCON, sets BLTCON0 to 59888 and BLTCON1 to zero, and writes 597 to BLTSIZE to start a blit of that many pixels.
- `advance_wrapping_table_index`: Reads a word index from a global variable, uses it to look up a byte in a local table via the pointer in a0; if that byte is zero it resets the index to zero and re-reads.
- `advance_table_entry_index`: Loads the address of a byte table into a0, reads a word index from a global variable, and tests the byte at that index.
- `initialize_four_entry_table`: Loads a base value into d0, then writes four entries of eight bytes each into a table starting at a fixed address.
- `init_music_sample_table`: Searches a byte table for the smallest value among 128 entries, then builds a pointer table by linking zeroed 30-byte entries to sample start addresses indexed from a second table.
- `clear_audio_volumes_set_dma`: Clears the four audio channel volume registers (AUD0VOL through AUD3VOL) by writing zero to each, then writes 15 to the DMACON register to enable DMA channels, and returns.
- `advance_music_player_tick`: Increments a global tick counter and compares it against a pattern-length limit; when the limit is reached it resets the tick, processes four audio channel event structures via a helper, computes sample data addresses from a pattern index byte shifted left by eight and multiplied by four, then writes computed sample lengths into AUD0LCH through AUD3LCH after a DMA start delay loop.
- `process_music_channel_event`: Processes one music event by looking up an instrument table entry, computing sample pointer and length from a pattern data array indexed by a multiplied offset, writing the period to the hardware audio registers at a fixed address with a 300-iteration delay loop, then copying channel parameters (sample pointer, volume, period mask) into four fixed offsets in the custom chip audio register block.
- `apply_audio_period_slide_vibrato`: Compares target and current periods, applies upward or downward slides, computes table-based vibrato, and writes the resulting period through a5.
- `dispatch_channel_effect_command`: Dispatches on the low nibble of the command word at offset 2 of the structure in a6: type 0 selects a period from a table, types 1 and 2 apply pitch-down or pitch-up slides to the period at offset 16 with clamping to decimal 113 and 856, type 3 applies a linear ramp toward a target period at offset 24, and type 4 computes a volume from a table.
- `fill_two_audio_pattern_tables`: Saves all registers, stores two initial word values into a global pair, then loops twice.
- `rotate_word_table_entries`: Saves registers, then loops 56 times copying words from offset 2 of entries pointed to by two pairs of pointers.

### Pl#unpacked (raw code file, load address unknown)

- `invoke_entity_subhandlers_pair`: Saves all data and address registers, loads a pointer from offset 296 of the structure in a4, backs it up by 64 bytes, then calls two function pointers stored at offsets 268 and 272 of that structure with the adjusted pointer as argument.
- `dispatch_entity_subhandler`: Reads a 16-bit index from the pointer stored at offset 296 of the structure in a4, advances that pointer by two bytes, and uses the doubled-and-doubled index to look up a handler address from a local jump table.
- `process_player_entity_frame`: Processes a player or entity structure in a4 through many subroutines: copies glyph data from a font table, converts numbers to decimal strings, updates position and velocity with boundary clamping, packs coordinates into bitmaps, invokes drawing callbacks, iterates sprite queue entries, handles joystick fire via CIAA_PRA, processes collision with delay loops, and computes tile parameters for rendering.
- `process_conditional_data_entries`: Calls a helper, then checks sign bits of values at offset 6 and in registers d3 and d4 to select branches.
- `render_sprite_batch_entries`: Checks that a byte at offset 6 of a global structure equals 255, otherwise returns.
- `frag_move_movea_swap_rts`: Short code fragment that copies a0 to d0, then copies the memory at an offset from a4 to a2, then copies d0 to the memory at an offset from a2, then swaps the halves of d0, then copies d0 to the memory at a2, then returns.
- `find_visible_sprite_index`: Computes screen coordinates from camera offsets at structure fields 222 and 224, then iterates backward through a sprite table in a1 checking each bounding box against those coordinates, returning the matching index in d3 or negative one if none is found.
- `lookup_and_test_byte_table`: Reads a byte from the buffer in a0 as an index into a table at offset 388 of the structure in a4, then reads the next byte from a0.
- `frag_lea_moveq_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads 0 into d0, then returns.
- `frag_st_moveq_rts`: Short code fragment that sets the memory at an offset from a4 to all ones, then loads 0 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `convert_number_to_string`: Saves registers, then converts a word value in d0 to decimal digits by repeatedly dividing by 10.
- `update_position_and_velocity`: Saves registers, copies the word at offset 256 of the structure in a4 to offset 258, then loads a new word from offset 10 of the structure in a6 into offset 256.
- `clamp_coordinates_to_bounds`: Compares current coordinates with calculated boundary values and updates the coordinates to stay within specified limits.
- `pack_coordinates_into_bitmaps`: Reads coordinate words from offsets 252 and 254 of the structure in a4, adds constants 8 and 16 respectively, and stores the low bytes into two four-byte tables at fixed PC-relative addresses.
- `compute_tile_coordinate_offsets`: Loops over a count read from offset 226 of the structure in a4, calling a helper routine four times per iteration with different pairs of coordinates and a stride value from offset 228.
- `calculate_direction_and_position`: Calculates directional and positional data based on coordinate differences, performs bit operations, and stores results in a structure.
- `invoke_two_drawing_callbacks`: Loads a pointer from offset 300 of the structure in a4 and calls the routine at offset 268, then advances the pointer by one and calls the routine at offset 272.
- `iterate_sprite_queue_entries`: Saves many registers, then loops up to eight times over a table of twelve-byte entries starting at a PC-relative address.
- `test_input_and_loop_sprite_calls`: Tests whether the word in d2 is zero and exits if so, otherwise stores its low byte into a global variable at offset 107 of the structure pointed to by a4.
- `process_collision_with_delay_loop`: Saves a5, tests bit 6 of a flag byte at offset 2 of the structure in a6 and exits immediately if set; otherwise loads a pointer from offset 238 of a4, adds two to it, reads a count from offset 246, sets up pointers for a delay loop and a secondary handler, loads 15 into d6 as a repeat count, and calls another routine that performs the collision or interaction processing.
- `execute_delayed_multi_call_loop`: Saves registers d0-d7 and a0-a5/a3, then tests the word in d5: if negative it skips to a simpler loop that repeatedly calls another routine while decrementing d6.
- `adjust_color_nibble_differences`: Loops over entries pointed to by a0 and a1, extracting three nibbles from each 16-bit word using masks of decimal 3840, 240, and 15.
- `check_and_set_flag`: Checks a byte value at offset 107 of a structure in a4, sets it to 1 if zero, then repeatedly checks if the same byte equals itself until it becomes zero.
- `render_sprite_batch_to_buffer`: Processes a batch of entries from a data buffer in a0 using a count in d2 and a PC-relative lookup table.
- `compute_sprite_tile_parameters`: Decomposes input values into tile indices and offsets, stores computed parameters at offsets 136 and 138 of the structure in a4, then loops over sprite rows writing display attributes, source pointers, and position data into a sprite entry pointed to by a6.
- `update_position_data`: Processes position and movement parameters from input registers and updates several global variables with computed values.
- `initialize_render_data`: Sets up rendering coordinates and data structures based on input parameters, including boundary calculations and bit flag manipulations.
- `handle_joystick_fire_button`: Calls a helper routine with a pointer to offset 146 of the structure in a4, then tests bit 7 of CIAA_PRA. If that bit is set, it clears the byte at the pointer.
- `apply_direction_offset_to_position`: Reads a 16-bit word at offset 12 of the structure in a6, masks it with the constant 771 to select one of eight direction codes, then maps that code to an index and adds corresponding x and y offsets from two lookup tables to the words at offsets 252 and 254 of the structure in a4.
- `update_position_data_2`: Processes coordinate differences and updates position-related data in a structure, including boundary checks and bit flag manipulations.

### SC#unpacked (raw code file, load address unknown)

- `initialize_and_run_main_loop`: Sets up chip memory pointers, initializes collision state at offset 140 of the structure in a4 to seven, and places sprites using a table lookup and subroutine calls.
- `initialize_collision_data`: Sets a global word variable at offset 140 of the structure in a4 to 7, clears the adjacent word at offset 142, then loops four times reading two words from a table via pointer arithmetic and calling another routine for each entry before returning.
- `read_cia_pra_register`: Calls another routine, then reads a single byte from a hardware I/O register and returns it in the low byte of d0.
- `frag_bsr_moveq_btst_bne_rts`: Short code fragment that calls another routine, then loads 0 into d1, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then loads 1 into d1, then returns.
- `map_input_to_value`: Maps input values to specific return values through a series of comparisons, returning different constants based on matching conditions in a lookup table.
- `process_collision_data`: Processes collision-related coordinates and updates global variables with computed values based on input parameters and bitwise operations.
- `frag_move_add_bcs_eori_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the carry flag is set, then exclusive-ors 15733 into d0, then copies d0 to the memory at an offset from a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_via_loaded_function_pointer`: Saves registers d2-d7 and a2-a4 on the stack, loads a structure pointer from a fixed address at 16320, reads a function pointer and data word from it, sets up a0 to point to the custom chip base at an address and a6 from system variable 4, then calls through the loaded function pointer via jsr before branching into another code fragment.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then returns from the exception.
