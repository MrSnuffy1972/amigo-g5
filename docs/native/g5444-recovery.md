# Game 5444 (Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05444). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (6314432 top-level bytes in 393 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 440 of 440 named (0 author symbols), 440 of 440 described (110 by rule, 146 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1351 of 1351 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 196608 bytes, 11 functions |
| Independent decoder cross-check (Ghidra against capstone) | 15017 of 15017 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1039289 |
| code | 49324 |
| data | 4707405 |
| padding | 88846 |
| unused | 429568 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:INSTALL | 1 | 421 | 12 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:DS | 9 | 12421 | 398 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe | 1 | 89 | 3 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 202 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 827 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe#unpacked | 1 | 1030 | 11 |

## Cases handled

- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:N03B: high-entropy data file (7.73 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:N03C: high-entropy data file (7.66 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:B3: high-entropy data file (7.74 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:M00A: high-entropy data file (7.74 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:M01A: high-entropy data file (7.67 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:M03A: high-entropy data file (7.63 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R04A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R04B: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R04C: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:W1: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N11L: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R05A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R05B: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N09L: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:B1: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R00A: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R00B: high-entropy data file (7.79 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R06A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R06B: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R01A: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N05L: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:I1: high-entropy data file (7.64 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R07A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R07B: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R07C: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R07D: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N00L: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N01A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N01B: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R02A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R02B: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:VC12: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (29715 -> 43868 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R08A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R08B: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:VC16: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (36232 -> 45830 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R03A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R03B: high-entropy data file (7.81 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:N07L: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf:R09A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N16L: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R26A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R13A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R27A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R65A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N20L: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R14A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R14B: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R36A: high-entropy data file (7.63 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R36B: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N19A: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N19B: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N13L: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R31A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R31C: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R31D: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R61A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R31E: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R61B: high-entropy data file (7.80 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:VC06: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (12877 -> 13832 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:VC07: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (16298 -> 17092 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R37A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R10A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R10B: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R32A: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:N06L: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R24A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R62A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R33A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R25A: high-entropy data file (7.64 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R25B: high-entropy data file (7.85 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf:R63A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:N02L: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R20A: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:F1: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R12A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R34A: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R18A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R64A: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R64B: high-entropy data file (7.83 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R64C: high-entropy data file (7.60 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R21A: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R19A: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:N12L: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R30A: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R22A: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R30C: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R30D: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R28A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC01: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (11831 -> 13162 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC02: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (20921 -> 23304 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC03: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (18597 -> 21102 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:N22B: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC04: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (34393 -> 40498 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R15A: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC05: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (50422 -> 55094 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R15C: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:N22L: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R16A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R16B: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R16C: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R11A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R11B: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:VC21: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (13536 -> 15024 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R17A: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:R17B: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf:N10L: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R39B: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:F2: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R42A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N08L: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R42C: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:W2: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N30L: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R43A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R43B: high-entropy data file (7.80 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N18A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N18B: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:B2: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N21D: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R44A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N00D: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:I2: high-entropy data file (7.62 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R45A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N14L: high-entropy data file (7.73 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R40A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:N15D: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:VC17: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (35367 -> 44316 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:VC18: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (38693 -> 47418 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R38A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:VC19: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (33495 -> 39394 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R38B: high-entropy data file (7.77 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R41A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:VC22: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (40760 -> 45458 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R41B: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:VC23: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (50034 -> 56688 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf:R39A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R50A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R48A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N09D: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N20D: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R51A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N12D: high-entropy data file (7.79 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R51B: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N26B: high-entropy data file (7.81 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N26D: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R49A: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R49B: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R60A: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R60B: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N05D: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R66A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R53A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R53C: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R53D: high-entropy data file (7.82 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R67A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R54A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R46A: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R68A: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N02D: high-entropy data file (7.76 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R55A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:N16D: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R55B: high-entropy data file (7.75 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf:R55C: high-entropy data file (7.74 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N25B: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N25D: high-entropy data file (7.78 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R56A: high-entropy data file (7.65 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R56B: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N04A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N04B: high-entropy data file (7.67 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R57A: high-entropy data file (7.66 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R57B: high-entropy data file (7.71 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R58A: high-entropy data file (7.69 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R58B: high-entropy data file (7.62 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC08: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (32383 -> 37378 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC09: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (39669 -> 42892 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:R59A: high-entropy data file (7.70 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC10: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (50309 -> 54288 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC11: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (21008 -> 22932 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N23B: high-entropy data file (7.68 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC13: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (56500 -> 64910 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC14: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (50137 -> 61286 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N23D: high-entropy data file (7.72 bits/byte), classified as packed data
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC15: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (45482 -> 55440 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC20: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (54223 -> 53542 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:VC24: (MDCS) Data Cruncher (xfd)-packed, unpacked with ancient (11964 -> 11712 bytes)
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf:N24D: high-entropy data file (7.72 bits/byte), classified as packed data
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 157 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 556 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe: crunched executable unpacked with ancient scan (TetraPack 2.1 (xfd), 10248 -> 196608 bytes), 8 of 8 windows confirmed in reference RAM, loaded at an address: recovered as u7
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+displacement
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 196608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:INSTALL

- `run_hard_drive_installer`: Opens dos.library, displays installation prompts for inserting disks or waiting, then loops up to seven times building destination paths by appending a disk number character to a base directory string and copying files via system command scripts.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `frag_move_moveq_add_jsr_rts`: Short code fragment that copies a location in the code to d1, then loads 1 into d3, then adds the memory at a0 (advancing a0) to d3, then copies a0 to d2, then calls another routine, then returns.
- `copy_install_files_to_ram`: Loads six string addresses from a table into d1 and calls another routine for each one, copying system command files to RAM: as indicated by the referenced text, these are cd, copy, delete, execute, makedir, and a ram:cd command.
- `delete_copied_ram_files`: Loads five string addresses into d1 and calls another routine for each one, deleting the previously copied files from RAM: as indicated by the referenced text, these are delete commands for cd, copy, delete, execute, and makedir.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `read_filtered_string_from_file`: Opens a file via a library call at offset minus 204, then reads bytes one at a time using library calls at offsets minus 42 and minus 48.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `write_marker_files_via_dos`: Builds a file path from the destination directory and a six-character name, then opens, writes and closes that file through DOS calls.
- `find_first_successful_attempt`: Tries up to four times, calling two routines on each attempt, and returns the attempt number that succeeds.
- `open_trackdisk_device_and_io`: Creates a message port, opens the trackdisk device and performs device I/O, polling the vertical position hardware register in a counted loop before removing the port.
- `examine_volume_by_lock`: Uses library calls to examine and lock a file, then compares data from a table against specific values to return a status.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:DS

- `check_exec_task_and_dispatch`: Saves the stack pointer into a global variable, finds the current task via FindTask, and checks a flag at offset 172 of the task structure; if set it waits on the task port, retrieves a message, calls another routine with it, then invokes a function through a stored library pointer.
- `open_graphics_library`: Opens three libraries sequentially using the system library-opening function, storing each pointer into separate global variables; if all three succeed, it opens a fourth library from the third pointer and stores that result as well.
- `frag_lea_lsl_moveq_move_sub_add_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then loads 0 into d2, then loads 0 into d3, then copies an indexed entry from a0 to d3, then copies an indexed entry from a0 to d2, then subtracts d2 from d3, then adds a1 to d2, then returns.
- `flush_audio_output_buffers`: Checks a global flag; if set, calls a helper routine and then invokes a library function at offset negative 48 of a graphics library pointer twice, passing a buffer address and a size of one in between.
- `frag_cmp_bne`: Short code fragment that compares d1 with the memory at a1 (advancing a1), then branches if the last result was not zero, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero.
- `process_script_command_byte`: Reads a command byte from the buffer in a1 and calls another routine with it, then sets bit 0 of the byte at offset 5 of the object pointed to by a2.
- `process_pending_input_and_room_events`: Checks a pending-input flag and if set processes a queued input code by comparing it against roughly twenty distinct command values, dispatching to helper routines for screen transitions, sound effects, object-flag clearing, and puzzle-state updates.
- `toggle_copper_list_pointer`: Alternates between two copper list buffers, checks the vertical position register, and writes the selected list address to the copper pointer register.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `process_room_transition_and_triggers`: Advances a room index with wraparound and plays a sound effect, then checks whether a transition timer has expired to select one of several dialog layouts by mode number and copy two words from a parameter table into a structure.
- `toggle_display_flag_by_mode`: Tests bit 0 at offset 5 of the object pointed to by a global pointer; if set, it sets the same bit on a second object and returns.
- `toggle_table_flag_bits`: Toggles bit 4 of a table entry chosen by the word index in D1 and, when the stored code is ten, toggles bit 0 of the flag byte at offset 5 in a second record found through the table.
- `fetch_indexed_byte_from_table`: Reads the word at address 28510 into d0, adds it to the base address 2264 in a0, loads the byte there into d1 and returns.
- `lookup_and_copy_dialog_parameters`: Reads a global longword and compares it against 68400; if below, returns zero.
- `lookup_entity_screen_coordinates`: Reads a byte from a table indexed by d0, adds d1 to it, multiplies the sum by 9, then indexes into a second table at that offset plus 6.
- `copy_dialog_parameters_to_struct`: Clears a global byte flag, loads a target structure address into a1, then copies two words from offsets 0 and 2 of the source in a0 to offsets 14 and 16 of the structure, copies two bytes from offsets 4 and 5 to offsets 55 and 62, stores the constant value 161 at offset 22, sets a separate global byte to 1, and returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (btst.l, andi.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `poll_input_and_send_key_codes`: Reads a long counter and a word input value from fixed memory; if the counter exceeds a threshold and the input byte is 64 or 11, sends key codes 9, 10, 27 or 28 via two subroutines.
- `clear_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, clears bit 0 of the byte at offset 5, and returns.
- `set_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, sets bit 0 of the byte at offset 5, and returns.
- `toggle_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, inverts bit 0 of the byte at offset 5, and returns.
- `update_npc_state_and_position`: Reads position coordinates from two structures, adjusts an animation frame index stored at offset 28 of the second structure with wrapping modulo 8, updates a facing direction byte at offset 26 and a sprite-related byte at offset 27, then applies special-case coordinate overrides for four room identifiers (55, 53, 61, 31) before computing Manhattan distances to determine movement parameters.
- `check_boundary_and_update_state_flags`: Validates a direction value in d5 against five, then tests bit 2 of the flag byte at offset 22 of the structure in a5.
- `store_position_and_compute_offset`: Stores d0 and d1 into 16-bit fields at offsets 14 and 16 of the structure in a0, then computes a vertical offset by subtracting from the value at offset 10 of the record in a5 the product of the value at offset 12 and a quotient derived from d1 minus 275 divided by 6.
- `store_offset_fields_with_flag`: Clears the high bit of a flag byte in a record, sets it and subtracts four when the input byte exceeds four, then stores the resulting value plus twenty-four into three record bytes.
- `check_line_of_sight_tile_bit`: Subtracts fixed offsets from d0-d3, steps the start coordinates toward the end by the a5 step bytes, tests the bit in the tile bitmap at a1 indexed by row and column, and returns d4 as 1 when blocked or 0 when clear.
- `pick_nearest_visible_target`: Computes Manhattan distances from d0/d1 to entries in the table at a2, selects the closest unmarked entry, checks it against the viewport and a visibility test, updates a5 fields and the selection byte, and returns the chosen coordinates in d0/d1.
- `compute_direction_and_step_size`: Computes the absolute differences between two pairs of coordinates (d2 minus d0 and d3 minus d1), storing them as unsigned magnitudes.
- `frag_move_cmpi_bhi_bsr`: Short code fragment that copies 1 to the memory at an offset from a0, then compares the memory at an offset from a5 with 740, then branches if the comparison was higher (unsigned), then calls another routine, then compares the memory at an offset from a5 with 350, then branches if the comparison was higher (unsigned).
- `halve_step_sizes`: Halves both per-axis step size bytes in a record and returns the value passed in the register.
- `scan_bitmap_for_clear_pixel`: Saves d0-d3, checks a flag, then scans a bitplane at the pointer from a PC-relative longword using d2/d3 as coordinates, returning early when a clear bit is found or restoring d2/d3 and returning.
- `clear_matching_table_entries_and_reset`: Loops through a table of three-byte entries starting at a global address, comparing each entry's first byte to d0; matching entries are overwritten with 254 (negative two).
- `restore_first_removed_entry`: Walks a three-byte-stride table at a fixed address, writes d0 into the first entry holding the value minus two, then calls two routines and returns one in d1.
- `initialize_slots_and_set_view_parameters`: Loops through a block of eight-byte slot entries starting at a global address, clearing bit 4 in each entry's first byte.
- `set_slot_flags_if_mode_in_range`: Reads the mode byte at address 1445, sets d1 to 1 when it is between 1 and 3, calls the slot routine with d0=14, then sets bits 2 and 3 at offset 13 of a0.
- `init_scene_after_mode_check`: Calls several setup routines, checks the mode byte, configures a2 slot fields, and when the flag at 1358 equals 254 sets bit 4 and writes display words at offsets 2, 34, 36 and 31.
- `double_table_entry_plus_offset`: Looks up a byte in the global table at an index formed from the second input byte plus one hundred fifty-two, doubles it, and returns that value added to the first input word.
- `dispatch_interaction_input_codes`: Dispatches on an input code in d2 through a long chain of comparisons, toggling room-state bits at offset 5 of structures pointed to by global pointers, setting or clearing flag bytes, copying position words from offsets 14 and 16 into globals, selecting animation script numbers, and calling setup, sound, and scene-drawing subroutines.
- `dispatch_interaction_input_code`: Dispatches on an input code in d2 through a long chain of comparisons, handling codes for toggling bit 4 of various global flag bytes, playing sound effects by number, managing a multi-state variable that controls scene transitions, swapping room states via bit 0 at offset 5 of structures pointed to by a table entry, and branching to animation or screen-loading routines based on the code value.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies 29 to the memory at an offset from a0, then calls another routine (2 times in a row), then copies 30 to the memory at an offset from a0, then calls another routine, then copies 29 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_jsr_eori_bra`: Short code fragment that calls another routine, then exclusive-ors 1 into a fixed memory address, then jumps to another point in the code.
- `frag_bsr_movea_bchg_rts_moveq`: Short code fragment that calls another routine, then copies a fixed memory address to a1, then flips bit 0 of the memory at an offset from a1, then returns, then loads 10 into d0.
- `clear_counter_and_dispatch_input`: Clears a global word at a fixed address, compares it against d0, and returns if d0 is above it.
- `check_flag_and_reset_input_state`: Tests a global byte; if it is nonzero and not equal to 4, clears that byte to zero, loads a pointer from a global address into a0, calls a subroutine, clears bit 0 of byte 5 in the pointed-to structure, adds 30 to d2 combined with a global byte, calls another routine, loads 4 into d7, and branches onward.
- `initialize_scene_and_load_resources`: Sets bit 0 of byte 5 in the structure pointed to by a0, then calls several subroutines in sequence: toggles a display flag word, loads scene data, sets global bytes and words for UI elements, stores the ASCII string 'R10A', initializes object tables with eight entries from a PC-relative table, configures cursor or input state, and finally branches to the main loop.
- `dispatch_input_code_selects_scene`: Compares the input code in d2 against 32; if below, stores scene indices and calls animation dispatch, otherwise selects a sound bank via a subroutine call using codes 8, 14 or 15 depending on the comparison result.
- `dispatch_screen_transition_mode`: Dispatches among multiple screen transition modes by calling helper routines to load graphics data, set or clear mode bytes at global offsets, toggle bit 4 of a flag byte, and update screen pointers with a bit flip at offset 5.
- `swap_active_room_state`: Swaps the active room by exchanging bit 0 of byte 5 between two structures pointed to by a0 and a2, copies words at offsets 14 and 16 from one structure to the other, sets offset 38 to 1000, toggles byte 54 with two calls to another routine, then restores the original active flag and calls a final routine with the saved value.
- `frag_move_bsr_moveq`: Short code fragment that copies 955 to d0, then calls another routine, then copies 1 to a fixed memory address, then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine (2 times in a row), then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine.
- `copy_screen_offsets_and_clear_flags`: Loads three pointers from a global table, sets bits in a byte field, copies word offsets into two structures, clears a bit and two global bytes, then returns.
- `scan_byte_table_for_d0_match`: Walks a byte table at a fixed address in steps of three, comparing each entry with d0 and returning when a match or terminator byte is found.
- `append_byte_to_input_buffer`: Calls a helper to get a buffer pointer, writes 254 to the byte before it, then stores d1 at offset two plus the current count and increments the count byte, wrapping the index past eight.
- `remove_byte_from_input_buffer`: Calls a helper to get a buffer pointer, clears the byte before it, scans the buffer for the byte in d1 and shifts later bytes down, then decrements the count and adjusts the trailing index byte.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `clear_flag_and_reset_sound_channel`: Clears bit 4 of a global flag, loads the sound pointer from memory, clears bit 0 of its byte at offset 5, sets d0 to 11 and calls the sound routine.
- `set_mode_and_configure_sound_channel`: Sets a global mode byte, loads the sound pointer, clears bit 0 at offset 5 and byte at offset 13, calls the sound routine, then writes command bytes 65 and 66 to offset 3.
- `frag_move_bsr_movea_lea_bra`: Short code fragment that copies 3 to a fixed memory address, then calls another routine, then copies a1 to a2, then loads the address of a location in the code into a0, then copies 16947 to the memory at a0, then copies a0 to d1, then loads the address of a location in the code into a3, then jumps to another point in the code.
- `toggle_display_and_blit_scene`: Toggles bit 0 of a global word at address 6756, calls a setup routine, checks a global word for zero to skip a conditional block, then loads two palette pointers and sets up blitter registers with mask mode and line count before jumping to the blit handler.
- `init_records_and_timed_waits`: Initializes a series of records with fixed word values until a subroutine returns zero, then runs nested loops that call subroutines and busy-wait on counter values before returning.
- `handle_input_and_animate_scene`: Stores the input code, dispatches on it to select an animation, copies six longwords into the work buffer, draws the scene, toggles the display flag and clears the input state.
- `free_bitmap_buffers_by_size`: Reads width and height from the structure at a0, computes width times height times eight, and calls exec FreeMem on each buffer pointer for d7 plus one iterations.
- `decode_bitplanes_to_chunky_buffers`: Reads width and height from a0, allocates three buffers via exec AllocMem, then converts bitplane data from a0 and a1 into chunky bytes using a lookup table, storing results in the allocated buffers.
- `build_sorted_palette_lookup`: Reads 16 words from a table, sums their nibbles into a byte buffer, then repeatedly selects the largest remaining byte to build an index table and clears 16 bytes of scratch memory.
- `dither_bitplanes_from_error_buffer`: Computes half the product of two words into a counter, then for each row compares error bytes against a threshold and sets or clears bits in four bitplane words before storing them.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then returns.
- `frag_bsr_clr_rts_2`: Short code fragment that calls another routine, then clears a fixed memory address, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (suba.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (movea.l, bclr.b) and then falls through into the code that follows, with no return of its own.
- `update_object_flags`: Sets a global byte to a constant, checks if a1 is null, and if not, calls several routines and library calls, potentially clearing a global byte, checking a counter, and setting bit 0 of a byte at offset 5 of a structure pointed to by a0, then sets a global byte to a constant and clears another global byte before returning.
- `build_sprite_control_bytes`: Calls a subroutine returning a0, writes byte 78 at a0, picks 76 or 68 based on the byte at 21074, stores it at offset 3, and returns a0 in d1.
- `toggle_display_and_run_script`: Clears a flag, calls setup routines, swaps two screen buffers via the copper, toggles the display enable word, runs a script, then restores the saved word and returns.
- `select_two_palette_pointers`: Loads two palette pointers, and if the display toggle word is set swaps a0 and a1, then returns the values 34 and 46 in d0 and d1.
- `frag_moveq_clr_cmp_bhi_rts_bsr`: Short code fragment that loads 2 into d0, then clears a fixed memory address, then compares d0 with a fixed memory address, then branches if the comparison was higher (unsigned), then returns, then calls another routine.
- `check_flag_and_load_scene_resources`: Calls another routine with 16 in d0, clears a global byte at offset 2AA3, and tests it; if zero it returns immediately.
- `clear_three_object_flag_bits`: Walks three pointers from a table, clears bit 0 of byte 5 of each pointed object, then clears two global flag bytes and restores d0/a0-a1.
- `copy_position_words_to_globals`: Copies the words at offsets fourteen and sixteen of the current record into two fixed global locations.
- `patch_version_string_and_copy_word`: Calls setup, then compares a longword at a string buffer against a version tag, rewrites it to a new tag plus byte, calls setup again, and copies a word from one global to another.
- `clear_record_flag_after_calls`: Clears a state value and calls three subroutines, then clears bit zero of a flag byte and the byte at offset thirteen in the current record.
- `toggle_6046_flag_twice_with_setup`: Loops twice: calls setup routine, loads address 705e into a0, clears a2, calls two library routines, toggles word at 6046, calls another routine, decrements d7.
- `dispatch_room_id_and_run_game_loop`: Calls setup routines, compares the four-byte room id at (a0) against three known ids, prints the matching message, then runs the main loop polling counters and calling the frame and input routines until exit, finally storing 70 to the exit flag.
- `setup_room_and_initialize_display`: Calls a setup subroutine, stores the ASCII string 'R42A' via another call, writes byte 67 to offset 3 of the structure in a0, then loads two PC-relative table addresses into a2 and a3 and calls an initialization routine.
- `clear_flag_and_initialize_scene`: Clears a global byte flag, loads the ASCII string 'R30C' into d1, calls setup routines to load scene data and add 50 to a word at offset 38 of the structure in a2.
- `init_r3d0_resource_and_palette`: Clears a flag byte, loads resource id R3D0 via the resource loader, opens a screen, then writes palette and display values into the screen structure and clears a global byte.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies d1 to the memory at a0, then copies a0 to d1, then jumps to another point in the code.
- `initialize_dark_seed_scene`: Loads two scene data tables by address into registers, sets up a pointer pair for a secondary routine, then initializes display state by writing command values 27, 28, and 26 to offset 54 of a structure pointed to by a global pointer at offset 23126, setting bit 7 of offset 8 in that structure before the final command write.
- `toggle_flag_and_initialize_scene_objects`: Calls another routine, invokes a library function through a pointer, toggles bit 0 of a global word at offset 6756, then returns.
- `frag_jsr_movea_move_rts`: Short code fragment that calls another routine, then copies the memory at a2 to a2, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to the memory at an offset from a2, then returns.
- `build_six_entry_panel_and_set_mode`: Initializes two subsystems, draws several 15-byte entries, sets three widget values, and stores 70 into a global mode word.
- `clear_state_then_call_four`: Clears a state value and calls four subroutines in sequence.
- `clear_flag_and_load_room`: Clears a global byte, clears bit 0 of byte 5 in the structure pointed to by a global pointer, then loads a longword identifier into d1 and calls a setup routine.
- `initialize_scene_data_and_load_resources`: Clears a global byte, calls several setup routines with constants including a four-character identifier loaded as a longword into d1, loads pointers to local data tables into a0 and a5, and calls multiple sub-routines to copy screen offsets and clear flags.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs three instructions (btst.l, andi.b, andi.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_interaction_command`: Dispatches on a command code passed in d2 through a long chain of comparisons, selecting among roughly twenty distinct actions.
- `compute_index_and_process_puzzle_state`: Divides a global word at offset 7686 by 3568, adjusts the quotient using a byte from offset 7685 multiplied by 24, and adds 24 from another global byte to compute an index.
- `load_table_byte_into_slot`: Multiplies the input byte by three, uses the result as an index into a fixed byte table, and stores the selected byte as a word in a global variable.
- `dispatch_interaction_event_type`: Dispatches based on an event type in d3 and a sub-type in d2, calling text display routines with string pointers from a table, managing screen transitions, object flags, sound playback, and resource loading for each interaction case.
- `dispatch_mode_and_load_scene`: Reads a global mode byte and branches on its value: if zero it returns immediately, if four it decrements then increments the mode byte, calls a setup routine, copies two words from offsets 14 and 16 of a pointed structure into globals, loads a text table pointer, calls two routines, and tail-calls a display routine with value 666.
- `spawn_animated_object_with_retries`: Clears a flag, checks a resource, loads graphics into a5 and a2, positions a sprite from a0 offsets, then loops three times updating its frame and calling the display routine.
- `set_mask_bits_clear_state`: Sets bits one, two, three and five in the byte just before the record at A2, sets a state value to zero, calls subroutines, then clears bit one of the global state byte before calling more subroutines.
- `walk_slot_positions_checked`: Walks nine positions stepping by seventeen from forty-nine to two hundred twenty-six, calling subroutines at each step and choosing between two call sequences; the referenced text is the string EMPTY.
- `frag_lea_lsl_moveq_move_adda_sub`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then shifts d0 left by 1, then loads 0 into d4, then copies an indexed entry from a0 to d7, then copies an indexed entry from a0 to d4, then adds d4 to a2, then subtracts d4 from d7.
- `repeat_calls_for_count`: Calls two subroutines once for each step of a countdown started from the input word.
- `save_state_and_release_device`: Calls a sub-routine, loads a data address into d3 with d4 cleared, stores 1006 then 1005 into a global variable calling a helper routine after each store.
- `run_main_game_loop`: Initializes display viewports by writing position and size values into a table of five entries, then enters a main loop that polls a command byte from a global variable.
- `dispatch_key_to_sound_handler`: Compares d0 against four key codes (60, 7, 42, 27) and branches to different handlers for each match; for key code 60 it checks a global word's sign before calling one handler, while the other three keys call separate handlers with values 71, 35, and 100 respectively.
- `return_shared_byte_times`: This routine returns a shared byte multiplied by 164, with no other logic.
- `return_global_times_seven`: Returns the global byte multiplied by seven as an integer.
- `frag_bsr_lea_moveq_move_dbra_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then loads 6 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_moveq_tst_bne_beq_rts_bra`: Short code fragment that calls another routine, then loads 1 into d0, then tests the memory at a1, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then returns, then calls another routine, then jumps to another point in the code.
- `serialize_state_into_output_buffer`: Copies two indexed tables into the a2 output buffer, then appends a run-length encoded list, sixteen words, and several fields from the state structures and globals.
- `deserialize_state_from_input_buffer`: Reads bytes from a1 and a2 buffers, expands indexed entries, fills the sixteen-word table and state fields, then calls two routines and returns zero in d0.
- `copy_bytes_with_skip_encoding`: Loops copying bytes from the source pointed to by a2 into the destination pointed to by a1, advancing both pointers each iteration.
- `toggle_sprite_flags_for_four_slots`: Clears bit 0 of a sprite control byte when a flag is clear, optionally plays sound 33, then for four slots clears byte 13 and toggles bits in bytes 54, 10 and 9 when their flag byte is zero.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs two instructions (lea.l, addq.l) and then falls through into the code that follows, with no return of its own.
- `write_two_digits_at_pointer`: Writes the last two decimal digits of a data register into a buffer addressed by an address register, filling from right to left, then stores the letter R after them.
- `process_room_transition_and_setup`: Clears a global byte flag, reads two consecutive word values as a transition pair, and dispatches on them through a series of comparisons to set various global mode bytes.
- `initialize_room_and_load_resources`: Sets a global byte to 1, loads an ASCII identifier into d1 and calls a setup routine, then loads two table pointers into a0 and a5 and calls another routine, followed by loading value 47 into d0 and calling a third routine, setting offset 38 of the structure in a2 to 830, and branching to a final handler.
- `set_state_if_active`: When a shared state is nonzero and is either not 34 or has its top bit set, this routine sets the shared state to 48 and then to 1.
- `frag_moveq_move_lea_adda`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 0 into d0, then copies the memory at a0 to d0.
- `switch_sound_mode_and_reload`: Compares d0 against a global mode byte and returns if equal or if an active flag is zero.
- `save_sound_state_call_switch`: Pushes all registers and the current sound state longword, calls the sound bank switcher with d0, restores the saved sound state and all registers, then returns.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (andi.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_keyboard_scan_code`: Reads the current key code, remaps comma, percent and greater-than, searches two tables and calls the matching key action before invoking the table dispatcher.
- `build_item_display_record`: Copies item fields from a0 into a display buffer, chooses an icon code from game state, calls two routines, and stores a pointer indexed by the item number.
- `expand_run_length_encoded_tile`: Reads run counts and values from a0, calls the plot helper for each column and row, advancing a0 by two bytes and returning when both counts are exhausted.
- `load_six_bytes_and_call_ce`: Reads six bytes from a0 into d0, d2, d3, d5 and d6, sets d4 to four, then jumps to the routine at address ce and returns.
- `initialize_chunk_display_once`: Checks a global flag byte; if already set, skips ahead.
- `dispatch_sound_command_from_stream`: Calls two setup routines, reads six bytes from a0 into d0-d6, and for command bytes at least 120 stores a2 into a command table; otherwise adjusts d5 and d6, optionally scans a table for d0, then calls the sound trigger routine.
- `build_sound_channel_from_three_records`: Points a0 at inline data, calls the setup routine, loads a5 with the sound buffer, advances a0 by four and parses three records, then sets a2, calls the channel builder, triggers sound command 99 and stores the result.
- `load_room_assets_and_render_scenes`: Loads three resource identifiers into d1 and calls a setup routine for each, sets up string and structure pointers in a0/a5/a2 between calls, then configures drawing parameters in registers d0 through d7 with coordinates and dimensions before calling a rendering routine via an indirect jump; this sequence repeats for multiple room scenes.
- `lookup_six_byte_record_and_dispatch`: Saves d2-d3/a0-a1, scans a table of six-byte records for a match with the value at d1, then copies the record and dispatches on its byte fields, returning zero or minus one.
- `copy_sixteen_words_into_record`: Copies sixteen words from the source at A0 into the record at A3 starting at offset thirty-six.
- `complement_two_bytes_into_buffer`: Writes the bitwise complement of each of two source bytes, computed as minus one minus the byte, into the destination buffer.
- `match_offset_text_set_state`: When a global flag is clear, calls subroutines to read keyboard input into a buffer and render text strings for a page-and-word prompt.
- `increment_counter_and_dispatch`: Loads a pointer to a global byte, increments it by one, and compares the result with 2.
- `read_keyboard_input_into_buffer`: Fills a local buffer with four space characters followed by a terminator byte, then enters a loop that polls the CIAA serial data register for keyboard scancodes.
- `frag_movem_move_lea_moveq_add_bsr_rts_b`: Short code fragment that saves registers on the stack, then copies d6 to a fixed memory address, then loads the address of a location in the code into a1, then loads 1 into d7, then adds a location in the code to d7, then calls another routine, then restores saved registers from the stack, then returns, then copies 32 to the memory at a2, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `nibble_subtract_and_pack_words`: Reads words from (a0), subtracts d0 from each nibble clamped at zero, repacks the nibbles into the word, stores it back, and repeats for d5+1 words.
- `copy_16_words_from_global_to_pc_buffer`: Copies sixteen words from the global area at address 278 into the buffer just before the current program counter, advancing the source by four bytes per word, then returns.
- `load_sixteen_words_from_arg`: Copies sixteen 16-bit words from the table at the address passed in the pointer register, starting 32 bytes before it, into the global area.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `dither_compare_two_bitmap_rows`: Compares nibbles of two bitmap rows pointed to by a0 and a1, nudging each nibble toward the other by one, packs results into words written back to a0, and repeats for sixteen rows.
- `read_ciaa_keyboard_adjust_cursor`: Reads the CIAA keyboard serial register into d2, stores it, then compares it against direction key codes and increments or decrements d0 and d1 accordingly before returning.
- `process_mouse_input_cursor`: Reads mouse movement from JOY0DAT, computes deltas with 16-bit wraparound clamping, and updates a cursor position stored in a global word pair.
- `process_sprite_command_data`: Processes sprite or object command data from a buffer pointed to by a0, looking up entries in a table indexed by a byte value and multiplying the index by nine to compute offsets into a nine-byte-per-entry data block.
- `frag_addq_cmpi_bne_bra`: Short code fragment that adds 1 to a0 (2 times in a row), then adds 1 to d5, then compares d5 with 15, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_lea_move_addq_dbra_rts`: Short code fragment that loads 15 into d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `read_sprite_frame_dimensions_2`: Saves registers d0-d3, a0-a2, and a6 on the stack, calls another routine to prepare data, then loops over a count in d2 reading words from the buffer pointed to by a2 and storing each into memory via a pointer at (a2)+. If any stored value is zero it branches away; otherwise it decrements d2 until done, restores registers, and returns.
- `free_stored_pointers_loop`: Saves registers, calls a setup routine, then loops over pointers at (a2), clearing each non-null entry and calling the library function at offset -210 on it, until d2 runs out or a null pointer is found, then restores registers and returns.
- `read_sprite_frame_dimensions`: Loads the ExecBase pointer into a6, reads a byte at offset 5 of a2 into d2 and a word at a2 into d3, multiplies d3 by the word at offset 2 of a2, advances a2 by 8 and returns.
- `clear_nested_block_tables`: Clears longwords in a nested loop structure where the outermost loop runs twice over pointers from a table at address 6A06, the middle loop runs 8 times with a stride of 20 bytes, and the inner loop clears 5 consecutive longwords starting at offset 170 of each block.
- `set_state_and_halt`: This routine sets several shared variables to fixed values, including a mode value of six, and then enters an endless loop with no exit.
- `copy_bytes_with_offset_passes`: Saves all registers, then copies 16-byte blocks in a nested loop (8 rows by 2 passes) from source offset 662 to destination offset 171 with a stride of 23 bytes per row; then computes an offset from d4 shifted left by 1 plus 640, and performs a second copy pass of 2-byte pairs in 8 iterations with a stride of 38 bytes.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `copy_byte_blocks_between_tables`: Saves all registers, loads source and destination pointer tables from addresses 6A06 and 6A74, then copies 17-byte blocks in a nested loop (8 rows by 2 passes) with a stride of 22 bytes per row from the source table to offset 171 of the destination structure.
- `dispatch_input_code_handler`: Compares the low byte of d0 against d7 and returns immediately if they match or if d0 is zero.
- `poll_input_and_apply_palette_change`: Calls the input routine with d3 and d4, checks the pending-change flag, dispatches the palette change, waits 50 ticks if needed, and refreshes when d7 is set.
- `init_object_from_template_if_empty`: Tests the longword at offset 8 of the a2 structure; if zero, copies word from a3 offset 20 to a2, byte from a3 offset 8 to a2 offset 5, word from a3 offset 6 to a2 offset 2, then calls the routine at 6064.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_tst_beq`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine.
- `reset_state_and_wait_for_input`: Clears a global byte, calls two routines, clears a global word, calls a routine, and if a certain counter is not or equal to five, calls another routine and a library call.
- `load_and_init_scene_chunk`: Loads a scene chunk file by reading its header (checking for an 'MDCS' magic signature), allocates chip memory for the decompressed data and a palette buffer, then builds a 256-entry color lookup table with descending and ascending byte values.
- `free_allocated_memory_and_clear_pointer`: Saves d0, a1 and a6, clears the byte flag at 648a, and if the pointer at 647e is nonzero calls exec FreeMem through a6 before clearing that pointer.
- `start_async_load_of_resource_block`: If the flag at 412e and the pointer at 647e are set, passes the pointer and following long to a loader with size 447 and type 11, stores the result at 6486 and sets bytes at 7a6 and 7a9.
- `frag_move_jsr_tst_bne_rts`: Short code fragment that copies a location in the code to d0, then calls another routine, then tests d0, then branches if the last result was not zero, then copies 48 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_bsr_bra`: Short code fragment that copies d0 to the stack, then copies d1 to d0, then calls another routine, then copies the top of the stack to d0, then calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_move_bsr_moveq_bra`: Short code fragment that copies d0 to the stack, then copies d1 to d0, then calls another routine, then loads 13 into d0, then calls another routine, then copies the top of the stack to d0, then calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 0 into d0, then jumps to another point in the code.
- `draw_room_viewport_by_mode`: Saves d0-d3 and a0, tests the byte at address 412E, then selects one of two screen buffers and sizes and calls the drawing routine with d2 and d3 parameters.
- `call_then_mask_word_bits`: Calls a subroutine, then returns the input word with bits six and seven cleared.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 16 to a fixed memory address, then calls another routine, then copies 64 to a fixed memory address, then returns.
- `call_pair_poll_until_zero`: Calls two subroutines, then repeatedly calls a third until it returns zero.
- `frag_lea_moveq_addq_cmp_beq_dbra_subq_r`: Short code fragment that loads the address of a location in the code into a1, then loads 3 into d2, then adds 6 to a1, then compares d0 with the memory at a1, then branches if the last result was zero, then adds 6 to a1, then loops back while counting down d2, then subtracts 6 from a1, then returns.
- `dispatch_key_to_handler_table`: Checks a global flag, looks up d0 in the key table, selects a handler index from d0, reads a pointer and word from a1, calls the dispatcher with d1, and stores the result at offset 2 of a1.
- `lookup_key_and_call_second_handler`: Calls the key table lookup, and if d2 is non-negative loads the longword at offset 8 of a1 into d0 and jumps to the second handler routine.
- `free_four_memory_blocks`: Loops four times over six-byte entries starting at a nearby table, and for each non-null pointer calls exec FreeMem with the size word from the entry, then clears the pointer and size.
- `open_and_load_sound_sample`: Checks a sound slot table, frees any existing sample buffer via exec.FreeMem, builds a filename, opens it with dos.Read, allocates memory with exec.AllocMem and reads the sample data into it.
- `load_and_decompress_chunk_file`: Reads a chunk file via a helper, allocates 19096 bytes of chip memory, reads the first eight bytes as a header to extract a format type nibble at offset 8, a width word at offset 4, a height word at offset 6, and a computed pixel data size at offset 26 of the structure in a3.
- `allocate_buffer_and_copy_data`: Calls an OS library function at offset -42 in a6 with size 15000 and a buffer pointer from offset 14 of the structure in a3, then checks the returned value; if non-positive it zeroes register a4 and returns, otherwise it sets a4 to the pointer stored at offset 22 of the structure in a3 and adds that pointer value to the result.
- `compact_word_buffer_structure`: Computes the byte difference between a1 and a pointer at offset 10 of the structure in a3, halves it for word count, and if the element size at offset 0 is zero calls a helper to reallocate.
- `advance_frame_index_in_structure`: Reads the byte at offset 9 of the structure in a3, increments it, and compares against the byte at offset 8.
- `frag_moveq_lea_move_bmi`: Short code fragment that loads 0 into d4, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d4.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 1 to d4, then returns.
- `draw_character_run_loop`: Reads bytes from the string at a2, converts each via a lookup call, divides by 13 and multiplies by 11 to index a glyph table, then draws each glyph using d2/d3 and advances the table pointer by d4 until d7 expires.
- `dispatch_value_and_format_display`: Clears a global byte flag, then tests a word value in d0 against thresholds 978 and 999 to select one of three branches.
- `format_counter_and_display_digits`: Calls another routine with the constant 958, loads a display buffer address into a1, converts a global byte to ASCII by adding 48 and stores it at offset 17 of the buffer.
- `format_two_digit_number_to_ascii`: Divides the byte in d0 by 10, adds ASCII zero (48) to both quotient and remainder, stores the two resulting digit characters sequentially into the buffer pointed to by a1, then advances a1 by 1.
- `frag_bsr_addq_addi_move`: Short code fragment that calls another routine, then adds 1 to a fixed memory address, then adds 13 to a fixed memory address, then copies 54 to a fixed memory address.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bcs_bsr_move_rts`: Short code fragment that compares a fixed memory address with 7, then branches if the carry flag is set, then calls another routine, then copies 6 to a fixed memory address, then copies 54 to a fixed memory address, then copies 371 to a fixed memory address, then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_lsl_moveq_move_adda_sub_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then loads 0 into d3, then copies an indexed entry from a0 to d5, then copies an indexed entry from a0 to d3, then adds d3 to a1, then subtracts d3 from d5.
- `frag_beq_movea_move_moveq_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a1 to a2, then copies a fixed memory address to d6, then loads 0 into d7, then calls another routine, then jumps to another point in the code, then loads 0 into d0, then copies the memory at a2 (advancing a2) to d0.
- `wrap_text_at_line_width`: Loops over characters pointed to by a2 for d5 iterations, calling another routine per character and accumulating widths in d6 via d4.
- `frag_movea_mulu_lsr`: Short code fragment that copies an address to a5, then copies a location in the code to a6, then multiplies d1 by 26 (unsigned), then shifts d0 right by 3.
- `initialize_sprite_with_bitmask`: Computes a bitmask from bits of d4 by shifting 2 left by (d4 XOR 15) then inverting, and stores it at offset 68 of the structure in a5.
- `blit_four_tiles_with_fixed_masks`: Owns the blitter, programs fixed first and last word masks and modulo values, then loops four times copying tile data from a3 and a4 into bitplanes before disowning the blitter.
- `stub_fixed_constant_return`: This routine returns a fixed constant with no calls or logic, which looks like table data rather than code.
- `frag_move_bsr_rts_2`: Short code fragment that copies 1994 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `set_global_constant`: Stores a specific constant value into a global variable.
- `frag_moveq_bsr_move_movea`: Short code fragment that loads 1 into d0, then calls another routine, then copies 1802 to a fixed memory address, then calls another routine, then copies a3 to a4, then calls another routine.
- `frag_move_clr_rts`: Short code fragment that copies 293 to a fixed memory address, then copies 54 to a fixed memory address, then clears a fixed memory address, then returns.
- `set_two_modes_and_blit_regions`: Writes 1994 to a global word, calls a setup routine, copies a3 to a4, sets d0 to 78 and adds 520 to d1, then calls a blit routine.
- `frag_bsr`: Short code fragment that calls another routine (4 times in a row).
- `toggle_flag_and_clear_byte`: Calls a routine, toggles a bit in a global word, calls a routine, calls a routine, calls a routine, clears a byte in a global variable, and returns.
- `load_chunked_tile_data_and_blit`: Calls a setup routine, stores the ASCII string 'R46A', initializes display state, and allocates an address bytes of chip memory stored at offset 22 of a record in a3.
- `set_up_text_and_display_letter_a`: Clears a byte, calls a subroutine, writes letters M and A into a buffer, sets letter B, sets a flag, adds 32 to d1 and jumps to a display routine.
- `toggle_display_mode_and_dither`: Toggles bit zero of a global word via eori with one, then calls several subroutines in sequence including one that loads a palette address into a1.
- `run_intro_scene_sequence`: Clears a global flag, loads chunk identifiers as ASCII tags, sets up display objects with sprite data and text strings, then runs a timed loop that iterates through numbered frames from 283 to 294, drawing sprites and text at computed positions while toggling the dither mode each frame; after the loop completes it clears the flag and branches to a cleanup routine.
- `return_from_subroutine`: Performs a return from a subroutine.
- `draw_centered_text_run`: Calls a text-width routine repeatedly to sum widths, then allocates a text object and writes centered x and y positions plus per-character data into its fields.
- `initialize_scene_and_blit`: Calls setup routines, sets a local object descriptor's type byte to 4 with position values 40 and 400, registers it via two blit-preparation calls, then loads palette pointers and invokes the graphics library to draw.
- `initialize_room_scene_variant_three`: Calls setup with d0 equal to 3, loads a scene structure pointer into a3 and stores a longword value of an address at offset 22.
- `initialize_room_scene_variant_one`: Calls setup with d0 equal to 1, loads the same scene structure and stores an address at offset 22.
- `frag_movea_move_jsr`: Short code fragment that copies the memory at an offset from a3 to a1, then copies the memory at an offset from a3 to d0, then copies a fixed memory address to a6, then calls another routine.
- `frag_move_moveq_jsr_rts_addq_bra`: Short code fragment that copies the memory at an offset from a3 to d1, then loads 0 into d0, then copies the memory at an offset from a3 to d0, then calls another routine, then returns, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_beq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then loads 0 into d1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to the memory at an offset from a3, then branches if the last result was zero, then returns.
- `read_file_header_into_struct`: Calls another routine to get a filename, stores a byte from d0 into offset 34 of the structure in a3, then calls the DOS Read function with an 8-byte buffer.
- `frag_movea_moveq_rol_adda`: Short code fragment that copies the memory at an offset from a3 to a4, then copies a4 to a5, then loads 25 into d5, then rotates d5 left by 5, then adds d5 to a4.
- `read_chunked_records_from_file`: Loops d7 times, each iteration reading a 4-byte header via the DOS Read function, extracting a 16-bit big-endian length from two bytes, storing the current pointer d5 into the table at a5, and advancing d5 by that length.
- `decode_and_xor_tile_bitplanes`: Reads a tile record indexed by d7, then for each set bit in its mask XORs run-length encoded bytes into four 40-byte bitplane rows at offsets from a2, advancing a0 and toggling the flip flag.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `open_hdfile_and_set_flag`: Calls the AmigaDOS open routine with mode 1002 and name 61, then closes the file handle and stores 1 or 0 at address 54 depending on success.
- `load_device_driver_from_disk`: Checks a global flag; if zero, saves d2 into a global, calls another routine to validate, and if the target is 1006 it probes for an existing driver via a helper with command 15.
- `check_flag_and_dispatch_device_call`: Tests a global flag at offset 54; if nonzero, loads the graphics library pointer from a global and calls library function negative 42 through it, returning zero.
- `check_flag_and_dispatch_device_call_alt`: Tests a global flag at offset 54; if nonzero, loads the graphics library pointer from a global and calls library function negative 48 through it, returning zero.
- `frag_tst_bne_movem_jsr_bpl_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then tests d0, then branches if the last result was not negative, then loads 1 into d0, then returns.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `dispatch_device_operation`: Tests a global flag at offset 54; if zero, calls another routine with d1 on the stack and returns one if the result is negative.
- `frag_movea_jsr_move_moveq_rts`: Short code fragment that copies a location in the code to a6, then calls another routine, then copies d0 to d1, then loads 0 into d0, then returns, then copies a location in the code to a6, then calls another routine, then copies d0 to d1, then loads 0 into d0, then returns.
- `scan_four_slots_for_match`: Stores d0 in a global, zeroes a counter, then repeatedly calls two helpers comparing counter against four, incrementing the counter and returning minus one if all four fail or the counter value otherwise.
- `open_trackdisk_device_and_request`: Opens the trackdisk device through library calls, adds and removes a message port, sends an I/O request and returns the result.
- `execute_device_io_sequence`: Performs a sequence of operations using function pointers retrieved from a global variable, involving device-related library calls.
- `check_saved_disk_signature`: Opens and reads a disk block through the DOS library, compares the first ten bytes of the read buffer against a table entry indexed by the saved d1, and returns zero on match or minus one otherwise.
- `fold_bytes_to_six_bits`: Adds the low and high bytes of a shared word and returns the sum masked to six bits.
- `skip_count_terminated_entries`: Reads a count and walks past that many entries in a shared table, each entry ending in a byte of all ones.
- `search_table_for_byte`: Iterates through a table of pointers to find an entry where a byte at a specific offset matches a given value.
- `compact_and_sort_pointer_table`: First compacts a table of 60-byte entries by scanning from the start and moving each nonzero entry into the first available null slot, clearing the vacated position.
- `sort_object_table_by_priority_byte`: Walks the object pointer table and swaps adjacent entries so pointers are ordered by the byte at offset 6, leaving the table sorted in place.
- `allocate_and_initialize_sprite_slot_2`: Calls a helper to get a count; if positive, allocates chip memory for a sprite slot whose size depends on flags in d5 (40 bytes for a plain slot, larger when bit 2 or bit 5 is set), stores the pointer through a2, and initializes fields including width from d2, height from d3, a priority byte from d4, flags from d5, and a depth of 1000 at offset 38.
- `allocate_and_initialize_sprite_slot`: Allocates forty bytes of chip memory for a sprite slot within a table, validates the slot index against a limit of fifty, and initializes the descriptor with dimensions and flags.
- `blit_sprite_with_blitter`: Owns the blitter, programs BLTCON and pointer registers from the sprite descriptor, waits for the blit, then disowns the blitter and returns.
- `check_hotspot_bounds_and_trigger`: Computes a screen position from the object's x and y fields, compares it against per-scene hotspot limits, and if inside, sets up a temporary graphics context and calls the trigger routine.
- `build_compressed_index_table`: Reads three-byte entries from a source table, writing sequential indices into a destination buffer for each marker byte until a terminator, then stores the count and a zero byte.
- `blit_compressed_tilemap_rows`: Owns the blitter, decodes run-length tile rows from a buffer, programs blitter pointers and modulo registers, and blits each tile row before releasing the blitter.
- `update_object_visibility_and_blit`: Enables DMA via DMACON, then iterates up to 14 object descriptors in reverse from a table at PC-relative offset 60, clearing visibility bits at offsets 13 and 15 based on flags in byte 5 and a global index, calling a sprite blit routine for each visible object.
- `composite_bitmaps_with_masks`: Clears two 10-word mask bitmasks, then for each object in a0 iterates its bitmap rows and sets bits when cumulative position exceeds 1000, storing counts into the output structure at a1.
- `compare_bitmaps_with_mask_table`: A large multi-entry routine that iterates over rows of two bitmap buffers pointed to by pointers loaded from a table at offset 8 of a0 and a1.
- `perform_blitter_loop`: Acquires the blitter, iterates through a list of values to update hardware registers, and then releases the blitter.
- `blit_masked_sprite_rows_to_screen`: Owns the blitter, sets up masked blit registers from sprite descriptors in a0/a1 and a2, then blits each row to the screen and disowns the blitter.
- `blit_masked_rows`: Calculates bitplane masks and dimensions to perform a series of blitter operations on a specified number of rows.
- `check_signed_value`: Compares a value stored in a data register against zero and returns if the value is negative.
- `blit_sprite_pair_columns_swap`: Reads two sprite descriptors, computes scaled source offsets, opens the graphics library, sets blitter registers, then loops over the sprite count blitting each pair with a0 as source and a1 as destination.
- `blit_sprite_pair_rows_swap`: Mirrors routine A with a0 and a1 roles exchanged: computes scaled offsets, opens graphics library, sets blitter registers, then loops blitting each pair with a0 as destination and a1 as source.
- `dispatch_byte_to_two_handlers`: Saves registers, loads the global pointer at a5, and if nonzero calls one handler with d0 byte in d4, otherwise calls a second routine, then restores registers and returns.
- `dispatch_animation_frame_via_engine`: Saves registers, calls the frame update routine, and if it returns zero sets a6 to the Exec base, clears d4, loads a5 from a2 and calls two further routines before restoring registers.
- `build_and_launch_animation_objects`: Walks object lists at offsets from d2, increments flags and copies coordinates into each object, calls the object setup routine, then issues library calls to launch up to fifty objects.
- `update_object_waypoint_progress`: Iterates through a table of 15 object records, decrementing a countdown at offset 12 for active objects (bit 0 set at offset 5) where the current waypoint (offset 9) differs from the target (offset 10).
- `process_input_event_and_scroll`: Tests bit 2 at offset 8 of the structure in a0; if set, decrements a countdown byte at offset 53 and when it reaches zero clears bit 0 of the byte at offset 5 and checks a key code at offset 55 before clearing a global byte.
- `allocate_and_init_sprite_slot`: Calls the allocator, takes the returned slot pointer from (a2), clamps d1 and d2 against the slot limit, stores flags, coordinates, dimensions and the frame table pointer into the slot, and returns -1 on failure.
- `animate_sprite_ring_by_direction`: Saves registers, loads the custom chip base into a3 and a graphics library pointer into a6, then reads two global bytes as direction and mode.
- `draw_rotated_sprite_ring`: Calls the blit setup routine repeatedly to draw a ring of sprites, stepping d1 and d3 by 240 each iteration until the angle wraps, then restores registers and returns.
- `draw_four_sprites_at_offsets`: Calls two graphics library functions, then fills sprite control fields in a3: offsets 68 and 70 from d3, offsets 96, 98, 102 set to 38 decimal, offset 116 to -1, offset 64 to 1994, and offset 66 cleared.
- `setup_and_draw_four_sprites`: Calls graphics library functions, sets sprite control words in a3, then loops four times adding d1 to coordinates read from a0 and a1 and blitting each sprite.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `clamp_scaled_value_into_struct`: It multiplies a starting value by two signed bytes from a structure, clamps the result to a maximum, and stores the clamped value back into the structure.
- `find_passable_neighbor_direction`: Takes a position index in d0 and a desired direction in d1, masks bit 3 from both.
- `store_bit_two_flag`: Stores a register byte masked with the value two through an address register pointer.
- `copy_global_variable`: This routine loads a value from a global variable into a register, stores that value into another global variable, and then returns.
- `compute_camera_scroll_position`: Reads a base value from offset 10 of a parent structure, optionally adds a delta computed by calling another routine and dividing by a speed factor when bit 1 of a flags byte is set.
- `store_value_when_delta_large`: Compares a 32-bit input with a stored value and, when the difference passes a fixed threshold, calls another routine and stores its result in a word field.
- `multiply_and_negate_if_negative`: If d1 is nonzero, saves d0 in d2, negates d0 if it was negative, multiplies the absolute value by 1000 and then by a global word at address 2050 via another routine.
- `frag_move_bra`: Short code fragment that copies d2 to d0, then jumps to another point in the code.
- `validate_object_and_test_bit_flags`: Loads a long pointer from the address in a2; if zero, branches to an exit.
- `frag_cmpi_bne_movea_bsr_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was not zero, then copies a2 to a0, then calls another routine, then jumps to another point in the code.
- `process_camera_waypoint_state`: Processes camera waypoint state by checking a state byte at offset 49 of the structure in a2, loading a waypoint pointer from offset 4 of the segment data, storing it at offset 8, reading a duration word into offset 36 and a scroll position shifted left by 8 bits into offset 20, then calling a helper routine to compute a scaled value stored at offset 28.
- `frag_move_bra_2`: Short code fragment that copies 4 to the memory at an offset from a2, then copies the memory at an offset from a5 to the memory at an offset from a2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_movea_move_moveq_bra`: Short code fragment that compares the memory at an offset from a2 with 3, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies a0 to the memory at an offset from a2, then branches if the last result was not zero, then copies 1 to the memory at an offset from a2, then loads 0 into d4, then jumps to another point in the code.
- `advance_camera_waypoint_segment`: Initializes a camera state by loading a segment duration from offset 14 of a5 into offset 36 of the structure in a2, setting the scroll position at offset 20 to the first waypoint value shifted left by 8, and storing the current position d2 at offset 16.
- `frag_move_bra_3`: Short code fragment that copies 4 to the memory at an offset from a2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `compute_scroll_offset_from_data_entry`: Advances a0 by 4 bytes and stores it at offset 8 of the structure in a2.
- `frag_moveq_move_add_bmi_cmpi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds the memory at an offset from a2 to d0, then branches if the last result was negative, then compares d0 with 32768, then branches if the last result was negative, then copies 32768 to d0, then jumps to another point in the code.
- `update_object_scroll_state`: Clears a word at offset 40 of the structure in a2, subtracts d2 from a long at offset 20, and calls another routine to compute a value stored in d4.
- `initialize_camera_from_object_fields`: Tests bit 7 at offset 16 of the structure in a3; if set, sets bit 4 at offset 50 of a2 and calls another routine with a2 as argument.
- `frag_move_clr_movea_jsr_rts`: Short code fragment that copies 1000 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then returns.
- `clear_structure_high_bits`: It runs a fixed loop three times, then clears the high bit of sixteen consecutive bytes in a global structure, and finally clears the high bit of a single byte at the start of that structure.
- `store_pow2_mask_and_flag`: It computes a power-of-two mask from a register value and stores it into a structure, sets a flag byte, and conditionally writes a constant into a hardware register.
- `reset_entry_and_clear_fields`: Decrements two counters (one at offset 14 of the pointed-to structure if its byte at offset 15 is not 16, and a global counter), then clears several fields of the structure in a0 including bytes at offsets 48, 49, 50 and a longword at offset 12.
- `init_struct_and_toggle_flag`: It initializes several fields of a structure with fixed values, then toggles and clears specific bits of a flag byte.
- `frag_move_cmpi_bne_moveq_lsl_bra`: Short code fragment that copies the memory at a1 to d0, then compares d0 with 5, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 7, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_andi_or_bra`: Short code fragment that compares d0 with 37, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 16256, then merges the memory at an offset from a1 into d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `handle_command_six`: When d0 equals 6, checks if the word at offset 4 of the structure in a0 is zero; if so, clamps the byte at offset 1 of a1 to a maximum of 24 and stores it at offset 12 of a0, then computes a scaled value from the word at offset 8 multiplied by that clamped value divided by 8192 and stores the result at offset 10, finally setting bit 7 of the byte at offset 16.
- `frag_cmpi_bne_move_beq_addq_bra`: Short code fragment that compares d0 with 7, then branches if the last result was not zero, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then adds 1 to d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `check_type_and_clear_bit`: Compares d0 with 10, then loads a byte from offset 1 of the structure in a1 and compares it with 64.
- `frag_bset_bra`: Short code fragment that sets bit 0 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_btst_beq_bset_bra`: Short code fragment that compares d0 with 64, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a1, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `clear_flags_and_zero_table_entries`: Clears bits 3 and 2 at offsets 16 and 50 of a global structure, then loops three times using dbra to store byte value 3 at offset 49 of successive 2-byte slots starting at offset 52 of that structure.
- `frag_cmpi_bne_btst_beq_bset_bra_2`: Short code fragment that compares d0 with 65, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a1, then branches if the last result was zero, then sets bit 2 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bclr_move_bra`: Short code fragment that clears bit 2 of the memory at an offset from a0, then copies 255 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_beq_bmi_bra`: Short code fragment that compares d0 with 81, then branches if the last result was not zero, then loads 0 into d0, then compares the memory at an offset from a1 with 64, then branches if the last result was zero, then branches if the last result was negative, then loads 1 into d0, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d0 with 100, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d0 with 101, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares d0 with 121, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra_2`: Short code fragment that compares d0 with 123, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bset_bsr_bra`: Short code fragment that compares d0 with 126, then branches if the last result was not zero, then sets bit 1 of the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bclr_bsr_bra`: Short code fragment that compares d0 with 127, then branches if the last result was not zero, then clears bit 1 of the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_rts`: Short code fragment that compares d0 with 120, then branches if the last result was not zero, then calls another routine, then returns.
- `assemble_value_and_scale_diff`: It assembles a 16-bit value from two bytes, stores it in a structure, computes a scaled difference, and sets a high bit in a flag byte.
- `signed_32bit_division`: It performs a 32-bit division using inputs in registers and returns the quotient, adjusting the sign based on the signs of the two operands.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies d1 to d0, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `perform_32bit_division`: Calculates the quotient and remainder of a 32-bit integer division using inputs in registers d0 and d1, returning the result in a concatenated 64-bit value.
- `multiply_32bit_fixed_point`: The routine takes two 32-bit fixed-point values from registers and returns a 32-bit fixed-point product.
- `interpolate_and_shift_table_value`: Uses the high byte of d0 as an index into a word table, reads two adjacent entries, computes their difference scaled by a fractional factor derived from d0, adds the result to the first entry, sets bit 0, rotates right by one, then conditionally shifts the combined result left when the low byte of d0 is below 32.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_audio_channels_and_init_ports`: Reads channel count from d0, allocates a 68-byte-per-channel memory block via exec AllocMem, fills channel structures and message ports, opens the audio device, and returns zero on success or one on failure.
- `free_audio_resources`: Saves a6 to the stack, calls two routines, and if a global variable is not zero, calls a routine with a pointer from a global variable and clears that global variable.
- `init_audio_device`: Sets up the sound channel table and opens the audio device through the exec library, copying prepared data into place and handling the device's message replies.
- `close_device_and_clear_sound_slots`: If the sound-active flag is set, clears two flag bits, calls three helpers, loops over four 52-byte sound slots clearing bit 3 and calling a stop helper, then closes the exec device and clears the active flag.
- `activate_entity_and_send_messages`: Searches a table of four entries for a matching entity pointer; if found and its type field at offset 49 is at least 4 with bit 2 set in the source flags, updates the existing entry's direction and timer fields.
- `find_neighbor_and_init_entity`: Tests bit 0 of a flag at offset 16 of the structure in a2; if set, calls find_passable_neighbor_direction with direction d2 and exits early if no neighbor is found.
- `send_message_and_process_input_2`: Initializes an object at a5 by storing pointers and parameters, then checks for a nonzero descriptor field at offset 12; if present, it retrieves a message from a port using exec.GetMsg, populates its fields (type 3, priority 1, command code 17), sends it via a library call, and processes the reply with exec.ReplyMsg.
- `send_message_and_process_input`: If a descriptor field at offset 12 is nonzero, allocates an Amiga message via GetMsg from a port, fills in its fields (type 3, priority 1, length and reply port from the descriptor), calls a function pointer through another library base, then replies to the message if still pending.
- `frag_clr_bra`: Short code fragment that clears the memory at a5, then clears the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `match_entry_and_set_flag`: Looks up an entry in a table of 52-byte records indexed by a global byte counter, verifies that the record pointer matches a0 and that a field at offset 49 is greater than 3, then selects a comparison byte from offset 45 or 46 depending on bit 1 of the flags at offset 50.
- `frag_cmp_bne_btst_move_bra`: Short code fragment that compares d0 with the memory at an offset from a2, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then copies 3 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_bset_movea_rts`: Short code fragment that sets bit 2 of the memory at an offset from a2, then copies the top of the stack to a2, then returns.
- `check_first_entry_and_set_flag`: Tests whether the byte at offset 14 of a0 is nonzero, then compares the first record pointer in a table to a0.
- `process_list_with_flags`: Loops through a linked list of structures, setting a flag byte and conditionally setting a bit while advancing pointers until a counter reaches zero.
- `decrement_and_clear_matching_structure`: It loops through a fixed number of entries in a table of structures looking for a matching pointer.
- `iterate_structures_and_toggle_flags`: Loops four times, calling another routine for each of four structures stored consecutively in a table whenever the first field of that structure is nonzero, advancing by a fixed stride each iteration.
- `store_table_entry_pointer`: Stores the address of a shared table entry, selected by masking the input value and multiplying by a fixed stride, into a pointer supplied in a register.
- `store_word_and_call_result`: Stores an input word in a shared global, calls another routine and stores its result in a second global.
- `get_global_word`: Loads a word from a global variable into d0 and returns.
- `frag_movea_move_lea_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1, then returns.
- `update_fire_button_flag`: Calls a routine that reads a controller-port register, then sets bit one of a shared flag byte when the reading is zero and clears it otherwise.
- `check_fire_flag_clear`: Returns one when bit one of a shared flag byte is clear, and zero otherwise.
- `process_scroll_entries_update_camera_2`: Loops over four scroll command entries of 6 bytes each starting at offset 64 of a camera state structure, subtracting a speed value from each entry's remaining distance and calling a handler routine (via a table indexed by command type multiplied by 20) when the distance reaches zero or below, then marks the entry as consumed by writing -1.
- `process_scroll_entries_update_camera`: Loops over scroll command entries, checking each entry's remaining distance against a threshold and calling subroutines to process completed entries.
- `check_flag_and_load_byte`: Compares d1 with 128 and branches away if not equal, then loads a longword from offset 10 of the structure in a4, shifts it right by 8 bits, and compares it as a word against the value at offset 4 of the structure in a2, branching if negative.
- `init_script_execution_state`: Initializes script execution state by copying a word from offset 98 to 100, calculating remaining length at offset 102, and setting the program counter at offset 20.
- `frag_cmpi_bne_btst_beq_movea_clr_bra`: Short code fragment that compares d1 with 255, then branches if the last result was not zero, then tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a0, then copies the memory at a0 to a2, then clears the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 0 of the memory at an offset from a4, then jumps to another point in the code.
- `handle_command_e0_dispatch`: Compares the command byte in d1 against 224; if equal, copies the masked bytes at offsets 5 and 4 of the structure in a2 into a two-byte buffer on the stack, then reads offset 1, masks it to 4 bits, multiplies by 20, and uses the result as an index into a table based at a global address.
- `dispatch_event_type_b0`: Compares the command type in d1 against 176 and branches away if not equal.
- `dispatch_event_type_c0`: Compares the command type in d1 against 192 and branches away if not equal.
- `signal_task_on_event_a0`: When the event type byte at offset 4 of the command structure in a2 equals 1, loads the task pointer from offset 28 and signal mask from offset 32 of the structure in a4, stores the payload byte from offset 5 into offset 3 of the response buffer in a5, then calls exec.Signal to wake the task.
- `dispatch_animation_event`: When the event type in d0 is 2, stores the slot index (from offset 108 of the structure in a4) into a byte array at offset 104, increments the active animation count if below 4, and stores a pointer to the command data at offset 6 of a2 into a longword table at offset 48 indexed by slot times 4.
- `decrement_active_animation_slot`: When the event type in d0 is 3 and the active animation count at offset 108 of the structure in a4 is nonzero, decrements the countdown byte for that slot in the array at offset 104, loads the corresponding pointer from the table at offset 48 into a2, and clears the fields at offsets 8 and 36.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 6 to a2, then jumps to another point in the code.
- `advance_counter_and_reset`: Stores a2 into offset 44 of the structure in a4, then if the longword at offset 20 is nonzero, adds the value at offset 12 to the accumulator at offset 24 and stores it back; when the accumulated value reaches or exceeds the threshold at offset 20, it sums the words at offsets 100 and 102, calls a word-input routine with that sum, and clears offset 20 to zero.
- `compute_and_check_record_flags`: Calls a word-input routine with the value at offset 102 of the structure in a4, then passes that result and the longword at offset 20 to another routine.
- `process_records_and_merge_flags`: Loops over a block of records pointed to by a2, testing bit 3 of byte 50 in each record; when set it copies a2 to a0 and calls another routine via bsr, then advances the pointer by 52 bytes per iteration using dbra on d2.
- `advance_table_loop_counter`: Decrements a loop counter and repeatedly advances through a global table, skipping entries that match a marker and zero flag, then reloads the traversal pointer from another global entry until the counter is exhausted.
- `trigger_cause_and_loop`: Sets a global byte to 5, stores a value from a register into a global pointer, calls a routine, and loops if a certain global byte is not zero.
- `initialize_and_setup_audio`: Calls a routine and, when it reports success, clears two flag bits, performs several setup and division side effects, and then stores a byte from one table into another.
- `frag_jsr_beq_bset_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then sets bit 4 of a fixed memory address, then returns.
- `clear_bit_and_walk_table`: Clears a bit in a global variable twice, then walks a table of integers in fixed strides, invoking a routine through each entry that is not zero.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address (2 times in a row), then returns.
- `select_table_entry_and_call_handler`: Loads a global index, branches if it is negative, clears bit 0 of two separate global bytes, then indexes into a table using the index shifted left by 3 and stores the resulting pointer in a global variable.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to d4, then jumps to another point in the code.
- `push_registers_and_trigger_cause`: Pushes several registers onto the stack, sets a global byte to 1, stores the stack pointer in a global variable, calls a routine, and loops if a certain global byte is not zero before restoring registers and returning.
- `frag_movem_movea_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then jumps to another point in the code.
- `post_async_reply_with_saved_registers`: Saves d2-d3/a6 and a 14-byte argument block on the stack, stores the block pointer and a request code of 2 in globals, calls exec Cause through a6, then waits until the global request code clears and returns the stored block pointer in d0.
- `frag_move_movea_lea_jsr_tst_bne_rts`: Short code fragment that copies 3 to a fixed memory address, then copies d0 to a fixed memory address, then copies a6 to the stack, then copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies the top of the stack to a6, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `send_message_to_port_and_check_reply`: Tests bit 3 of a byte at offset 50 of the structure in a0, retrieves a message from a port using exec.GetMsg, sets the message priority to 2 and a code derived from byte 46 shifted left, sends it via a function pointer from a global library base, then checks whether the reply was received.
- `clear_bit_and_maybe_recurse`: Clears bit 3 of a byte at offset 80 of a structure in a2, zeroes bytes at offsets 48 and 47, and if the byte at offset 47 is not equal to the byte at offset 46, it calculates an offset and calls another routine.
- `cause_signal_and_wait`: Stores 4 in word 81c and d0 in long 81e, calls exec.Cause via a6 with a1 pointing at 878, then spins until word 81c is zero and returns the stored long 81e in d0.
- `process_pending_entity_messages`: Checks a global event type flag; if set to one, it retrieves an entity pointer, validates it via a helper, and upon success populates a six-byte entry in a table with data derived from the entity structure.
- `allocate_and_send_entity_messages`: When a global event type equals 2, retrieves an entity structure, allocates up to two messages via the system message pool, populates them with coordinates and flags from the entity data, marks the entities as active by setting bit 3 at offset 50, and dispatches the messages to a target port.
- `reply_message_and_clear_flag`: Copies a3 to a1, loads a fixed address into a6, calls another routine via jsr through that address, then clears a3.
- `frag_movea_jsr_moveq_bclr_bra`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then loads 0 into d3, then copies d2 to a1, then clears bit 3 of the memory at an offset from a1, then jumps to another point in the code.
- `initialize_struct_fields_and_allocate`: Stores value 2 at offset 48 and copies byte 46 to offset 47 of the structure in d2.
- `clear_matched_record_entries`: When d2 equals 3, reads a global longword, masks the low two bits to index into a table of 52-byte records at a fixed address, and if the record's longword at offset 12 matches and bit 3 of byte 50 is set, calls a subroutine with the byte at offset 46 then clears bytes 48 through 50 and the longword at offset 12.
- `match_record_and_set_global_flag`: Checks if d2 equals 4; if so, reads a global longword into d0, masks the low 2 bits, multiplies by 52 to index into a table at a fixed address in a2, and compares the longword at offset 12 of that record against d1.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `check_d2_five_and_flag_then_call`: If d2 equals 5, clears the longword at 1294, tests bit 0 of byte 1305, and when set calls a routine and stores 1 back; returns 0 after restoring registers.
- `allocate_buffer_pair_with_header`: Allocates a 16-byte header block via exec.AllocMem with memory type 65536, then allocates a second buffer of size d0+d1 with attributes 2.
- `free_linked_list_from_slot_table`: Takes a slot index in d0, doubles it twice to compute a byte offset into a global pointer table, loads the head-of-list pointer from that entry, and clears the table slot.
- `free_two_buffers_in_record`: Uses d0 as an index multiplied by 22 to address a fixed-size record in a global table.
- `reset_sound_system_by_mode`: Depending on d0 mode, frees all 64 sound slots and entries, then releases each active sample buffer, clears counters and sets timer and flag values.
- `load_sound_resources_from_file`: Opens a file, validates it by reading two 4-byte header fields, then parses sound sample entries in a loop: each entry's size and data are read from the file into chip memory via AllocMem and stored as pointer-size pairs in a table at offset 2082.
- `frag_tst_bne_moveq_rts_movea_lea_jsr`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then returns, then copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then loads 0 into d0, then returns.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine, then loads 0 into d0, then returns.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe

- `decompress_and_load_bitmapped`: Decompresses data from a serial bit stream into a destination buffer, using variable-length codes that specify either literal bytes or back-references with offsets and lengths.
- `extract_bit_from_data_stream`: Reads a 32-bit word from the data stream pointed to by a0, stores its low byte through the pointer in a5, sets the T-bit in the condition code register, and rotates bit zero into d0 before returning.
- `read_serial_bits_from_stream`: Loops d1 times, shifting d0 right one bit each iteration; when d0 becomes zero it calls another routine to reload it, and rotates the fetched bit into d2 via roxl.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `swap_coppper_and_run_input_loop`: Clears a 32 KiB memory region, opens and immediately closes a library, saves the current interrupt and DMA enable states, then disables all channels and interrupts before loading a custom coppper list address and jumping to it.
- `frag_move_movem_bsr_rte`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_moveq_move_addq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 29 into d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 4 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `init_display_bitplane_pointers`: Waits for display hardware readiness by polling bit 6 of a status byte at offset 2 of the structure in a6, then sets default chip configuration values including base address, dimensions, and control registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_audio_channel_table`: Clears a 32-longword block and builds a table of four entries from a source list, computing their pointers and fixed values.
- `install_handler_and_reset_state`: If a global variable is not one, it saves the current value of a global pointer into a location two bytes after another routine and replaces that global pointer with its own address, then sets a global variable to one, clears two 32-bit fields in a structure, and loads a value from a table into a third field in that structure before returning.
- `frag_lea_tst_beq_move_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address, then copies 15 to a fixed memory address, then clears the memory at a0, then returns.
- `update_audio_and_check_triggers`: Sets a channel-type selector to values 1, 2, 8, and 4 in sequence, calling an audio update routine each time with source data pointers, hardware chip register addresses, and state table offsets.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `process_animation_frame_state`: Processes animation frame data for an entity pointed to by a0, clearing several global state variables, then reading frame count from the entity's descriptor table to select and configure the current animation sequence.
- `update_audio_channels`: Updates audio channel registers for four sound channels based on state transitions and data pointers, writing channel addresses and lengths to hardware registers.
- `frag_lea_adda_neg_rts`: Short code fragment that loads the address of a location in the code into a0, then adds the memory at an offset from a0 to a0, then loads the address of a location in the code into a6, then adds the memory at a6 to a0, then negates the memory at a0, then returns.
- `mix_two_sample_buffers`: Checks two separate count fields in a structure; if a count is non-zero and its corresponding internal counter is zero, it initializes the counter and performs a loop that averages two 32-byte sample buffers into a third destination buffer by adding a bias of 128 to each sample and using a wrapping index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD].adf:dark.exe#unpacked

- `init_copper_interrupts_and_blt`: Clears a 32768-byte memory region, opens and closes an OS library to save a pointer, then saves the current DMA and interrupt enable states with bit 15 set in both.
- `frag_move_movem_bsr_rte_2`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_moveq_move_addq_clr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads 29 into d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 4 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `init_blitter_and_build_tables`: Initializes two blitter structures at offsets 64, 76, 80, 84, 88, 98, 100 and 102 of the state structure in a6 with default values, then loops 29 times to build lookup tables from source data: for each entry it reads a word index into a table at a1, computes a bit-packed offset into chip memory at address 70002, and stores the resulting pointer and control words into the blitter structures.
- `build_audio_channel_table_2`: Stores four computed pointers from a base structure into global slots, writes 15 to AUD0LCH to enable DMA audio channels, then clears a block of 32 longwords.
- `update_audio_and_check_triggers_alt`: Sets a channel-type selector to values 1, 2, 8, and 4 in sequence, calling an audio update routine each time with source data pointers, hardware chip register addresses at a fixed address through a fixed address, and state table offsets.
- `return_then_set_d5_bit`: Returns immediately via rts.
- `process_sprite_animation_frame`: Processes an animation state structure pointed to by a0, resolving sprite data pointers from lookup tables indexed by frame number, copying pixel data into a global buffer, setting up DMA transfer parameters in a global word, and optionally writing to the DMACON register when a pending flag at offset 31 is set.
- `update_audio_channels_2`: Updates audio channel registers for four sound channels based on state transitions and data pointers, writing channel addresses and lengths to hardware registers.
- `frag_lea_adda_neg_rts_2`: Short code fragment that loads the address of a location in the code into a0, then adds the memory at an offset from a0 to a0, then loads the address of a location in the code into a6, then adds the memory at a6 to a0, then negates the memory at a0, then returns.
- `mix_two_sample_buffer_pairs`: Checks two separate count fields at offsets 36 and 40 of a structure; if a count is non-zero and its corresponding internal counter is zero, it initializes the counter and performs a loop that averages two 32-byte sample buffers into a third destination buffer by adding a bias of 128 to each sample, summing, shifting right by one, and subtracting the bias back, using a wrapping index over 32 entries.
