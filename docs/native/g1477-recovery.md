# Game 1477 (castle master (1990)(domark)(m3)[cr][m acu]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01477). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908074 top-level bytes in 59 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 54 of 54 units identical (bytes and relocations), 65 raw-word lines |
| Functions named and described | pass, 133 of 133 named (0 author symbols), 133 of 133 described (26 by rule, 72 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 954 of 954 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 526110 bytes, 41 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4340 of 4346 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 155020 |
| code | 12134 |
| data | 525828 |
| padding | 2100 |
| unused | 212992 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:dawn4 | 1 | 99 | 3 |
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:cm | 1 | 116 | 2 |
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 104 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 104 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 163 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 147 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 145 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 137 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 4 |
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:dawn4#unpacked | 1 | 1041 | 18 |
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:x (raw code file, load address unknown) | 1 | 290 | 2 |
| Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:intro (raw code file, load address unknown) | 1 | 1253 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |

## Cases handled

- runtime segment an address: 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 63 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 63 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 143 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 146 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 53 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 47 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 70 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 70 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- castle master (1990)(domark)(m3)[cr][m acu]/Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:dawn4: crunched executable unpacked with ancient scan (TetraPack 2.2 (xfd), 10568 -> 53248 bytes), 9 of 9 windows confirmed in reference RAM, loaded at an address: recovered as u50
- castle master (1990)(domark)(m3)[cr][m acu]/Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:x: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- castle master (1990)(domark)(m3)[cr][m acu]/Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:intro: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 74 bytes, added as run-time units
- 2 never-loaded region(s), 472862 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:intro (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:dawn4

- `start_program_set_colour01`: This is the program entry point.
- `store_word_and_shift_stream`: Stores a 16-bit word built from the low byte of a longword and the high byte of a register, then returns that longword shifted right by one with its top bit forced on.
- `shift_bits_refilling_when_empty`: Shifts a longword right one bit per iteration over a count taken from a register, and reloads it through a call whenever it becomes zero.

### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:cm

- `load_intro_file_via_dos`: Opens dos.library, allocates memory with exec.AllocMem, and opens a file named intro through the DOS Open, Read and Close calls.
- `print_null_terminated_string`: Measures a null-terminated string and passes its length through the library entry at offset -60.

### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_library_read_mouse_buttons`: Opens a library with exec.OldOpenLibrary and reads the POTGOR register, which holds the right and middle mouse buttons.
- `write_string_to_output`: Calls the library entry at offset -60, scans a string to its null terminator, and then calls the entry at offset -48 to write it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_move`: Short code fragment that jumps to another point in the code, then copies d0 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_move_2`: Short code fragment that jumps to another point in the code, then copies d0 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block_3`: Clears a block of memory by writing zero to a series of words.
- `scan_tilemap_collect_matching`: Loops 104 times over a tile data buffer starting at 80C28, checking each byte for bit 7 set and a companion flag at offset 111; when conditions are met it reads a byte from a pointer table, compares it to the character 'e', stores the result into an output buffer at 826B6, and stops after collecting 5 matches.
- `frag_clr_addq_dbra_rts`: Short code fragment that clears the memory at an offset from a0, then adds 1 to a1, then loops back while counting down d0, then returns.
- `clear_memory_range`: Fills a range of 111 words starting at a specific memory address with zeros.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a fixed memory address, then returns.
- `initialize_audio_from_signature`: Checks for the four-byte signature 'cast' at a global pointer; if matched, it scans 128 bytes to find the maximum value, builds a table of 30 pointers into sub-structures spaced by word values from the data block, zeroes all 31 entries in that table, clears four Amiga audio volume registers (AUD0VOL through AUD3VOL), and stores several initialization values into global variables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block_2`: Clears a block of memory by writing zero to a series of words.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block`: Clears a block of memory by writing zero to a series of words and then updates a global variable with the value of another global variable.
- `process_memory_blocks`: Processes memory blocks by clearing flags, handling bit operations, and managing data transfer between different memory locations based on conditional checks.
- `frag_clr_addq_dbra_rts_2`: Short code fragment that clears the memory at an offset from a0, then adds 1 to a1, then loops back while counting down d0, then returns.
- `clear_memory_range_2`: Fills a range of 111 words starting at a specific memory address with zeros.
- `frag_movea_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a fixed memory address, then returns.
- `update_audio_parameters_2`: Checks for a specific memory signature and if matched, updates audio volume registers and performs table data manipulation involving multiple hardware audio channels.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_copper_and_bitplane_masks`: Opens a library, computes four bitplane pointer values spaced 8000 bytes apart into a copper instruction table terminated by a sentinel of -2, saves and replaces the COP1LCH register to point at that table, then enters a main loop that repeatedly calls sub-routines and applies per-row bitmask data from a lookup table to clear and set bits across four bitplane memory regions.
- `clear_interleaved_planes_and_call`: Loops 189 times from a base pointer loaded from a global variable, writing zeros to eight offsets across four interleaved planes spaced 2000 bytes apart (at offsets 0, 7D1, FA1, and 1771 words), then calls two subroutines followed by two more routines at addresses 8189E and 818D8.
- `write_shifted_values_to_buffers_2`: Reads 32-bit values from a table at a computed offset determined by a global variable, shifts each value left by a bit count derived from that same global variable, and writes the resulting high word into four separate destination buffers spaced 8000 bytes apart (at offsets 0, 8000, 16000, and 24000 from the base pointer in a1), clearing each buffer before writing.
- `shift_and_install_cop_list`: Reads four 32-bit words from a source table at offsets 0, 40, 80 and 120 bytes, shifts each left by a variable bit count stored in a global byte, and writes the results into four destination planes spaced 2000 bytes apart.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_library`: Opens a library and initializes global variables based on the library's return value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_sprite_data_rows`: Iterates over rows using two counters, shifting source data left by a variable amount and writing four longword values per row into a destination buffer at offsets 0, 4000, 8000, and 12000 bytes apart.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_render_data_3`: Sets up rendering parameters for a sequence of graphical elements by copying data from a source table to a target buffer, updating counters and pointers as it progresses through the data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_sprite_rows_with_palette_cycling`: Loops over sprite data pointed to by a0, writing word-width color entries into two output buffers at offsets 8000, 16000, and 24000 from a1, decrementing a row counter in d6 each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_render_data_3`: Sets up rendering parameters for a sequence of graphical elements by copying data from a source table to a target buffer, updating counters and pointers as it progresses through the data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_to_interleaved_buffers`: Loops over a source table in a0, reading four 16-bit words at offsets 4, 42, 80 and 120, then writes them into four destination buffers pointed to by a1 at strides of 8000 bytes each.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_chip_memory_blocks`: Loads two size values from global variables into d1 and d2, sets a third value in d3, then calls two library routines via offsets -42 and -36 from the system base in a6 to allocate chip memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_suba_bra`: Short code fragment that copies the memory at an offset from a0 to d2, then copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d4, then copies the memory at an offset from a0 to d5, then subtracts 40 from a0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_and_set_bitfield_flags`: Calls two library routines via offsets -42 and -36 from the system base in a6 to allocate chip memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_suba_bra_2`: Short code fragment that copies the memory at an offset from a0 to d5, then subtracts 40 from a0, then jumps to another point in the code.
- `frag_movea_dbra_addq_rts`: Short code fragment that copies the top of the stack to a0, then loops back while counting down d0, then adds 2 to a7, then returns.
- `copy_table_rows_to_four_buffers`: Reads four 16-bit words from each row of a source table starting at an absolute address, spaced 40 bytes apart, and writes them into four destination buffers pointed to by a1 at strides of 8000 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_buffer_values`: Updates buffer values by loading a word from memory, storing it at multiple offsets, performing arithmetic operations, and then swapping bytes before storing results to specific memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_table_to_interleaved_buffers`: Reads four 16-bit words from each row of a source table in a0 at offsets 0, 40, 80 and 120, writing them into four destination buffers pointed to by a1 at strides of 8000 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_offsets_and_copy_buffer_data`: Takes a base address in d0, writes its high word to the table at a0, then adds 8000 and stores low and high words at successive 8-byte intervals for four groups.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_to_strided_destinations`: Reads four 16-bit words from a source table in a0 at offsets 0, 2, 4 and 120, writing them into four destination buffers pointed to by a1 at strides of 8000 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_offsets_and_copy_buffer_data`: Takes a base address in d0, writes its high word to the table at a0, then adds 8000 and stores low and high words at successive 8-byte intervals for four groups.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_to_strided_destinations`: Reads four 16-bit words from a source table in a0 at offsets 0, 2, 4 and 120, writing them into four destination buffers pointed to by a1 at strides of 8000 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_pairs`: Stores a 16-bit value and its swapped version into memory locations spaced by 8 bytes, repeating this pattern four times while incrementing the source pointer each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addq_dbra_lea_rts`: Short code fragment that copies d5 to the memory at an offset from a1, then copies d2 to the memory at a1 (advancing a1), then adds 2 to a0, then loops back while counting down d6, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_pairs`: Stores a 16-bit value and its swapped version into memory locations spaced by 8 bytes, repeating this pattern four times while incrementing the source pointer each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addq_dbra_lea_rts`: Short code fragment that copies d5 to the memory at an offset from a1, then copies d2 to the memory at a1 (advancing a1), then adds 2 to a0, then loops back while counting down d6, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_buffer_with_data`: Copies data from a source location to multiple destinations in a buffer pattern, updating global variables and performing bitwise operations based on the copied values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_dbra_rts`: Short code fragment that loops back while counting down d0, then returns.
- `fill_buffers_from_table_rows`: Reads a count and three data words from successive entries of a source table at an absolute address, then writes those words plus a zero into four destination buffers pointed to by a1 at strides of 8000 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_buffer_with_data`: Copies data from a source location to multiple destinations in a buffer pattern, updating global variables and performing bitwise operations based on the copied values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_rts`: Short code fragment that merges 20936 into a fixed memory address, then returns.
- `fill_buffers_from_table`: Reads four 16-bit values per entry from a source table in a0 and writes them into three destination buffers at offsets 0, 8000, 16000, and 24000 bytes from a1, repeating each entry 19 times across 12 outer iterations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_until_sentinel`: Stores two 32-bit values into a structure at a0 with an offset of 8000 added to the second value, then copies 16-bit words from a global table to a destination buffer until a sentinel value of -2 is encountered, writes the current COP1LCH register to a global variable, and begins a nested fill loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_buffers_from_table_3`: Reads four 16-bit values per entry from a source table in a0 and writes them into three destination buffers at offsets 0, 8000, and 16000 bytes from a1, repeating each entry 19 times across nested loops.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_until_sentinel`: Stores two 32-bit values into a structure at a0 with an offset of 8000 added to the second value, then copies 16-bit words from a global table to a destination buffer until a sentinel value of -2 is encountered, writes the current COP1LCH register to a global variable, and begins a nested fill loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_buffers_from_table_4`: Reads four 16-bit values per entry from a source table in a0 and writes them into three destination buffers at offsets 0, 8000, and 16000 bytes from a1, repeating each entry 19 times across nested loops.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_word_pairs`: Copies word pairs from a source table to a destination buffer until encountering the value -2, then updates hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts`: Short code fragment that copies d4 to the memory at an offset from a1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d5, then loops back while counting down d0, then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_word_pairs`: Copies word pairs from a source table to a destination buffer until encountering the value -2, then updates hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_dbra_rts_2`: Short code fragment that loops back while counting down d0, then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_swap_coppper_and_call`: Copies 16-bit words from a global table to the buffer in a1 until a sentinel value of -2 is found, saves and restores the COP1LCH register through a global variable, replaces a linked-list pointer at address 108 with a new address, calls another routine, then jumps to a third routine.
- `clear_multiple_offsets`: Clears specific longword offsets in a memory block through a loop, writing zero values to each offset.
- `write_shifted_values_to_buffers`: Reads values from a table, shifts them based on a global value, and writes them to multiple destination buffers.
- `copy_shifted_longs_to_planes_2`: Reads four source longwords per step from a table, shifts them left by the low four bits of a position value, and writes each one to a different plane buffer.
- `copy_table_to_buffers_2`: Copies data from a source table into multiple destination buffers using nested loops with fixed iteration counts.
- `fill_buffers_from_table_2`: Reads values from a table and writes them into multiple destination buffers in a repeating pattern with specific offsets.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blend_pixels_with_mask_table`: Reads four 16-bit mask words from a source table and applies bitwise AND-then-OR operations to four destination planes at offsets 0, 8000, 16000, and 24000 bytes from a base in a global variable plus an offset of 2080, iterating over 147 rows of 19 words each.
- `blend_pixels_with_mask_table_2`: Reads four 16-bit mask words from a source table and applies bitwise AND-then-OR operations to four destination planes at offsets 0, 8000, 16000, and 24000 bytes from a base address stored in a global variable, iterating over 38 rows of 19 words each.
- `select_and_call_blit_repeatedly`: Selects one of three data table addresses by comparing a global variable against 69 and 70, defaulting to the third table.
- `blit_masked_words_to_bitplanes`: Computes a base address into a chipset bitmap table using two coordinate values (one multiplied by 40, the other shifted right by 3 and masked), then loops over rows and columns to read four 16-bit words from a source buffer in a0, shifts each word left by a bit offset derived from the low nibble of one coordinate, and ORs or ANDs the result into four separate bitplane word locations spaced 8192 bytes apart.
- `load_four_values_from_args`: Reads four 32-bit values from negative offsets relative to a0 into registers d4 through d7, then tests d2; if d2 is zero it branches away, otherwise it overwrites d4 through d7 with four successive 16-bit words read forward from a0 and branches onward.
- `write_bitplane_masks_to_chipset`: Clears four 32-bit registers, shifts them left by a count in d1, and computes a combined mask.
- `composite_bitmask_onto_planes`: After several subroutine calls, checks a global flag; if nonzero it loops over a source table of four-word mask entries and applies bitwise operations to four destination bitplane buffers at offsets 0, 8000, 12000, and beyond from a base pointer plus 820 hex, ANDing the complement of each mask group then ORing in individual words.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `clear_destination_area_v2`: Iterates through a source table to perform bitwise masking and OR operations on a destination buffer to clear specific pixel patterns, using a different base address.
- `apply_bitwise_operations`: Processes a source table of 16-bit words through a destination buffer using bitwise AND, OR, and NOT operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_clr_tst_bpl_addq_bra`: Short code fragment that calls another routine, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (addi.l, cmpi.w) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_loop`: Sets up the main game execution loop by initializing various hardware registers, clearing global variables, and configuring interrupt handlers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_rts`: Short code fragment that adds 2 to d0, then copies d0 to a fixed memory address, then returns.
- `interpolate_nibble_values`: Reads target 16-bit words from a source table and current values from a buffer, extracts three nibbles per word, and increments or decrements each current nibble by one toward the target when the difference is within a threshold of 15, then repacks and stores the result; repeats for 16 entries across multiple outer passes.
- `swap_buffers_and_fill_pointers`: Toggles a byte flag and conditionally swaps two global pointers, then writes six pairs of 32-bit addresses into a table at a fixed location with each address offset by 8000 from the previous one, sets a status byte, clears a word, and returns.
- `zero_fill_large_block`: Loops 200 times from a base pointer loaded from a global variable, writing 40 bytes of zeros at each iteration using four movem stores spaced 8000 bytes apart, then advancing the pointer by 40 bytes per pass to clear a large memory region.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `interpolate_nibbles`: Adjusts three nibbles within each word of a table toward target values from another table, incrementing or decrementing each nibble by one step per iteration if the difference is less than sixteen.
- `update_timer_values_2`: Updates multiple timer-related values in a global structure starting at offset a fixed address, using data from global variables and a loop that increments a counter until it reaches 10000.
- `clear_memory_blocks_2`: Writes zero values to multiple memory locations in a global table, advancing the write pointer by ten elements each iteration for a total of 199 iterations.

### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:dawn4#unpacked

- `frag_lea_movea_jsr_move_bsr_btst_bne_br`: Short code fragment that loads the address of a location in the code into a1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `handle_file_operations`: Handles file operations by writing data to output streams using DOS library calls.
- `process_input_sequence`: Processes input bytes from a buffer and updates various game state variables based on the byte values.
- `initialize_render_data`: Sets up rendering parameters for multiple data entries using a global variable as a base, updating offsets in a structure referenced through a6 with values derived from shifts and additions.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_audio_channels`: Updates four audio channel parameters by decrementing countdown timers and reading values from tables into memory registers.
- `initialize_sequence`: Writes a series of longwords and words to memory locations starting at a global variable, updating values in a loop with incrementing counters and conditional data loading from another table.
- `frag_lea_move_add_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies an address to d0, then copies an address to d1, then copies 31 to d2, then copies d1 to the memory at a0, then adds d0 to d1, then adds 8 to a0, then loops back while counting down d2, then returns.
- `manage_audio_channel_operations`: Manages audio channel operations by checking channel status flags, updating channel parameters, and writing values to audio registers.
- `configure_audio_parameters`: Configures audio parameters for multiple channels by setting up channel addresses, updating length and period values, and managing playback state through DMA control registers.
- `fill_data_structure`: Populates a data structure with repeated sequences of longwords and words, using nested loops to write fixed values and read from a source table while incrementing pointers.
- `setup_context`: Processes input word values through bit rotation and XOR operations before storing them at specific offsets within a structure pointed to by a6 register, along with other input values.
- `frag_move_clr_rts`: Short code fragment that copies 2304 to the memory at an offset from a6, then clears the memory at an offset from a6 (3 times in a row), then copies d1 to the memory at an offset from a6, then copies 33856 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then copies d2 to the memory at an offset from a6, then copies 1024 to the memory at an offset from a6, then returns.
- `disable_audio_playback`: Clears the audio playing flag and zeroes four audio channel period registers.
- `initialize_game_object`: Sets up a game object's properties including position, graphics data, and audio parameters using values from predefined tables, then configures DMA and interrupt settings.
- `initialize_render_data_2`: Initializes rendering data structures by setting up parameters for multiple data entries using a global variable as a base, updating offsets in referenced structures.
- `update_channel_sequence`: Reads the next event byte from a per-channel pattern, moves the pattern pointer forward when a block ends, and updates the channel's volume and playback fields from the bytes that follow.
- `parse_command_stream`: Reads a byte stream to update internal state, manipulate a global bitmask, and control pointers based on encoded commands.

### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:x (raw code file, load address unknown)

- `stub_two_instruction_entry`: A two-instruction stub at the start of a raw code region, with no calls, callers, registers or text in the listed facts.
- `copy_table_entries`: Copies 31 word-sized entries from one table to another, then copies 68 longword-sized entries from a second table to a third location.

### Castle Master (1990)(Domark)(M3)[cr][m ACU].adf:intro (raw code file, load address unknown)

- `open_libraries_init_copper`: Opens a system library through exec.OpenLibrary and then calls library entries at offsets -30, -36 and -42.
- `clear_long_slots_across_planes`: Zeroes pairs of longword slots spread across four plane-sized regions over a fixed run of passes.
- `blit_shifted_source_to_planes`: Copies rows of a source table into four plane buffers, shifting each word left by the low four bits of a position value.
- `copy_shifted_longs_to_planes`: Reads four source longwords per step from a table, shifts them left by the low four bits of a position value, and writes each one to a different plane buffer.
- `copy_four_plane_block`: Copies a twenty-word-wide block from a source whose four sub-blocks sit twenty words apart into four plane buffers spaced 8000 bytes apart.
- `fill_run_length_plane_rows`: Reads records of a row count and three words from a table, then writes the three words across twenty columns of planes 0 to 2 and zeroes plane 3 for count plus one rows.
- `merge_masked_planes_and_clear`: Merges a twenty-column block from four source planes into four destination planes, keeping destination pixels wherever all four source planes are zero.
- `dispatch_on_phase_counter`: Calls unnamed routines depending on a signed state value tested against fixed ranges, and resets a phase counter to zero when it equals three.
- `advance_phase_counter_once`: Resets a signed counter to zero when it is below minus twelve, otherwise calls an unnamed routine and, when the counter equals three, resets it and calls the routine again.
- `draw_clipped_masked_block`: Draws a bit-shifted block from four source planes into four destination planes, limiting the column count by the distance to a 320-pixel edge and keeping destination pixels wherever all source planes are zero.
- `draw_wide_clipped_masked_block`: Draws a bit-shifted, masked four-plane block like the narrower variant, but limits the column count to eight and reads its source planes further apart.
- `draw_mode_selected_plane_row`: Draws one source word per row into destination planes after a sub-word shift, clamping the column count to two and adding an extra plane write when the mode value equals two.
- `draw_shifted_row_with_spill`: Draws up to eight source rows into four planes, each shifted by the low four bits of an x position with spilled bits carried into the following word.
- `merge_sparse_table_at_offset`: Walks a fixed source table four words at a time, skipping all-zero groups and merging the others into four destination planes at an offset while keeping background pixels where the source is zero.
- `merge_sparse_table_at_base`: Walks a second fixed source table four words at a time, skipping all-zero groups and merging the others into the base of the plane area.
- `repeat_call_four_times`: Loops four times, calling another routine on each iteration and decrementing a counter, then returns.
- `draw_shifted_masked_planes_wide`: Draws a bit-shifted, masked block of four consecutive source words per group into four destination planes, with a separate case for the final partial word.
- `wrap_position_and_read_words`: Adds an offset to a 16-bit position and wraps it when it passes 318, repeating for a second offset.
- `nudge_palette_components_toward_source`: Compares the 4-bit red, green and blue components of sixteen words with those of a second table, nudging a component one step toward it only when the two differ by fifteen.
- `spin_in_infinite_loop`: The decompiled body is an empty infinite loop with no calls and no hardware access, and its 40 instructions are not all visible.
- `clear_ten_longs_across_planes`: Zeroes ten consecutive longwords and matching slots in four plane-sized regions on each pass, advancing ten longwords per pass over a fixed run of passes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_librarys_set_up_chip`: Closes two libraries by calling their negative library offsets, then writes decimal 3072 to a global word and decimal 4032 to a global longword.
