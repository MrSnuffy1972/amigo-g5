# Game 5445 (Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05445). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (6314432 top-level bytes in 393 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 438 of 438 named (0 author symbols), 438 of 438 described (108 by rule, 145 by the local model) |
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
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:INSTALL | 1 | 421 | 12 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:DS | 9 | 12421 | 396 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe | 1 | 89 | 3 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 202 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 827 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe#unpacked | 1 | 1030 | 11 |

## Cases handled

- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:N03B: high-entropy data file (7.73 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:N03C: high-entropy data file (7.66 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:B3: high-entropy data file (7.74 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:M00A: high-entropy data file (7.74 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:M01A: high-entropy data file (7.67 bits/byte), classified as packed data
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:M03A: high-entropy data file (7.63 bits/byte), classified as packed data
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
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe: crunched executable unpacked with ancient scan (TetraPack 2.1 (xfd), 10248 -> 196608 bytes), 8 of 8 windows confirmed in reference RAM, loaded at an address: recovered as u7
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 immediate+displacement
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 2 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 2 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 3 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 3 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 4 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 4 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 5 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 5 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 6 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 6 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- dark seed v1.0 (1993)(cyberdreams)(de)(disk 7 of 7)/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 7 of 7).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- Dark Seed v1.0 (1993)(Cyberdreams)(DE)[cr DCD][a crack]/Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 196608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:INSTALL

- `run_dark_seed_installer`: Opens dos.library, displays a hard-drive installation title and prompts the user for a destination drive letter (accepting 'J' or 'N'), then constructs source and target directory paths by appending fixed suffix strings to the chosen drive.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `frag_move_moveq_add_jsr_rts`: Short code fragment that copies a location in the code to d1, then loads 1 into d3, then adds the memory at a0 (advancing a0) to d3, then copies a0 to d2, then calls another routine, then returns.
- `run_installation_copy_commands`: Loads six string addresses from a text table into d1 and calls another routine for each one, executing the copy commands needed to install files from sys:c to ram:.
- `run_cleanup_delete_commands`: Loads five string addresses from a text table into d1 and calls another routine for each one, executing delete commands to remove temporary files from ram: after installation.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `read_filtered_console_input`: Reads characters from the console via library calls, filtering out control codes and non-alphanumeric bytes except when a mode flag in d6 equals 1, accumulating accepted characters into a buffer at a5 with a count in d7, then null-terminates and passes the result to another routine.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `write_marker_files_via_dos`: Builds a file path from the destination directory and a six-character name, then opens, writes and closes that file through DOS calls.
- `find_first_successful_attempt`: Tries up to four times, calling two routines on each attempt, and returns the attempt number that succeeds.
- `open_trackdisk_device_and_io`: Creates a message port, opens the trackdisk device and performs device I/O, polling the vertical position hardware register in a counted loop before removing the port.
- `examine_volume_by_lock`: Uses library calls to examine and lock a file, then compares data from a table against specific values to return a status.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:DS

- `check_window_and_cleanup`: Saves the stack pointer to a global, reads the system task structure, and checks a field at offset 172; if nonzero it branches forward.
- `open_graphics_intuition_dos`: Opens three system libraries by name using a shared open-library helper, storing each handle into separate global variables and also copying the first handle into a second global at offset 82 of another structure.
- `frag_lea_lsl_moveq_move_sub_add_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then loads 0 into d2, then loads 0 into d3, then copies an indexed entry from a0 to d3, then copies an indexed entry from a0 to d2, then subtracts d2 from d3, then adds a1 to d2, then returns.
- `conditionally_close_and_free_resources`: Tests a global flag at offset 54 and if nonzero calls a subroutine, then checks another global pointer for null; when both are valid it invokes two library functions through offsets -48 of the graphics library base to close a resource and free a memory block.
- `frag_cmp_bne`: Short code fragment that compares d1 with the memory at a1 (advancing a1), then branches if the last result was not zero, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero.
- `process_object_command_stream`: Reads a command byte from the stream in a1 and calls another routine, sets bit 0 of the byte at offset 5 of the slot pointed to by a2, then checks for command code 74; if matched it reads coordinate bytes into d1, d2, d4, d7, loads dimensions and a pointer from the stream, calls another routine, and sets two global flag bytes to 1; otherwise it checks for terminator byte 255 or skips ahead by 14 bytes.
- `process_input_and_dispatch_scene`: Reads two input codes from a pair of global words, dispatches on their values through a long chain of comparisons to select screen indices loaded into d0 for a handler routine, sets mode flags at fixed addresses, calls the scene-transition routine when specific code pairs match, and processes object data by reading command bytes from a table and copying word fields between structures based on command type.
- `toggle_copper_list_pointer`: Alternates between two copper list buffers, checks the vertical position register, and writes the selected list address to the copper pointer register.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `process_room_transition_events`: Advances a cycling index through a table of bytes and plays corresponding sound effects, then dispatches dialog or menu selections by copying word pairs from a data table into a structure at offsets 34 and 36.
- `toggle_active_object_flags`: Tests bit 0 at offset 5 of the object pointed to by a global pointer; if set, it sets the same bit on a second global object and returns, otherwise if a global mode word equals 6 it clears that bit on the second object, zeroes a global byte, and loads another global byte into d1.
- `toggle_table_flag_bits`: Toggles bit 4 of a table entry chosen by the word index in D1 and, when the stored code is ten, toggles bit 0 of the flag byte at offset 5 in a second record found through the table.
- `fetch_indexed_byte_from_table`: Reads the word at address 28510 into d0, adds it to the base address 2264 in a0, loads the byte there into d1 and returns.
- `lookup_and_copy_sprite_data`: Reads a global longword and compares it against 42736; if below, returns zero, otherwise divides by 3600 and subtracts 18.
- `lookup_table_entry_coordinates`: Uses d0 as an index into a table at a fixed address, reads a byte, adds d1, multiplies by 9 to compute an offset into a second table, then reads three bytes from that entry adding constants 34 and 46 to the last two, returning them in d2, d3, and d0.
- `copy_data_from_source_pointer`: Clears a global byte, then copies two words from offsets 0 and 2 of the source pointed to by a0 into a table at offsets 14 and 16, and two bytes from offsets 4 and 5 into offsets 55 and 62 of that table.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (btst.l, andi.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `poll_input_and_send_key_codes`: Reads a long counter and a word input value from fixed memory; if the counter exceeds a threshold and the input byte is 64 or 11, sends key codes 9, 10, 27 or 28 via two subroutines.
- `clear_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, clears bit 0 of the byte at offset 5, and returns.
- `set_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, sets bit 0 of the byte at offset 5, and returns.
- `toggle_bit0_at_a2_offset5`: Calls the routine at address 64, dereferences a2 to get a pointer, inverts bit 0 of the byte at offset 5, and returns.
- `update_camera_and_transition_view_2`: Updates camera position fields at offsets 14 and 16 of a global structure, then processes transition state by reading a flag byte at offset 22 of a local record.
- `update_camera_and_transition_view`: Checks bit 2 of a flag byte at offset 22 in the structure pointed to by a5 and, if set, compares d0 and d1 against 16-bit bounds at offsets 18 and 20 with countdown loops using counters at offsets 24 and 25.
- `store_position_and_compute_offset`: Stores d0 and d1 into 16-bit fields at offsets 14 and 16 of the structure in a0, then computes a vertical offset by subtracting from the value at offset 10 of the record in a5 the product of the value at offset 12 and a quotient derived from d1 minus 275 divided by 6.
- `store_offset_fields_with_flag`: Clears the high bit of a flag byte in a record, sets it and subtracts four when the input byte exceeds four, then stores the resulting value plus twenty-four into three record bytes.
- `check_line_of_sight_tile_bit`: Subtracts fixed offsets from d0-d3, steps the start coordinates toward the end by the a5 step bytes, tests the bit in the tile bitmap at a1 indexed by row and column, and returns d4 as 1 when blocked or 0 when clear.
- `pick_nearest_visible_target`: Computes Manhattan distances from d0/d1 to entries in the table at a2, selects the closest unmarked entry, checks it against the viewport and a visibility test, updates a5 fields and the selection byte, and returns the chosen coordinates in d0/d1.
- `compute_direction_and_step_size`: Computes the absolute differences between two coordinate pairs in d0-d1 and d2-d3, stores step values of 5 or 7 at offsets 24 and 25 of the structure in a5 based on which axis has the larger scaled difference, calls another routine, then tail-calls into a movement loop routine.
- `frag_move_cmpi_bhi_bsr`: Short code fragment that copies 1 to the memory at an offset from a0, then compares the memory at an offset from a5 with 740, then branches if the comparison was higher (unsigned), then calls another routine, then compares the memory at an offset from a5 with 350, then branches if the comparison was higher (unsigned).
- `halve_step_sizes`: Halves both per-axis step size bytes in a record and returns the value passed in the register.
- `scan_bitmap_for_clear_pixel`: Saves d0-d3, checks a flag, then scans a bitplane at the pointer from a PC-relative longword using d2/d3 as coordinates, returning early when a clear bit is found or restoring d2/d3 and returning.
- `clear_matching_table_entries`: Scans a table starting at a fixed address in three-byte strides, replacing each entry whose first byte matches d0 with 254 until it encounters a terminator of 255, then calls two other routines to finalize state.
- `restore_first_removed_entry`: Walks a three-byte-stride table at a fixed address, writes d0 into the first entry holding the value minus two, then calls two routines and returns one in d1.
- `initialize_slots_for_difficulty_mode`: Loops through a block of eight-byte slot structures clearing bit 4 at offset 0 of each, calls another routine with d0 equal to 14, then reads a global mode byte and selects coordinate pairs and an offset value accordingly, stores them into the current slot, sets bit 4 on two sub-entries, and if mode equals 3 clears 42 longwords starting at a fixed address in a bitmap table.
- `set_slot_flags_if_mode_in_range`: Reads the mode byte at address 1445, sets d1 to 1 when it is between 1 and 3, calls the slot routine with d0=14, then sets bits 2 and 3 at offset 13 of a0.
- `init_scene_after_mode_check`: Calls several setup routines, checks the mode byte, configures a2 slot fields, and when the flag at 1358 equals 254 sets bit 4 and writes display words at offsets 2, 34, 36 and 31.
- `double_table_entry_plus_offset`: Looks up a byte in the global table at an index formed from the second input byte plus one hundred fifty-two, doubles it, and returns that value added to the first input word.
- `dispatch_hotspot_action_codes_2`: Dispatches on an action code in d2 through a long chain of comparisons, toggling screen-buffer visibility bits at offset 5 of pointer structures, copying position words from room records into globals, cycling animation indices modulo five, scanning a three-byte-stride table for matching entries, appending bytes to an input buffer, and branching to script or sound routines based on the code.
- `dispatch_hotspot_action_codes`: Dispatches on an action code in d2 through a long chain of comparisons, clearing bit 4 at various fixed global addresses (offsets 1626, 1922, 2682, 2434, 2314, 2058, etc.), toggling object flag bits via pointers from a table indexed by the action code, cycling a state byte at offset 1446 through values one through four to select different screen indices, and loading dialog or animation data for specific codes.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies 29 to the memory at an offset from a0, then calls another routine (2 times in a row), then copies 30 to the memory at an offset from a0, then calls another routine, then copies 29 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_jsr_eori_bra`: Short code fragment that calls another routine, then exclusive-ors 1 into a fixed memory address, then jumps to another point in the code.
- `frag_bsr_movea_bchg_rts_moveq`: Short code fragment that calls another routine, then copies a fixed memory address to a1, then flips bit 0 of the memory at an offset from a1, then returns, then loads 10 into d0.
- `clear_counter_and_dispatch_key`: Clears a 16-bit global variable at address 26456, compares it against d0, and returns immediately if d0 is below or equal.
- `check_flag_and_reset_scene_state`: Tests a global byte; if it is nonzero and not equal to 4, clears that byte, loads a pointer from a global variable into a0, calls another routine, then clears bit 0 of the byte at offset 5 in that structure.
- `initialize_dark_seed_scene_2`: Sets up two pointer tables via a helper, loads a resource file identified by an ASCII identifier, sets a global flag byte to 1, then configures UI elements and registers resources.
- `dispatch_input_code_selects_scene`: Compares a byte in d2 against 32; if below, sets global word values and branches to an animation handler, otherwise compares against 33 to select between two sub-routines by loading different constants into d0 before calling them.
- `dispatch_scene_transition_actions`: Dispatches on a scene or transition code through multiple branches, each calling a setup routine, loading a specific word value into d0 for another handler, setting or clearing flag bytes at fixed global addresses (offsets 407, 677, and bit 4 of the byte at offset 2426), toggling bit 0 at offset 5 of a structure pointed to by a global pointer, and loading pointers from global variables into a0.
- `swap_active_room_structures`: Swaps the active room structure between a0 and a2 by copying fields at offsets 14, 16 and 38 (set to 1000), toggling bit 0 of byte 5 in both structures, calling two sub-routines with offset 54 set to 0 then 1, and restoring the original active structure.
- `frag_move_bsr_moveq`: Short code fragment that copies 955 to d0, then calls another routine, then copies 1 to a fixed memory address, then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine (2 times in a row), then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine.
- `copy_screen_offsets_and_clear_flags`: Loads three pointers from a global table, sets bits in a byte field, copies word offsets into two structures, clears a bit and two global bytes, then returns.
- `scan_byte_table_for_d0_match`: Walks a byte table at a fixed address in steps of three, comparing each entry with d0 and returning when a match or terminator byte is found.
- `append_byte_to_input_buffer`: Calls a helper to get a buffer pointer, writes 254 to the byte before it, then stores d1 at offset two plus the current count and increments the count byte, wrapping the index past eight.
- `remove_byte_from_input_buffer`: Calls a helper to get a buffer pointer, clears the byte before it, scans the buffer for the byte in d1 and shifts later bytes down, then decrements the count and adjusts the trailing index byte.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `clear_flag_and_reset_sound_channel`: Clears bit 4 of a global flag, loads the sound pointer from memory, clears bit 0 of its byte at offset 5, sets d0 to 11 and calls the sound routine.
- `set_mode_and_configure_sound_channel`: Sets a global mode byte, loads the sound pointer, clears bit 0 at offset 5 and byte at offset 13, calls the sound routine, then writes command bytes 65 and 66 to offset 3.
- `frag_move_bsr_movea_lea_bra`: Short code fragment that copies 3 to a fixed memory address, then calls another routine, then copies a1 to a2, then loads the address of a location in the code into a0, then copies 16947 to the memory at a0, then copies a0 to d1, then loads the address of a location in the code into a3, then jumps to another point in the code.
- `toggle_display_and_blit_masked`: Toggles a display flag by XOR-ing a global word with one, calls two sub-routines, then checks a global word and conditionally loads palette pointers.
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
- `clear_flag_toggle_screen_run_script`: Clears a byte flag, calls setup routines, swaps two screen buffers via the copper, toggles the display enable word by XOR-ing with 1, runs a script, then restores the saved word and returns.
- `select_two_palette_pointers`: Loads two palette pointers, and if the display toggle word is set swaps a0 and a1, then returns the values 34 and 46 in d0 and d1.
- `frag_moveq_clr_cmp_bhi_rts_bsr`: Short code fragment that loads 2 into d0, then clears a fixed memory address, then compares d0 with a fixed memory address, then branches if the comparison was higher (unsigned), then returns, then calls another routine.
- `check_flag_and_register_resources`: Calls a routine with argument 16, clears a global byte at offset 2AA3, and tests it; if the result is zero it returns immediately.
- `clear_three_object_flag_bits`: Walks three pointers from a table, clears bit 0 of byte 5 of each pointed object, then clears two global flag bytes and restores d0/a0-a1.
- `copy_position_words_to_globals`: Copies the words at offsets fourteen and sixteen of the current record into two fixed global locations.
- `patch_version_string_and_copy_word`: Calls setup, then compares a longword at a string buffer against a version tag, rewrites it to a new tag plus byte, calls setup again, and copies a word from one global to another.
- `clear_record_flag_after_calls`: Clears a state value and calls three subroutines, then clears bit zero of a flag byte and the byte at offset thirteen in the current record.
- `toggle_6046_flag_twice_with_setup`: Loops twice: calls setup routine, loads address 705e into a0, clears a2, calls two library routines, toggles word at 6046, calls another routine, decrements d7.
- `dispatch_room_id_and_run_game_loop`: Calls setup routines, compares the four-byte room id at (a0) against three known ids, prints the matching message, then runs the main loop polling counters and calling the frame and input routines until exit, finally storing 70 to the exit flag.
- `setup_room_and_initialize_tables`: Calls a setup routine, loads the ASCII identifier 'R42A' as a resource name, stores byte value 67 at offset 3 of the structure in a0, then initializes two lookup tables by passing their addresses and a shared data pointer to a table-building routine.
- `clear_flag_and_initialize_scene`: Clears a global byte, loads the ASCII string 'R30C' into d1 and calls setup routines with two text pointers.
- `init_r3d0_resource_and_palette`: Clears a flag byte, loads resource id R3D0 via the resource loader, opens a screen, then writes palette and display values into the screen structure and clears a global byte.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies d1 to the memory at a0, then copies a0 to d1, then jumps to another point in the code.
- `initialize_dark_seed_scene`: Sets up two pointer tables via a helper, loads a resource file identified by an ASCII identifier, sets a global flag byte to 1, then configures a display structure pointed to by a global pointer by writing command bytes 27, 28, and 26 at offset 54 and setting bit 7 of the byte at offset 8, calling a sub-routine after each write.
- `toggle_flag_and_initialize_scene`: Calls a routine, invokes a library function through a pointer, toggles bit 0 of a global word at offset 6756, then returns.
- `frag_jsr_movea_move_rts`: Short code fragment that calls another routine, then copies the memory at a2 to a2, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to the memory at an offset from a2, then returns.
- `build_six_entry_panel_and_set_mode`: Initializes two subsystems, draws several 15-byte entries, sets three widget values, and stores 70 into a global mode word.
- `clear_state_then_call_four`: Clears a state value and calls four subroutines in sequence.
- `clear_flag_and_load_room`: Clears a byte at a fixed global address, clears bit 0 of the byte at offset 5 of a structure pointed to by a global pointer, loads a four-character identifier into d1 and calls a setup routine.
- `initialize_scene_and_load_resources`: Clears a global byte, sets d0 to 71 and calls a setup routine, then loads the four-character identifier 'R55C' into d1 and calls a registration routine.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs three instructions (btst.l, andi.b, andi.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_hotspot_action_code`: Dispatches on an action code passed in d2 through a long chain of comparisons, selecting a screen or dialog index loaded into d0 from constants such as 659, 670, 683, and 704 based on the current value of various global state bytes.
- `advance_puzzle_state_and_update_ui`: Computes a screen offset by dividing a global word at offset 7686 by 3600 and adding a row index derived from the byte at offset 7685 scaled by 24.
- `load_table_byte_into_slot`: Multiplies the input byte by three, uses the result as an index into a fixed byte table, and stores the selected byte as a word in a global variable.
- `dispatch_interaction_event`: Dispatches on an event type in d3 (values 1 through 11) and an event code in d2, calling text display routines with string pointers from a table, playing sound effects via resource identifiers, toggling screen buffers, setting or clearing bit flags on object structures at offset 5, copying word offsets between global structures, and appending or removing bytes from an input buffer depending on the matched branch.
- `dispatch_dialog_by_mode_state`: Reads a global mode byte into d0 and branches based on its value.
- `spawn_animated_object_with_retries`: Clears a flag, checks a resource, loads graphics into a5 and a2, positions a sprite from a0 offsets, then loops three times updating its frame and calling the display routine.
- `set_mask_bits_clear_state`: Sets bits one, two, three and five in the byte just before the record at A2, sets a state value to zero, calls subroutines, then clears bit one of the global state byte before calling more subroutines.
- `walk_slot_positions_checked`: Walks nine positions stepping by seventeen from forty-nine to two hundred twenty-six, calling subroutines at each step and choosing between two call sequences; the referenced text is the string EMPTY.
- `frag_lea_lsl_moveq_move_adda_sub`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then shifts d0 left by 1, then loads 0 into d4, then copies an indexed entry from a0 to d7, then copies an indexed entry from a0 to d4, then adds d4 to a2, then subtracts d4 from d7.
- `repeat_calls_for_count`: Calls two subroutines once for each step of a countdown started from the input word.
- `set_device_command_and_call_library`: Calls a setup routine, stores a pointer to a data table as d3 with d4 cleared, sets a global variable to 1006 and calls another routine, then sets that same global variable to 1005.
- `run_inventory_menu_loop`: Initializes display buffers and sprite tables, then enters a main loop that polls for input including raw keyboard scans via the CIAA serial data register.
- `dispatch_keycode_to_sound_slot`: Compares d0 against four specific byte values (60, 7, 42, 27) and branches accordingly.
- `return_shared_byte_times`: This routine returns a shared byte multiplied by 164, with no other logic.
- `return_global_times_seven`: Returns the global byte multiplied by seven as an integer.
- `frag_bsr_lea_moveq_move_dbra_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then loads 6 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_moveq_tst_bne_beq_rts_bra`: Short code fragment that calls another routine, then loads 1 into d0, then tests the memory at a1, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then returns, then calls another routine, then jumps to another point in the code.
- `serialize_state_into_output_buffer`: Copies two indexed tables into the a2 output buffer, then appends a run-length encoded list, sixteen words, and several fields from the state structures and globals.
- `deserialize_state_from_input_buffer`: Reads bytes from a1 and a2 buffers, expands indexed entries, fills the sixteen-word table and state fields, then calls two routines and returns zero in d0.
- `copy_run_length_encoded_data`: Copies bytes from the source buffer pointed to by a2 into the destination at a1 in a loop; reads a count byte from a0, stops when it equals 255, otherwise multiplies the count by the stride value in d1 and advances a1 by that product before branching back to repeat.
- `toggle_sprite_flags_for_four_slots`: Clears bit 0 of a sprite control byte when a flag is clear, optionally plays sound 33, then for four slots clears byte 13 and toggles bits in bytes 54, 10 and 9 when their flag byte is zero.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs two instructions (lea.l, addq.l) and then falls through into the code that follows, with no return of its own.
- `write_two_digits_at_pointer`: Writes the last two decimal digits of a data register into a buffer addressed by an address register, filling from right to left, then stores the letter R after them.
- `process_input_and_setup_scene`: Reads two input codes from a global pair of words, dispatches on their values to set various mode flags at fixed addresses, then configures a scene structure by copying sprite coordinates, pointer offsets, and slot data from indexed tables into fields at offsets 0 through 58 of the structure, and calls a positioning routine with the resulting parameters.
- `initialize_and_load_scene_data`: Stores byte 1 to a fixed global address, loads a four-character identifier into d1 and calls a setup routine.
- `set_state_if_active`: When a shared state is nonzero and is either not 34 or has its top bit set, this routine sets the shared state to 48 and then to 1.
- `frag_moveq_move_lea_adda`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 0 into d0, then copies the memory at a0 to d0.
- `switch_sound_bank_mode`: Compares the input byte in d0 against a global mode byte; returns if equal or if a global flag is zero.
- `save_sound_state_call_switch`: Pushes all registers and the current sound state longword, calls the sound bank switcher with d0, restores the saved sound state and all registers, then returns.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (andi.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_keyboard_scan_code`: Reads the current key code, remaps comma, percent and greater-than, searches two tables and calls the matching key action before invoking the table dispatcher.
- `build_item_display_record`: Copies item fields from a0 into a display buffer, chooses an icon code from game state, calls two routines, and stores a pointer indexed by the item number.
- `expand_run_length_encoded_tile`: Reads run counts and values from a0, calls the plot helper for each column and row, advancing a0 by two bytes and returning when both counts are exhausted.
- `load_six_bytes_and_call_ce`: Reads six bytes from a0 into d0, d2, d3, d5 and d6, sets d4 to four, then jumps to the routine at address ce and returns.
- `initialize_sprite_display_once`: Checks a global flag byte at offset 22473; if nonzero, branches away.
- `dispatch_sound_command_from_stream`: Calls two setup routines, reads six bytes from a0 into d0-d6, and for command bytes at least 120 stores a2 into a command table; otherwise adjusts d5 and d6, optionally scans a table for d0, then calls the sound trigger routine.
- `build_sound_channel_from_three_records`: Points a0 at inline data, calls the setup routine, loads a5 with the sound buffer, advances a0 by four and parses three records, then sets a2, calls the channel builder, triggers sound command 99 and stores the result.
- `load_room_assets_and_draw_scenes`: Loads two resource identifiers into d1 via separate calls to a setup routine, then uses string and structure pointers in a0, a5, and a2 to call drawing sub-routines.
- `lookup_six_byte_record_and_dispatch`: Saves d2-d3/a0-a1, scans a table of six-byte records for a match with the value at d1, then copies the record and dispatches on its byte fields, returning zero or minus one.
- `copy_sixteen_words_into_record`: Copies sixteen words from the source at A0 into the record at A3 starting at offset thirty-six.
- `complement_two_bytes_into_buffer`: Writes the bitwise complement of each of two source bytes, computed as minus one minus the byte, into the destination buffer.
- `validate_word_puzzle_solution`: Returns immediately if a global flag is nonzero.
- `dispatches_based_on_counter_value`: Loads a pointer to a global byte, increments it by one, and compares the result with 2.
- `read_keyboard_input_line`: Fills a buffer with spaces terminated by a newline, then enters a loop that polls the CIAA keyboard serial data register.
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
- `process_mouse_cursor_movement`: Reads JOY0DAT for relative mouse deltas, clamps the accumulated cursor position to screen bounds (x from 157 to 407, y from 71 to 206), and stores the result.
- `process_command_bytes_and_update_state`: Reads command bytes from a0, validates them against bounds (e.g., 69), and dispatches to multiple handlers that write coordinates, flags, and dimensions into structures at offsets like 25 through 68.
- `frag_addq_cmpi_bne_bra`: Short code fragment that adds 1 to a0 (2 times in a row), then adds 1 to d5, then compares d5 with 15, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_lea_move_addq_dbra_rts`: Short code fragment that loads 15 into d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_movem_bsr_bra_move_jsr`: Short code fragment that saves registers on the stack, then calls another routine, then jumps to another point in the code, then copies d3 to d0, then copies a location in the code to d1, then calls another routine.
- `frag_move_tst_beq_dbra_movem_rts`: Short code fragment that copies d0 to the memory at a2 (advancing a2), then tests d0, then branches if the last result was zero, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `free_stored_pointers_loop`: Saves registers, calls a setup routine, then loops over pointers at (a2), clearing each non-null entry and calling the library function at offset -210 on it, until d2 runs out or a null pointer is found, then restores registers and returns.
- `read_sprite_frame_dimensions`: Loads the ExecBase pointer into a6, reads a byte at offset 5 of a2 into d2 and a word at a2 into d3, multiplies d3 by the word at offset 2 of a2, advances a2 by 8 and returns.
- `clear_nested_block_tables`: Clears longwords in a nested loop structure: the outermost loop runs once, a middle loop of 8 iterations steps through rows with a stride that skips 6 extra bytes between groups, and an inner loop of 4 iterations zeroes each block.
- `set_state_and_halt`: This routine sets several shared variables to fixed values, including a mode value of six, and then enters an endless loop with no exit.
- `copy_bytes_with_offset_passes`: Saves all registers, then copies bytes in two passes using nested loops.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `copy_table_blocks_to_destination`: Saves all registers, loads two pointers from separate global tables into a2 and a1, then copies bytes in nested loops: an inner loop of 17 iterations per row, a middle loop of 8 rows with a stride of 22 between them, advancing through the destination at offset 171.
- `handles_input_code_dispatch`: Compares d0 with d7 (a stored previous value) and exits if equal or if d0 is zero; otherwise stores d0 into d7.
- `poll_input_and_apply_palette_change`: Calls the input routine with d3 and d4, checks the pending-change flag, dispatches the palette change, waits 50 ticks if needed, and refreshes when d7 is set.
- `frag_tst_bne_move_bsr_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies the memory at an offset from a3 to the memory at an offset from a2 (3 times in a row), then calls another routine, then returns.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_tst_beq`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine.
- `reset_state_and_wait_for_input`: Clears a global byte, calls two routines, clears a global word, calls a routine, and if a certain counter is not or equal to five, calls another routine and a library call.
- `load_and_decode_mcmp_sprite_2`: Allocates a 19096-byte chip memory buffer, reads an MCMP chunk header to extract sprite dimensions, allocates a second buffer sized from the decoded width, then decodes compressed pixel data into the first buffer using a bit-flag loop that copies literal bytes or run-length repeats.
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
- `load_and_decode_mcmp_sprite`: Allocates a 19096-byte buffer via exec.AllocMem, reads an MCMP chunk header to extract sprite dimensions and computes the decoded size, fills a 256-byte palette ramp in the buffer, then decodes RLE-compressed pixel data from a file into the buffer by reading control bytes that specify literal copies or back-references into previously decoded output.
- `allocate_memory_for_buffer`: Calls the library function at offset -42 of the executive base in a6 with size 15000 bytes from the structure in a3.
- `copy_words_into_buffer_structure`: Computes the byte distance between a1 and the source pointer at offset 10 of the structure in a3, halves it to get a word count, then copies that many words from the source into the write pointer at offset 30 using dbra loops.
- `advance_index_and_load_pointer`: Increments a byte counter at offset 9 of the structure in a3 and compares it against a limit byte at offset 8; if within range, stores the new counter value, uses it (minus one, shifted left by 2) as an index into a table at offset 8 of another base register to load a pointer into offset 30 of the structure, then copies a long from offset 26 to offset 0.
- `frag_moveq_lea_move_bmi_addq_rts`: Short code fragment that loads 0 into d4, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d4, then adds 1 to d4, then returns.
- `draw_character_run_loop`: Reads bytes from the string at a2, converts each via a lookup call, divides by 13 and multiplies by 11 to index a glyph table, then draws each glyph using d2/d3 and advances the table pointer by d4 until d7 expires.
- `process_dialog_text_selection`: Takes a word value in d0 representing a menu or dialog selection index, clears a global flag byte, then dispatches based on the range of the value: values below 978 call one handler, values 978 to 999 cycle through a small counter (wrapping at 5) and compute an offset into a data table for further processing, and values above 999 call another handler.
- `display_numeric_stat_values`: Calls a setup routine with a fixed code value, loads a text buffer address into a1, converts a global byte to an ASCII digit by adding 48 and stores it at offset 17 of the buffer, then divides a global long by 3600 and by 60 (via a helper that formats two-digit values) to write additional numeric fields.
- `convert_byte_to_two_ascii_digits`: Divides the byte in d0 by 10, adds ASCII offset 48 to both quotient and remainder, and stores the two resulting digit bytes sequentially through a1.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_addq_addi_move_rts`: Short code fragment that adds 1 to a fixed memory address, then adds 13 to a fixed memory address, then copies 54 to a fixed memory address, then returns.
- `frag_cmpi_bcs_bsr_move_rts`: Short code fragment that compares a fixed memory address with 7, then branches if the carry flag is set, then calls another routine, then copies 6 to a fixed memory address, then copies 54 to a fixed memory address, then copies 371 to a fixed memory address, then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_lsl_moveq_move_adda_sub_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then loads 0 into d3, then copies an indexed entry from a0 to d5, then copies an indexed entry from a0 to d3, then adds d3 to a1, then subtracts d3 from d5.
- `wrap_text_into_lines`: Scans characters in a1, counts non-space characters, advances the line position by d4 per character, and when the column exceeds the limit resets the column, bumps the line counter and calls the drawing routines.
- `blit_masked_sprite_tiles_to_bitplanes`: Owns the blitter, computes source and destination offsets from d0-d4, sets blitter control and modulo registers, then loops four times copying masked tile data into bitplanes before disowning the blitter.
- `blit_four_tiles_with_fixed_masks`: Owns the blitter, programs fixed first and last word masks and modulo values, then loops four times copying tile data from a3 and a4 into bitplanes before disowning the blitter.
- `stub_fixed_constant_return`: This routine returns a fixed constant with no calls or logic, which looks like table data rather than code.
- `frag_move_bsr_rts_2`: Short code fragment that copies 1994 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `set_global_constant`: Stores a specific constant value into a global variable.
- `frag_moveq_bsr_move_movea`: Short code fragment that loads 1 into d0, then calls another routine, then copies 1802 to a fixed memory address, then calls another routine, then copies a3 to a4, then calls another routine.
- `frag_move_clr_rts`: Short code fragment that copies 293 to a fixed memory address, then copies 54 to a fixed memory address, then clears a fixed memory address, then returns.
- `set_two_modes_and_blit_regions`: Writes 1994 to a global word, calls a setup routine, copies a3 to a4, sets d0 to 78 and adds 520 to d1, then calls a blit routine.
- `frag_bsr_2`: Short code fragment that calls another routine (4 times in a row).
- `toggle_flag_and_clear_byte`: Calls a routine, toggles a bit in a global word, calls a routine, calls a routine, calls a routine, clears a byte in a global variable, and returns.
- `load_room_graphics_and_sprites`: Calls setup routines, loads the ASCII identifier 'R46A', initializes a structure at a3 with a size of an address bytes at offset 22, then loads two bitmap resources by writing identifiers 'BM20' and 'BM00' into a buffer and calling a loader routine for each (with counts 72 and 27).
- `set_up_text_and_display_letter_a`: Clears a byte, calls a subroutine, writes letters M and A into a buffer, sets letter B, sets a flag, adds 32 to d1 and jumps to a display routine.
- `toggle_display_and_dither_rows`: Toggles bit 0 of a global word at offset 26582 (flipping between two display states), then calls several setup routines including one that loads palette pointers and another that prepares bitmap data.
- `run_intro_sequence`: Clears a global flag, loads four-chunk identifiers including 'NO1A' through 'NO1D', sets up display parameters with specific dimensions and positions via sprite-drawing calls, then runs a loop over frames indexed from 275 to 390 that dithers bitmap rows toward each other nibble by nibble.
- `return_from_subroutine`: Performs a return from a subroutine.
- `draw_centered_text_run`: Calls a text-width routine repeatedly to sum widths, then allocates a text object and writes centered x and y positions plus per-character data into its fields.
- `initialize_scene_and_display`: Calls setup subroutines, sets a global structure's flag byte to 4 with width 40 and height 400, then registers two sprite descriptors via blit-setup calls.
- `initialize_display_with_tile_data`: Calls setup routines with d0 set to 3, stores the constant an address at offset 22 of a global structure, loads a data address into d1 and calls two more subroutines.
- `initialize_scene_and_dither_bitmaps`: Calls setup routines with d0 set to 1, stores the constant an address at offset 22 of a global structure, loads tile data and calls subroutines with d7 set to 39.
- `frag_movea_move_jsr`: Short code fragment that copies the memory at an offset from a3 to a1, then copies the memory at an offset from a3 to d0, then copies a fixed memory address to a6, then calls another routine.
- `frag_move_moveq_jsr_rts_addq_bra`: Short code fragment that copies the memory at an offset from a3 to d1, then loads 0 into d0, then copies the memory at an offset from a3 to d0, then calls another routine, then returns, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_beq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then loads 0 into d1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to the memory at an offset from a3, then branches if the last result was zero, then returns.
- `read_header_and_populate_structure`: Calls two subroutines to gather initial values into the structure at a3, then reads eight bytes from disk via the DOS Read function; if the first long word matches a specific four-byte identifier, it extracts nibbles and words from the buffer into fields at offsets 8, 4, 6, and 20 of the structure.
- `frag_movea_moveq_rol_adda`: Short code fragment that copies the memory at an offset from a3 to a4, then copies a4 to a5, then loads 25 into d5, then rotates d5 left by 5, then adds d5 to a4.
- `read_chunks_in_loop_until_count_expires`: Loops up to a count in d7, reading four bytes then a variable-length chunk from disk via DOS Read; after each read it stores the current pointer from d5 into a table at a5, advances d5 by the chunk size, and continues until a global flag is set or the counter reaches zero.
- `decode_and_xor_tile_bitplanes`: Reads a tile record indexed by d7, then for each set bit in its mask XORs run-length encoded bytes into four 40-byte bitplane rows at offsets from a2, advancing a0 and toggling the flip flag.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `open_hdfile_and_set_flag`: Calls the AmigaDOS open routine with mode 1002 and name 61, then closes the file handle and stores 1 or 0 at address 54 depending on success.
- `load_device_driver_from_disk`: Checks a global flag, then calls a helper to validate or locate a device.
- `check_flag_and_dispatch_device_call`: Tests a global flag at offset 54; if nonzero, loads the graphics base pointer and calls library function -42 via that pointer.
- `check_flag_and_dispatch_device_call_alt`: Tests a global flag at offset 54; if nonzero, loads the graphics base pointer and calls library function -48 via that pointer.
- `frag_tst_bne_movem_jsr_bpl_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then tests d0, then branches if the last result was not negative, then loads 1 into d0, then returns.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `dispatch_device_library_call`: Tests a global flag at offset 54; if set, it loads the graphics base pointer and calls the routine at offset minus 36, returning zero in d0.
- `frag_movea_jsr_move_moveq_rts`: Short code fragment that copies a location in the code to a6, then calls another routine, then copies d0 to d1, then loads 0 into d0, then returns, then copies a location in the code to a6, then calls another routine, then copies d0 to d1, then loads 0 into d0, then returns.
- `scan_four_slots_for_match`: Stores d0 in a global, zeroes a counter, then repeatedly calls two helpers comparing counter against four, incrementing the counter and returning minus one if all four fail or the counter value otherwise.
- `open_trackdisk_device_and_request`: Opens the trackdisk device through library calls, adds and removes a message port, sends an I/O request and returns the result.
- `execute_device_io_sequence`: Performs a sequence of operations using function pointers retrieved from a global variable, involving device-related library calls.
- `check_saved_disk_signature`: Opens and reads a disk block through the DOS library, compares the first ten bytes of the read buffer against a table entry indexed by the saved d1, and returns zero on match or minus one otherwise.
- `fold_bytes_to_six_bits`: Adds the low and high bytes of a shared word and returns the sum masked to six bits.
- `skip_count_terminated_entries`: Reads a count and walks past that many entries in a shared table, each entry ending in a byte of all ones.
- `search_table_for_byte`: Iterates through a table of pointers to find an entry where a byte at a specific offset matches a given value.
- `compact_pointer_table_and_sort_by`: First compacts a 60-byte pointer table by shifting non-null entries forward over null slots, then sorts the compacted table in place by swapping adjacent entries based on the priority byte at offset 6 of each pointed-to object.
- `sort_object_table_by_priority_byte`: Walks the object pointer table and swaps adjacent entries so pointers are ordered by the byte at offset 6, leaving the table sorted in place.
- `allocate_and_initialize_tile_buffer_2`: Calls a sub-routine to get a count; if positive, allocates memory via Exec AllocMem (size 256, 320, or 384 bytes depending on flags in d5 bits 2 and 5) with chip memory preference of 65536 bytes.
- `allocate_and_initialize_tile_buffer`: Allocates a sixty-four byte memory block for a tile descriptor using Exec, stores the pointer into a slot within the structure pointed to by a2, and initializes fields including width, height, and bitplane data.
- `blit_sprite_with_blitter`: Owns the blitter, programs BLTCON and pointer registers from the sprite descriptor, waits for the blit, then disowns the blitter and returns.
- `check_hotspot_bounds_and_trigger`: Computes a screen position from the object's x and y fields, compares it against per-scene hotspot limits, and if inside, sets up a temporary graphics context and calls the trigger routine.
- `build_compressed_index_table`: Reads three-byte entries from a source table, writing sequential indices into a destination buffer for each marker byte until a terminator, then stores the count and a zero byte.
- `blit_compressed_tilemap_rows`: Owns the blitter, decodes run-length tile rows from a buffer, programs blitter pointers and modulo registers, and blits each tile row before releasing the blitter.
- `update_object_visibility_and_blit`: Enables DMA read/write bits in DMACON, then iterates backward through a table of 14 object pointers, clearing per-object visibility flags at offset 13 based on flag bits in the byte at offset 5 and a global parity value.
- `compare_bitmaps_with_mask`: Builds two bitmasks by testing repeated offsets against a threshold of 1000, counts set bits in each mask, then iterates over bitmap layers comparing source and destination pixels through the masks using per-layer copy methods (byte copy, nibble comparison, or palette lookup).
- `compare_bitmaps_by_nibbles`: Compares two source bitmaps against a mask bitmap nibble-by-nibble across multiple rows and columns, writing a combined result word to the destination buffer for each column.
- `perform_blitter_loop`: Acquires the blitter, iterates through a list of values to update hardware registers, and then releases the blitter.
- `blit_masked_sprite_rows_to_screen`: Owns the blitter, sets up masked blit registers from sprite descriptors in a0/a1 and a2, then blits each row to the screen and disowns the blitter.
- `blit_masked_rows`: Calculates bitplane masks and dimensions to perform a series of blitter operations on a specified number of rows.
- `check_signed_value`: Compares a value stored in a data register against zero and returns if the value is negative.
- `blit_sprite_pair_columns_swap`: Reads two sprite descriptors, computes scaled source offsets, opens the graphics library, sets blitter registers, then loops over the sprite count blitting each pair with a0 as source and a1 as destination.
- `blit_sprite_pair_rows_swap`: Mirrors routine A with a0 and a1 roles exchanged: computes scaled offsets, opens graphics library, sets blitter registers, then loops blitting each pair with a0 as destination and a1 as source.
- `dispatch_byte_to_two_handlers`: Saves registers, loads the global pointer at a5, and if nonzero calls one handler with d0 byte in d4, otherwise calls a second routine, then restores registers and returns.
- `dispatch_animation_frame_via_engine`: Saves registers, calls the frame update routine, and if it returns zero sets a6 to the Exec base, clears d4, loads a5 from a2 and calls two further routines before restoring registers.
- `build_and_launch_animation_objects`: Walks object lists at offsets from d2, increments flags and copies coordinates into each object, calls the object setup routine, then issues library calls to launch up to fifty objects.
- `update_timed_object_frames`: Loops over up to fourteen object pointers, decrementing a countdown at offset 12 of each and when it reaches zero updating a frame index at offset 54 or 84 based on direction flags in the byte at offset 8, then optionally calling another routine if the value at offset 55 equals 7.
- `process_input_device_command_packet`: Reads a command byte from a packet table pointed to by offset 48 of the structure in a0, dispatches on a type field at offset 37 and a sub-command value d1 against constants such as 75, 79, 75, 21, and 16 to call different handlers or set flags.
- `allocate_and_init_sprite_slot`: Calls the allocator, takes the returned slot pointer from (a2), clamps d1 and d2 against the slot limit, stores flags, coordinates, dimensions and the frame table pointer into the slot, and returns -1 on failure.
- `draw_sprite_ring_with_angle_dispatch`: Saves registers, sets up the blitter base and graphics library pointer, reads two global control bytes, dispatches to different angle-stepping loops based on their values, and calls a sprite-drawing subroutine repeatedly while stepping through angular positions until the range is exhausted.
- `draw_rotated_sprite_ring`: Calls the blit setup routine repeatedly to draw a ring of sprites, stepping d1 and d3 by 240 each iteration until the angle wraps, then restores registers and returns.
- `draw_four_sprites_with_blitter_setup`: Calls two graphics library functions, writes fixed control words into the blitter structure at a3 including dimensions of 38 decimal and position values, then loops four times reading coordinate pairs from tables at a0 and a1, adding an offset d1, writing them into the blitter control block, and calling the blitter draw function each iteration.
- `setup_and_draw_four_sprites`: Calls graphics library functions, sets sprite control words in a3, then loops four times adding d1 to coordinates read from a0 and a1 and blitting each sprite.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `clamp_scaled_value_into_struct`: It multiplies a starting value by two signed bytes from a structure, clamps the result to a maximum, and stores the clamped value back into the structure.
- `find_best_matching_grid_cell`: Searches a grid of 52-byte records starting at a global table, comparing byte values at offset 49 for the input cell and its four neighbors (found by XOR-ing index bits 0 and 1); selects the neighbor with the highest value if it exceeds 3 and passes occupancy and priority checks via bit 3 of offset 50 and signed comparison at offset 48, otherwise returns zero.
- `store_bit_two_flag`: Stores a register byte masked with the value two through an address register pointer.
- `copy_global_variable`: This routine loads a value from a global variable into a register, stores that value into another global variable, and then returns.
- `compute_camera_scroll_position`: Reads a base scroll value from a parent structure, optionally adds a velocity correction computed by dividing a distance by a divisor, incorporates sub-byte offsets from bytes at offsets 44 and 45, applies a fixed-point scaling formula involving shifts and division by 3, then walks a linked list subtracting 65536 per node while the result exceeds a threshold, storing overflow into offset 32.
- `store_value_when_delta_large`: Compares a 32-bit input with a stored value and, when the difference passes a fixed threshold, calls another routine and stores its result in a word field.
- `scale_value_by_fixed_multiplier`: If the multiplier in d1 is nonzero, takes the absolute value of d0, multiplies it by 1000 and by a global factor at an absolute address via a called subroutine, then restores the original sign to the result in d0.
- `frag_move_bra`: Short code fragment that copies d2 to d0, then jumps to another point in the code.
- `validate_and_test_structure_fields`: Loads a pointer from offset 0 of the structure in a2 and branches away if it is null.
- `frag_cmpi_bne_movea_bsr_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the last result was not zero, then copies a2 to a0, then calls another routine, then jumps to another point in the code.
- `init_camera_scroll_segment`: When the state byte at offset 49 of the structure in a2 equals 6, loads a pointer from offset 4 of the source structure into offset 8, stores a word from offset 12 of the source into offset 36, shifts a word from that pointer left by 8 into offset 20, sets state to 5, saves d2 at offset 16, then calls scale_value_by_fixed_multiplier with two words from the pointer and stores the result at offset 28.
- `frag_move_bra_2`: Short code fragment that copies 4 to the memory at an offset from a2, then copies the memory at an offset from a5 to the memory at an offset from a2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_movea_move_moveq_bra`: Short code fragment that compares the memory at an offset from a2 with 3, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies a0 to the memory at an offset from a2, then branches if the last result was not zero, then copies 1 to the memory at an offset from a2, then loads 0 into d4, then jumps to another point in the code.
- `advance_camera_scroll_segment`: Initializes a camera scroll state by storing a segment count from offset 14 of the source structure, computing a target position from the first word at a0 shifted left by 8, setting a phase byte to 2, and calling a scaling helper on the second word minus the current scroll offset.
- `frag_move_bra_3`: Short code fragment that copies 4 to the memory at an offset from a2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `compute_scroll_values_from_source_data`: Advances a0 by 4 bytes and stores it at offset 8 of the structure in a2.
- `frag_moveq_move_add_bmi_cmpi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds the memory at an offset from a2 to d0, then branches if the last result was negative, then compares d0 with 32768, then branches if the last result was negative, then copies 32768 to d0, then jumps to another point in the code.
- `update_camera_scroll_state`: Clears a word at offset 40 in the structure pointed to by a2, subtracts d2 from the long at offset 20, then calls a helper to compute a value into d0 which is saved in d4.
- `initialize_camera_scroll_parameters`: Tests bit 7 of a byte at offset 16 in the structure pointed to by a3; if set, it sets bit 4 at offset 50 of the structure in a2 and calls another routine.
- `frag_move_clr_movea_jsr_rts`: Short code fragment that copies 1000 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then returns.
- `clear_structure_high_bits`: It runs a fixed loop three times, then clears the high bit of sixteen consecutive bytes in a global structure, and finally clears the high bit of a single byte at the start of that structure.
- `store_pow2_mask_and_flag`: It computes a power-of-two mask from a register value and stores it into a structure, sets a flag byte, and conditionally writes a constant into a hardware register.
- `decrement_counter_and_clear_structure`: Decrements a byte counter at offset 14 of the structure pointed to by a0 and another global counter unless a type field equals 16, then clears fields at offsets 48 through 50 and 12 of the input structure, loads a byte from offset 46, and tail-jumps to a routine that stores a power-of-two mask derived from that byte.
- `init_struct_and_toggle_flag`: It initializes several fields of a structure with fixed values, then toggles and clears specific bits of a flag byte.
- `frag_move_cmpi_bne_moveq_lsl_bra`: Short code fragment that copies the memory at a1 to d0, then compares d0 with 5, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 7, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_andi_or_bra`: Short code fragment that compares d0 with 37, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 16256, then merges the memory at an offset from a1 into d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `process_sprite_command_six`: When d0 equals 6, checks that the word at offset 4 of the structure in a0 is zero; if so, reads a size byte from offset 1 of the parameter block in a1, clamps it to a maximum of 24, stores it at offset 12 of the structure, then computes a scaled value by subtracting 8192 from the word at offset 8, multiplying by the clamped size, shifting left 8 bits, and dividing by 8192, storing the result as a word at offset 10.
- `frag_cmpi_bne_move_beq_addq_bra`: Short code fragment that compares d0 with 7, then branches if the last result was not zero, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then adds 1 to d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `check_event_type_and_clear_flag`: Compares d0 with 10 and branches away if not equal; otherwise loads a byte from offset 1 of a1, checks it against 64, tests bit 0 at offset 15 of the structure in a0, and clears bit 0 at offset 16 of that structure before branching onward.
- `frag_bset_bra`: Short code fragment that sets bit 0 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_btst_beq_bset_bra`: Short code fragment that compares d0 with 64, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a1, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `clear_flags_in_matched_entry`: Clears bits 3 and 2 at offsets 16 and 50 of a global table entry whose pointer matches a0, then loops three times writing the value 3 to offset 49 of successive entries at stride 2 bytes from offset 52 in a1 before branching onward.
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
- `interpolate_table_pair_with_shift`: Uses the high byte of d0 as an index into a table of word pairs, linearly interpolates between the two values using the low byte of d0 with a bias of 128, sets bit 0 of the result, rotates right by one, and then conditionally shifts right by the complement of the index when it is below 32.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_audio_channels_and_init_ports`: Reads channel count from d0, allocates a 68-byte-per-channel memory block via exec AllocMem, fills channel structures and message ports, opens the audio device, and returns zero on success or one on failure.
- `free_audio_resources`: Saves a6 to the stack, calls two routines, and if a global variable is not zero, calls a routine with a pointer from a global variable and clears that global variable.
- `init_audio_device`: Sets up the sound channel table and opens the audio device through the exec library, copying prepared data into place and handling the device's message replies.
- `close_device_and_clear_sound_slots`: If the sound-active flag is set, clears two flag bits, calls three helpers, loops over four 52-byte sound slots clearing bit 3 and calling a stop helper, then closes the exec device and clears the active flag.
- `activate_grid_cell_audio_2`: Checks bit 0 at offset 16 of the structure in a2, looks up a grid cell by index from d2 via another routine, and if found calls a sub-routine to activate it.
- `activate_grid_cell_audio`: Checks bit 0 at offset 16 of the structure in a2, looks up a grid cell by index from d2 via another routine, and if found calls a sub-routine on it then sets byte 50 to 1.
- `initialize_audio_channel_and_send_command`: Initializes an audio channel structure by storing source pointers, calculating a volume or pan value based on flags, and setting a default duration of 1000 if unspecified.
- `allocate_port_and_send_message`: Checks a field at offset 12 of the structure in d3, allocates a message port via an Exec call, fills in its fields including command, reply port, and data pointers from the input structure, sends it via another Exec call, waits for a reply, then updates counters and flag bytes in global state based on the response.
- `frag_clr_bra`: Short code fragment that clears the memory at a5, then clears the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `match_and_update_table_entry`: Looks up an entry in a global table of 52-byte records using an index from a global variable, verifies the pointer at offset 0 matches a0 and that the byte at offset 49 exceeds 3, then compares a byte from a1 against a value selected by bit 1 at offset 50 and conditionally writes to offsets 49 or sets bit 2 at offset 50.
- `frag_cmp_bne_btst_move_bra`: Short code fragment that compares d0 with the memory at an offset from a2, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then copies 3 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_bset_movea_rts`: Short code fragment that sets bit 2 of the memory at an offset from a2, then copies the top of the stack to a2, then returns.
- `test_entry_and_set_global_bit`: Checks that the byte at offset 14 of the structure in a0 is nonzero, compares the pointer at offset 0 of the first global table entry with a0, tests bit 3 at offset 16 of a0, and if set, sets bit 2 at offset 50 of that table entry before branching onward.
- `process_list_with_flags`: Loops through a linked list of structures, setting a flag byte and conditionally setting a bit while advancing pointers until a counter reaches zero.
- `decrement_and_clear_matching_structure`: It loops through a fixed number of entries in a table of structures looking for a matching pointer.
- `iterate_structures_and_toggle_flags`: Loops four times, calling another routine for each of four structures stored consecutively in a table whenever the first field of that structure is nonzero, advancing by a fixed stride each iteration.
- `store_table_entry_pointer`: Stores the address of a shared table entry, selected by masking the input value and multiplying by a fixed stride, into a pointer supplied in a register.
- `store_word_and_call_result`: Stores an input word in a shared global, calls another routine and stores its result in a second global.
- `get_global_word`: Loads a word from a global variable into d0 and returns.
- `frag_movea_move_lea_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1, then returns.
- `update_fire_button_flag`: Calls a routine that reads a controller-port register, then sets bit one of a shared flag byte when the reading is zero and clears it otherwise.
- `check_fire_flag_clear`: Returns one when bit one of a shared flag byte is clear, and zero otherwise.
- `process_scroll_list_and_update_camera_2`: Processes a pending scroll request by copying its parameters into the camera state, setting bit 7 at offset 16 of each of four 52-byte records in a pointer table, then iterates over four 6-byte entries decrementing a timer field and calling a lookup routine when an entry expires.
- `process_scroll_list_and_update_camera`: Iterates over a list of 6-byte entries, decrementing a timer field at offset 2 of each entry by a value from offset 16 of the structure in a4 and marking entries expired when it reaches zero or below.
- `check_script_index_and_reset`: Compares d1 with 128 and branches away if not equal, then loads a longword from offset 12 of the structure in a4, shifts it right by 8 bits, and compares it as a word against the value at offset 4 of the record in a2.
- `init_script_playback_state`: Initializes playback state by copying offset 98 to 100, computing a remaining value at offset 102 from byte 1 of the script in a2 shifted left four bits, storing word 4 of the script shifted left eight bits at offset 20, and clearing offset 24 before branching to another routine.
- `frag_cmpi_bne_btst_beq_movea_clr_bra`: Short code fragment that compares d1 with 255, then branches if the last result was not zero, then tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a0, then copies the memory at a0 to a2, then clears the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 0 of the memory at an offset from a4, then jumps to another point in the code.
- `handle_command_e0_sprite_lookup`: Checks whether the command type equals 224; if so, extracts two bytes from offsets 5 and 4 of the command buffer (masking each with 127) into a local structure, reads a low nibble from offset 1 of the command buffer, multiplies it by 20 to index into a table at a global address, then calls a shared routine with the assembled value and scaled difference before branching onward.
- `dispatch_command_type_b0_store`: Compares the command type in d1 against 176 and branches away if it does not match.
- `dispatch_command_type_b0`: Compares the command type in d1 against 176 and branches away if it does not match.
- `signal_animation_semaphore`: When the event type byte at offset 4 of the command structure in a2 equals 1, stores the byte from offset 5 into offset 3 of the structure in a5 and signals the semaphore pointed to by offset 28 of the structure in a4 using the signal mask at offset 32.
- `dispatch_animation_event`: Handles event type 2 by adding one to the active animation count at offset 108 of the structure in a4 (capped at four), storing a byte from d1 into the queue at offset 104, and writing a pointer derived from a2 plus six into the corresponding slot of the pointer table at offset 48.
- `decrement_active_animation_frame`: When the event type in d0 equals 3 and the active animation count at offset 108 of the structure in a4 is nonzero, decrements that count, then checks whether the frame flag at offset 104 plus the new index minus 1 is nonzero; if so, decrements that byte, loads the corresponding pointer from the table at offset 48 into a2, clears the fields at offsets 8 and 36, and falls through to the shared continuation.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 6 to a2, then jumps to another point in the code.
- `advance_counter_and_check_threshold`: Stores a2 into offset 44 of the structure in a4, then if the longword at offset 20 is nonzero, adds the value at offset 12 to the accumulator at offset 24 and compares it against the threshold at offset 20; when the accumulator has reached or exceeded the threshold, it sums the words at offsets 100 and 102, calls a helper routine with that sum, and clears offset 20 to zero.
- `process_records_and_set_flag`: Calls a routine with the word at offset 102 of the structure in a4, then calls another routine with the longword at offset 20 as input.
- `process_flagged_records_and_merge_flags`: Loops over a count in d2 records pointed to by a2, advancing each record by 13 bytes (52 decimal divided among iterations).
- `advance_table_loop_counter`: Decrements a loop counter and repeatedly advances through a global table, skipping entries that match a marker and zero flag, then reloads the traversal pointer from another global entry until the counter is exhausted.
- `trigger_cause_and_loop`: Sets a global byte to 5, stores a value from a register into a global pointer, calls a routine, and loops if a certain global byte is not zero.
- `initialize_and_setup_audio`: Calls a routine and, when it reports success, clears two flag bits, performs several setup and division side effects, and then stores a byte from one table into another.
- `frag_jsr_beq_bset_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then sets bit 4 of a fixed memory address, then returns.
- `clear_bit_and_walk_table`: Clears a bit in a global variable twice, then walks a table of integers in fixed strides, invoking a routine through each entry that is not zero.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address (2 times in a row), then returns.
- `check_version_and_store_pointer`: Reads a global longword and compares it against a constant; if non-negative, clears bit 0 of two separate global bytes, then computes an address by left-shifting the value by 3 bits and adding it to a base pointer stored in a global variable, saving the result into another global.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to d4, then jumps to another point in the code.
- `push_registers_and_trigger_cause`: Pushes several registers onto the stack, sets a global byte to 1, stores the stack pointer in a global variable, calls a routine, and loops if a certain global byte is not zero before restoring registers and returning.
- `frag_movem_movea_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then jumps to another point in the code.
- `post_async_reply_with_saved_registers`: Saves d2-d3/a6 and a 14-byte argument block on the stack, stores the block pointer and a request code of 2 in globals, calls exec Cause through a6, then waits until the global request code clears and returns the stored block pointer in d0.
- `frag_move_movea_lea_jsr_tst_bne_rts`: Short code fragment that copies 3 to a fixed memory address, then copies d0 to a fixed memory address, then copies a6 to the stack, then copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies the top of the stack to a6, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `get_message_and_configure_port`: Tests bit 3 of a byte at offset 50 of the structure in a0; if set, retrieves a message from a global port using exec.GetMsg, sets the message type to 2 at offset 28, clears bytes at offsets 30 and 31, computes a bitmask from the byte at offset 46 shifted left by that value into offset 24, then posts the message back via a function pointer from a global.
- `clear_bit_and_maybe_recurse`: Clears bit 3 of a byte at offset 80 of a structure in a2, zeroes bytes at offsets 48 and 47, and if the byte at offset 47 is not equal to the byte at offset 46, it calculates an offset and calls another routine.
- `cause_signal_and_wait`: Stores 4 in word 81c and d0 in long 81e, calls exec.Cause via a6 with a1 pointing at 878, then spins until word 81c is zero and returns the stored long 81e in d0.
- `process_pending_user_event`: Reads a global event-type flag; if 1, processes a pending structure by calling a sub-routine and on success stores channel data into a table entry at offset 2026 indexed by a global byte, then sets the pending flag to 1.
- `allocate_and_send_user_events`: When triggered by event type 2, retrieves a pending structure from a global pointer and clears it, then calls a lookup routine to find a matching entity.
- `reply_message_and_clear_flag`: Copies a3 to a1, loads a fixed address into a6, calls another routine through a negative offset from a6 (which invokes exec.ReplyMsg), then clears a3.
- `frag_movea_jsr_moveq_bclr_bra`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then loads 0 into d3, then copies d2 to a1, then clears bit 3 of the memory at an offset from a1, then jumps to another point in the code.
- `initialize_message_structures_and_update`: Sets byte at offset 48 to 2 and copies the byte at offset 46 into offset 47 of the structure in d2, then does the same for the structure in a5 if either d3 or a3 is nonzero.
- `deactivate_matched_record_entries`: When d2 equals 3, reads a global longword, masks its low 2 bits and multiplies by 52 to index into a table.
- `match_record_and_set_active_flag`: Checks if d2 equals 4; if so, reads a global longword, masks its low 2 bits, multiplies by 52 to index into a table at a fixed address, and compares the longword at offset 12 of that entry against the saved value.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `check_d2_five_and_flag_then_call`: If d2 equals 5, clears the longword at 1294, tests bit 0 of byte 1305, and when set calls a routine and stores 1 back; returns 0 after restoring registers.
- `allocate_buffer_pair_with_header`: Allocates a 16-byte header from chip memory (attributes a fixed address) via exec.AllocMem, then allocates a second block of size d0+d1 with attributes 2.
- `free_linked_list_from_slot_table`: Takes a slot index in d0, doubles it twice to compute a byte offset into a global pointer table, loads the head-of-list pointer from that entry, and clears the table slot.
- `free_two_buffers_in_record`: Uses d0 as an index multiplied by 22 to address a fixed-size record in a global table.
- `reset_sound_system_by_mode`: Depending on d0 mode, frees all 64 sound slots and entries, then releases each active sample buffer, clears counters and sets timer and flag values.
- `load_sound_bank_from_file`: Opens a file by name, validates an XTXT magic header, reads sound sample entries allocating chip memory for each and loading their data from disk into a global slot table, then reads instrument definitions allocating separate buffers for waveform and loop data, and finally closes the file if it was opened internally.
- `frag_tst_bne_moveq_rts_movea_lea_jsr`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then returns, then copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then loads 0 into d0, then returns.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine, then loads 0 into d0, then returns.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe

- `decompress_data_to_chip_memory`: Decodes compressed data by reading bits from a global bitstream word, refilling it via a helper routine when exhausted, using flag bits to distinguish literal bytes from back-reference copies into a destination buffer in chip memory.
- `store_byte_and_shift`: Reads a longword from the stack via a0, stores its low byte into d7 and writes that byte through the pointer in a5, then sets the extend flag to one, rotates d0 right by one bit with carry set, and returns.
- `read_bits_from_input_stream`: Loops d1 times, shifting d0 right by one bit each iteration.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_hardware_state_run_display_loop`: Clears a 32 KiB region starting at address a fixed address, opens graphics.library to save its coprocessor list pointer and entry vector into global variables, then saves the current DMA and interrupt enable registers.
- `frag_move_movem_bsr_rte`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_moveq_move_addq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 29 into d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 4 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `init_blitter_sprite_tables`: Initializes blitter control fields at offsets 64 through 102 of the structure in a6, then loops 30 times over sprite descriptor entries to compute source and destination addresses from lookup tables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_audio_channel_table`: Clears a 32-longword block and builds a table of four entries from a source list, computing their pointers and fixed values.
- `install_handler_and_reset_state`: If a global variable is not one, it saves the current value of a global pointer into a location two bytes after another routine and replaces that global pointer with its own address, then sets a global variable to one, clears two 32-bit fields in a structure, and loads a value from a table into a third field in that structure before returning.
- `frag_lea_tst_beq_move_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address, then copies 15 to a fixed memory address, then clears the memory at a0, then returns.
- `initialize_audio_and_check_triggers`: Stores channel type values 1, 2, 8, and 4 into a global variable and calls an audio setup routine four times with chip memory addresses at a fixed address through a fixed address and local data offsets.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_display_list_entry`: Processes an entry from a display list pointed to by a pointer in the structure at a0, reading command bytes and operand data from indexed tables to configure DMA-controlled blitter operations.
- `update_audio_channels`: Updates audio channel registers for four sound channels based on state transitions and data pointers, writing channel addresses and lengths to hardware registers.
- `frag_lea_adda_neg_rts`: Short code fragment that loads the address of a location in the code into a0, then adds the memory at an offset from a0 to a0, then loads the address of a location in the code into a6, then adds the memory at a6 to a0, then negates the memory at a0, then returns.
- `mix_two_sample_buffers`: Checks two separate count fields in a structure; if a count is non-zero and its corresponding internal counter is zero, it initializes the counter and performs a loop that averages two 32-byte sample buffers into a third destination buffer by adding a bias of 128 to each sample and using a wrapping index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### Dark Seed v1.0 (1993)(Cyberdreams)(DE)(Disk 1 of 7)[cr DCD][a crack].adf:dark.exe#unpacked

- `init_custom_hardware_shutdown`: Clears chip memory from a fixed address to a fixed address, opens and closes the exec library saving a pointer from it, saves current INTENAR and DMACONR into a global structure with bit 15 set in both halves, then disables all DMA and interrupts before re-enabling with specific values.
- `frag_move_movem_bsr_rte_2`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_moveq_move_addq_clr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads 29 into d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 4 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `init_blitter_and_build_lookup_tables`: Initializes two blitter channel structures at offsets 64 and 80 of the structure pointed to by a6 with default values, then loops 29 times over a descriptor table aligned to four bytes, building two lookup tables: one mapping character codes (byte minus 32) to font glyph data via packed coordinate pairs, and another computing bit-plane offsets for 64 iterations using shifts and additions.
- `build_audio_channel_table_2`: Stores computed pointers from a source data block into four global pointer variables at offsets 15202 through 15214, then writes 15 to the DMACON register.
- `update_audio_and_animation_frame`: Configures four audio channels by writing channel type constants (1, 2, 8, 4) and calling a setup routine for each with its data table, chip memory address, and parameter pointer.
- `return_immediately`: Returns immediately without performing any operation.
- `update_sprite_animation_frame`: Clears several global animation state variables, then walks through sprite data tables indexed by offsets stored in the structure pointed to by a0, computing source pixel addresses from chunk pointers and frame indices.
- `update_audio_channels_2`: Updates audio channel registers for four sound channels based on state transitions and data pointers, writing channel addresses and lengths to hardware registers.
- `frag_lea_adda_neg_rts_2`: Short code fragment that loads the address of a location in the code into a0, then adds the memory at an offset from a0 to a0, then loads the address of a location in the code into a6, then adds the memory at a6 to a0, then negates the memory at a0, then returns.
- `average_two_buffer_pairs`: Performs two independent averaging passes on 32-byte sample buffers indexed from a shared data table via count fields at offsets 36 and 40 of the structure.
