# Game 3967 (hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03967). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2737032 top-level bytes in 325 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 240 of 240 units identical (bytes and relocations), 93 raw-word lines |
| Functions named and described | pass, 312 of 312 named (0 author symbols), 312 of 312 described (164 by rule, 133 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4613 of 4627 (99.70%) |
| Recovered without load address (counted in proof 1, flagged) | 217334 bytes, 17 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8165 of 8215 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 974208 |
| code | 28752 |
| data | 1696045 |
| padding | 12427 |
| unused | 25600 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:type | 2 | 117 | 2 |
| Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo | 4 | 368 | 12 |
| Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:bootblock | 1 | 10 | 1 |
| Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 875 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3225 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 116 | 3 |
| Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo#unpacked | 1 | 875 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |

## Cases handled

- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 2 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 2 of 3)[cr Amiga Masters].adf: custom-format (non-DOS) disk, 1737 non-empty blocks: matched against track-loaded segments
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:71: PowerPacker Data (xfd)-packed, unpacked with ancient (4164 -> 11208 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:72: PowerPacker Data (xfd)-packed, unpacked with ancient (37560 -> 143428 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:21: PowerPacker Data (xfd)-packed, unpacked with ancient (14756 -> 51272 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:6E: PowerPacker Data (xfd)-packed, unpacked with ancient (15100 -> 54280 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:25: PowerPacker Data (xfd)-packed, unpacked with ancient (3356 -> 12700 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:26: PowerPacker Data (xfd)-packed, unpacked with ancient (19588 -> 35200 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:1E: PowerPacker Data (xfd)-packed, unpacked with ancient (16952 -> 51272 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:82: PowerPacker Data (xfd)-packed, unpacked with ancient (16004 -> 22896 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:85: PowerPacker Data (xfd)-packed, unpacked with ancient (22380 -> 72496 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:31: PowerPacker Data (xfd)-packed, unpacked with ancient (14476 -> 51064 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:89: PowerPacker Data (xfd)-packed, unpacked with ancient (36812 -> 84440 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:2A: PowerPacker Data (xfd)-packed, unpacked with ancient (5236 -> 14044 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:34: PowerPacker Data (xfd)-packed, unpacked with ancient (62256 -> 79592 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:2F: PowerPacker Data (xfd)-packed, unpacked with ancient (7408 -> 31284 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:99: PowerPacker Data (xfd)-packed, unpacked with ancient (14308 -> 40008 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:3F: PowerPacker Data (xfd)-packed, unpacked with ancient (16780 -> 32200 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:04: PowerPacker Data (xfd)-packed, unpacked with ancient (8064 -> 22008 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:06: PowerPacker Data (xfd)-packed, unpacked with ancient (8884 -> 20888 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:5F: PowerPacker Data (xfd)-packed, unpacked with ancient (95484 -> 202112 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:74: PowerPacker Data (xfd)-packed, unpacked with ancient (16780 -> 32200 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:1D: PowerPacker Data (xfd)-packed, unpacked with ancient (4164 -> 11208 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:1E: PowerPacker Data (xfd)-packed, unpacked with ancient (28116 -> 107412 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:28: PowerPacker Data (xfd)-packed, unpacked with ancient (14476 -> 51064 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:7F: PowerPacker Data (xfd)-packed, unpacked with ancient (122372 -> 340380 bytes)
- hugo - skaermtrolden (19xx)(silverrock)(dk)[cr amiga masters][t +2 afl](disk 3 of 3)/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:3B: PowerPacker Data (xfd)-packed, unpacked with ancient (7408 -> 31284 bytes)
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 613 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3214 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 58 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo: crunched executable unpacked with ancient scan (emu (own depacker stub), 55116 -> 217334 bytes), 12 of 12 windows confirmed in reference RAM, loaded at an address: recovered as u237
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 2 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 2 of 3)[cr Amiga Masters].adf: blocks 1376-1759 (bytes 704512-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.04)
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 112 bytes, added as run-time units
- hugo - skaermtrolden (19xx)(silverrock)(dk)(disk 1 of 3)[cr amiga masters]/Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 217334 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 692736 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo

- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `load_hunks_and_apply_relocations`: Allocates memory via Exec for each hunk listed in the loaded program header, copies hunk data into the allocated buffers, then iterates over all hunks applying AmigaDOS relocation types 1001 and 1002 (absolute long fixups), 1003 (skip), and 1004 (addend application) by reading relocation entries from the header table and patching the loaded memory.
- `frag_tst_beq_addq_moveq_rts`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `traverse_tree_and_copy_nodes`: Walks a linked or tree structure starting from a global pointer in a5, following child pointers indexed by d1 with left-shift arithmetic.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (suba.w) and then falls through into the code that follows, with no return of its own.
- `copy_memory_blocks`: Performs a complex memory copy operation involving conditional loops and bit-shifting logic to move data between memory locations.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_subq_lsr_roxl_bne_move_dbra`: Short code fragment that loads 0 into d1, then subtracts 1 from d0, then shifts d5 right by 1, then rotates d1 left through the extend flag by 1, then subtracts 1 from d7, then branches if the last result was not zero, then copies 32 to d7, then copies the memory just below a0 (moving a0 down) to d5, then loops back while counting down d0, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (movep.w, ext.w, or.b) and then falls through into the code that follows, with no return of its own.
- `decode_huffman_bitstream_to_table`: Copies bytes from a global source table into a working buffer up to an offset computed from that table's base, then decodes a bitstream stored in a long word by repeatedly calling a bit-extraction routine and a Huffman lookup routine.
- `extract_byte_and_call_bit_routine`: Pops a long word from the stack pointed to by a0, stores its low byte into d7, writes that value as a word through a5, sets the condition code register to 16, rotates d0 right by one bit with extend, and returns.
- `count_bits_and_copy_bytes`: Shifts d0 right one bit at a time in a loop, calling another routine when the shifted value reaches zero, accumulating results via addx.

### Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)[cr Amiga Masters][t +2 AFL](Disk 3 of 3).adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_library_install_vectors`: Opens a library by name from a table at offset 314F2, stores the returned handle into a global variable, then opens another library via the system base pointer and saves its interrupt vector (at offset 50) into a global variable before replacing it with a custom handler address.
- `initialize_sprite_pointer_tables`: Loops with an index starting at 52, incrementing by 52 each iteration until it reaches 8320.
- `initialize_structure_with_constants`: Calls another routine, then stores constant values into fields at offsets 64 (2544), 66 (0), 70 (pointer from a4), 84 (pointer from a3), 70 (65535), 100 (0), 102 (32), and 88 (11530) of the structure pointed to by a5, then calls another routine again before returning.
- `initialize_structure_variant_two`: Calls another routine, then stores constant values into fields at offsets 64 (2544), 66 (0), 70 (pointer from a4), 84 (pointer from a3), 70 (65535), 100 (0), 102 (0), and 88 (10266) of the structure pointed to by a5, then calls another routine before returning.
- `decompress_four_tables_vsync_loop`: Loops up to 170 times, each iteration calling a decompression routine four times on consecutive data tables spaced 52 bytes apart, then waits for the vertical blank bit in the custom chip video status register before checking whether the iteration counter has reached 170.
- `initialize_data_tables`: Finds the maximum byte value in a table, uses it to calculate an offset, and then clears several memory locations using a loop.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channel_state`: Increments a global frame counter, resets it on overflow, then loads four audio channel descriptors from a table indexed by two counters and calls a subroutine for each to fill hardware DMA structures.
- `wait_vbi_then_update_audio_channels`: Waits for four vertical blank interrupts by polling the vertical start-of-frame register until its value changes, then busy-loops eight times.
- `initialize_object_from_type_table`: Loads an object pointer from a table indexed by d1, reads a type index from the combined high nibbles of the first two bytes, looks up graphics and animation data from tables at a fixed address and via a3, and populates fields for sprite pointer, dimensions, frame counter, and direction.
- `update_coordinate_with_bounds`: Reads a 16-bit counter at offset 22 of the structure in a4; if nonzero, reads a direction byte at offset 20 and a magnitude byte at offset 21, then adds or subtracts the magnitude from a 16-bit value at offset 16.
- `update_coordinate_data`: Calculates a new value using bitwise operations and multiplication from a structure, updates a field in that structure, and stores the result in another field.
- `process_object_movement_type`: Dispatches on the low nibble of the byte at offset 2 of the structure in a4 to move the word at offset 16 by the magnitude at offset 3 with bounds clamping, or to update a scroll position using a direction and speed from offsets 20-22, then writes the result to offset 6 of the structure in a5.
- `process_scoreboard_display`: Manages a scoreboard display state machine that reads characters from a script table, sets a speed value based on command codes (letters v through z mapping to increasing values), and uses the Blitter to copy digit graphics from a tile table at chip address corresponding to a fixed address into two screen buffers by computing source and destination addresses from the parsed score digits.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `load_graphics_resources_and_pointers`: Calls two library routines through the system base pointer in a6 (one with parameters 4, 416, 426 and another with a data address), stores a global address, then writes four pairs of 32-bit addresses split into high and low words into consecutive global variables at offsets from a base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_8`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this unreached range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_misidentified_data_sequence_2`: Comprises fourteen data words in the segment decoded into a complex pseudo-code pattern by the disassembler, but the underlying bytes are a data table rather than working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_8`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this unreached range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bit_fields_in_structure`: Sets specific bits in multiple bytes of a structure pointed to by a0 using computed offsets derived from an index in d0, OR-ing values such as 96, 192, and 64 into the bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_4`: An eighteen-word block of zeros decoded as no-op ori.b instructions to d0, located in a different segment offset from the others; it is a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_register_constant_data_words`: An eleven-word block containing zeros, a bclr instruction pattern, and constants like 64, 128, 48, and 192 applied to registers d0, d6, d7 and memory via a0; it is a data table referenced by address, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_4`: Thirteen ori.b #0,d0 words in this range are data values forming a lookup or configuration table rather than executable code; no operations are performed and nothing is called.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bclr`: Short code fragment that merges 0 into d0, then clears bit d1 of d0, then merges 0 into d6, then merges 48 into d0, then merges 0 into d0, then merges 64 into the memory at a0 (advancing a0), then merges 0 into d0, then merges 192 into a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `null_data_padding_area`: Comprises fourteen no-op ori.b instructions to d0, all of which are zero words decoded as harmless operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bclr`: Short code fragment that merges 0 into d0, then clears bit d1 of d0, then merges 0 into d6, then merges 48 into d0, then merges 0 into d0, then merges 64 into the memory at a0 (advancing a0), then merges 0 into d0, then merges 192 into a fixed memory address.
- `indexed_byte_store_sequence`: Clears d0, stores a zero byte at the address in a0 indexed by d0 multiplied by 4, then ORIs immediate 64 into the byte at a0 and post-increments a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_mixed_data_constants`: Contains thirteen words with immediate values including 192 and 128 applied to byte operands via a0 and a4 pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_4`: Consists of fifteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_bitmask_into_two_structures`: ORs the constant 192 into the first byte of a structure pointed to by a0 and also into the first two bytes of another structure pointed to by a4, then ORs 128 into the second byte of the first structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_4`: Consists of fifteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_region_as_code`: A sequence of sixteen ori.b instructions with immediate value zero targeting various registers and memory locations, which are no-ops that change nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroed_data_table_region`: Consists entirely of eighteen ori.b instructions with immediate value zero to data registers, each of which is a no-op.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_addi`: Short code fragment that merges 0 into d0, then merges 0 into the memory at a0 (advancing a0), then adds 24 to d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_addi`: Short code fragment that merges 0 into d0, then merges 0 into the memory at a0 (advancing a0), then adds 24 to d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `null_filled_data_segment`: Contains sixteen consecutive ori.b instructions with immediate value zero applied to data register d0, all of which are no-ops that leave every register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroed_filler_data_block`: Comprises sixteen identical ori.b instructions with immediate value zero to d0, each performing no modification.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `short_zero_filled_data_area`: Thirteen consecutive ori.b instructions with immediate value zero to data registers, all of which are no-ops.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_operations`: This range contains fifteen sixteen-bit words whose values decode as ori.b with immediate zero to various data registers, each of which is a no-op; this is most likely a data table referenced by address from other code rather than executable instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misdecoded_data_block`: This range is not executable code; the bytes are data words misinterpreted as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_operations`: This range contains fifteen sixteen-bit words whose values decode as ori.b with immediate zero to various data registers, each of which is a no-op; this is most likely a data table referenced by address from other code rather than executable instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_flags_byte_table_entry`: Sets bit 7 of the first byte in a table pointed to by a0, then reads bytes at offsets 1 through 10 without modifying them, and finally ORs value 24 into the byte at offset 11.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code_2`: This range contains fourteen no-op word values (each a data register OR with zero) that change nothing when executed, indicating it is a data table referenced by address from other code rather than executable routine logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_zero_words_2`: Contains eighteen consecutive data words, each decoded as a no-op instruction that leaves its register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_data_table_words`: This range contains thirteen sixteen-bit data words, each with the value zero in the low byte and a small distinct value in the high byte, forming a lookup or pointer table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_9`: Consists of sixteen data words in the segment, decoded as code by the disassembler; the instructions are no-ops that change nothing and the range is not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_valued_data_entries`: Contains fourteen data words all decoding to ori.b with immediate zero to a data register, which changes nothing; this range is a data table referenced by address elsewhere, not working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_9`: Consists of sixteen data words in the segment, decoded as code by the disassembler; the instructions are no-ops that change nothing and the range is not executable code.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `contains_unreached_data_block`: Consists of twelve data words including one that decodes as an indexed store via a0+, but the routine is unreached and the range appears to be a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `stores_sixteen_zero_data_words`: Contains sixteen data words all decoding to ori.b with immediate zero to a data register, which changes nothing; this range is most likely a data table referenced by address, not working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_misidentified_data_sequence`: Comprises thirteen data words in the segment decoded as code by the disassembler; the underlying bytes form a data table rather than working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `holds_short_unreached_data_block`: Consists of fourteen data words in the segment that decode as code performing byte reads and one OR with immediate 24 at offset 2; the range is most likely a data table, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `holds_short_unreached_data_block`: Consists of fourteen data words in the segment that decode as code performing byte reads and one OR with immediate 24 at offset 2; the range is most likely a data table, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_2`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this unreached range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris`: Consists of eleven ori.b instructions with an immediate value of zero applied to data registers and memory through a0, which change no bits; the range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_2`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this unreached range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori`: Short code fragment that merges 0 into d0 (2 times in a row), then merges 6 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 0 into the memory at a0 (advancing a0), then merges 0 into d0 (2 times in a row), then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_3`: Consists of fourteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_4`: Consists of seventeen ori.b instructions with an immediate value of zero applied to data registers and memory, none of which alter any bits; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_5`: Consists of fourteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_6`: Consists of thirteen ori.b instructions with an immediate value of zero applied to data registers and memory, none of which alter any bits; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_7`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_addi_2`: Short code fragment that merges 24 into d0, then merges 0 into the memory just below a0 (moving a0 down), then adds 0 to d0, then merges 24 into d0, then merges 0 into the memory just below a0 (moving a0 down), then merges 0 into d0 (5 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_9`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_2`: Short code fragment that merges 24 into d0, then merges 0 into the memory just below a0 (moving a0 down), then merges 0 into d0 (5 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_9`: Consists of fifteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_immediate_oris_10`: Consists of eighteen ori.b instructions with an immediate value of zero applied to data registers, none of which alter any register contents; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_immediate_values_into_memory`: Builds a value in d0 by OR-ing several immediates together, then uses it as an offset to OR a byte into the buffer pointed to by a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_3`: Short code fragment that merges 0 into d0, then merges 6 into d0, then merges 2 into d0, then merges 0 into an indexed entry from a0, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `is_data_table_not_code`: Contains sixteen no-op instructions that are actually data words misinterpreted as code; every word is zero or near-zero, changing nothing when decoded.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `is_data_table_not_code_2`: Contains eighteen no-op instructions that are data words decoded as code; each word changes nothing when executed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_4`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_4`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table`: A block of sixteen zero-valued 16-bit words that the disassembler decoded as no-op ori.b instructions to d0; it is a data table referenced by address, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_5`: Short code fragment that merges 24 into d0, then merges 4096 into d0, then merges 0 into d0, then merges 128 into the memory at a0 (advancing a0), then merges 0 into d6, then merges 48 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_2`: An unreached block of fifteen zero-valued 16-bit words decoded as no-op ori.b to d0, kept from a prior recovery pass; it is a data region, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_2`: An unreached block of fifteen zero-valued 16-bit words decoded as no-op ori.b to d0, kept from a prior recovery pass; it is a data region, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_6`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_3`: An unreached block of fourteen zero-valued 16-bit words decoded as ori.b no-ops to d0, kept from a previous recovery; it contains data, not working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_6`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).
- `frag_ori_move`: Short code fragment that merges 0 into d0, then copies d0 to d4, then merges 0 into d0, then merges 192 into d0, then merges 24 into the memory at a0 (advancing a0).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_3`: An unreached block of fourteen zero-valued 16-bit words decoded as ori.b no-ops to d0, kept from a previous recovery; it contains data, not working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_word_data_table_5`: A block of eighteen zero-valued 16-bit words misidentified as repeated ori.b no-op instructions to d0; this memory range is a data table referenced by address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bset`: Short code fragment that merges 24 into d0, then sets bit d0 of d0, then merges 0 into d0 (2 times in a row), then merges 192 into the memory at a0 (advancing a0), then merges 0 into d6, then merges 48 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `holds_mixed_constant_data_words`: An unreached sequence of eleven 16-bit words containing zero values and constants such as 192, 16, and 224, decoded as a mix of ori.b and ori.w instructions with pre-decrement and post-increment addressing; it is a data table, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `holds_mixed_constant_data_words_2`: A block of thirteen 16-bit words containing zero values and small constants that the disassembler decoded as ori.b instructions with various addressing modes; this range holds data rather than working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words`: This range is not executable code but a data table referenced by address from other code; the repeated ori.b #0,d0 instructions are zero-valued data words decoded as opcodes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_2`: This range consists of fourteen no-op ori.b #0,d0 words that are actually data values in a table, not working code; it clears nothing and calls nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words`: This range is not executable code but a data table referenced by address from other code; the repeated ori.b #0,d0 instructions are zero-valued data words decoded as opcodes.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_7`: Short code fragment that merges 16 into the memory at a4 (advancing a4), then merges 0 into d0 (3 times in a row), then merges 224 into the memory at a0, then does the same 3 steps again, then merges 0 into d6, then merges 48 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_47`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_48`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_50`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_8`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into the memory just below a0 (moving a0 down).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_3`: This range is a block of fourteen zero-valued data words misinterpreted as instructions; the bytes represent table entries referenced by address elsewhere, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_8`: Short code fragment that merges 0 into d0, then merges 12 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into the memory just below a0 (moving a0 down).
- `undecodable_bytes_51`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_3`: This range is a block of fourteen zero-valued data words misinterpreted as instructions; the bytes represent table entries referenced by address elsewhere, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_53`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_5`: This eighteen-word range is composed entirely of zero-valued data entries decoded as ori.b #0,d0 instructions; it is a data table, not working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_9`: Short code fragment that merges 24 into d0, then merges 0 into an indexed entry from a0, then merges 0 into d0, then merges 112 into the memory at a0 (advancing a0), then merges 0 into d6, then merges 48 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_zero_words`: A table of thirteen consecutive no-op word values (each decoding as an OR immediate zero to a data register) that changes no register state; this range is referenced by address from other code rather than executed as working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_11`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.w, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.w) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_6`: Fourteen zero-valued data words misread as ori.b #0,d0 instructions form a table in this range; it is not executable code and calls nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_11`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.w, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_10`: Short code fragment that merges 0 into d0, then merges 14 into an indexed entry from a0, then merges 0 into d0 (2 times in a row), then merges 192 into the memory just below a0 (moving a0 down).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_6`: Fourteen zero-valued data words misread as ori.b #0,d0 instructions form a table in this range; it is not executable code and calls nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_57`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words_7`: Sixteen ori.b #0,d0 entries in this range are data values forming part of a table referenced by other code; no computation or branching occurs here.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `writes_constants_through_pointer`: Sets register d0 to 24, writes zero to a global word at address 12288, sets d0 to 0, stores 56 through the pointer in a0 and advances it by one byte, clears d6, sets d0 to 48, clears d6 again, stores zero at the address in a0, sets d0 to 0, decrements a0 by 256 bytes, then sets d6 to 96.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_table`: Consists entirely of fifteen no-op ori.b instructions with immediate value zero targeting d0, which are actually zero-valued data words misinterpreted as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_11`: Short code fragment that merges 24 into d0, then merges 6 into a fixed memory address, then merges 48 into d0, then merges 0 into d6, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 96 into d6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_table`: Consists entirely of fifteen no-op ori.b instructions with immediate value zero targeting d0, which are actually zero-valued data words misinterpreted as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_12`: Short code fragment that merges 0 into d0, then merges 6 into an indexed entry from a0, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 96 into d6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block`: Contains fourteen identical no-op ori.b instructions to d0 that change nothing and represent zero-valued data rather than working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_12`: Short code fragment that merges 0 into d0, then merges 6 into an indexed entry from a0, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 96 into d6.
- `undecodable_bytes_58`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_59`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block`: Contains fourteen identical no-op ori.b instructions to d0 that change nothing and represent zero-valued data rather than working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_61`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `inactive_data_word_region`: Made up of eighteen repeated no-op ori.b instructions targeting d0 that perform no meaningful computation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `writes_constants_via_pointer`: Writes a series of immediate values into registers d0, d6 and d7 and stores bytes and a word through pointer a0 using post-increment and pre-decrement addressing modes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_filled_data_segment`: Thirteen consecutive no-op ori.b instructions to d0 that leave all registers unchanged and represent zero-valued data rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_13`: Short code fragment that merges 24 into d0, then merges 6 into the memory at a0 (advancing a0), then merges 0 into d0, then merges 7 into an indexed entry from a0, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 64 into d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_filler_region`: Fourteen repeated no-op ori.b instructions to d0 that are actually zero data words decoded as harmless operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_13`: Short code fragment that merges 24 into d0, then merges 6 into the memory at a0 (advancing a0), then merges 0 into d0, then merges 7 into an indexed entry from a0, then merges 0 into the memory at a0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 64 into d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_filler_region`: Fourteen repeated no-op ori.b instructions to d0 that are actually zero data words decoded as harmless operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_btst`: Short code fragment that merges 16 into d0, then tests bit d3 of d0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 64 into d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_word_padding`: Consists of fourteen no-op ori.b instructions to d0 that are zero-valued data words misread as code by the disassembler.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_btst`: Short code fragment that merges 16 into d0, then tests bit d3 of d0, then merges 0 into d0, then merges 192 into the memory just below a0 (moving a0 down), then merges 64 into d7.
- `fall_through_entry_15`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `undecodable_bytes_62`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: This range contains sixteen identical no-op word values (zero immediate OR'd into a data register) that are actually data words, not executable code; they form a table referenced by address from other routines rather than being executed as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_constants_via_pointers`: Sets several immediate values into registers d0, d3 and d7 using OR instructions, stores two bytes through pointer a4 and three bytes through pointer a0 with post-increment addressing, and writes a word constant to the address pointed to by a0 with pre-decrement.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words`: Comprises fifteen identical no-op ori.b #0,d0 entries that are zero-valued data words decoded as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_16`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_2`: Made up of sixteen no-op ori.b #0,d0 instructions representing zero-valued data words misread as executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_63`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_3`: Consists of eighteen identical no-op ori.b #0,d0 entries, all zero-valued data words decoded as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_64`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_65`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_66`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_67`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_68`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_69`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_70`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_71`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_72`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_73`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_74`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_75`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_76`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_77`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_78`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_4`: Contains eighteen no-op ori.b #0,d0 instructions that are actually zero-valued data words misinterpreted as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_79`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_5`: Composed of sixteen no-op ori.b #0,d0 entries, each being a zero-valued data word decoded as an instruction.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_2`: Short code fragment that merges 0 into d0, then merges 0 into the memory at a0 (advancing a0), then copies d0 to d0, then merges 0 into d0, then merges 24 into d0, then merges 128 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_6`: Made up of fifteen identical no-op ori.b #0,d0 instructions that are zero-valued data words misread as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_17`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, bclr.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_80`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_81`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_82`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_3`: Short code fragment that merges 0 into d0, then merges 0 into the memory at a0, then copies d0 to d0, then merges 0 into d0, then merges 16 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_83`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_18`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, btst.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_84`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_85`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_filled_data_words_7`: Consists entirely of sixteen no-op ori.b #0,d0 entries representing zero-valued data words decoded as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_4`: Short code fragment that merges 0 into d0, then merges 0 into the memory just below a0 (moving a0 down), then copies d0 to d0, then merges 0 into d0, then merges 32 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_2`: Consists of fifteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_19`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, btst.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_86`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_87`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `misread_data_as_or_sequence`: Decoded as a series of OR-immediate operations setting bits 5 and 6 across bytes at offsets from the pointer in a0 down to offset minus 4, but these are zero-valued data words misinterpreted as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_88`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_87`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `misread_data_as_or_sequence`: Decoded as a series of OR-immediate operations setting bits 5 and 6 across bytes at offsets from the pointer in a0 down to offset minus 4, but these are zero-valued data words misinterpreted as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_3`: Consists of sixteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misread_data_as_or_sequence_2`: Decoded as OR-immediate operations setting bits 5 and 6 across bytes at offsets from the pointer in a0 down to offset minus 3, but these are zero-valued data words misinterpreted as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_89`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_90`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_5`: Consists of eighteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_91`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_filled_data_area`: Consists of twelve zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_function_stub`: Contains sixteen instructions with no decompiled function body produced, indicating the range holds data or padding rather than meaningful executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_6`: Consists of fourteen zero-valued words that decode as no-op ori.b instructions to d0, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_92`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_93`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_94`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_95`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_filled_data_region`: Consists entirely of zero words decoded as no-op ori.b instructions with one store-to-predecrement-a0 artifact; this range is a zero-filled data area, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_96`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `mostly_zero_data_block`: Contains sixteen mostly zero words decoded as no-op ori.b instructions to d0 and d2, with one word having immediate value 64; the range is a data table rather than working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_97`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_98`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_99`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_100`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `all_zero_padding_region`: All fourteen instructions are ori.b #0,d0 which changes nothing; this is a zero-filled data area referenced by address, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_101`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_102`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_103`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_data_block_7`: Twelve consecutive zero words each decode as ori.b #0,d0, forming a zero-filled data region that other code references by address rather than executing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sparse_non_zero_data_area`: Twenty-four mostly zero words with one word containing immediate value 8 and two words decoding as btst d0,d0 and ori.b #0,(a0); the range is a data table, not working code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_word_padding_block`: All fourteen instructions are ori.b #0,d0 no-ops from zero words; this is a data table or padding area referenced by address, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_104`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_moveq_rts_2`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_memory_and_set_graphics`: Saves registers d0-d7 and a1-a5, adds an offset in d0 to a bitmap pointer in a0, calls a graphics library function, allocates memory via exec.AllocMem after checking availability with exec.AvailMem, wraps allocation in exec.Forbid and exec.Permit, and writes to COLOR00 and INTENA hardware registers.
- `query_graphics_and_scale_offset`: Saves registers d0-d7/a1-a5, adds the offset in d0 to the bitmap pointer in a0, calls a graphics library function at offset -534 from the system base, tests bit 2 of the result, and if clear divides the offset by 2 then exits early when the absolute value exceeds 8.
- `frag_movem_movea_lea_move_subq_bne_move`: Short code fragment that saves registers on the stack, then copies d2 to a0, then loads the address of a location in the code into a1, then copies 83160 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then restores saved registers from the stack, then loads 0 into d0, then returns.

### Hugo - Skaermtrolden (19xx)(Silverrock)(Dk)(Disk 1 of 3)[cr Amiga Masters].adf:hugo#unpacked

- `initialize_game_and_wait_disk`: Opens a library, forbids tasks, saves the old task list pointer and installs a new one, then calls an initialization routine that sets up sprite pointer tables and decompresses data tables.
- `initialize_four_structure_blocks`: Sets up an index in d4 starting at 52 and increments by 52 each iteration until it reaches 8320.
- `initialize_structure_with_dimensions`: Calls a shared helper routine, then writes width 2544 at offset 64, height 0 at offset 66, pointers from a4 and a3 at offsets 80 and 84, value 65535 at offset 70, zero at offset 100, 32 at offset 102, and 11530 at offset 88 of the structure in a5, then calls the helper again before returning.
- `initialize_structure_with_zero_height`: Calls a shared helper routine, then writes width 2544 at offset 64, height 0 at offset 66, pointers from a4 and a3 at offsets 80 and 84, value 65535 at offset 70, zero at offset 100, 0 at offset 102, and 10266 at offset 88 of the structure in a5, then calls the helper again before returning.
- `decompress_four_tables_per_frame`: Loops up to 170 times, each iteration calling a decompression routine on four consecutive data tables spaced 52 bytes apart using pointers in registers a0, a1, a2, and a6, then waits for vertical blank by polling the VHPOSR register until it reaches the expected value.
- `initialize_data_tables_2`: Finds the maximum byte value in a table, uses it to calculate an offset, and then clears several memory locations using a loop.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channel_registers`: Increments a global frame counter, resets it when it reaches a threshold, then copies audio sample pointer, length, and volume values from four channel descriptor structures into the Amiga AUD0 through AUD3 hardware registers.
- `sync_vpos_and_update_audio_channels`: Waits for the vertical beam position register to change value four times, then performs an eight-iteration delay loop, then calls a subroutine four times with four data descriptors and corresponding hardware audio channel base addresses at offsets 160, 176, 192, and 208 to update audio channel states.
- `initialize_object_from_type`: Computes a combined type index from the high nibble of the first byte and the upper nibble of the second byte of the structure in a4, then looks up graphics data from a table at chip address a fixed address (stride 120 bytes) and animation frame dimensions from a table indexed by the type.
- `update_coordinate_with_counter`: If the 16-bit counter at offset 22 of the structure in a4 is nonzero, it reads the direction byte at offset 20 and the magnitude byte at offset 21, then adds or subtracts the magnitude from the 16-bit value at offset 16.
- `update_coordinate_data_2`: Calculates a new value using bitwise operations and multiplication from a structure, updates a field in that structure, and stores the result in another field.
- `process_object_behavior_type`: Reads the behavior type from the low nibble of offset 2 in the structure pointed to by a4 and dispatches through seven cases: selecting an animation frame from a table, moving vertically with bounds clamping at 113 and 856, applying timed movement using offsets 20-22, adjusting a value at offset 19 with clamping at 64, modifying the audio control register, or setting global flags.
- `process_score_display_digits`: Decrements a frame counter by a speed value stored in a global word; when the counter reaches a threshold, it performs two small blit operations to refresh display elements, then parses ASCII digit characters from a pointer table to compute a decimal number using repeated multiplication and division by ten.
- `configure_blitter_for_display`: Loops over two iterations controlled by a global byte, computing chip-memory source and destination addresses using multiplication by stride constants (10240 and 13312) and offsets derived from d1 and d3.
- `frag_move_bsr_movem_jmp`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_graphics_resources`: Compares two global bytes for equality; if equal it clears one global byte, resets another to zero then increments it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_function`: Loads several global variables into registers, calls a function through a pointer in one of the global variables, tests the return value, and if non-zero, calls another function through a pointer offset by six bytes from the first function's address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address (2 times in a row), then copies 16271 to a fixed memory address, then returns from the exception.
- `dispatch_via_loaded_function_pointer`: Saves registers d2-d7 and a2-a4 on the stack, loads a4 with a data table address, reads a longword from it and branches if zero.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then returns from the exception.

The function list continues in: .
