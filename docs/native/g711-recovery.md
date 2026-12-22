# Game 711 (blob (1993)(core design)[cr dcs]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00711). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1083104 top-level bytes in 78 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 52 of 52 units identical (bytes and relocations), 129 raw-word lines |
| Functions named and described | pass, 759 of 759 named (0 author symbols), 759 of 759 described (132 by rule, 317 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2385 of 2385 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 16529 of 16529 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 440633 |
| code | 64286 |
| data | 165650 |
| padding | 7031 |
| unused | 405504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blob (1993)(Core Design)[cr DCS].adf:blob | 3 | 65 | 1 |
| Assign | 2 | 117 | 2 |
| Blob (1993)(Core Design)[cr DCS].adf:INTRO | 2 | 267 | 8 |
| explode.library | 1 | 521 | 29 |
| Blob (1993)(Core Design)[cr DCS].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1117 | 36 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 617 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1245 | 74 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1245 | 74 |
| Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked | 6 | 1245 | 89 |
| Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked | 6 | 1245 | 89 |
| unit:u0#packproof-None#unpacked | 1 | 8248 | 275 |

## Cases handled

- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 195 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 398 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 619 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 533 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- blob (1993)(core design)[cr dcs]/Blob (1993)(Core Design)[cr DCS].adf:blob: Imploder Library (xfd) stream found by ancient scan (27936 -> 81288 bytes) but only 6 of 27 sampled windows are in reference RAM: not used
- blob (1993)(core design)[cr dcs]/Blob (1993)(Core Design)[cr DCS].adf:INTRO: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 33072 -> 75288 bytes), 22 of 22 windows confirmed in reference RAM: recovered as a hunk executable
- INTRO: code lead from fmtread (75288 bytes, hunk exe), 22 of 22 windows confirmed in reference RAM at an address: recovered
- u0#packproof-None: code lead from fmtread (81288 bytes, hunk exe), 6 of 27 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (53 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- blob (1993)(core design)[cr dcs]/Blob (1993)(Core Design)[cr DCS].adf:blob: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- blob (1993)(core design)[cr dcs]/Blob (1993)(Core Design)[cr DCS].adf:INTRO: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Blob (1993)(Core Design)[cr DCS].adf:INTRO
- Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked
- Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked

## Copy protection found

- none found

## Functions


### Blob (1993)(Core Design)[cr DCS].adf:blob

- `run_startup_library_sequence`: Checks a global state value and a flag, then either makes a sequence of exec and dos library calls through function pointers or tests a returned pointer on another path.

### Assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: If the output pointer argument is non-null, copies sixteen longwords from a fixed offset in a base register into the memory it points to, then calls a function pointer held in a register.

### Blob (1993)(Core Design)[cr DCS].adf:INTRO

- `load_hunk_file_sections`: Parses AmigaDOS hunk records and allocates memory for each code, data and BSS section, copying section contents into it.
- `countdown_until_zero_loop`: Decrements a 16-bit register in a loop until it has counted past zero, then returns, so it only consumes time.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_backward_run_stream`: Decodes a packed stream into memory from the end toward the start, copying literal bytes when a flag is clear and copying runs of earlier bytes when it is set.
- `check_shifted_flag`: The routine tests whether a shifted version of a global variable is non-zero and returns early if it is; otherwise it returns.
- `tiny_sub`: Small routine of 1 instruction that subtracts d4 from d0.
- `shift_bit_buffer_loop`: Repeatedly shifts a multi-longword bit buffer by a count taken from the low bits of a value, refilling it from memory when it runs empty and carrying each outgoing bit into a flag.
- `trigger_software_interrupt`: Triggers a software interrupt via a trap instruction.

### explode.library

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `patch_branch_word_in_place`: Library code that writes a fixed 16-bit value into a location inside a structure addressed from the stack, then returns.
- `handle_message_request`: Reads a request structure from the caller, resolves a dos.library base via an indirect call and stores a handle, then extracts a short flag and a pointer from the request, and dispatches based on the flag value using table lookups, storing a result pointer and invoking further library routines before returning.
- `increment_counter_and_clear_flag`: The routine increments a 16-bit counter stored at an offset from a pointer in A6 and clears a single bit in a byte at another offset from the same pointer.
- `restore_patched_jump_on_timeout`: Library code that decrements a countdown field in a structure, and when the count reaches zero with a flag set, checks for a patched jump and restores the saved words.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `restore_jump_and_release_library`: Checks whether a patched jump is still in place and, if so, restores the saved words and clears the processor cache.
- `set_structure_flag_bit_three`: Library code that sets bit three of a flag byte at a fixed offset in a structure addressed by a base register, and returns.
- `match_explode_library_entry`: Looks up an index through an unnamed routine, then checks the table entry at that index for a register-save prologue and for the name explode.library, packed into longwords.
- `tiny_moveq`: Small routine of 1 instruction that loads 0 into d0.
- `verify_library_entry_name`: Looks up an index through an unnamed routine, then checks the table entry at that index for a register-save prologue and for the explode name spelled in four words.
- `check_library_name`: The routine receives a pointer in a0 and checks whether the four words pointed to by that pointer spell a library name string.
- `decrement_count_then_clear_cache`: Library code that decrements a 16-bit count field in a structure, calls one unnamed routine, and clears the processor cache when the library version is above a threshold.
- `build_table_and_expand_stream`: Library code that builds a decoding table from a header of bit lengths, then expands packed data by copying literal runs and back-references into the output.
- `copy_blocks_and_fix_pointers`: Library code that copies longword blocks from the input into the output, and for each indexed entry adds a base pointer value to a stored location.
- `copy_blocks_then_decode_fixups`: Library code in the same expansion family as the stream decoder: it copies longword blocks from the input, then decodes fixup entries by adding a base pointer value into stored locations.
- `decode_fixups_then_release_block`: Library code that copies longword blocks and decodes fixup entries against an indexed table, and releases a block through a library call once the input is finished.
- `enter_block_copy_loop`: A two-instruction entry in the explode library that calls one unnamed routine and then continues in the longword block copy loop shared with the expansion code.
- `decode_backward_bit_literals`: Library code that shifts bits out of a control byte with carry and copies bytes backwards from the input into the output while a counter remains.
- `decode_backward_length_codes`: Library code that reads bit-coded length codes from the input by shifting a control byte with carry, then copies a run of earlier output bytes.
- `decode_table_length_value`: Library code that reads a bit-coded value from the input, using bit counts taken from a table in the library's data, and then continues into the shared bit-decoding loop.
- `enter_bit_decode_loop_five`: Enters the shared bit-decoding loop with a starting count of five and a table index of three, then decodes bit-coded length and distance values from the input.
- `enter_bit_decode_loop_four`: Enters the shared bit-decoding loop with a starting count of four and a table index of two, then decodes bit-coded length and distance values from the input.
- `enter_bit_decode_loop_three`: Enters the shared bit-decoding loop with a starting count of three and a table index of one, then decodes bit-coded values from the input.
- `run_bit_decode_loop_zero`: Starts the shared bit-decoding loop with a counter of two and a table index of zero, then decodes bit-coded values from the input.
- `decode_bit_coded_distance`: Reads bit flags from the input and looks up a base value and an extra-bit count in the library's tables, then reads a byte from the input as an extra value.
- `read_table_sized_bit_field`: Reads a number of bits given by a library table entry from the input and shifts them into a value, then adds that value to a base count.
- `copy_back_reference_run`: Reads a length code from the input and a distance from a table-based bit field, then copies that many bytes from earlier in the output.
- `free_counted_memory_blocks`: Frees a counted list of memory blocks through the exec library's FreeMem function, working down from a block count stored in the structure, then clears the final link word.

### Blob (1993)(Core Design)[cr DCS].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_function_four_times`: Calls offset -222 of the library at a6 (set to 5120) four times with different address values in d1 (initially zero, then a fixed address, a fixed address, and a fixed address), passing d2=0 and d3=0 each time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_rts`: Short code fragment that copies several registers to or from memory, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_function_then_jump_expansion`: Calls offset -222 of the library at a6 (set to 5120) four times with d1 set to zero, a fixed address, a fixed address, and a fixed address respectively, passing d2=0 and d3=0 each time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_memory_and_store_pointer`: Loads the exec library base from an absolute location into a6, calls AllocMem (offset -198) requesting a fixed address bytes with flags 2, and stores the returned pointer into a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_lea_jsr_tst_beq_movea_roxr_o`: Short code fragment that loads 0 into d0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a6, then calls another routine, then rotates d2 right through the extend flag by 4, then merges 0 into the memory just below a0 (moving a0 down), then copies the memory at a6 (advancing a6) to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_two_memory_buffers`: Calls AllocMem twice via the Exec base: first for 2 bytes, storing the result pointer in a global variable at offset a fixed address, then for an address bytes (a fixed address), storing the result in a global variable at offset a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_explode_library_and_load`: Opens the explode.library by calling through a negative offset in a6, then if the returned pointer is non-zero calls another routine at offset -30 from that pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_memory_and_open_library`: Allocates an address bytes of chip memory via AllocMem and returns if allocation fails; otherwise stores three pointers at offsets 8000, 16000, and 24000 into the allocated block.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_open_library`: Attempts to locate a library by name using exec.FindName; if not found, it waits on a port and retries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_variables`: Stores the value in a0 through a pointer in a1 with post-increment, writes a constant to a global variable, and switches the stack pointer to a new location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_input_and_dispatch_event`: Loops checking a condition at offset 35 of the structure in a2 and a status byte at offset 5 of the structure in a6, calling a function via an indirect pointer from a6 until both conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_stack_and_clear_memory`: Sets the stack pointer to a new address and calls another routine via bsr.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_and_link_memory_blocks`: Allocates a block of 75000 longwords, zeroes it, then walks a descriptor table at absolute address a fixed address to link sub-blocks into the allocated region by storing pointers and advancing through cumulative sizes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_zero_block_and_set_pointer`: Calls an external routine via library offset -552, stores its return value into a global variable, then zeroes a fixed address (74996) longwords at the address held in another global pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_and_link_memory_blocks`: Allocates a block of 75000 longwords, zeroes it, then walks a descriptor table at absolute address a fixed address to link sub-blocks into the allocated region by storing pointers and advancing through cumulative sizes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_fill_and_build_pointer_table`: Calls an Amiga library function via offset -552 from a6, stores the result in a global variable, then zeroes 75000 longwords starting at the pointer held in a global.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_port_send_reply`: Calls two routines via offsets from a6, storing the first result on the stack and switching a6 to the second result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_pointer_table_from_segments`: Loads a starting address from a global variable, stores it back, adds 600 to it, then iterates over a table of count-and-size pairs at a second global location, writing the running pointer into consecutive longwords of a destination table and advancing by each segment's size.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_and_load_resource_file`: Checks a flag at offset 160 of the structure in a2; if zero, opens a resource file via an AmigaOS library call using negative offset -30 from the base in d0/a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_pointer_table_from_segments`: Loads a starting address from a global variable, stores it back, adds 600 to it, then iterates over a table of count-and-size pairs at a second global location, writing the running pointer into consecutive longwords of a destination table and advancing by each segment's size.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_libraries_and_fill_table`: Closes a library via the exec base, optionally forbids tasks and replies to a message, then fills a word table at a global address by iterating over a descriptor table: each entry provides a count and a stride, and the running value is stored into successive words.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_word_table_from_descriptors`: Seeds a 32-bit accumulator with 600, then iterates over a descriptor table at a fixed address: each entry supplies a count byte and a stride word, and the accumulator is stored into successive words of a destination table while being advanced by the stride.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_libraries_and_fill_table`: Closes a library via the exec base, optionally forbids tasks and replies to a message, then fills a word table at a global address by iterating over a descriptor table: each entry provides a count and a stride, and the running value is stored into successive words.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_word_table_from_descriptors`: Seeds a 32-bit accumulator with 600, then iterates over a descriptor table at a fixed address: each entry supplies a count byte and a stride word, and the accumulator is stored into successive words of a destination table while being advanced by the stride.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_library_and_reply_message`: Calls a function at offset -30 from the library base (library ID 1006) and stores the result; if it returns zero, branches to cleanup.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_table_and_read_cia_registers`: Iterates over a descriptor table at a fixed address, using each entry's count byte and stride word to fill successive words in a destination buffer pointed to by a0 with a running accumulator value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_library_and_reply_message_variant`: If the zero flag is clear, removes a task with priority 127 and closes a library handle.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_movea_lea_move_bsr`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then copies an address to a3, then loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_library_and_reply_message_variant`: If the zero flag is clear, removes a task with priority 127 and closes a library handle.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_movea_lea_move_bsr`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then copies an address to a3, then loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_move_beq_movem_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to d2, then branches if the last result was zero, then calls another routine, then copies d2 to a1, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_bsr_clr`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then calls another routine, then copies 1 to a fixed memory address, then clears a fixed memory address, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_move_beq_movem_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to d2, then branches if the last result was zero, then calls another routine, then copies d2 to a1, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_bsr_clr`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then calls another routine, then copies 1 to a fixed memory address, then clears a fixed memory address, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_move_beq_movem_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to d2, then branches if the last result was zero, then calls another routine, then copies d2 to a1, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_bsr_clr`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then calls another routine, then copies 1 to a fixed memory address, then clears a fixed memory address, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_run_main_loop`: Reads the CIAA timer low/high registers into bytes at offsets 2 and 3 of the structure pointed to by a0, sets DMA control to enable channels, then enters a main loop that polls the fire button from CIAA port A, decrements a countdown timer, calls sub-routines for input handling and game logic updates, and periodically forbids tasks via exec while updating display or state variables.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `run_game_loop_with_input`: Reads the fire button from CIAA_PRA in a polling loop, decrements a global countdown timer each iteration, indexes into a lookup table of values (including 200 and several small constants) based on that counter's sign and range, calls multiple subroutines for game logic updates, and when the character 'Y' is detected it disables DMA by writing 15 to DMACON and frees two memory allocations before returning.
- `cleanup_on_exit`: The routine performs library calls to close a library, free memory, and unlock an interface base, then executes several other routines via offsets from a global variable.
- `call_set_function`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `initialize_hardware_and_call_routines`: The routine writes values to custom chip registers, sets a global variable, calls another routine, and then invokes three routines via offsets from a global variable.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_hardware_interrupts`: Writes to hardware registers and certain memory locations, installs a handler pointer, and calls several routines via a table to configure interrupt and DMA control registers.
- `read_table_byte_to_globals`: The routine reads a byte from a table using an index derived from a global variable, stores the resulting byte into a global variable, and then clears two other global variables and stores a byte from a fixed memory location into a fourth global variable.
- `fill_linear_interpolation_table`: The fills a table in a global variable with ten interpolated values between two consecutive short entries.
- `compute_2d_rotation`: The routine reads two short values from a pointer in A3 and two short values from a global table using an index derived from a global variable.
- `decrement_loop_with_recursive_call`: The routine reads a short from a global variable and, if another global variable is non-zero, repeatedly calls another routine while decrementing the first value until it reaches -1.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `call_stub_2`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `call_stub_3`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `copy_table_block`: The routine copies a block of 16-bit words from a source located at an offset from a global variable to a destination global variable, using a loop that decrements a counter until it reaches -1.
- `copy_table_block_2`: The routine copies a fixed-size block of 9000 words from a source table to a destination table, where the source address is computed from a global variable and two global tables.
- `initialize_dma_and_display_state_2`: Copies a word between two globals, then reads another global, increments it by 1, divides by 5, and stores the quotient.
- `initialize_dma_and_display_state`: Checks whether a global word is nonzero and divisible by 5; if so it stores 5 into another global, calls two subroutines, clears a third global to zero, writes 15 to the DMACON register at offset 150 in Chip memory, loads a value from a global into d3 and zeroes it before calling another subroutine.
- `reset_global_flag`: The routine clears a global variable to zero and then executes an empty loop whose condition tests another global variable, performing no further operations.
- `frag_move_bsr_rts`: Short code fragment that copies 230 to a fixed memory address, then calls another routine, then returns.
- `decrement_memory_block`: The routine decrements each byte in a fixed memory block by one, iterating through 160 bytes.
- `load_data_blocks_with_checks`: Sets a global flag to 1, stores a base address, then repeatedly calls another routine and tests its return value.
- `initialize_game_state`: Sets several global variables to constant values, updates a function pointer, enables DMA channels, and enters an infinite loop.
- `reset_global_and_recurse`: Writes zero to a global variable, then writes five to the same global variable and calls another routine.
- `conditionally_set_global_and_recurse`: Checks if a global variable is greater than negative one, then stores a constant into another global variable and calls another routine.
- `reinit_dma_and_enter_loop`: Calls several subroutines, writes 15 to the DMA control register, calls exec.Permit, sets a global variable to 100 and then to 1, calls more subroutines, and checks a return value; if zero it writes 15 to the DMA control register again and returns, otherwise it calls exec.Forbid, zeroes a global variable, masks its low byte with 255, and enters an infinite loop.
- `set_global_and_call`: Stores a constant into a global variable and calls another routine before returning.
- `toggle_global_counter`: Toggles a global flag, decrements a global counter and resets it to ten if it underflows, and sets a global variable to a constant before calling another routine.
- `decrement_table_entries`: Loops seven times, decrementing a short field located four bytes after a pointer that steps through an eight-byte stride starting from a global variable.
- `copy_table_10000_words`: The routine copies 10001 words from one global table to another global table by repeatedly storing each source word to the destination and advancing both pointers.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies 1000 to d0, then calls another routine, then returns.
- `iterate_level_record_list`: Walks a list of level records, calling setup and draw routines for each, advancing the record pointer by sixteen bytes and the destination pointer by four hundred until a zero terminator is found.
- `copy_indexed_block_with_loop`: Computes a source address by adding an offset derived from a global word multiplied by 3000 to a base loaded from a global long.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_sub_clr_rts`: Short code fragment that subtracts d3 from the memory just below a6 (moving a6 down), then clears a fixed memory address, then returns.
- `decrement_counters_and_set_flag`: Decrements four separate counters in memory, writes a new value to a global variable if any counter reaches zero, clears two other memory locations if the last counter reaches zero, and clamps the last counter so it does not become negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_clr_rts`: Short code fragment that copies a fixed memory address to a0, then clears the memory at a0 (advancing a0), then copies a fixed memory address to a0, then clears the memory at a0 (advancing a0), then does the same 4 steps again, then returns.
- `clear_global_word_entries`: Tests a condition via a called code fragment, then stores zero into four consecutive word-sized locations through a global pointer before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wrap_animation_frame`: Updates a counter or a flag based on certain conditions and may load a value from a table or execute other routines.
- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `generate_bitmask_from_lfsr`: The routine uses a global variable as a linear feedback shift register seed, repeatedly doubles it, conditionally sets the least significant bit based on the sign of the xor with the certain value, and accumulates the resulting bits into a mask by setting one bit per iteration for eight iterations.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a3 to d7, then jumps to another point in the code.
- `scramble_word_bits`: Reads a 16-bit value from an offset in a structure, scrambles its bits using XOR and masking, and returns a byte derived from the result.
- `clear_object_pool`: Calls another routine and then zeroes a large contiguous block of memory starting from an offset of a global variable, repeating the clearing process multiple times.
- `copy_input_blocks_to_globals`: The routine copies five consecutive 32-bit words from a pointer in a register into five global variables, and copies five consecutive 32-bit words from a pointer in another register into five other global variables.
- `set_display_window_parameters`: Writes values to custom chip registers to configure display window start and stop positions and bitplane modulation.
- `reset_global_state`: The routine repeatedly calls a function pointer taken from a global variable, decrementing the pointer each iteration until it reaches zero, then clears the global variable and writes zero to two other global variables and a constant to a third global variable.
- `set_entity_fields`: The routine writes several fields into a structure pointed to by a register, using values from registers and the result of another routine.
- `wait_for_dma_ack`: Spins until a specific bit in a hardware register or a mirrored global variable is cleared.
- `clear_global_state`: The routine repeatedly calls af function pointer taken from a global variable, decrementing the pointer each iteration until it reaches zero, then clears the global or a global variable and writes a constant to another global variable.
- `initialize_entity_state`: The routine writes several fields of a structure pointed to by a register, using values returned from another routine and from registers, and masks a word from a table with flags from a register and a global variable.
- `clear_blitter_setup`: The routine calls another routine and stores its two return values into two global variables.
- `clear_global_table`: The routine calls another routine and then repeatedly writes zero to a series of memory locations, advancing a pointer through a global table, until a counter reaches zero.
- `configure_blitter_copy`: Loads a pointer from a global variable, retrieves a value from that pointer, and calls a routine to configure the blitter.
- `recursive_self_call_2`: The routine calls another routine three times in a row and then returns.
- `configure_blitter_for_copy`: The routine sets up a series of hardware registers used by the Amiga blitter to define a copy operation and then stores the values returned by another routine into a global variable.
- `set_global_and_call_3`: The routine stores the constant 5 into a global variable and then calls another routine before returning.
- `frag_move_bsr_tst_bne_bra_rts`: Short code fragment that copies 1005 to d2, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code, then copies a fixed memory address to d2, then calls another routine, then copies a fixed memory address to d6, then calls another routine, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `initialize_memory_table`: The routine writes constant values into a global table and a pointer, then calls another routine twice and clears the routine pointer, stores a return value into a global, and writes a constant to memory via an output pointer.
- `fill_table_with_incrementing_values`: Writes a sequence of incrementing 16-bit values and a zero 16-bit value into a memory block pointed to by a register until a certain value is reached.
- `process_data_loop`: Runs a loop eighteen times, where each iteration performs arithmetic on values from a source table and stores the results into a destination table.
- `decrement_global_and_store`: The routine checks a global variable and another global variable.
- `fill_noise_table`: The routine fills a table with a repeating sequence where each entry contains a value derived from a register and a value derived from a byte buffer, while also checking a global flag to potentially clear an entry.
- `convert_five_bitplane_pointers_to_chunky`: Loads five long pointers from consecutive globals, passes each with a destination offset to a conversion routine, then makes four more calls with leftover registers before returning.
- `store_word_pair_to_table`: Stores a 16-bit value, a high 16-bit value from a 32-bit register, an incremented 16-bit value, and a low 16-bit value from a 32-bit register into a table.
- `populate_jump_table`: The routine fills a table in memory with a sequence of short values derived from the addresses of another routine.
- `swap_global_pointers_and_recurse`: The routine swaps the values of two global variables using a temporary local variable and then calls another routine twice.
- `locate_amiga_signature`: Scans the code segment for a specific two-word magic number sequence.
- `decode_and_shift_buffer`: This routine processes a byte stream from a global pointer, copying or shifting bytes into a global buffer while adjusting a counter.
- `search_for_marker_bytes`: Scans a global table of short values to find a specific two-word sequence acting as a marker.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_play_segment_resources`: Sets the custom chip COP1 jump address and DMACON, clears a global flag byte, installs a new handler at offset 108 of a global structure (saving the old pointer), enables interrupts via INTENA, then waits in three sequential loops for two helper routines to return nonzero and for CIAA_PRA bit 6 to clear.
- `frag_move_andi_cmp_bne_beq_rts`: Short code fragment that copies the memory at an offset from a5 to d7, then masks d7 with an address, then compares d7 with 73728, then branches if the last result was not zero, then copies the memory at an offset from a5 to d7, then masks d7 with an address, then compares d7 with 73728, then branches if the last result was zero, then returns.
- `frag_move_movem_bsr_rte`: Short code fragment that copies the status register to the stack, then saves registers on the stack, then copies 15 to d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to the status register, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_move_btst_bne_rts`: Short code fragment that copies 33792 to the memory at an offset from a5, then tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then copies 1024 to the memory at an offset from a5, then returns.
- `initialize_word_arrays_and_pointers`: Fills 32 consecutive words starting at a fixed address with the constant 38 decimal.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1, then returns.
- `decompress_tile_row_data`: Reads a byte from a global source pointer and, if it is a printable character (after subtracting 32), copies a two-by-two block of rows from a font table at a fixed address into a chip-memory destination using nested loops with stride offsets of 92 in the source and 44 in the destination.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then loads 4 into d6, then calls another routine, then returns.
- `frag_lea_moveq_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then loads 4 into d6, then calls another routine, then returns.
- `adjust_sprite_positions_with_wrapping`: Loops over a count in d7, reading target positions from a word array pointed to by a0 and comparing each against the current position at a1.
- `return_empty_stub`: Returns at once without any work.
- `frag_move_andi_moveq_rts`: Short code fragment that copies d6 to d3, then copies d5 to d2, then masks d3 with 240, then masks d2 with 240, then loads 16 into d4, then returns.
- `frag_move_andi_rts`: Short code fragment that copies d6 to d3, then copies d5 to d2, then masks d3 with 3840, then masks d2 with 3840, then copies 256 to d4, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `initialize_audio_subsystem`: Checks a global flag and returns immediately if zero; otherwise saves registers, loads a sound data pointer from a global, sets byte at offset 1691 of the audio structure to 64, then branches on d0 (0, 1, or 2) to select one of three handler addresses stored at offset 1676.
- `dispatch_audio_channels_by_flag`: Tests four individual bits at offset 1692 in the structure pointed to by a2.
- `initialize_entity_from_template`: Looks up an entity template via a pointer table indexed by d1, copies its fields (sprite data pointer, dimensions, type byte, animation frame count) into the entity record at a6, computes sprite memory addresses and total size, sets a flag at offset 44 if the entity has multiple frames, then dispatches to a handler via a jump table indexed by the event type byte at offset 2 of the record.
- `process_entity_event_record`: Reads a type byte at offset 18 of the record in a6 to index into a table at a2, computes a word offset by subtracting 2 from the byte at offset 1 and adding the table value, stores that offset at offset 46 of the record and copies a word from offset 72 of the indexed table entry to offset 16.
- `init_timer_and_audio_volumes`: Configures CIA-A timer by masking interrupts, clearing control, setting timer reload to 168, enabling continuous auto-reload mode, then re-enables interrupt requests.
- `frag_tst_move_lea_movea_rte`: Short code fragment that tests a fixed memory address, then copies a0 to the stack, then loads the address of a fixed memory address into a0, then copies a location in the code to the memory at a0, then copies 8 to the memory at an offset from a0, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns from the exception.
- `start_ciaa_audio_dma_handler`: Reads a CIA-A interrupt control register, then conditionally copies four pairs of audio channel length and period values from a local table into the custom chip audio registers for channels zero through three based on bits in a flag byte.
- `init_audio_dma_and_volumes`: Disables CIA-B interrupts by writing 127 to its interrupt control register, clears its control register A, sets timer A low byte to 168 and high byte to 0, then re-enables timer A in free-running mode via control register 17 and restores the interrupt control register to 129.
- `install_audio_dma_handler`: Reads the CIA-B interrupt control register, then stores a saved DMACON word from a global variable into the DMA control register and sets bit 13 of the interrupt request register.
- `start_ciab_audio_dma_handler`: Reads a CIA-B interrupt control register, then conditionally copies four pairs of audio channel length and period values from a local table into the custom chip audio registers for channels zero through three based on bits in a flag byte.
- `update_audio_channels_volumes`: Enables DMA via DMACON with bit 15 set, then programs Amiga audio channel 0 length/pointer registers and conditionally channels 1 through 3 based on bitmask flags.
- `frag_bsr_tst_beq_move_moveq_add_jmp`: Short code fragment that calls another routine, then tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then loads 0 into d7, then copies d0 to d7, then adds d7 to d7, then copies a location in the code to d7, then jumps to another point in the code.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then compares d0 with 7, then branches if the last result was zero, then compares d0 with 10, then branches if the last result was zero, then returns, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_frame_by_modulo`: Divides a global variable by 3 and uses the remainder to select a word from a table indexed through the structure in a6, storing it at offset 6 of the structure in a5.
- `frag_moveq_move_and_add_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then adds d0 to d0, then adds the memory at an offset from a6 to d0, then copies an indexed entry from a2 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrease_position_with_floor_clamp`: If a flag at offset 1682 of a2 is clear, subtracts a masked byte from offset 3 of a6 from the 16-bit value at offset 16 of a6, clamps the result to a minimum of 113, and stores it at offset 6 of a5.
- `increase_position_with_ceiling_clamp`: If a flag at offset 1682 of a2 is clear, adds a masked byte from offset 3 of a6 to the 16-bit value at offset 16 of a6, clamps the result to a maximum of 358, and stores it at offset 6 of a5.
- `compare_position_against_boundary`: Reads a byte from offset 1 of a6, subtracts 2, and uses it with a table index from offset 18 of a6 to look up a word in a table at a2.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_with_clamping`: Reads a speed byte at offset 23 of the structure in a6 and adds or subtracts it from the position word at offset 16 depending on a direction flag at offset 22.
- `adjust_position_and_check_boundary`: Subtracts d0 from the word at offset 16 of a6, adjusts offset 46 of a6 when a table entry matches, and clamps offset 16 to the value at offset 24 if it exceeds it.
- `frag_move_rts_3`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `compute_velocity_and_advance_position_3`: Reads a byte from offset 3 of the structure in a6, applies two direction masks held in d5 and d6 to blend into the collision byte at offset 26.
- `compute_velocity_and_advance_position`: Reads a byte from offset 27 of a6, shifts and masks it to index a lookup table in a4, then selects a signed multiplier based on a 2-bit field at offset 30.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_and_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `adjust_score_and_flags`: Subtracts a 16-bit value from another and stores the result in a memory location.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_velocity_and_advance_position`: Applies direction masks from d5 and d6 to the collision byte at offset 28 using the mask at offset 3, then reads a speed byte at offset 29 shifted right by 2 and masked to index a lookup table.
- `decrement_timer_with_wraparound`: Reads a byte from offset 3 of the structure in a6 and if nonzero stores it into offset 32.
- `update_counter_with_direction_mask`: Reads offset 3 of a6, shifts right by 4 bits, and if nonzero adds it to the byte at offset 19 of a6, clamping to a positive maximum.
- `frag_moveq_move_subq_add_clr_st_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then adds d0 to d0, then copies d0 to the memory at an offset from a2, then clears the memory at an offset from a2, then sets the memory at an offset from a2 to all ones, then returns.
- `frag_move_cmp_bls_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a location in the code, then branches if the comparison was lower or same (unsigned), then copies a location in the code to d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `compute_combined_index_and_store`: Reads the byte at offset 3 of a6, shifts it right by 4, multiplies by 9 via shifts and adds, then adds a masked version of the same byte.
- `dispatch_via_jump_table`: Reads a byte from offset 3 of a6, branches if zero, then clears the flag at offset 1682 of a2 and stores the byte at offset 1683.
- `frag_move_and_lsr_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d6, then shifts d0 right by 4, then loads 0 into d7, then copies d0 to d7, then adds d7 to d7, then copies a location in the code to d7, then jumps to another point in the code.
- `update_global_from_pointer`: The routine reads a byte from a memory location three bytes after an uninitialized pointer, tests bit 0 of that byte, and updates a global variable by setting bit 1 according to the test result while preserving the other bits of the global variable.
- `frag_move_and_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then masks the memory at an offset from a6 with d6, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_and_or_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then masks the memory at an offset from a6 with d6, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_and_moveq_sub_add_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then loads 0 into d7, then copies the memory at an offset from a6 to d7, then subtracts d7 from the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies d0 to d7, then adds d7 to the memory at an offset from a6, then returns.
- `decrement_timer_and_store_flag`: Checks a flag at offset 1682 of a2, then masks offset 3 of a6 with d5.
- `frag_move_bra_3`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 3, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_lsl_and_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 left by 4, then masks the memory at an offset from a6 with d5, then merges d0 into the memory at an offset from a6, then returns.
- `update_dma_audio_conditionally`: Tests a bitmask from d5 against a byte at offset 3 of the structure in a6 and exits early if zero or if certain flags are set.
- `frag_tst_bne_moveq_move_and_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_and_bra_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then jumps to another point in the code.
- `frag_moveq_move_and_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then clears the memory at an offset from a5, then returns.
- `frag_moveq_move_and_cmp_bne_tst_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then compares d0 with a location in the code, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_and_addq_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then tests the memory at an offset from a2, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `update_pointer_table`: Reads a byte from offset 31 of the structure in a6, uses it to index into a table to find a value, adds that value to offset 35 of the structure in a6, and if bit 7 of that byte is set, clears the byte and updates a pointer at offset 36 of the structure in a6 by incrementing it and potentially wrapping it based on a limit.
- `frag_movem_move_addq_cmp_bne_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then adds 4 to d0, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `initialize_custom_and_exec_resources`: Calls a helper routine, then stores the Exec base pointer into a global variable.
- `initialize_custom_and_open_library`: Writes 32767 to DMACON, INTENA, and INTREQ at the custom chip base to enable all DMA and interrupts, then loads two words from a table into INTENA and DMACON. It calls exec.Permit via the Exec base, opens a library by calling through its negative-size field, stores a pointer from offset 38 of the library structure into custom register at 128 (COP1LCH), then closes the library via exec.CloseLibrary and returns zero.
- `probe_exec_flags_open_library`: Checks bits 0, 3, and 1 of a byte at offset 297 of the Exec base to decide which supervisor call to make, storing the result in a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_play_segment_resources_wide`: Identical initialization sequence as the other copy but operating on its own segment's global flag byte at a different address.
- `frag_move_andi_cmp_bne_beq_rts_2`: Short code fragment that copies the memory at an offset from a5 to d7, then masks d7 with an address, then compares d7 with 73728, then branches if the last result was not zero, then copies the memory at an offset from a5 to d7, then masks d7 with an address, then compares d7 with 73728, then branches if the last result was zero, then returns.
- `handle_timer_interrupt_exception`: Saves the status register and all data and address registers on the stack, loads 15 into d0 and a byte from a fixed memory address into d1, then calls another routine.
- `frag_move_btst_bne_rts_2`: Short code fragment that copies 33792 to the memory at an offset from a5, then tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then copies 1024 to the memory at an offset from a5, then returns.
- `fill_chip_memory_tables`: Loops 32 times writing the value 38 into consecutive word-sized entries starting at a fixed memory address.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1, then returns.
- `blit_character_from_font_table`: Decrements a delay counter at a fixed address and returns if nonzero.
- `frag_lea_moveq_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then loads 4 into d6, then calls another routine, then returns.
- `frag_lea_moveq_bsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then loads 4 into d6, then calls another routine, then returns.
- `scroll_grid_with_delay_counter`: Increments a byte delay counter at a fixed address and compares it to d6; if they differ or the high nibble of the counter reaches 16, it returns -1.
- `return_empty_stub_2`: Returns at once without any work.
- `frag_move_andi_moveq_rts_2`: Short code fragment that copies d6 to d3, then copies d5 to d2, then masks d3 with 240, then masks d2 with 240, then loads 16 into d4, then returns.
- `frag_move_andi_rts_2`: Short code fragment that copies d6 to d3, then copies d5 to d2, then masks d3 with 3840, then masks d2 with 3840, then copies 256 to d4, then returns.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `initialize_audio_subsystem_2`: Checks a global flag and returns immediately if zero; otherwise saves registers, loads a sound data pointer from a global, sets byte at offset 1691 of the audio structure to 64, then branches on d0 (0, 1, or 2) to select one of three handler addresses stored at offset 1676.
- `dispatch_audio_channels_by_flag_2`: Tests four individual bits at offset 1692 in the structure pointed to by a2.
- `initialize_entity_from_template_2`: Initializes an entity record pointed to by a6 by copying fields (graphic pointer, dimensions, animation data) from a template table indexed by a type byte, then dispatches to a sub-handler via a jump table based on the event type at offset 2 of the record.
- `dispatch_event_and_update_dma_state`: Calls a helper routine, then reads a byte at offset 18 of the structure in a6 as a table index into a word table at a2.
- `configure_timer_and_audio`: Disables all CIA-A interrupts by writing 127 to the interrupt control register, clears the timer control register, sets the timer reload value to 168, re-enables the timer in free-running mode with bit 4 set, then restores interrupt enables for bits 3 and 15.
- `install_ciaa_dma_audio_handler`: Tests a fixed memory address, saves a0 on the stack, writes a DMACON value from a global word to the DMA control register and sets bit 3 of INTREQ for a CIA-A audio interrupt, then stores its own address into a global variable before returning from exception.
- `service_cia_a_audio_interrupt`: Reads CIAA interrupt control register to acknowledge the interrupt, then checks bits 0 through 3 of a global mask byte to selectively copy audio length and pointer pairs from a table into AUD0LCH through AUD3LEN registers at custom base plus 160.
- `install_audio_dma_handler_2`: Disables CIA-B interrupts by writing 127 to its interrupt control register, clears its control register, sets the timer low byte to 168 and high byte to 0, then configures the control register to 17 and re-enables interrupts with value 129.
- `install_ciab_dma_audio_handler`: Tests a fixed memory address, saves a0 on the stack, writes a DMACON value from a global word to the DMA control register and sets bit 13 of INTREQ for a CIA-B audio interrupt, then stores its own address into a global variable before returning from exception.
- `service_ciab_audio_interrupt`: Reads CIAB interrupt control register to acknowledge the interrupt, then checks bits 0 through 3 of a global mask byte to selectively copy audio length and pointer pairs from a table into AUD0LCH through AUD3LEN registers at custom base plus 160.
- `update_audio_channels_playback`: Updates Amiga audio hardware registers for up to four channels by writing sample addresses and lengths, then adjusts playback parameters including volume counters and repeat flags stored in a game state structure accessed through a2.
- `frag_bsr_tst_beq_move_moveq_add_jmp_2`: Short code fragment that calls another routine, then tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then loads 0 into d7, then copies d0 to d7, then adds d7 to d7, then copies a location in the code to d7, then jumps to another point in the code.
- `frag_move_cmpi_beq_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then compares d0 with 7, then branches if the last result was zero, then compares d0 with 10, then branches if the last result was zero, then returns, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_value_by_remainder_modulo_three`: Divides a global variable by 3 and branches on the remainder: when zero it stores a word from offset 16 of the structure in a6 into offset 6 of the structure in a5, otherwise it computes an index from the upper nibble of byte 3 of the structure in a6 combined with the word at offset 46 and reads a word from a table pointed to by a2 plus that index into offset 6 of the structure in a5.
- `frag_moveq_move_and_add_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then adds d0 to d0, then adds the memory at an offset from a6 to d0, then copies an indexed entry from a2 to the memory at an offset from a5, then returns.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrease_value_with_lower_clamp`: If a byte at offset 1682 of the table in a2 is zero, it masks byte 3 of the structure in a6 with d5, subtracts that masked value from the word at offset 16 of the structure in a6, clamps the result to a minimum of 113, and stores the clamped value into offset 6 of the structure in a5; otherwise it returns.
- `increase_value_with_upper_clamp`: If a byte at offset 1682 of the table in a2 is zero, it masks byte 3 of the structure in a6 with d5, adds that masked value to the word at offset 16 of the structure in a6, clamps the result to a maximum of 856, and stores the clamped value into offset 6 of the structure in a5; otherwise it returns.
- `compare_position_against_table_entry`: Reads byte 1 of the structure in a6 minus 2 as an index, checks bit 4 of byte 18 for direction, looks up a word from a table indexed by a2 and the computed offset, stores it at offset 24 of the structure in a6, clears byte 22, then compares it with the word at offset 16: if equal it zeroes offset 24, if less than offset 16 it sets byte 22 to 1.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr_2`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_with_clamping_2`: Reads a direction byte at offset 23 of the structure in a6 and adds or subtracts it from the position word at offset 16 depending on the sign flag at offset 22; when the new position matches a table entry indexed by the value at offset 46, it advances that index by two.
- `adjust_position_and_check_boundary_2`: Subtracts d0 from the word at offset 16 of the structure in a6, checks whether the result matches a table entry indexed by the word at offset 46 and adjusts that index if so, clamps offset 16 to the value at offset 24 when it exceeds it, then stores either a table-derived value or the position into offset 6 of the structure in a5 depending on a masked flag at byte 31.
- `frag_move_rts_5`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `compute_velocity_and_advance_position_4`: Applies a direction mask from d5 and d6 to the byte at offset 26 of the structure in a6 using bitwise AND and OR operations, then computes a velocity by shifting and masking a byte at offset 27 into a lookup table index in a4, selecting a signed multiplier based on a two-bit field at offset 30.
- `compute_velocity_and_advance_position_2`: Reads byte 27 of the structure in a6 as an index into a table via a4, reads byte 30 masked with 3 to select a velocity calculation mode (table lookup, sign-adjusted multiplication by 8, or constant 255), multiplies the result by a masked value from byte 26 shifted right by 7, adds it to the word at offset 16 and stores the sum into offset 6 of the structure in a5, then increments byte 27.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `apply_velocity_to_position_value`: Loads a byte from the table indexed by a4 and d0 into d2, multiplies it by the masked value of byte 26 of the structure in a6 using an unsigned multiply, shifts the product right by 7, adds it to the word at offset 16 of the structure in a6 (negating if byte 27 is negative), and branches onward.
- `adjust_score_and_flags_2`: Subtracts a 16-bit value from another and stores the result in a memory location.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_counter_with_direction_mask_2`: Calls another routine first, then reads the byte at offset 3 of a6 shifted right by four; if nonzero it adds that value to the byte at offset 19 and clamps it to a positive maximum from a global variable.
- `decrement_timer_and_advance_pointer`: Reads the byte at offset 3 of a6 into d0; if nonzero it shifts d0 left by seven and compares against the word at offset 8, subtracting from that word and adding twice the result to the longword at offset 4 when the comparison is greater or equal.
- `adjust_byte_counter_with_bounds`: In one path sets the word at offset 8 of the structure in a6 to 1 and returns; in another it reads the upper nibble of byte 3, adds it to the byte at offset 19 clamping to a maximum from a table constant, or subtracts the lower nibble masked by d5 clamping to zero, then stores the result into byte 9 of the structure in a5.
- `frag_moveq_move_subq_add_clr_st_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then adds d0 to d0, then copies d0 to the memory at an offset from a2, then clears the memory at an offset from a2, then sets the memory at an offset from a2 to all ones, then returns.
- `frag_move_cmp_bls_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a location in the code, then branches if the comparison was lower or same (unsigned), then copies a location in the code to d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `compute_combined_index_store_flag`: Reads byte 3 of the structure in a6, computes an index as nine times the upper nibble plus the lower nibble masked by d5, and if the result is at most 63 stores it at offset 1684 of the table in a2 and sets byte 1685 to all-ones; otherwise it skips the store.
- `dispatch_via_jump_table_index`: Reads byte 3 of the structure in a6, branches if zero, otherwise clears the byte at offset 1682 of the table in a2 and stores that byte at offset 1683; then calls another routine, reads byte 2 of the structure in a6, doubles it as an index into a word-sized jump table near the code, and jumps through the address found in the table indexed by a2.
- `frag_move_and_lsr_moveq_add_jmp_2`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d6, then shifts d0 right by 4, then loads 0 into d7, then copies d0 to d7, then adds d7 to d7, then copies a location in the code to d7, then jumps to another point in the code.
- `update_global_from_pointer_2`: The routine reads a byte from a memory location three bytes after an uninitialized pointer, tests bit 0 of that byte, and updates a global variable by setting bit 1 according to the test result while preserving the other bits of the global variable.
- `frag_move_and_or_rts_3`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then masks the memory at an offset from a6 with d6, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_and_or_rts_4`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then masks the memory at an offset from a6 with d6, then merges d0 into the memory at an offset from a6, then returns.
- `frag_move_and_moveq_sub_add_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with d5, then loads 0 into d7, then copies the memory at an offset from a6 to d7, then subtracts d7 from the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies d0 to d7, then adds d7 to the memory at an offset from a6, then returns.
- `check_flags_and_store_byte`: Tests a global flag at offset 1682 of the structure in a2, reads a byte from offset 3 of the structure in a6 masked with d5, then decrements a counter at offset 34 of a6; if that counter reaches zero it stores a byte from offset 33 of a6 into offset 1684 of the a2 structure and clears the byte at offset 1686.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts_2`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 3, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_lsl_and_or_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 left by 4, then masks the memory at an offset from a6 with d5, then merges d0 into the memory at an offset from a6, then returns.
- `configure_dma_audio_registers`: Reads a byte from offset 3 of the structure in a6 masked with d5, checks divisibility against a global constant using unsigned division, then writes a word from offset 20 of a6 to DMACON, stores a word from offset 8 into a pointer at offset 4 of a6, rewrites DMACON with bit d5 set, and finally copies two words from offsets 10 and 14 of a6 through the pointer at offset 10 of a6.
- `frag_tst_bne_moveq_move_and_bra_3`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_and_bra_4`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then jumps to another point in the code.
- `frag_moveq_move_and_cmp_bne_clr_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then clears the memory at an offset from a5, then returns.
- `frag_moveq_move_and_cmp_bne_tst_beq_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with d5, then compares d0 with a location in the code, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `increment_global_counter_byte`: Tests a global flag at offset 1682 of the structure in a2, reads a byte from offset 3 of a6 masked with d5, checks another flag at offset 1691 of a2, then increments d0 by one and stores the result into the byte at offset 1688 of the a2 structure.
- `update_pointer_table_2`: Reads a byte from offset 31 of the structure in a6, uses it to index into a table to find a value, adds that value to offset 35 of the structure in a6, and if bit 7 of that byte is set, clears the byte and updates a pointer at offset 36 of the structure in a6 by incrementing it and potentially wrapping it based on a limit.
- `frag_movem_move_addq_cmp_bne_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then adds 4 to d0, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `initialize_audio_dma_and_custom_registers`: Calls another routine, loads an Exec base pointer, stores a value from offset 34 into a global variable, then calls Forbid and two library open routines through negative offsets in the Exec base.
- `initialize_custom_interrupts_libraries`: Writes 32767 to DMACON, INTENA, and INTREQ, then loads two words from a table into DMACON and INTENA; calls Permit via the exec library, opens a library by calling its negative-offset function, stores the COP1LCH register from offset 38 of the library structure, closes the library with CloseLibrary, and returns zero.
- `open_graphics_library_conditionally`: Checks bits in the exec library flags at offset 297 to decide whether to call Supervisor for a global pointer; then reads the DENISEID register and if it equals 248 opens a library with version 39, retrying with version 0 on failure, and stores the resulting library handle into a global variable.

### Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked

- `initialize_system_state`: Sets up a structure in a5, calls several routines to initialize hardware and tables, performs a jump to an address from a table, and eventually updates a pointer in a structure before returning.
- `wait_for_specific_bitmask`: Loops until a 32-bit word at offset 4 of the structure in a5, when masked with 65280, does not equal a fixed address, and then loops until that same masked value equals a fixed address.
- `update_audio_interrupt`: Loads a byte from an offset of 16 into d1, calls another routine, writes 32 to the interrupt request register, and returns.
- `toggle_structure_word`: Writes 33792 to offset 150 of the structure in a5, waits for bit 14 of offset 2 to be cleared, and then writes 1024 to offset 150 of the structure in a5.
- `fill_and_setup_table`: Fills a table with the value 38 using a loop, then populates another table with pointers and high-word components derived from a base address incremented by 7744 in each iteration.
- `copy_pointer_to_structure`: Loads the address of a location relative to the program counter into a0 and copies it to the address stored at offset 4 of the structure in a1.
- `decompress_data_stream`: Processes a data stream by reading bytes, performing bitwise operations, and using nested loops to copy blocks of data from one location to another based on the decoded values.
- `setup_buffer_comparison`: Loads two memory addresses into registers a0 and a1, sets d7 to 31 and d6 to 4, calls another routine, and returns.
- `setup_buffer_comparison_alt`: Loads memory addresses 1322 and 90 into registers a0 and a1, sets d7 to 31 and d6 to 4, calls another routine, and returns.
- `compare_and_adjust_buffer`: Iterates through a buffer, comparing words from two tables and adjusting values in a third table by adding or subtracting a constant based on the comparison results.
- `mask_lower_nibble`: Copies the contents of d6 and d5 to d3 and d2, then masks the lower four bits of d3 and d2 and returns.
- `mask_upper_nibble`: Copies the contents of d6 and d5 to d3 and d2, then masks bits four through seven of d3 and d2 and returns.
- `mask_byte_high`: Copies the contents of d6 and d5 to d3 and d2, then masks bits eight through fifteen of d3 and d2 and returns.
- `branch_to_address_2`: Performs a relative branch to a specific address.
- `jump_to_audio_update`: Performs a short branch to another routine.
- `branch_to_address`: Performs a relative branch to another routine.
- `check_byte_zero`: Pushes d0 to the stack, loads a byte from a constant offset, and returns d0 if that byte is not zero; otherwise it restores d0 from the stack and returns.
- `configure_audio_parameters`: Sets a byte at offset 1691 of a structure in a3 to 40, and if d1 is non-zero, clears that byte and performs conditional assignments to offsets 1676 and 1690 of the structure in a3 based on the value in d0.
- `setup_audio_tables`: If d0 is not 1, it loads a pointer from a relative address into a1, stores it at offset 1708 of a structure in a3, and then copies two words from a table into memory using a1 as a pointer.
- `initialize_audio_hardware`: If d0 is 2, it stores a routine address in a structure, populates a table with values from a0, sets a bit in a hardware register, clears several values in a structure, and performs two loops to initialize a table and audio volumes before clearing DMA channels and setting hardware registers.
- `update_audio_channel_parameters`: Stores a byte from d0 and a byte from d1 into offsets 1692 and 1694 of the structure in a2, increments a byte at offset 1682 of that structure, and performs conditional checks to either call another routine or branch to a different location.
- `call_audio_update_and_branch`: Calls update_audio_channels_2 and then branches to another routine.
- `update_audio_channels_2`: Checks bits 0 through 3 of a byte at offset 1692 of the structure in a2 and, if set, loads a hardware register address into a5 and calls another routine with a specific value in a6.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `execute_audio_callbacks`: Checks bits in a byte at offset 1692 of a structure in a2 and calls one of four subroutines using addresses from a table, then jumps to an address in a3.
- `update_object_properties`: Fetches an object pointer from a table using an index in d1, then populates a structure in a6 with data from a table in a3, including an offset calculation and various word and byte values.
- `execute_jump_table_2`: Clears a byte at offset 44 of a structure in a6, copies a longword from offset 4 to offset 10 and offset 36, copies a word from a table into offset 14, and then performs an indirect jump using a value from a table.
- `call_and_branch_alt`: Calls another routine and then performs a relative branch to a different location.
- `call_and_branch_2`: Calls another routine and then performs a relative branch.
- `process_table_and_dma`: Calculates a value using a byte from a structure and a table, stores it in a structure, and if a specific condition is met, updates the DMA control register and writes data to a pointer stored in a structure before calling another routine.
- `initialize_audio_dma_and_interrupts_3`: Configures the CIAA control and interrupt registers, enables the audio DMA controller, and sets the custom chip interrupt enable register.
- `configure_dma_and_interrupt_2`: Writes a value to the DMA control register, sets bit 3 of the interrupt request register, and stores a pointer to a table in a global variable before returning via an exception return.
- `configure_audio_channels_2`: Checks a byte at a specific memory location and, based on its bits, copies four sets of channel and length data from a table to the hardware audio registers, then clears a byte at a specific address and sets a bit in the CIAA interrupt register before returning via an exception.
- `initialize_audio_dma_and_interrupts_4`: Configures the audio DMA control registers and interrupt request registers, enables the audio DMA via the custom chip, and stores the address of another routine into a global variable before branching to a subsequent routine.
- `configure_dma_and_interrupt_bit_13`: Writes a value to the DMA control register, sets bit 13 of the interrupt request register, and stores a pointer to a table in a global variable before returning via an exception return.
- `configure_audio_channels_b`: Checks a byte at a specific memory location and, based on its bits, copies four sets of channel and length data from a table to the hardware audio registers, then clears a byte at a specific address and sets a bit in the CIAB interrupt register before returning via an exception.
- `update_audio_channels_and_volumes`: Enables DMA and configures the four audio channels by loading their respective addresses and lengths from a table.
- `update_volume_table`: Checks two bytes at offsets of a structure in a2, and if certain conditions are met, iterates through a table to update volume values at hardware register offsets based on values stored in a structure in a0.
- `dispatch_via_table`: Calls another routine, then uses a byte from offset 2 of a structure in a6 to index into a table and performs an indirect jump using a2 and the resulting value.
- `copy_word_from_offset`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5 and returns.
- `select_offset_from_table`: Calculates a value by dividing a byte from a PC-relative location by 3, then uses a byte from offset 3 of a structure in a6 and an offset from 46 of a6 to index into a table and store a 16-bit word into offset 6 of a structure in a5.
- `fetch_table_value`: Calculates an index using a byte from a structure in a6, a byte in d5, and a word from a structure in a6, then copies a 16-bit word from a table at a2 using that index to offset 6 of a structure in a5.
- `copy_word_from_offset_alt`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5 and returns.
- `decrement_and_clamp_value`: If a byte at offset 1682 of a structure in a2 is zero, it stores d5 into offset 1687 of that structure, subtracts a masked byte from offset 3 of a structure in a6 from a 16-bit value at offset 16 of a6, and clamps the result to a minimum of 71 before storing it at offset 6 of a structure in a5.
- `increment_and_clamp_value`: If a byte at offset 1682 of a structure in a2 is zero, it stores d5 into offset 1687 of that structure, adds a masked byte from offset 3 of a structure in a6 to a 16-bit value at offset 16 of a6, and clamps the result to a maximum of 856 before storing it at offset 6 of a structure in a5.
- `update_value_from_table`: Calculates a value using a byte from offset 1 of a structure in a6 and a byte from offset 18 of a6, fetches a word from a table using a2, stores it in offset 24 of a structure in a6, and sets offset 22 of a structure in a6 to 1 if a comparison fails.
- `clear_word_at_offset_2`: Clears a 16-bit word at offset 24 of a structure in a6 and returns.
- `update_byte_value`: Checks a byte at offset 3 of a structure in a6; if it is non-zero, it copies that byte to offset 23 of the structure and clears the byte at offset 3.
- `update_structure_values`: Checks a word at offset 24 of a structure in a6; if non-zero, it performs arithmetic on offset 16 of the structure using a byte from offset 23 and updates offset 46 based on a value from a table in a2, potentially clearing offset 24 and updating offset 16.
- `decrement_and_store_word`: Subtracts a word from offset 16 of a structure in a6, performs several comparisons and updates to offset 46 and 24 of a structure in a6, and then either stores a word from a table into offset 6 of a structure in a5 or stores offset 16 of a structure in a6 into offset 6 of a structure in a5.
- `store_word_to_offset_2`: Stores a 16-bit word from d2 into offset 6 of a structure in a5 and returns.
- `update_structure_flags`: Updates a byte at offset 26 of a structure in a6 by performing bitwise operations with a byte at offset 3 of the same structure and values in d5 and d6, then returns.
- `calculate_scaled_offset_3`: Fetches a value from a table using an index derived from a byte at offset 27 of a structure in a6, scales it by a value at offset 26 of the structure and a value in d5, and adds the result to a 16-bit value at offset 16 of the structure.
- `calculate_signed_byte`: Checks a byte at offset 27 of a structure in a6; if it is negative, it sets d2 to the result of subtracting d0 from negative 255, otherwise it branches.
- `move_and_branch`: Copies a byte from d0 to d2 and then performs a relative branch.
- `calculate_scaled_offset`: Fetches a byte from a table using a4 and d0, multiplies it by a value derived from a byte at offset 1a of a structure in a6 and d5, and adds the result to a word from offset 10 of a structure in a6.
- `subtract_and_advance_phase_2`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `call_clamping_routine`: Calls another routine and then performs a relative branch to another location.
- `branch_to_subroutine`: Calls a subroutine and then performs a relative branch.
- `update_clamped_offset`: Performs bitwise operations on bytes at offsets 3, 28, and 29 of a structure in a6 using d5 and d6, then calculates a scaled value using a table and bits from offset 29 and 30.
- `calculate_signed_byte_alt`: Checks a byte at offset 27 of a structure in a6; if it is negative, it sets d2 to the result of subtracting d0 from negative 255, otherwise it branches.
- `move_and_branch_alt`: Copies a byte from d0 to d2 and then performs a relative branch to a different location.
- `calculate_clamped_offset`: Fetches a byte from a table using a4 and d0, multiplies it by a value derived from a byte at offset 1c of a structure in a6 and d5, and adds the result to a byte from offset 13 of a structure in a6.
- `update_clamped_byte_and_phase`: Subtracts d2 from d0, clamps the result to a minimum of zero and a maximum defined by a global variable, stores the result in offset 9 of a structure in a5, and advances a phase byte in a structure in a6 using the high nibble of a byte at offset 28.
- `update_offset_and_pointer`: Reads a byte from offset 3 of the structure in a6 and, if non-zero, stores it at offset 32 of the structure, then calculates a value by shifting that byte left by 7 bits, compares it to a 16-bit word at offset 8, and if the value is smaller, subtracts it from the word at offset 8 and adds the doubled value to a 32-bit longword at offset 4 before returning.
- `set_word_to_one`: Stores the value 1 into a 16-bit word at offset 8 of a structure in a6 and returns.
- `clamp_and_store_byte_3`: Takes a byte from offset 3 of a structure in a6, shifts it, and adds it to offset 13 of a structure in a6, then clamps the result against a constant and stores the byte into offset 9 of a structure in a5.
- `decrement_byte_and_store`: Subtracts a masked byte from offset 3 of a structure in a6 from a byte at offset 19 of a6, clamps the result to zero if negative, and stores the byte in offset 9 of a structure in a5.
- `calculate_scaled_value`: Calculates a 16-bit value by taking a byte from offset 3 of a structure in a6, subtracting 1, doubling it, and storing it at offset 1434 of a structure in a2, then clears offset 1684 and sets offset 1685 of that structure to 255.
- `clamp_and_store_byte_2`: Compares a byte from offset 3 of a structure in a6 against a global variable, selects the smaller of the two, stores it in offset 19 of a structure in a6, and stores it in offset 9 of a structure in a5.
- `store_scaled_byte`: Calculates a value by scaling a byte from offset 3 of a structure in a6 and adding a masked version of that byte, then stores the result into offset 1684 of a structure in a2 if it is less than 63.
- `update_status_byte`: If a byte at offset 3 of a structure in a6 is not zero, it clears a byte at offset 692 of a2 and stores the byte from offset 3 into offset 693 of a2.
- `execute_jump_table_entry`: Fetches a byte from offset 2 of a structure in a6, uses it to index into a table of word offsets, adds the resulting offset to a6, and performs an indirect jump to the calculated address.
- `modify_offset_value`: Performs arithmetic on a 16-bit value at offset 46 of a structure in a6 by subtracting a byte from offset 18 and then adding a bitmasked byte from offset 3.
- `process_byte_and_store`: Tests a byte at offset 692 of a structure in a2; if non-zero, it performs a conditional branch, otherwise it masks a byte from offset 3 of a6 with d5, decrements a byte at offset 22 of a6, and stores a byte from offset 21 of a6 into a structure in a2.
- `store_byte_and_branch_2`: Stores a byte from register d0 into a global variable at offset 34 of the structure in a6 and branches to another routine.
- `shift_and_store_value`: Loads a 16-bit word from a table using the program counter, shifts it right by 3 bits, and stores the result in a byte at offset 33 of a structure in a6.
- `mask_and_shift_byte`: Takes a byte from offset 3 of a structure in a6, shifts it left by 4 bits, and performs an OR operation with a bitmasked byte at offset 30 of the same structure.
- `update_dma_configuration`: Checks several conditions involving a byte in a6, a byte at offset 1682 of a2, and a division result; if conditions are met, it updates the DMA controller, copies data from a structure in a6 to a pointer in a5, calls another routine, sets a bit in d5, updates the DMA controller again, calls another routine, and finally updates the pointer in a5 with data from a6.
- `mask_and_branch`: Tests a byte at offset 692 of a structure in a2; if non-zero, it branches, otherwise it masks a byte from offset 3 of a6 with d5 and branches.
- `check_byte_condition`: Tests a byte at offset 1682 of a2 and, if non-zero, performs a bitwise AND between a byte at offset 3 of a6 and d5 before branching to another routine.
- `clear_bytes_on_match`: If a byte at offset 3 of a structure in a6, when bitmasked with d5, matches a constant, it clears a byte at offset 19 of a6 and a byte at offset 9 of a5.
- `check_and_branch`: Masks a byte from offset 3 of a6 with d5, compares it to a byte from a table, and if they match and a byte at offset 1 of a6 is non-zero, it branches.
- `increment_register_on_condition`: If a byte at offset 692 of a2 is zero and a byte at offset 699 of a2 is zero, it increments a bitmasked byte from offset 3 of a6 and stores it in offset 698 of a2.
- `update_pointer_and_decrement`: Uses a byte from offset 31 of a6 to index into a table, adds the result to offset 53 of a6, and if a bit is set, updates a pointer at offset 36 of a6 and decrements the value at that pointer.
- `wait_for_vposr_change`: Polls the vertical position register until the value increases by 4.
- `initialize_hardware_registers_2`: Calls another routine, loads a pointer from a structure in a6, calls three library routines, calls another routine, and then performs multiple bitwise OR operations to update hardware registers and sets several custom register values including DMA and interrupt control.
- `disable_interrupts_and_dma`: Disables interrupts and DMA, loads values from a table into custom registers, calls a routine via a pointer, and then closes a library.
- `initialize_graphics_library_2`: Checks system flags to potentially call a supervisor routine, then attempts to open a specific version of the graphics library and stores the result in a global variable.

### Blob (1993)(Core Design)[cr DCS].adf:INTRO#unpacked

- `initialize_system_state`: Sets up a structure in a5, calls several routines to initialize hardware and tables, performs a jump to an address from a table, and eventually updates a pointer in a structure before returning.
- `wait_for_specific_bitmask`: Loops until a 32-bit word at offset 4 of the structure in a5, when masked with 65280, does not equal a fixed address, and then loops until that same masked value equals a fixed address.
- `update_audio_interrupt`: Loads a byte from an offset of 16 into d1, calls another routine, writes 32 to the interrupt request register, and returns.
- `toggle_structure_word`: Writes 33792 to offset 150 of the structure in a5, waits for bit 14 of offset 2 to be cleared, and then writes 1024 to offset 150 of the structure in a5.
- `fill_and_setup_table`: Fills a table with the value 38 using a loop, then populates another table with pointers and high-word components derived from a base address incremented by 7744 in each iteration.
- `copy_pointer_to_structure`: Loads the address of a location relative to the program counter into a0 and copies it to the address stored at offset 4 of the structure in a1.
- `decompress_data_stream`: Processes a data stream by reading bytes, performing bitwise operations, and using nested loops to copy blocks of data from one location to another based on the decoded values.
- `setup_buffer_comparison`: Loads two memory addresses into registers a0 and a1, sets d7 to 31 and d6 to 4, calls another routine, and returns.
- `setup_buffer_comparison_alt`: Loads memory addresses 1322 and 90 into registers a0 and a1, sets d7 to 31 and d6 to 4, calls another routine, and returns.
- `compare_and_adjust_buffer`: Iterates through a buffer, comparing words from two tables and adjusting values in a third table by adding or subtracting a constant based on the comparison results.
- `mask_lower_nibble`: Copies the contents of d6 and d5 to d3 and d2, then masks the lower four bits of d3 and d2 and returns.
- `mask_upper_nibble`: Copies the contents of d6 and d5 to d3 and d2, then masks bits four through seven of d3 and d2 and returns.
- `mask_byte_high`: Copies the contents of d6 and d5 to d3 and d2, then masks bits eight through fifteen of d3 and d2 and returns.
- `branch_to_address_2`: Performs a relative branch to a specific address.
- `jump_to_audio_update`: Performs a short branch to another routine.
- `branch_to_address`: Performs a relative branch to another routine.
- `check_byte_zero`: Pushes d0 to the stack, loads a byte from a constant offset, and returns d0 if that byte is not zero; otherwise it restores d0 from the stack and returns.
- `configure_audio_parameters`: Sets a byte at offset 1691 of a structure in a3 to 40, and if d1 is non-zero, clears that byte and performs conditional assignments to offsets 1676 and 1690 of the structure in a3 based on the value in d0.
- `setup_audio_tables`: If d0 is not 1, it loads a pointer from a relative address into a1, stores it at offset 1708 of a structure in a3, and then copies two words from a table into memory using a1 as a pointer.
- `initialize_audio_hardware`: If d0 is 2, it stores a routine address in a structure, populates a table with values from a0, sets a bit in a hardware register, clears several values in a structure, and performs two loops to initialize a table and audio volumes before clearing DMA channels and setting hardware registers.
- `update_audio_channel_parameters`: Stores a byte from d0 and a byte from d1 into offsets 1692 and 1694 of the structure in a2, increments a byte at offset 1682 of that structure, and performs conditional checks to either call another routine or branch to a different location.
- `call_audio_update_and_branch`: Calls update_audio_channels_2 and then branches to another routine.
- `update_audio_channels_2`: Checks bits 0 through 3 of a byte at offset 1692 of the structure in a2 and, if set, loads a hardware register address into a5 and calls another routine with a specific value in a6.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `execute_audio_callbacks`: Checks bits in a byte at offset 1692 of a structure in a2 and calls one of four subroutines using addresses from a table, then jumps to an address in a3.
- `update_object_properties`: Fetches an object pointer from a table using an index in d1, then populates a structure in a6 with data from a table in a3, including an offset calculation and various word and byte values.
- `execute_jump_table_2`: Clears a byte at offset 44 of a structure in a6, copies a longword from offset 4 to offset 10 and offset 36, copies a word from a table into offset 14, and then performs an indirect jump using a value from a table.
- `call_and_branch_alt`: Calls another routine and then performs a relative branch to a different location.
- `call_and_branch_2`: Calls another routine and then performs a relative branch.
- `process_table_and_dma`: Calculates a value using a byte from a structure and a table, stores it in a structure, and if a specific condition is met, updates the DMA control register and writes data to a pointer stored in a structure before calling another routine.
- `initialize_audio_dma_and_interrupts_3`: Configures the CIAA control and interrupt registers, enables the audio DMA controller, and sets the custom chip interrupt enable register.
- `configure_dma_and_interrupt_2`: Writes a value to the DMA control register, sets bit 3 of the interrupt request register, and stores a pointer to a table in a global variable before returning via an exception return.
- `configure_audio_channels_2`: Checks a byte at a specific memory location and, based on its bits, copies four sets of channel and length data from a table to the hardware audio registers, then clears a byte at a specific address and sets a bit in the CIAA interrupt register before returning via an exception.
- `initialize_audio_dma_and_interrupts_4`: Configures the audio DMA control registers and interrupt request registers, enables the audio DMA via the custom chip, and stores the address of another routine into a global variable before branching to a subsequent routine.
- `configure_dma_and_interrupt_bit_13`: Writes a value to the DMA control register, sets bit 13 of the interrupt request register, and stores a pointer to a table in a global variable before returning via an exception return.
- `configure_audio_channels_b`: Checks a byte at a specific memory location and, based on its bits, copies four sets of channel and length data from a table to the hardware audio registers, then clears a byte at a specific address and sets a bit in the CIAB interrupt register before returning via an exception.
- `update_audio_channels_and_volumes`: Enables DMA and configures the four audio channels by loading their respective addresses and lengths from a table.
- `update_volume_table`: Checks two bytes at offsets of a structure in a2, and if certain conditions are met, iterates through a table to update volume values at hardware register offsets based on values stored in a structure in a0.
- `dispatch_via_table`: Calls another routine, then uses a byte from offset 2 of a structure in a6 to index into a table and performs an indirect jump using a2 and the resulting value.
- `copy_word_from_offset`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5 and returns.
- `select_offset_from_table`: Calculates a value by dividing a byte from a PC-relative location by 3, then uses a byte from offset 3 of a structure in a6 and an offset from 46 of a6 to index into a table and store a 16-bit word into offset 6 of a structure in a5.
- `fetch_table_value`: Calculates an index using a byte from a structure in a6, a byte in d5, and a word from a structure in a6, then copies a 16-bit word from a table at a2 using that index to offset 6 of a structure in a5.
- `copy_word_from_offset_alt`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5 and returns.
- `decrement_and_clamp_value`: If a byte at offset 1682 of a structure in a2 is zero, it stores d5 into offset 1687 of that structure, subtracts a masked byte from offset 3 of a structure in a6 from a 16-bit value at offset 16 of a6, and clamps the result to a minimum of 71 before storing it at offset 6 of a structure in a5.
- `increment_and_clamp_value`: If a byte at offset 1682 of a structure in a2 is zero, it stores d5 into offset 1687 of that structure, adds a masked byte from offset 3 of a structure in a6 to a 16-bit value at offset 16 of a6, and clamps the result to a maximum of 856 before storing it at offset 6 of a structure in a5.
- `update_value_from_table`: Calculates a value using a byte from offset 1 of a structure in a6 and a byte from offset 18 of a6, fetches a word from a table using a2, stores it in offset 24 of a structure in a6, and sets offset 22 of a structure in a6 to 1 if a comparison fails.
- `clear_word_at_offset_2`: Clears a 16-bit word at offset 24 of a structure in a6 and returns.
- `update_byte_value`: Checks a byte at offset 3 of a structure in a6; if it is non-zero, it copies that byte to offset 23 of the structure and clears the byte at offset 3.
- `update_structure_values`: Checks a word at offset 24 of a structure in a6; if non-zero, it performs arithmetic on offset 16 of the structure using a byte from offset 23 and updates offset 46 based on a value from a table in a2, potentially clearing offset 24 and updating offset 16.
- `decrement_and_store_word`: Subtracts a word from offset 16 of a structure in a6, performs several comparisons and updates to offset 46 and 24 of a structure in a6, and then either stores a word from a table into offset 6 of a structure in a5 or stores offset 16 of a structure in a6 into offset 6 of a structure in a5.
- `store_word_to_offset_2`: Stores a 16-bit word from d2 into offset 6 of a structure in a5 and returns.
- `update_structure_flags`: Updates a byte at offset 26 of a structure in a6 by performing bitwise operations with a byte at offset 3 of the same structure and values in d5 and d6, then returns.
- `calculate_scaled_offset_3`: Fetches a value from a table using an index derived from a byte at offset 27 of a structure in a6, scales it by a value at offset 26 of the structure and a value in d5, and adds the result to a 16-bit value at offset 16 of the structure.
- `calculate_signed_byte`: Checks a byte at offset 27 of a structure in a6; if it is negative, it sets d2 to the result of subtracting d0 from negative 255, otherwise it branches.
- `move_and_branch`: Copies a byte from d0 to d2 and then performs a relative branch.
- `calculate_scaled_offset`: Fetches a byte from a table using a4 and d0, multiplies it by a value derived from a byte at offset 1a of a structure in a6 and d5, and adds the result to a word from offset 10 of a structure in a6.
- `subtract_and_advance_phase_2`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `call_clamping_routine`: Calls another routine and then performs a relative branch to another location.
- `branch_to_subroutine`: Calls a subroutine and then performs a relative branch.
- `update_clamped_offset`: Performs bitwise operations on bytes at offsets 3, 28, and 29 of a structure in a6 using d5 and d6, then calculates a scaled value using a table and bits from offset 29 and 30.
- `calculate_signed_byte_alt`: Checks a byte at offset 27 of a structure in a6; if it is negative, it sets d2 to the result of subtracting d0 from negative 255, otherwise it branches.
- `move_and_branch_alt`: Copies a byte from d0 to d2 and then performs a relative branch to a different location.
- `calculate_clamped_offset`: Fetches a byte from a table using a4 and d0, multiplies it by a value derived from a byte at offset 1c of a structure in a6 and d5, and adds the result to a byte from offset 13 of a structure in a6.
- `update_clamped_byte_and_phase`: Subtracts d2 from d0, clamps the result to a minimum of zero and a maximum defined by a global variable, stores the result in offset 9 of a structure in a5, and advances a phase byte in a structure in a6 using the high nibble of a byte at offset 28.
- `update_offset_and_pointer`: Reads a byte from offset 3 of the structure in a6 and, if non-zero, stores it at offset 32 of the structure, then calculates a value by shifting that byte left by 7 bits, compares it to a 16-bit word at offset 8, and if the value is smaller, subtracts it from the word at offset 8 and adds the doubled value to a 32-bit longword at offset 4 before returning.
- `set_word_to_one`: Stores the value 1 into a 16-bit word at offset 8 of a structure in a6 and returns.
- `clamp_and_store_byte_3`: Takes a byte from offset 3 of a structure in a6, shifts it, and adds it to offset 13 of a structure in a6, then clamps the result against a constant and stores the byte into offset 9 of a structure in a5.
- `decrement_byte_and_store`: Subtracts a masked byte from offset 3 of a structure in a6 from a byte at offset 19 of a6, clamps the result to zero if negative, and stores the byte in offset 9 of a structure in a5.
- `calculate_scaled_value`: Calculates a 16-bit value by taking a byte from offset 3 of a structure in a6, subtracting 1, doubling it, and storing it at offset 1434 of a structure in a2, then clears offset 1684 and sets offset 1685 of that structure to 255.
- `clamp_and_store_byte_2`: Compares a byte from offset 3 of a structure in a6 against a global variable, selects the smaller of the two, stores it in offset 19 of a structure in a6, and stores it in offset 9 of a structure in a5.
- `store_scaled_byte`: Calculates a value by scaling a byte from offset 3 of a structure in a6 and adding a masked version of that byte, then stores the result into offset 1684 of a structure in a2 if it is less than 63.
- `update_status_byte`: If a byte at offset 3 of a structure in a6 is not zero, it clears a byte at offset 692 of a2 and stores the byte from offset 3 into offset 693 of a2.
- `execute_jump_table_entry`: Fetches a byte from offset 2 of a structure in a6, uses it to index into a table of word offsets, adds the resulting offset to a6, and performs an indirect jump to the calculated address.
- `modify_offset_value`: Performs arithmetic on a 16-bit value at offset 46 of a structure in a6 by subtracting a byte from offset 18 and then adding a bitmasked byte from offset 3.
- `process_byte_and_store`: Tests a byte at offset 692 of a structure in a2; if non-zero, it performs a conditional branch, otherwise it masks a byte from offset 3 of a6 with d5, decrements a byte at offset 22 of a6, and stores a byte from offset 21 of a6 into a structure in a2.
- `store_byte_and_branch_2`: Stores a byte from register d0 into a global variable at offset 34 of the structure in a6 and branches to another routine.
- `shift_and_store_value`: Loads a 16-bit word from a table using the program counter, shifts it right by 3 bits, and stores the result in a byte at offset 33 of a structure in a6.
- `mask_and_shift_byte`: Takes a byte from offset 3 of a structure in a6, shifts it left by 4 bits, and performs an OR operation with a bitmasked byte at offset 30 of the same structure.
- `update_dma_configuration`: Checks several conditions involving a byte in a6, a byte at offset 1682 of a2, and a division result; if conditions are met, it updates the DMA controller, copies data from a structure in a6 to a pointer in a5, calls another routine, sets a bit in d5, updates the DMA controller again, calls another routine, and finally updates the pointer in a5 with data from a6.
- `mask_and_branch`: Tests a byte at offset 692 of a structure in a2; if non-zero, it branches, otherwise it masks a byte from offset 3 of a6 with d5 and branches.
- `check_byte_condition`: Tests a byte at offset 1682 of a2 and, if non-zero, performs a bitwise AND between a byte at offset 3 of a6 and d5 before branching to another routine.
- `clear_bytes_on_match`: If a byte at offset 3 of a structure in a6, when bitmasked with d5, matches a constant, it clears a byte at offset 19 of a6 and a byte at offset 9 of a5.
- `check_and_branch`: Masks a byte from offset 3 of a6 with d5, compares it to a byte from a table, and if they match and a byte at offset 1 of a6 is non-zero, it branches.
- `increment_register_on_condition`: If a byte at offset 692 of a2 is zero and a byte at offset 699 of a2 is zero, it increments a bitmasked byte from offset 3 of a6 and stores it in offset 698 of a2.
- `update_pointer_and_decrement`: Uses a byte from offset 31 of a6 to index into a table, adds the result to offset 53 of a6, and if a bit is set, updates a pointer at offset 36 of a6 and decrements the value at that pointer.
- `wait_for_vposr_change`: Polls the vertical position register until the value increases by 4.
- `initialize_hardware_registers_2`: Calls another routine, loads a pointer from a structure in a6, calls three library routines, calls another routine, and then performs multiple bitwise OR operations to update hardware registers and sets several custom register values including DMA and interrupt control.
- `disable_interrupts_and_dma`: Disables interrupts and DMA, loads values from a table into custom registers, calls a routine via a pointer, and then closes a library.
- `initialize_graphics_library_2`: Checks system flags to potentially call a supervisor routine, then attempts to open a specific version of the graphics library and stores the result in a global variable.

### unit:u0#packproof-None#unpacked

- `allocate_memory_initialize_game`: Allocates two memory blocks, clears the first block of 75000 longwords to zero, populates a pointer table from a descriptor list, reads four hardware registers into a global buffer, enables DMA channels by writing to the custom register, sets several game state variables to initial values, and enters the main loop that polls for input events.
- `initialize_game_and_load_resources`: Clears multiple global word variables, sets pointer globals to fixed data addresses, loads game resources via helper routines, configures the DMA control register for display operation, initializes tile and palette tables, sets scroll parameters including a vertical offset of negative 80 and horizontal speed of 10, then enters a main loop that increments counters and calls sub-routines for game state updates.
- `frag_move_btst_bne_ori_bra`: Short code fragment that copies 1 to a fixed memory address, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then merges 1 into a fixed memory address, then jumps to another point in the code.
- `reset_game_state_and_check`: Clears multiple global word variables to zero, sets two pointer globals to fixed data addresses, loads them into address registers a0 and a1, then calls several subroutines in sequence.
- `initialize_level_and_lives`: Initializes game state by forbidding tasks, setting up display parameters via custom registers, and clearing global counters.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `run_main_game_loop`: Initializes game state variables and tables based on a level index, then enters a main loop that decrements multiple animation and event timers, updates a score variable, reads joystick fire button input from CIAA_PRA to handle player actions or skip delays, and processes keyboard commands via a character code lookup switch.
- `cleanup_on_exit_2`: The routine performs library calls to close a library, free memory, and unlock an interface base, then executes several other routines via offsets from a global variable.
- `call_set_function_2`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `initialize_hardware_and_call_routines_2`: The routine writes values to custom chip registers, sets a global variable, calls another routine, and then invokes three routines via offsets from a global variable.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_hardware_interrupts_2`: Writes to hardware registers and certain memory locations, installs a handler pointer, and calls several routines via a table to configure interrupt and DMA control registers.
- `read_table_bytes_to_globals`: Uses a global index variable doubled as an offset into a table at a fixed address, reads two consecutive bytes from that table, sign-extends each to a word, and stores them into two separate global variables while clearing two other global words to zero.
- `fill_linear_interpolation_table_2`: The fills a table in a global variable with ten interpolated values between two consecutive short entries.
- `compute_2d_rotation_2`: The routine reads two short values from a pointer in A3 and two short values from a global table using an index derived from a global variable.
- `decrement_loop_with_recursive_call_2`: The routine reads a short from a global variable and, if another global variable is non-zero, repeatedly calls another routine while decrementing the first value until it reaches -1.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_jsr_rts_3`: Short code fragment that calls another routine, then returns.
- `copy_table_block_3`: The routine copies a block of 16-bit words from a source located at an offset from a global variable to a destination global variable, using a loop that decrements a counter until it reaches -1.
- `copy_table_block_2_2`: The routine copies a fixed-size block of 9000 words from a source table to a destination table, where the source address is computed from a global variable and two global tables.
- `process_level_counter_with_divisors`: Saves a global value, divides another global plus one by 5; if the remainder is zero it sets a global to 20, calls subroutines to copy data and configure DMACON to 15, then sets the global to 50 and copies more data; otherwise if the global is nonzero and divisible by 5 it sets the global to 5, performs similar setup, and sets a flag to 1; finally restores two globals from the saved value.
- `reset_global_flag_3`: The routine clears a global variable to zero and then executes an empty loop whose condition tests another global variable, performing no further operations.
- `frag_move_bsr_rts_2`: Short code fragment that copies 230 to a fixed memory address, then calls another routine, then returns.
- `decrement_memory_block_2`: The routine decrements each byte in a fixed memory block by one, iterating through 160 bytes.
- `load_level_data_blocks`: Sets a global flag to 1, stores a pointer to a string table, then sequentially loads multiple data blocks from a packed resource buffer by computing source addresses as offsets from a base pointer and calling a block-copy routine for each one.
- `initialize_game_state_2`: Sets several global variables to constant values, updates a function pointer, enables DMA channels, and enters an infinite loop.
- `reset_global_and_recurse_2`: Writes zero to a global variable, then writes five to the same global variable and calls another routine.
- `conditionally_set_global_and_recurse_2`: Checks if a global variable is greater than negative one, then stores a constant into another global variable and calls another routine.
- `set_global_and_call_routine`: Stores a constant into a global variable and then calls another routine.
- `initialize_game_and_enter_loop`: Initializes game state by copying a global value, resetting multiple flags and counters, enabling DMA channels, calling exec.Permit, setting up display parameters, loading tile and block data pointers from fixed memory addresses, and allocating or verifying chip memory; on success it calls exec.Forbid, stores a pointer to allocated memory into a global variable, sets a ready flag, then enters an infinite loop.
- `set_global_and_call_4`: Stores a constant into a global variable and calls another routine before returning.
- `toggle_global_counter_2`: Toggles a global flag, decrements a global counter and resets it to ten if it underflows, and sets a global variable to a constant before calling another routine.
- `decrement_table_entries_2`: Loops seven times, decrementing a short field located four bytes after a pointer that steps through an eight-byte stride starting from a global variable.
- `copy_table_10000_words_2`: The routine copies 10001 words from one global table to another global table by repeatedly storing each source word to the destination and advancing both pointers.
- `frag_movea_move_bsr_rts_2`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies 1000 to d0, then calls another routine, then returns.
- `load_and_process_data_blocks`: Stores a mask of three bytes into a global variable, copies a pointer from one global to another, then loads a block descriptor pointer and calls a routine with the size field at offset 8.
- `copy_block_from_indexed_source`: Computes a source address by adding an offset derived from a global index multiplied by 3000 to a base pointer, then copies 610 longwords in a loop from that source to a destination buffer; decrements the global index and resets it to 2 when it goes below zero.
- `reset_game_state`: The routine writes a fixed set of constants and zero values into a collection of global variables, including pointers to a global variable and a few control flags.
- `fill_lookup_tables`: The routine fills a global variable with repeated division results.
- `initialize_collision_table`: The routine writes a set of short values into a table at a fixed offset, then searches the table for a sentinel value and overwrites the entry and its following fields with values taken from global variables and constants, finally storing a constant into another global variable.
- `update_blob_tile_table`: The routine updates a global counter and writes three 16-bit values from three globals into a table entry indexed by that counter.
- `fill_palette_entries`: The routine loops 40 times and writes three values into each of 40 consecutive entries in a table pointed to by a pointer argument.
- `wrap_positional_coordinates`: The routine updates three short values pointed to by a pointer, applying a delta and wrapping coordinates within a certain range, repeating until a certain status is returned.
- `set_tile_bitmask`: The routine computes an index from two input values and a table base pointer, then builds a bitmask from the low nibble of one input and ORs it into a 16-bit word at the computed offset in one or two tables depending on a flag derived from another input.
- `swap_two_tables`: The routine swaps the contents of two global tables element by element, iterating 4000 times.
- `copy_memory_block`: The routine copies a block of memory from a source address derived from a global variable plus an offset to a destination global variable using a counter that starts at 5000.
- `initialize_and_run_level_loop`: Initializes game state variables including display dimensions, sprite counters, and tile parameters, then enters a main loop that decrements a counter from 128, updates positional offsets with wrapping, and calls various subsystem routines each iteration.
- `initialize_game_level_state`: Calls exec.Forbid, initializes global state variables and pointers from fixed data tables, then enters a loop that updates position counters, polls input flags, and checks for specific exit conditions before calling exec.Permit.
- `update_displayed_name`: This routine polls input flags in a global variable to update counters and, when in a name-edit mode, writes characters from a table into a buffer while inserting separators.
- `set_memory_bytes`: The routine writes four constant byte values to consecutive locations of a global variable.
- `other_routine`: The routine sets a global variable to 5 and calls another routine.
- `format_score_digits_and_clear_grid_cells`: Divides the word at a global by ten, writes the two quotient and remainder digits as ASCII into a buffer, fills six grid bytes with spaces, marks the current cell with a dot and dash, then loops calling a routine until it returns zero.
- `reset_game_state_2`: Writes constant values to several global variables and writes a constant byte into a table indexed by a scaled value before calling another routine until it returns zero.
- `setup_parameters_call_draw_routine`: Computes two pointers by adding fixed offsets to global base addresses, loads constants into d0 through d4 and d7 (values 9, 80, 96, 50, and a color mask), stores 5 into a global byte, then calls another routine with these parameters.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `poll_input_and_update_state`: Calls several sub-routines to refresh state, then reads a byte from one global variable and compares it against a second global variable.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `validate_checksum_and_clear_table`: Loads a pointer to a data table at offset 76 from a global base, then loops decrementing a counter in a global variable while summing bytes and subtracting one per iteration.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `populate_entry_table_with_values`: Compares a global counter against seven; if not greater, it computes a destination pointer from the counter and a source byte from a table indexed by the counter minus 16, stores that byte followed by the value 47 at consecutive addresses, increments the counter, then calls two other routines and sets a global flag to one before branching onward.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `read_vhpo_counter_display_digits`: Reads the VHPOSR register masked to 5 bits, shifts left by 2 to index into a table and stores that address globally; then reads three consecutive bytes from the indexed location, calls a digit-writing subroutine for each at offsets spaced 18 bytes apart in a display buffer, and writes a slash character at offset 12 of the final position.
- `frag_lea_movea_adda_moveq_bsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies 45588 to a5, then copies a fixed memory address to a3, then adds 3658 to a3, then loads 4 into d0, then calls another routine, then adds 18 to a4, then adds 640 to a3, then loops back while counting down d0, then returns.
- `copy_font_glyphs_in_loop`: Sets up a source pointer and a destination pointer from computed offsets into two global tables, then loops one iteration calling another routine that copies 14 glyph bitmaps.
- `write_two_digit_ascii`: The routine writes two ASCII digits derived from a word in a register into memory pointed to by a pointer, storing the tens digit at the first address and the units digit at the next byte.
- `wait_for_nonzero_result`: Repeatedly calls another routine until it returns a non-zero short value.
- `call_other_routine`: The routine invokes another routine and then returns.
- `call_other_routine_2`: The routine calls another routine and then returns without any other operations.
- `decrement_timer_and_loop_until_zero`: Tests the word at a0a8, calls a routine if negative, decrements the word at a072 and branches back to itself while the counter at a0a8 stays nonzero.
- `reset_state_and_display_counters`: Clears several global word variables to zero or initial constants, then conditionally clamps negative counters at offsets in a global structure to zero and calls another routine to write their values into display fields of a data table pointed to by a4.
- `set_global_then_call`: The routine stores a constant into a global variable and then calls another routine.
- `process_input_and_update_scoreboard`: Processes keyboard input by mapping key codes (A, D, and alphanumeric characters) into a text buffer at a global pointer, inserting '/' separators every 12 characters.
- `check_global_and_recurse`: The routine checks a global variable and, if it is non-zero, calls another routine before returning.
- `poll_until_zero`: The routine repeatedly calls another routine and checks its short return value, continuing until that value is zero.
- `decode_font_glyphs`: Copies 14 glyph bitmaps from a font table into a destination buffer.
- `check_timer_draw_red_overlay`: Compares a global timer word against 300 and otherwise returns; if less, computes two chip memory pointers from a base address with offsets 1280 and 14560, sets drawing parameters (width 12, height 58, x 64, y 135, color red, size 106), stores 5 into a global byte flag, and calls a drawing routine.
- `update_three_timers`: The routine updates three independent countdown timers.
- `recursive_self_call`: The routine performs a recursive call to itself.
- `copy_block_data`: The routine copies a block of bytes from a source area to a destination area, using a pointer offset derived from an input byte value and a base pointer.
- `set_vhposr_table_entries`: The routine fills a table of word entries with constants and values derived from a global variable, repeatedly calling another routine and updating three short fields in a structure pointed to by the stack using the low and high nibbles of the global variable.
- `format_two_digit_score`: The routine writes a two-digit decimal representation of a global variable into two global character locations, then calls another routine twice with different global control values set between the calls.
- `initialize_level_and_clear_state`: Calls exec.Forbid, sets a global variable to 4 and calls another routine, then writes 64 to the BltDDat hardware register at custom offset 0.
- `configure_cia_keyboard`: The routine modifies a global variable using bitwise rotations and a bitwise NOT, then clears a global variable and writes a value to a hardware register.
- `invert_global_variable`: Reads a global variable, rotates its bits left by seven and right by one, and writes the bitwise NOT of the result back to that global variable.
- `reset_state_flags`: The routine checks two global variables and, if certain conditions are met, clears a set of global flags and returns.
- `reset_dma_control`: The routine writes to the DMA control register to enable DMA channels and clears several global variables while updating others from a table.
- `decrement_counters_and_set_flag_2`: Decrements four separate counters in memory, writes a new value to a global variable if any counter reaches zero, clears two other memory locations if the last counter reaches zero, and clamps the last counter so it does not become negative.
- `process_animation_counters`: The routine updates several global counters and repeatedly calls another routine while stepping those counters toward zero, clamping a counter to a maximum and resetting flags; it returns a global variable value.
- `copy_blob_state`: Copies four values from a set of source global variables into a destination set of global variables, and calculates a fifth value using a source global, an offset, a right shift, and a subtraction, storing the result in a global variable.
- `reset_state_and_sync_position`: The routine clears several global variables and, if a condition on a global variable holds, computes a position value from another global, compares it with a stored position, and if the difference is one step updates the stored position and triggers another routine.
- `set_player_vertical_direction_flag`: Clears the vertical direction flag, then sets it to two or one depending on the sign and magnitude of the player's vertical velocity word.
- `find_nearest_object`: Scans a table of objects to find the closest entry within a certain radius of a target position.
- `compute_scaled_signed_value`: The routine reads a nibble from a structure pointed to by a pointer, computes the absolute difference between two short values, selects a signed entry from a table using that difference, and then computes a scaled signed value using another global short, a global short multiplier, and the table entry.
- `compute_scaled_signed_value_2`: The routine reads a nibble from a structure pointed to by a pointer, computes the absolute difference between two short inputs, selects a 16-bit entry from a table using that difference as an index, and then computes a signed scaled value from the absolute value of a unable global short, the table entry, and another global short, storing the result in a global short.
- `scale_global_variable`: Checks a global variable and a flag and, if a condition is met, halves a global variable and sets the flag.
- `reset_and_wait_loop`: Waits for a flag to clear, resets several global variables to constant values, and then enters a loop that decrements a counter and executes a routine ten times.
- `initialize_globals_and_spin`: Sets several global variables to constant values and enters a countdown loop that decrements a counter and executes another routine repeatedly until the counter reaches zero, then spins forever.
- `set_global_and_call_routine_2`: The routine stores a constant into a global variable, calls another routine, and then returns.
- `process_object_command_dispatch`: Processes an object command by dispatching on its opcode: for movement commands (15-18) it adjusts position offsets with clamping at plus or minus 10, for command 20 it adds a scaled value to one of four resource counters based on the low nibble of a state word and clears the command, and for commands 21 through 26 it sets various global timers and resource values.
- `process_input_command_byte`: Reads a command word from the pointed structure and branches on its value to adjust global counters, sound state and position values, calling subroutines for sound and display updates.
- `object_state_dispatch_table`: Compares the word at a0 against state values and branches to per-state handling that writes globals such as the sound request and timer fields.
- `direction_key_move_object`: Writes 99 into the object field at a0 plus d1, then for state values 11 through 14 adds or subtracts the speed global to the x or y position globals.
- `object_physics_update_from_a0ca`: Loads the object pointer from the global at a0ca, saves its state word, and applies velocity, gravity and collision adjustments to the position and sound globals.
- `clamp_and_set_flags`: The routine reads a global variable, computes a scaled absolute value, clamps it to a maximum, and writes the result to a global variable while setting or clearing flags, then calls another routine multiple times.
- `copy_font_glyphs`: Copies a fixed number of 16-byte records from a source table to a destination buffer, where the source address is determined by a global flag and a character index.
- `update_entity_tile_collision`: Advances the entity's tile position by its velocity, scans the tile map at a1 for a matching cell, and on collision adjusts velocity, score and sound globals before returning.
- `reset_game_state_flags`: The routine checks two global variables and, if both are zero, writes constant values to two other global variables and calls another routine.
- `resolve_ball_collision_by_type`: Reads a sprite type from the object at a0, compares positions against the ball globals, and updates velocity, bounce counters and sound state for each collision type.
- `append_collision_entries`: Increments a global variable, calls another routine, then finds the end of a short list terminated by -999 and writes a series of fixed short entries into the list, creating multiple blocks with mirrored offsets and a terminating -999 pair, and finally sets two global variables.
- `process_object_collision`: Checks a global flag and, if clear, reads a packed object descriptor from a pointer to check if its coordinates are within a squared distance or certain type/subtype values, and if so, updates global variables or calls another routine.
- `update_object_state_table`: The routine walks a table of objects pointed to by a global pointer, reads a type field from each entry and updates per-object counters and position fields using other routines.
- `copy_short_list_to_previous`: Copies a list of words from an offset relative to a pointer in a0, moving each entry down by four bytes until a sentinel value is found, and writes that sentinel into the memory location preceding the moved list.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `clamp_entity_motion`: Checks a global flag and, if not set, updates a block of memory pointed to by a0.
- `update_blob_velocity_position`: Updates a blob's velocity from joystick input (reading chip memory at a fixed address for directional bits) and accumulated acceleration, applies friction decay toward zero on both axes, then computes speed with multiple clamping stages including a minimum bound of negative 5 during active movement and a maximum of 32 otherwise.
- `frag_tst_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then does the same 3 steps again, then returns.
- `copy_tilemap_bytes`: Copies bytes from a global table into two global tables using indices derived from a global variable.
- `self_calling_loop`: Performs a fixed number of recursive calls to itself and then returns.
- `copy_palette_block`: Copies a fixed number of entries from a table indexed by a short value to two destination buffers.
- `call_other_routine_if_flag_set`: Checks if a global variable is positive and, if so, calls another routine.
- `check_global_and_recurse_2`: Tests if a global variable is positive and calls another routine if it is.
- `copy_sprite_frame_data_if_active`: Tests a global word counter and, if positive, loads three pointers from global variables, offsets the first two by 404 bytes and the third by 564 bytes, passes the counter value in d0, and calls another routine to copy sprite frame data.
- `check_global_and_recurse_3`: Tests if a global variable is positive and calls another routine if it is.
- `wait_for_completion_flag`: Checks if a global variable is positive and repeatedly calls another routine until that routine returns a value of one.
- `frag_movea_bsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a2, then calls another routine, then returns.
- `frag_movea_bsr_rts_2`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a2, then calls another routine, then returns.
- `wait_for_flag`: Repeatedly calls another routine until it returns a value of one, then returns zero.
- `wait_for_completion_flag_2`: Checks if a global variable is positive and repeatedly calls another routine until that routine returns a value of one.
- `copy_sprite_frame_data`: Copies four 16-bit words from a source table into two destination tables at an offset derived from an input index.
- `wait_for_routine_return`: Repeatedly calls another routine until it returns a non-zero value, then returns zero.
- `copy_tilemap_rows`: Copies a fixed number of 16-bit entries from a source table to two destination tables using an index derived from an input value.
- `recursive_global_check`: Checks whether a global variable is greater than -1, and if so, calls another routine twice.
- `initialize_tilemap_and_clear_buffer`: Tests a global flag word and, if zero, performs four pairs of tile-copy operations using different source tables and destination offsets (including two destinations offset by 16000 bytes), setting bit 7 on the last word of two of the source entries via an OR immediate, then zeroes sixteen bytes at a fifth global pointer; otherwise it writes zeros to four separate global pointers.
- `frag_tst_bne`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero.
- `copy_word_pairs_from_table`: The routine copies a series of 16-bit words from a source table into a destination buffer, advancing the source pointer by a fixed stride each iteration and stopping after a counted number of iterations.
- `pack_two_bytes_and_flag`: The routine writes a 16-bit value composed from the low byte of the first input word and the high byte of the second input word to the memory location pointed to by a pointer argument, and stores a 16-bit constant with a bit set according to flags in the inputs to the next word.
- `initialize_game_state_3`: The routine writes four constant values into four consecutive words of a global variable, effectively initializing a small block of state.
- `initialize_level_and_sprite_state`: Clears several global counters, initializes sprite pointers from a data table at a fixed address, then iterates over an 8-byte-per-entry sprite table counting entries with specific type bytes and swapping type codes between matching sprites.
- `decode_bytes_to_table`: The routine decodes a 32-bit value in a register into four 16-bit words and writes them through a pointer.
- `copy_word_table_until_marker`: Copies 16-bit words from one location in a global variable to another, advancing two pointers in lockstep until the copied word equals -99, then calls another routine.
- `copy_struct_array_with_termination`: The routine copies a series of eight-word entries from a global variable table to another location in memory, zeroing four words in each entry, and stops when a sentinel value isencountered.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `update_table_values`: Checks if a 16-bit value at a global variable is not equal to a specific constant; if it is not, it calculates a new value based on a word from a table, stores it in another table, and writes a constant to the next word in that table.
- `set_level_flags`: The routine prepares two global variables then scans a table of short entries for a match against a masked value derived from a global variable.
- `update_blob_collision_params`: Checks a byte from a pointer and several globals, and if a condition holds, computes a signed offset from a global and two table entries to store scaled values into globals.
- `select_and_test_collision`: Selects a table entry based on a pointer and certain flags, loads a short and a word, and computes scaled offsets from signed values.
- `set_global_state_and_maybe_call`: The routine sets a global variable to a constant and conditionally changes it based on an unrelated short value, then if another global is zero it computes an absolute difference between two values, stores a derived value into a global variable and conditionally calls another routine.
- `adjust_animation_frame_index`: Updates a global animation counter and a frame index based on a signed offset stored in a global variable.
- `check_cheat_conditions`: The routine checks a set of global flags and a value, computes an index into a table of short values, adds an offset and a constant, and tests the result against a range.
- `reset_global_counter`: The routine scans a short array starting at a global variable for a positive entry.
- `set_global_and_recurse`: The routine checks a global variable and, if it is greater than -1, stores 5 into another global variable and calls another routine, then returns.
- `update_game_state_flags`: The routine early-exits if a global flag is set and then updates several global counters and timers, clamping values and decrementing them each call.
- `set_state_and_recurse`: The routine checks two global variables and, if conditions are met, writes values to two global variables and calls another routine, then unconditionally writes a value to a global variable and calls another routine again.
- `self_recursive_setter`: The routine writes the constant 5 to a global variable, then calls another routine, which is itself, creating a self-recursive loop.
- `set_global_and_call_routine_3`: The routine stores the value 5 into a global variable and then calls another routine.
- `set_global_and_call_2`: The routine writes the constant 5 to a global variable and then calls another routine.
- `toggle_global_flag`: The routine writes a constant to a global variable and toggles a second global variable by bitwise NOT. If the toggled variable is non-zero, it overwrites the first global variable with a different constant.
- `update_global_counter`: The routine adjusts a signed global variable by a small step and clamps it, then uses the resulting value to modify another global variable with a scaled subtraction when a flag is zero.
- `frag_tst_bne_not_bsr_move_cmpi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then inverts a fixed memory address, then branches if the last result was not zero, then calls another routine, then copies a fixed memory address to d0, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `increment_wrapping_byte_counter`: Increments a global 16-bit counter at offset 98e0 by one, resetting it to one when it exceeds seven.
- `set_defaults_and_branch`: Loads constants 21 into d6, 16 into d1, and 1 into d2, copies a global pointer into a0 and a2, then reads a byte from the address in a4 and subtracts 65 to convert it.
- `parse_and_spawn_object_entries`: Iterates over entries in a data structure pointed to by a0, parsing each byte as a type code (subtracting 65 for letter encoding).
- `update_object_state_and_return_id`: Updates a set of global variables that track an object's state and position, adjusts a signed offset against a limit, and clamps the resulting position.
- `looped_subroutine_calls`: The routine sets up a base address from a global variable plus an offset and a constant value, then repeatedly calls another routine with a decreasing short counter, an accumulator, an unused register, the constant, and the base address incremented by a fixed amount each iteration until the counter reaches zero.
- `clear_sprite_area_and_blit_background`: Calls the five-plane clear routine, then sets up source and destination pointers and calls the blit routine to draw a background region.
- `clamp_and_draw_scroll_tile_block`: Reads scroll offsets and a vertical position, clamps the computed tile row and column within bounds, sets a flag byte, then calls the blitter routine with size 682.
- `check_and_reset_flag`: The routine checks a global variable and, if it is greater than two, sets another global or a global variable to five and calls another routine.
- `reset_global_flag_2`: The routine writes the constant 5 to a global variable, calls another routine, and if a global flag is non-zero it writes the constant 5 to the same global variable again, calls another routine, and clears the flag.
- `set_global_flag`: Stores a value into a global variable and writes a constant to a location in a table.
- `set_global_pointer`: Stores the current value of a register into a global variable, then sets a 32-bit value at an offset of 842 from a pointer stored in another global variable.
- `set_global_pointer_short`: Stores the current value of a register into a global variable, then sets a 32-bit value at an offset of 420 from a pointer stored in another global variable.
- `scale_and_clamp_values`: Computes two scaled values using a global variable and other globals, then calculates a clamped divisor and certain derived offsets before calling another routine.
- `initialize_object_table_entry`: The routine walks a short table of entries terminated by -999 starting at a global variable, finds the first free slot, and writes a new entry into it using values from a pointer argument and a global counter.
- `initialize_object_entry`: If a certain global flag is clear, this routine initializes a table entry with a sentinel-terminated list of derived values and a header, then returns the input registers unchanged.
- `process_blob_input_action`: Reads the low nibble of the action word at offset 6 in the input buffer; if less than 6 and a global flag is zero, it sets three globals to 7, 45, and 0, scans a table for an empty slot marked with -999, fills that entry with scaled coordinates from offsets 2 and 4, computes scroll parameters using VHPOSR, and stores a color word selected by the action value.
- `process_input_buffer`: Reads a byte from a pointer and processes a small command set, updating several global variables and invoking other routines based on the command and sign flags.
- `check_level_index`: The routine computes a value from an input word and an unspecified word, then returns early if the input word differs from the computed value by more than one.
- `clamp_short_difference`: The routine computes the difference between the input value in D0 and a global variable offset by a constant, and returns that difference when the input is greater than or equal to the adjusted global value; otherwise it returns the computed difference unchanged.
- `check_signed_sum_range`: The routine receives two short values in registers and returns early if they are not opposites and their sum is greater than -1.
- `check_player_invulnerability`: The routine computes a short value from a global variable and a register value, then returns early if a register input matches or is less than that value and a global flag is set.
- `check_d7_against_d1`: The routine compares a value derived from an input register with a constant offset and returns early if the condition is met.
- `check_division_threshold`: The routine receives a short value in D1 and two unsigned values in D6 and D7, then computes a signed quotient and returns early if the quotient is less than the D1 value.
- `execute_empty_sequence`: a routine consisting of six instructions that performs no observable work and ends without modifying any registers or memory.
- `save_processor_registers`: Stores the contents of all data and address registers into a contiguous block of memory.
- `frag_movem_movea_rts`: Short code fragment that copies several registers to or from memory, then copies a fixed memory address to a6, then returns.
- `save_processor_registers_2`: Stores the contents of all data and address registers into a contiguous block of memory.
- `frag_movem_movea_rts_2`: Short code fragment that copies several registers to or from memory, then copies a fixed memory address to a6, then returns.
- `save_processor_registers_3`: Stores the contents of all data and address registers into a contiguous block of memory.
- `frag_movem_movea_rts_3`: Short code fragment that copies several registers to or from memory, then copies a fixed memory address to a6, then returns.
- `wrap_animation_frame_2`: Updates a counter or a flag based on certain conditions and may load a value from a table or execute other routines.
- `frag_movem_jmp_rte`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code, then returns from the exception.
- `generate_bitmask_from_lfsr_2`: Uses a global variable as a linear feedback shift register seed, repeatedly doubles it and conditionally sets the least significant bit based on the sign of the xor with the doubled value, accumulating resulting bits into a mask over eight iterations.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a3 to d7, then jumps to another point in the code.
- `scramble_word_bits_2`: Reads a 16-bit value from an offset in a structure, scrambles its bits using XOR and masking, and returns a byte derived from the result.
- `clear_object_pool_2`: Calls another routine and then zeroes a large contiguous block of memory starting from an offset of a global variable, repeating the clearing process multiple times.
- `copy_input_blocks_to_globals_2`: The routine copies five consecutive 32-bit words from a pointer in a register into five global variables, and copies five consecutive 32-bit words from a pointer in another register into five other global variables.
- `set_display_window_parameters_2`: Writes values to custom chip registers to configure display window start and stop positions and bitplane modulation.
- `reset_global_state_2`: The routine repeatedly calls a function pointer taken from a global variable, decrementing the pointer each iteration until it reaches zero, then clears the global variable and writes zero to two other global variables and a constant to a third global variable.
- `set_entity_fields_from_flags`: Calls another routine to obtain a short value, then writes multiple fields into a structure pointed to by a3 using values from registers and that result.
- `wait_for_dma_ack_2`: Spins until a specific bit in a hardware register or a mirrored global variable is cleared.
- `clear_global_state_2`: The routine repeatedly calls af function pointer taken from a global variable, decrementing the pointer each iteration until it reaches zero, then clears the global or a global variable and writes a constant to another global variable.
- `initialize_entity_state_2`: Calls another routine to obtain a value, stores it at offset 66 of the structure in a3, then combines it with a global word and masks the result using flags from d4 and a global byte: clearing bit 10 when the global byte is nonzero and substituting constant 202 with bit 11 cleared when flag bit 1 is unset.
- `clear_blitter_setup_2`: The routine calls another routine and stores its two return values into two global variables.
- `clear_global_table_2`: The routine calls another routine and then repeatedly writes zero to a series of memory locations, advancing a pointer through a global table, until a counter reaches zero.
- `configure_blitter_copy_2`: Loads a pointer from a global variable, retrieves a value from that pointer, and calls a routine to configure the blitter.
- `recursive_self_call_3`: The routine calls another routine three times in a row and then returns.
- `configure_blitter_for_copy_2`: The routine sets up a series of hardware registers used by the Amiga blitter to define a copy operation and then stores the values returned by another routine into a global variable.
- `set_global_and_call_5`: The routine stores the constant 5 into a global variable and then calls another routine before returning.
- `run_frame_with_flag_and_cleanup`: Sets a word flag to 1, calls several setup routines, saves all registers, runs the main frame routines, tests bit 7 of a status byte and conditionally calls another routine, then clears the flag and restores registers.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies a fixed memory address to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `frag_move_bsr_tst_bne_bra`: Short code fragment that copies 1005 to d2, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `load_d2_d6_and_call_three_helpers`: Calls one helper, then loads d2 from a longword global, calls a second helper, loads d6 from another longword global, calls a third helper and returns.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `reset_global_counter_and_loop`: The routine clears a global variable and a global function pointer, then repeatedly calls the routine pointed to by that pointer twice per iteration while incrementing the pointer until a certain value is reached.
- `reset_global_counter_and_loop_2`: The routine clears a global variable and a global function pointer, then repeatedly calls the routine pointed to by that pointer twice per iteration while incrementing the pointer until a certain value is reached.
- `clear_global_and_loop_calls`: The routine clears a global variable and sets another global variable to a constant, then repeatedly calls another routine twice per iteration while decrementing that global variable until it reaches zero.
- `clear_global_and_loop_calls_2`: The routine clears a global variable and sets another global variable to a constant, then repeatedly calls another routine twice per iteration while decrementing that global variable until it reaches zero.
- `frag_move_bsr_rts_4`: Short code fragment that copies 2 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_5`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then returns.
- `initialize_memory_table_2`: The routine writes constant values into a global table and a pointer, then calls another routine twice and clears the routine pointer, stores a return value into a global, and writes a constant to memory via an output pointer.
- `fill_table_with_incrementing_values_2`: Writes a sequence of incrementing 16-bit values and a zero 16-bit value into a memory block pointed to by a register until a certain value is reached.
- `process_data_loop_eighteen_times`: Runs a loop eighteen times where each iteration reads a word from the source table in a4, adds 44 to it, shifts left by 8, sets bit 0, and stores the result followed by 65280 into the destination pointed to by a0.
- `decrement_global_and_store_2`: The routine checks a global variable and another global variable.
- `fill_noise_table_2`: The routine fills a table with a repeating sequence where each entry contains a value derived from a register and a value derived from a byte buffer, while also checking a global flag to potentially clear an entry.
- `convert_five_bitplane_pointers`: Loads five long pointers from consecutive global variables, passes each pointer in a1 with its address copied to d2 and a sequential offset (288, 292, 296, 300, 304) in d1 to another routine via bsr.
- `store_word_pair_to_table_2`: Stores a 16-bit value, a high 16-bit value from a 32-bit register, an incremented 16-bit value, and a low 16-bit value from a 32-bit register into a table.
- `populate_jump_table_from_addresses`: Reads a byte from offset 6 of the custom chip base address, then loops five times writing pairs of short values into a table pointed to by a global pointer.
- `swap_global_pointers_and_recurse_2`: The routine swaps the values of two global variables using a temporary local variable and then calls another routine twice.
- `locate_amiga_signature_2`: Scans the code segment for a specific two-word magic number sequence.
- `decode_and_shift_buffer_2`: This routine processes a byte stream from a global pointer, copying or shifting bytes into a global buffer while adjusting a counter.
- `search_for_marker_bytes_2`: Scans a global table of short values to find a specific two-word sequence acting as a marker.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_rts_6`: Short code fragment that copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then returns.
- `configure_hardware_registers`: Writes three longwords to specific memory locations, sets two values from a table into the COP1LCH and COP2LCH registers, and updates the INTENA and DMACON registers with bitwise ORed values.
- `initialize_audio_dma_tables`: Clears a block of a global variable, builds a table of cumulative offsets from a source table, and installs a handler table.
- `clear_audio_and_dma`: Clears four audio volume registers, masks a global variable, writes a constant to a global variable, writes a constant to a custom chip register, and copies a value from a table into a global variable.
- `update_audio_channel_3`: The routine updates the Amiga audio channel 3 hardware registers using values taken from a global variable structure that is populated from a byte stream.
- `parse_script_command`: The routine reads bytes from a script buffer pointed to by a pointer and updates a working structure in memory.
- `parse_input_stream`: The routine reads a byte from a pointer, updates several words in a structure pointed to by another pointer, and uses a table lookup to dispatch to another routine based on a nibble value.
- `process_blob_data`: The routine writes input words into a destination buffer using a source pointer and a table of function pointers, updates several accumulator words and a global variable, and loops over bits of an input word while calling another routine through an indirect jump.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a3, so the target is only known at run time.
- `decode_tile_map`: The routine walks a table of short entries using a pointer and a dispatch table, shifts a word in D0 and builds a 32-bit value from A0 and D1.
- `process_input_buffer_3`: The routine walks a pointer-based input buffer using a shift loop and updates several short fields in a block of memory, writing a byte from a pointer into a global variable and touching CIAB_CRA. It then dispatches through a table of function pointers indexed by a nibble derived from the buffer and returns.
- `frag_move_bra_7`: Short code fragment that copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies d6 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 63 to the memory at an offset from a6, then copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_andi_or_bra`: Short code fragment that masks a fixed memory address with 253, then merges d4 into a fixed memory address, then jumps to another point in the code.
- `decode_tile_map_entry`: The routine decodes a tile map entry using a bitstream in D0 and a pointer table in A0, updating several short fields in a structure pointed to by A2 and A4 and writing values into a global variable and a table.
- `frag_move_bra_11`: Short code fragment that copies d6 to the memory at an offset from a2, then jumps to another point in the code.
- `find_and_call_handler`: The routine walks a linked list of 32-byte entries starting from a global variable, skipping entries whose 8-byte offset field is zero or greater than eight, for up to three steps.
- `frag_adda_suba_dbra_rts`: Short code fragment that adds 32 to a0, then subtracts 16 from a4, then loops back while counting down d0, then returns.
- `decrement_and_dispatch`: Subtracts a value from a pointer-relative offset, clamps it to a minimum, and then traverses a linked list to perform an indirect call.
- `increase_channel_volume_clamp_maximum`: Adds the step in a0 offset ten to the volume at a0 offset twelve, clamps it to the maximum of 856, stores it to a4 offset six and branches back to the shared exit.
- `select_sprite_frame_by_animation_delta`: Reads a word at offset minus two from a6, subtracts the word at offset sixteen from a6, negates it, then uses the low byte as an index into a table near the program counter to pick a frame offset.
- `clamp_sound_note_index_from_a0`: Reads a nibble and offset from a0, doubles it, clamps the result to 72, then loads a word from a table into a4 offset 6 and branches onward.
- `frag_move_bra_12`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq`: Short code fragment that copies the memory at an offset from a0 to d3, then branches if the last result was zero, then copies d3 to the memory at an offset from a0.
- `compute_scaled_velocity_from_table`: Uses fields at offsets 16 and 30 of a0 to index a byte table, multiplies and shifts to get a velocity, then adds or subtracts it from the word at offset 12.
- `subtract_velocity_and_advance_angle`: Subtracts d2 from d3, stores d3 at offset 6 of a4, then adds a shifted field from a0 offset 30 into the byte at offset 17 of a0.
- `modify_list_element`: Updates a byte in a list by adding a value from a pointer-relative offset and then clamps a pointer-relative word to a maximum value before traversing a linked list.
- `frag_move_bra_13`: Short code fragment that copies d6 to the memory at an offset from a0, then copies d6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq_2`: Short code fragment that copies the memory at an offset from a0 to d2, then branches if the last result was zero, then copies d2 to the memory at an offset from a0.
- `update_list_element_properties`: Modifies a value in a list element by adding or subtracting a value, clamps certain fields to a maximum or minimum, and updates a related word.
- `update_list_element`: Subtracts a value from a list element, clamps a list element to a certain value, and updates a pointer-relative word.
- `set_dma_interrupt_handler`: Stores a sequence of values and pointers into a global variable table and returns an input word while modifying hardware registers responsible for DMA and interrupts.
- `frag_tst_bra`: Short code fragment that tests a fixed memory address, then jumps to another point in the code.
- `unknown_routine`: The routine stores seven values from a table into a global variable, then stores a constant into the same global variable, and returns.
