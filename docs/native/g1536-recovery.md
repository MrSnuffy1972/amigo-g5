# Game 1536 (ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01536). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911668 top-level bytes in 97 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 51 of 51 units identical (bytes and relocations), 79 raw-word lines |
| Functions named and described | pass, 138 of 138 named (0 author symbols), 138 of 138 described (14 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1267 of 1267 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 81775 bytes, 4 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3649 of 3649 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 129740 |
| code | 9804 |
| data | 739008 |
| padding | 12636 |
| unused | 20480 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| SENSEI | 2 | 24 | 4 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:boot | 3 | 223 | 6 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro | 2 | 206 | 7 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:nydos | 1 | 129 | 12 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 118 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 179 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 622 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 306 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:boot#unpacked | 1 | 306 | 8 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro#unpacked | 3 | 786 | 22 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:ghouls.prg (raw code file, load address unknown) | 1 | 265 | 4 |

## Cases handled

- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:HIGH.T1: high-entropy data file (7.84 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL4.IFF: high-entropy data file (7.69 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:TITLE.T1: high-entropy data file (7.80 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL202.IFF: high-entropy data file (7.65 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:BIGCHAR.IFF: high-entropy data file (7.65 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL101.IFF: high-entropy data file (7.67 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:COUNT.T1: high-entropy data file (7.78 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LUCIFER.IFF: high-entropy data file (7.62 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL2.T1: high-entropy data file (7.81 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL5.IFF: high-entropy data file (7.68 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL3.T1: high-entropy data file (7.78 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL3.IFF: high-entropy data file (7.67 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL4.T1: high-entropy data file (7.74 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL5.T1: high-entropy data file (7.82 bits/byte), classified as packed data
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:LEVEL102.IFF: high-entropy data file (7.72 bits/byte), classified as packed data
- 1 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 106 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 99 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 442 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-x25k): 123 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 3 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:boot: crunched executable decrunched by XFDMaster (TNM Cruncher 1.1 (xfd), 20236 -> 37460 bytes), 18 of 18 windows confirmed in reference RAM: recovered as a hunk executable
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro: crunched executable decrunched by XFDMaster (PowerPacker 2.3 (xfd), 67208 -> 114892 bytes), 38 of 38 windows confirmed in reference RAM: recovered as a hunk executable
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:ghouls.prg: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-rs-x25k) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-x25k)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 2 jump target
- ghouls 'n ghosts (1989)(u. s. gold)[cr defjam - ccs][t +6 topswap]/Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 81775 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro
- Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro#unpacked

## Copy protection found

- none found

## Functions


### SENSEI

- `call_library_entry`: At program entry it calls one routine, and if the zero flag is clear it calls a second routine and then a function pointer taken from a table.
- `open_dos_library`: Calls the exec OldOpenLibrary entry through a library table pointer and stores the returned handle in a global variable.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:boot

- `pass_control_to_routine`: A two-instruction routine that only passes control on to one other routine.
- `load_executable_hunks`: Walks the executable hunk records by comparing their type codes, allocating memory for each hunk and copying its data across, then applies relocation offsets to the copied targets.
- `stub_return_only`: Its decompiled body only returns.
- `unpack_backward_bitstream_block_2`: Unpacks a block backwards into memory by reading bits from a stream and copying byte runs and literal bytes until the destination reaches its start.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_and_mask_loop`: Shifts a bit register right in a loop, reloading it from the previous longword with its high bit set when it runs out, and stores the current pointer in a global variable on each pass.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro

- `load_executable_hunks_2`: Program entry that walks executable hunk records, allocating memory for each hunk and copying its data, and then applies relocations.
- `empty_stub`: Performs no observable work: its decompiled body only returns.
- `count_down_delay_loop`: Counts down the D1 register in a loop until it wraps past zero, producing a timed delay.
- `decode_backward_run_copies`: Decodes a stream of run-length codes and copies bytes backward into a buffer, selecting run lengths from a small set of control values and stopping when the write pointer reaches the start of the buffer.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_loop`: Decrements a byte in a register once per count of a 16-bit input and, when it underflows to zero, resets it to a space character.
- `null_routine`: This routine is empty and contains no executable instructions.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:nydos

- `copy_image_block_low_memory`: Program entry that copies a block of words from its own image into low memory starting at address 512, stopping at a fixed end address.
- `load_indirect_value_and_call`: Loads a longword through a pointer computed from a global value, stores it back into the global, and calls one routine.
- `decode_variable_length_bitstream_3`: Extracts variable-length bit sequences from a source stream and writes the resulting bits into a destination buffer.
- `decode_variable_length_bitstream_2`: Extracts variable-length bit sequences from a source stream and writes the resulting bits into a destination buffer.
- `decode_variable_length_bitstream`: Extracts variable-length bit sequences from a source stream and writes the resulting bits into a destination buffer.
- `unpack_bitstream_to_buffer_2`: Extracts a sequence of bits from a source stream and packs them into a destination buffer.
- `unpack_compressed_bitstream`: Extracts variable-length bit sequences from a source stream and packs them into a destination buffer.
- `unpack_bitstream_to_buffer_3`: Extracts variable-length bit sequences from a source stream and packs them into a destination buffer.
- `unpack_bitstream_to_buffer`: Extracts bits from a source stream and packs them into a destination buffer.
- `shift_pointer_value_2`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `refill_bit_buffer_from_stream`: Shifts a bit buffer right by one bit per step and reloads it from the previous longword with its high bit set when it empties, returning once a count reaches minus one.
- `reload_bit_buffer_words`: Reloads a bit buffer from the previous longword with the high bit set, shifting through it while counting down a register, and returns when the count reaches minus one.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `clear_memory_and_set_registers`: Sets a global variable and fills a memory range starting at a specific address with zeros before writing to several hardware or memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_global_and_trap`: Stores a value into a global variable and executes a software interrupt.
- `initialize_hardware_and_clear_memory`: Sets a global variable, modifies a value through a pointer, clears a memory range, and writes several values to a structure and other memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_and_set_parameters`: Fills a memory range with zeros and writes specific values to a structure and several other memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_global_and_trap`: Stores a value into a global variable and executes a software interrupt.
- `initialize_hardware_and_clear_memory`: Sets a global variable, modifies a value through a pointer, clears a memory range, and writes several values to a structure and other memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block`: Fills a block of memory starting at a specific address with zeros using a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_dma_channel`: Writes a value to a hardware register to enable a DMA channel and updates a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_table_values`: Stores several values into a table at specific offsets and calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_dma_channel`: Writes a value to a hardware register to enable a DMA channel and updates a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_table_values`: Stores several values into a table at specific offsets and calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_dma_channel`: Writes a value to a hardware register to enable a DMA channel and updates a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_and_wait`: Stores a 32-bit value into a table as two 16-bit words, calls several routines, and waits for a specific bit to be set in a byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_from_pointer`: Writes a value to a table, calls other routines, and then copies a 32-bit value from a location pointed to by a global variable into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_bit_set`: Sets values in a table, calls several routines, and waits for a specific bit to be set in a byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `nop_sequence_padding`: This routine consists entirely of no-operation instructions and performs no functional tasks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `complex_table_update`: Updates a table, calls several routines, waits for a bit to be set, and then copies a 32-bit value from a location pointed to by a global variable into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `nop_sequence_padding`: This routine consists entirely of no-operation instructions and performs no functional tasks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `complex_table_update`: Updates a table, calls several routines, waits for a bit to be set, and then copies a 32-bit value from a location pointed to by a global variable into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `nop_sequence_padding`: This routine consists entirely of no-operation instructions and performs no functional tasks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `complex_table_update`: Updates a table, calls several routines, waits for a bit to be set, and then copies a 32-bit value from a location pointed to by a global variable into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `nop_sequence_padding`: This routine consists entirely of no-operation instructions and performs no functional tasks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_and_clear_structure`: Executes nested loops to check bits in a structure, clears a value, performs a bitwise OR on a global variable, and copies a longword from a nested pointer structure into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_longword_only`: Copies a longword from a nested pointer structure into a location relative to a pointer.
- `frag_move_swap_addi_addq_dbra_lea`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then adds 4280 to d0, then adds 8 to a0, then loops back while counting down d5, then loads the address of a fixed memory address into a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_and_clear_structure`: Executes nested loops to check bits in a structure, clears a value, performs a bitwise OR on a global variable, and copies a longword from a nested pointer structure into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_longword_only`: Copies a longword from a nested pointer structure into a location relative to a pointer.
- `frag_move_swap_addi_addq_dbra_lea`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then adds 4280 to d0, then adds 8 to a0, then loops back while counting down d5, then loads the address of a fixed memory address into a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_and_clear_structure`: Executes nested loops to check bits in a structure, clears a value, performs a bitwise OR on a global variable, and copies a longword from a nested pointer structure into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_longword_only`: Copies a longword from a nested pointer structure into a location relative to a pointer.
- `frag_move_swap_addi_addq_dbra_lea`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then adds 4280 to d0, then adds 8 to a0, then loops back while counting down d5, then loads the address of a fixed memory address into a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block`: Copies a block of data from a source address to a destination address using a register-based counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `initialize_data_table_and_copy_memory`: Populates a memory table with incrementing values and copies a block of data to a specific memory location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block`: Copies a block of data from a source address to a destination address using a register-based counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `initialize_data_table_and_copy_memory`: Populates a memory table with incrementing values and copies a block of data to a specific memory location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_tables`: Populates several memory tables with incremental values and copies a block of data from a source address to a destination address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_initialize_structures`: This routine performs a series of memory copy operations, populating specific memory locations from tables and transferring a block of data to a high memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_and_initialize_data`: Copies a block of data from a source table to a destination memory address and performs a series of writes to initialize specific offsets within a data structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_initialize_structures`: This routine performs a series of memory copy operations, populating specific memory locations from tables and transferring a block of data to a high memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_and_initialize_data`: Copies a block of data from a source table to a destination memory address and performs a series of writes to initialize specific offsets within a data structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_initialize_structures`: This routine performs a series of memory copy operations, populating specific memory locations from tables and transferring a block of data to a high memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_structure_and_copy`: Updates several fields in a structure and then copies a block of data from a source to a destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `populate_structured_table`: Fills a table with incrementing values, copies data to a specific address, and then populates a series of structure entries with calculated values.
- `execute_loop_five_times`: Calls another routine five times in a loop.
- `execute_loop_five_times_2`: Performs a loop that executes another routine five times.
- `update_structure_from_table`: Iterates through a table to update multiple fields within a structure based on values read from memory.
- `increment_table_values`: Updates a global counter and uses it to index into a table to increment specific byte values if they do not match a certain character.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_input_state`: Updates input state based on joystick/mouse fire button status and manages game control variables, then performs system trap execution with conditional data copying.
- `execute_system_trap`: Copies the stack pointer to a register, executes a software interrupt, and performs a bitwise NOT operation on a word in a data register.
- `copy_data_via_offsets`: Executes a triple-nested loop that reads from a source table and writes to a destination table using offsets derived from a byte value.
- `update_blt_parameters`: Decrements a global counter and, when it reaches zero, calculates a destination address and updates several hardware registers and a structure in a6.
- `process_byte_stream`: Iterates through a source buffer, handling specific byte values by either skipping them, copying them, or performing arithmetic on them to determine how many bytes to move to a destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_registers`: An empty routine that simply returns the values currently held in two registers.
- `call_and_return_registers`: Calls another routine and returns the concatenated result in registers.
- `update_audio_parameters`: Initializes audio channels and updates specific memory values using an offset derived from a register.
- `calculate_memory_offsets`: Sets a flag and performs multiple arithmetic operations to calculate and store several memory addresses into a series of global variables.
- `update_audio_channels`: Clears audio registers if a stop flag is set; otherwise, it manages a step timer and updates the pointer, length, period, and volume registers for four audio channels before enabling DMA.
- `spin_on_volatile_byte`: Repeats an empty loop that compares a byte with itself, so it only ends if the hardware changes that byte between reads.
- `advance_channel_sequence_pointer`: Advances one sound channel's event pointer through its data.
- `interpret_music_channel_commands`: Interprets a music command stream for one channel, where special command bytes select instrument or sample data from a table.
- `initialize_four_sound_channels`: Disables the four audio channel interrupts, then initialises four channel structures from a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_system_state`: Clears a memory range, configures hardware and interrupts, and copies a block of code from a routine to a memory location.
- `configure_hardware_and_interrupts`: This routine manipulates DMA and interrupt enable registers and performs library operations.
- `update_input_and_copy_data`: Reads a byte from a memory location and performs conditional arithmetic and bitwise operations on a global variable.
- `trigger_software_interrupt`: Moves the stack pointer to a register, invokes a trap, and inverts the bits of a word in a data register.
- `tiny_ori_3`: Small routine of 1 instruction that merges 0 into d0.
- `copy_structured_data`: Uses nested loops to copy bytes from a source table to a destination, calculating source offsets based on a value retrieved from a table.
- `update_state_and_parameters_2`: Decrements a global variable and, upon reaching zero, updates multiple fields within a structure and performs a lookup to set a value.
- `process_byte_stream_2`: Iterates through a source buffer, handling specific byte values by either skipping them, copying them, or performing arithmetic on them to determine how many bytes to move to a destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_rts`: Short code fragment that copies an address to a fixed memory address, then copies several registers to or from memory, then returns.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:boot#unpacked

- `initialize_system_and_copy_code`: Clears a memory range, manages system state through various routines, and copies a block of code to a new location.
- `open_library_and_set_state`: Calls library functions to open a library and manage system state while interacting with DMA and interrupt registers.
- `update_input_state_2`: Reads joystick input from a hardware register and updates global variables based on button states, then performs conditional operations on a table of data using indexed offsets.
- `copy_stack_pointer_then_trap`: Copies the stack pointer a7 into address register a0, then raises trap 15 (the Amiga system call trap), and finally inverts all 16 bits of data register d6.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_structured_data_2`: Uses nested loops to copy bytes from a source table to a destination, calculating source offsets based on a value retrieved from a table.
- `update_blt_parameters_2`: Decrements a global counter and, when it reaches zero, calculates a destination address and updates several hardware registers and a structure in a6.
- `process_byte_stream_3`: Iterates through a source buffer, handling specific byte values by either skipping them, copying them, or performing arithmetic on them to determine how many bytes to move to a destination.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:intro#unpacked

- `set_trap_vector_and_trap`: Stores the address of a routine into a global variable, executes trap #0, and then clears d0 and returns it as zero.
- `initialize_system_and_update_state`: Sets the status register, writes a longword and a byte to a global variable, calls three different routines, updates three offsets in a structure pointed to by a register, and finally updates a longword in that structure by dereferencing a pointer found within a table before returning from an interrupt.
- `initialize_data_tables`: Populates several memory locations with specific values and copies data from a source table into a destination table using three separate loops.
- `run_write_block_five_times`: Loads three buffer pointers and two constants, calls another routine once, then advances the first pointer by 640 bytes and the second by 20 bytes, repeating five times via a counter in d5.
- `execute_loop_five_times_3`: Performs a loop that executes another routine five times.
- `write_structured_data`: Iterates through a buffer to write multiple multi-byte values into a structured memory block at fixed offsets.
- `wait_and_reset_data`: Loops until a specific byte in a structure is no longer negative, calls another routine twice, writes 32 to an offset and 0 to another offset in a structure, and then loops while bit 6 of the CIAA_PRA register is set; once the loop exits, it writes 15 to the first offset and returns.
- `increment_and_mask_counter`: Adds 1 to a 16-bit global variable, then keeps only its lowest bit by ANDing it with 1.
- `process_table_and_decrement`: If a 16-bit value at a specific location is 512, it sets it to 12800, then uses a value from a table to calculate an offset into another table to check a byte; if that byte is negative, it calls a routine to decrement a 16-bit global variable, otherwise it calls another routine.
- `increment_table_values_2`: Iterates through a buffer, increments bytes in a table at specific offsets if they do not equal a constant, and calls another routine after incrementing a global counter.
- `decrement_global_word_if_positive`: Tests a global word and, when it is nonzero, subtracts one from it before returning.
- `reset_table_index`: Calls a subroutine, clears a global variable, increments another global variable, and if the value at a calculated offset in a table is negative, resets that variable to zero; it then calls another subroutine and writes two constants to global variables.
- `set_hardware_parameters`: Checks a bit in a memory location and, if not set, writes several constant values to a structured memory block at fixed offsets.
- `branch_to_middle_routine`: Branches unconditionally to a point inside another routine, without saving any registers or returning on its own.
- `call_routine_and_return_registers`: Saves registers d0-d7 and a0-a6 on the stack, calls another routine, restores the saved registers and returns.
- `update_audio_parameter`: Updates specific global variables using values retrieved from a calculated offset in a table.
- `initialize_memory_pointers`: If a global variable is zero, it sets it to one, enables a bit in the CIAA Port A Data Register, and calculates and stores several memory addresses into a table using various arithmetic operations and multiplications.
- `update_audio_channel_registers`: If a global flag is nonzero, it turns off the four audio channel volumes and returns 0.
- `frag_move_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d6, then compares d6 with the memory at an offset from a6, then branches if the last result was zero, then returns.
- `advance_channel_sequence_pointer_2`: Checks if a sound channel's current event or step counter has expired, and if so, loads a new event entry from a table, updating the channel's pointer, step count, and frequency-related parameters.
- `interpret_music_channel_commands_2`: Iterates through a command stream to update a single audio channel's properties, such as pointer, period, and volume, or to switch instrument/sample data or check for a specific four-letter signature in a data block.
- `initialize_four_sound_channels_2`: Disables the four audio channel interrupts, then initialises four channel structures from a table.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr Defjam - CCS][t +6 Topswap].adf:ghouls.prg (raw code file, load address unknown)

- `read_cia_button_port`: Accesses the CIA port A register, which holds the joystick and mouse fire buttons and disk status, and calls one other routine.
- `run_update_sequence_until_done`: Repeats a sequence of six routine calls, clearing a flag byte when it is set, until a counter reaches the value in a table.
- `run_twelve_step_update_cycle`: Runs a fixed sequence of seven routine calls twelve times in a row.
- `run_twelve_step_update_cycle_2`: Runs a fixed sequence of seven routine calls twelve times in a row.
