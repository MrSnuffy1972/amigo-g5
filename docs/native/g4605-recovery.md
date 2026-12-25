# Game 4605 (orb (19xx)(u. anfang)(de)[cr avantgarde]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04605). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (927104 top-level bytes in 91 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 89 of 89 units identical (bytes and relocations), 140 raw-word lines |
| Functions named and described | pass, 451 of 451 named (0 author symbols), 451 of 451 described (110 by rule, 292 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2856 of 2856 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11367 of 11367 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2627 |
| code | 21616 |
| data | 353811 |
| padding | 1210 |
| unused | 547840 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy | 2 | 214 | 7 |
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB | 1 | 242 | 5 |
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 950 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3612 | 101 |
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy#unpacked | 1 | 945 | 72 |
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB#unpacked | 4 | 3789 | 129 |

## Cases handled

- runtime segment an address: 413 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-cy60a): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 1981 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- orb (19xx)(u. anfang)(de)[cr avantgarde]/Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy: crunched executable decrunched by XFDMaster (Spike Cruncher (xfd), 38036 -> 96296 bytes), 29 of 29 windows confirmed in reference RAM: recovered as a hunk executable
- orb (19xx)(u. anfang)(de)[cr avantgarde]/Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.2 (xfd), 287960 -> 413228 bytes), 162 of 167 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-cy60a) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-deep-cy60a)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- orb (19xx)(u. anfang)(de)[cr avantgarde]/Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy

- `process_data_with_loop_2`: Processes data through pointer arithmetic in a loop with decrementing counters, copies bytes between memory locations, and performs conditional operations based on register values.
- `process_data_with_loop`: Performs conditional operations based on register values, executes a loop with decrementing counters, and processes data through pointer arithmetic and memory operations.
- `decrement_word_until_wrap`: Decrements a 16-bit register in a loop until it wraps past zero, then returns.
- `initialize_movement`: Initializes movement parameters by loading data from memory tables and setting up counters, then performs a series of conditional operations based on comparison results before copying bytes between memory locations.
- `frag_add_bne_move_addx_rts`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `initialize_game_loop`: Initializes a loop counter in d1, calls another routine, adds the carry flag to d1, decrements d4, and continues the loop while d4 is positive.
- `expand_run_length_bytes`: Copies bytes from an input to an output, expanding bytes that match a specific marker by reading a count and repeating that byte.

### Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB

- `decompress_and_initialize_data_stream`: Allocates memory and opens a library, then processes a compressed data stream by reading values from a source, performing bitwise manipulations, and writing the resulting data into a destination buffer.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `process_data_stream`: Processes a data stream by loading values into registers, performing bit shifts, and calling other routines based on conditional branches, while managing loop counters and memory pointers.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sets_global_pointer_returns_minus_one`: Stores a constant into a global variable, removes 4 bytes from the stack, restores registers from memory, and returns the value -1 in d0.
- `setup_video_system`: Sets up video hardware registers including DMA control and copper pointers, initializes color registers, and configures interrupt handlers for the graphics system.
- `frag_movem_addi_bsr_moveq_rts`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address (2 times in a row), then calls another routine, then restores saved registers from the stack, then loads 1 into d0, then returns.
- `copy_pixel_data`: Copies pixel data from multiple source locations to a destination buffer, processing 39 rows of 6 columns each with specific offset calculations.
- `copy_buffer_data`: Copies data from three different buffers to two output buffers, processing 40 rows of 39 bytes each with specific address increments.
- `initialize_color_registers`: Initializes multiple color registers by writing specific values to various memory locations with byte-swapped operations and incremental additions.
- `setup_interrupt_handler`: Sets up an interrupt server by configuring a structure with pointer values, then calls the system routine to register it as an interrupt handler.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `initialize_game_data`: Initializes game data structures by setting up pointers, performing comparisons, and configuring hardware registers including joystick status and audio volumes.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `manage_audio_sync`: Saves all general-purpose and address registers to the stack, increments a byte value at a fixed memory location, reads bytes from specific memory locations, compares them, and branches conditionally based on the comparison result.
- `update_audio_channels`: Updates audio channel registers based on object state data and movement codes, then processes audio period values for sound generation.
- `update_object_state`: Updates object position and state data based on input parameters and movement flags, then stores the resulting position and state information to global memory locations.
- `process_movement_code`: Processes a movement code from a structure, updates position data based on the code's value, and handles boundary checks.
- `store_position_data`: Copies a word value from a structure at offset 16 to another location at offset 6, then returns immediately without performing any other operations.
- `adjust_position_2`: Adjusts a position value based on movement parameters and boundary checks, updating the position and clearing movement flags when boundaries are exceeded.
- `adjust_position`: Adjusts a position value based on movement parameters and boundary checks, updating the position and clearing movement flags when boundaries are reached.
- `process_movement_data`: Processes movement parameters from a structure, calculates shifted values using lookup tables, and updates position data with addition or subtraction based on sign flags.
- `process_input_data`: Reads input parameters from a structure and updates position or state data based on control codes, with specific handling for joystick/mouse input and bit manipulation.
- `copy_low_nibble`: Copies the lower four bits of a byte value from offset 3 of a structure to offset 18 of the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_initialize_game`: Loads game data into memory using AmigaDOS file operations, initializes custom chip registers for display (DMA control, coprocessor lists), sets up interrupt handlers, and enters a main loop that polls CIAA port bits and joystick input while copying pixel and buffer data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_byte_blocks_backward`: Saves all registers, computes a base address from a global table entry multiplied by four plus four, then copies d0 bytes backward one at a time from a source pointer to a destination offset 256 bytes ahead.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_initialize_game`: Loads game data into memory using AmigaDOS file operations, initializes custom chip registers for display (DMA control, coprocessor lists), sets up interrupt handlers, and enters a main loop that polls CIAA port bits and joystick input while copying pixel and buffer data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_byte_blocks_backward`: Saves all registers, computes a base address from a global table entry multiplied by four plus four, then copies d0 bytes backward one at a time from a source pointer to a destination offset 256 bytes ahead.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_initialize_game`: Loads game data into memory using AmigaDOS file operations, initializes custom chip registers for display (DMA control, coprocessor lists), sets up interrupt handlers, and enters a main loop that polls CIAA port bits and joystick input while copying pixel and buffer data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_process_buffer_blocks_2`: Copies bytes backward from a source buffer to a destination offset by 512 in a loop driven by a global count, calls a helper with the midpoint and base of that block, then repeats the same backward copy for a second block indexed by a3 times 4 plus 4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_process_data_twice`: Copies two data blocks backward using loop counters from global variables, calling helper routines after each copy, then invokes a function through a pointer loaded from a global table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_and_dispatch_callback`: Copies bytes backward from a source address derived from a global table plus an offset in a3 into a destination buffer at another global table entry plus 512, for a count read from a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_backward_and_dispatch_callback`: Copies bytes backward from the buffer pointed to by a1 into a destination at an address in a2 plus 512, for a count in d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_from_d0_source_and_dispatch`: Copies bytes backward from a source address formed by adding a1 to the value in d0 into a destination buffer at a global address plus an offset in a2, then plus 512, for a count in d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_backward_and_dispatch_callback`: Copies bytes backward from the buffer pointed to by a1 into a destination at an address in a2 plus 512, for a count in d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_from_d0_source_and_dispatch`: Copies bytes backward from a source address formed by adding a1 to the value in d0 into a destination buffer at a global address plus an offset in a2, then plus 512, for a count in d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_backward_and_dispatch_callback`: Copies bytes backward from the buffer pointed to by a1 into a destination at an address in a2 plus 512, for a count in d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_hunk_type_codes_2`: Compares values against AmigaDOS hunk type code constants as part of executable loading or relocation logic, calling into the AmigaDOS library to perform the operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_hunk_relocation_table`: Iterates over hunk relocation entries by computing offsets relative to a base address, compares values against AmigaDOS hunk type codes, and zeroes global variables conditionally based on whether certain counts are zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_hunk_type_codes_2`: Compares values against AmigaDOS hunk type code constants as part of executable loading or relocation logic, calling into the AmigaDOS library to perform the operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_hunk_relocation_table`: Iterates over hunk relocation entries by computing offsets relative to a base address, compares values against AmigaDOS hunk type codes, and zeroes global variables conditionally based on whether certain counts are zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunks_and_init_game`: Iterates over hunk entries from an AmigaDOS file, relocating them into memory by writing target addresses and storing segment pointers into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segment_pointers`: Iterates over segments from a table in a3, calling a function through an offset of the library dispatch table pointed to by a6 for each segment, and stores computed pointer values (segment size times four plus eight) into a local stack area while writing sentinel values into global variables when a returned segment handle is null.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunks_and_init_game`: Iterates over hunk entries from an AmigaDOS file, relocating them into memory by writing target addresses and storing segment pointers into a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segment_pointers`: Iterates over segments from a table in a3, calling a function through an offset of the library dispatch table pointed to by a6 for each segment, and stores computed pointer values (segment size times four plus eight) into a local stack area while writing sentinel values into global variables when a returned segment handle is null.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segment_pointers_2`: Opens a file via an AmigaDOS library call, then iterates over hunk entries from a stack-provided parameter block, computing pointer tables for each hunk type (HUNK_CODE, HUNK_DATA) by multiplying the hunk count by four and storing base addresses into global variables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segment_entries`: Iterates over hunk table entries pointed to by a3, reading each entry's word value and testing bit 30 to determine whether it is an absolute or PC-relative reference.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_hunk_header_entries`: Iterates over multiple hunk entries from a table, calling a library function at offset -198 of a structure pointer for each one to retrieve segment information.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segments_from_file`: Repeatedly reads hunk segment entries from an open AmigaDOS file via a library call, writing each segment's size and destination address into a table of relocation records.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_hunk_header_entries`: Iterates over multiple hunk entries from a table, calling a library function at offset -198 of a structure pointer for each one to retrieve segment information.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_hunk_segments_from_file`: Repeatedly reads hunk segment entries from an open AmigaDOS file via a library call, writing each segment's size and destination address into a table of relocation records.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_hunk_header_chain`: Allocates memory blocks via a function pointer at offset -198 from a base register, writes hunk header words (type code a fixed address or size fields) into each block, and chains them together by storing the next-block pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunk_relocation_entries`: Allocates memory blocks via a library function pointer stored at offset -198 of a structure, writing hunk type codes (computed as a value times four plus eight) into each block header and storing long-word relocation addresses into the preceding block.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `relocate_hunk_segment_pointers`: Walks through hunk segments by calling an allocation function repeatedly, writing into each segment's first long word a size value computed as four times the current address plus eight, then storing the next segment's starting address divided by four as a relocation entry in the previous segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunks_and_run_main_loop`: Allocates memory hunks via a library call, writes size headers into each allocation, then processes a table of entries checking for type codes 1001, 1002 and 1003 to relocate pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunk_relocation_tables`: Loops multiple times, each time calling through a function pointer at offset -198 or -195 from a base in a6 to allocate memory blocks, writing a hunk-type header word (computed value times 4 plus 8) into each block, storing the next-block pointer as a longword address divided by 4 into the previous block's data area, and decrementing a counter in d6; on allocation failure it writes byte 115 to signal an error.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunks_and_run_main_loop`: Allocates memory hunks via a library call, writes size headers into each allocation, then processes a table of entries checking for type codes 1001, 1002 and 1003 to relocate pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunk_relocation_tables`: Loops multiple times, each time calling through a function pointer at offset -198 or -195 from a base in a6 to allocate memory blocks, writing a hunk-type header word (computed value times 4 plus 8) into each block, storing the next-block pointer as a longword address divided by 4 into the previous block's data area, and decrementing a counter in d6; on allocation failure it writes byte 115 to signal an error.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_hunks_and_run_main_loop`: Allocates memory hunks via a library call, writes size headers into each allocation, then processes a table of entries checking for type codes 1001, 1002 and 1003 to relocate pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_and_relocate_hunks`: Loops through hunk entries of an Amiga executable header, allocating memory via a library call for each hunk, copying hunk data into the allocated region, and writing relocation addresses.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_hunk_relocation_types`: Iterates over hunk entries comparing each entry's type word against AmigaDOS hunk type codes (HUNK_CODE, HUNK_DATA, HUNK_BSS, HUNK_RELOC32) to classify hunks, then calls a routine via a pointer at offset -210 of a base register for each classified group.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `resolve_hunk_relocation_types`: Scans a table of entries pointed to by a3, comparing the 16-bit value at offset 2 of each entry against AmigaDOS hunk type codes (1001 through 1004) in repeated loops, and calls a function via an offset from a6 when no matching type is found.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_hunk_relocations_and_launch`: Walks through hunk header entries checking type codes (HUNK_CODE, HUNK_DATA, HUNK_BSS, HUNK_RELOC32) and applies relocations by copying words from source to destination addresses.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_hunk_types_select_relocation`: Scans a table of 4-byte entries comparing the 16-bit value at offset 2 against AmigaDOS hunk type constants (1001 through 1004) to classify hunks, then stores a relocation target address into an output buffer and calls a library function via a pointer at offset -210 from a base register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_hunk_relocations_and_launch`: Walks through hunk header entries checking type codes (HUNK_CODE, HUNK_DATA, HUNK_BSS, HUNK_RELOC32) and applies relocations by copying words from source to destination addresses.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_hunk_relocations_init_display`: Scans a hunk table for entries whose type word matches 68000 branch or jump opcodes, calling an error-reporting function and writing a diagnostic code to a global flag if no matching entry is found.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_hunks_and_init_game`: Scans a table of four-byte entries checking each word for opcode values 1004 or 1003, calling an error-reporting function and writing an error code if validation fails.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_hunk_relocations_init_display`: Scans a hunk table for entries whose type word matches 68000 branch or jump opcodes, calling an error-reporting function and writing a diagnostic code to a global flag if no matching entry is found.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `main_game_loop_init`: Initializes video hardware, opens graphics library, sets up copper lists and DMA, then enters a polling loop waiting for a joystick button press before cleaning up and closing the library.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_game_loop`: Runs the main game loop: forbids tasks, opens a library, initializes color registers, game data, and interrupt handlers, sets up DMA and coprocessor pointers, copies pixel and buffer data, then enters a polling loop that checks for quit events or joystick input to trigger further screen updates while waiting for a specific bit in the CIAA port.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_move_lsr_movem_jmp`: Short code fragment that branches if the last result was not zero, then copies a0 to d0, then shifts d0 right by 2, then copies d0 to the memory at a4, then restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_move_lsr_movem_jmp`: Short code fragment that tests the memory at a0, then branches if the last result was not zero, then copies a0 to d0, then shifts d0 right by 2, then copies d0 to the memory at a4, then restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_addq_move_beq_subq_bne_bra`: Short code fragment that calls another routine, then adds 4 to a3, then copies the memory at a3 (advancing a3) to d0, then branches if the last result was zero, then copies d6 to d1, then calls another routine, then copies the memory at a3 (advancing a3) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_beq_addq_moveq_rts`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_addq_move_beq_subq_bne_bra`: Short code fragment that calls another routine, then adds 4 to a3, then copies the memory at a3 (advancing a3) to d0, then branches if the last result was zero, then copies d6 to d1, then calls another routine, then copies the memory at a3 (advancing a3) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_beq_addq_moveq_rts`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_from_table_loop`: Calls a fragment that tests d5 and conditionally increments d6, then advances a3 by four and loads a word count from the table.
- `frag_tst_beq_addq_moveq_rts_2`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `frag_movea_subq_bcs_adda`: Short code fragment that copies the memory at a5 to a1, then subtracts 4 from a1, then subtracts 1 from d1, then branches if the carry flag is set, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_addq_moveq_rts`: Short code fragment that branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `accumulate_word_entries_in_loop`: Calls a routine that decrements a 16-bit register until it wraps past zero, then enters a loop that reads a count from offset four of the structure in a3 and, while nonzero, calls another routine to get an addend and accumulates that value into successive word-sized entries starting at offset eight of the structure.
- `decrement_word_until_wrap_2`: Decrements a 16-bit register in a loop until it wraps past zero, then returns.
- `tiny_addq_rts_3`: Small routine of 2 instructions that adds 4 to a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_addq_moveq_rts_3`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_addq_moveq_rts`: Short code fragment that branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `accumulate_word_entries_in_loop`: Calls a routine that decrements a 16-bit register until it wraps past zero, then enters a loop that reads a count from offset four of the structure in a3 and, while nonzero, calls another routine to get an addend and accumulates that value into successive word-sized entries starting at offset eight of the structure.
- `decrement_word_until_wrap_2`: Decrements a 16-bit register in a loop until it wraps past zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 1 into d5, then returns.
- `accumulate_entries_with_fragment`: Calls a fragment that tests d5 and conditionally increments d6, then reads a count from offset four of the structure in a3 and loops while nonzero.
- `decrement_word_until_wrap_3`: Decrements a 16-bit register in a loop until it wraps past zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_addq_rts`: Small routine of 2 instructions that adds 4 to a1, then returns.
- `copy_and_shift_tile_row`: Copies a row of bytes from a source buffer pointed to by a0 into a destination buffer pointed to by a1, decrementing a counter each iteration.
- `frag_add_bne_move_addx_rts_2`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_addq_rts_2`: Small routine of 2 instructions that adds 4 to a1, then returns.
- `copy_fragments_to_buffer`: Iterates over fragment entries by calling helper routines that return source pointers, lengths, and type flags, then copies each fragment's bytes from a source pointer into a destination buffer pointed to by a1 while advancing both pointers.
- `frag_add_bne_move_addx_rts_3`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_bytes_with_count_loop`: Loops over d0 iterations, loading a byte from a table indexed by d0 into d2 and adding d1 to it, then copies bytes from the buffer at a0 to the destination at a1 in a loop controlled by d2.
- `frag_add_bne_move_addx_rts_4`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts_3`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns, then loads 4 into d0, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_table_entries_and_copy`: Subtracts 2 from d2, loads a byte from a table indexed by d0 into d4, calls a subroutine to accumulate a value, compares the result with a word from another table entry indexed by d1, and loops over d0 iterations.
- `frag_add_bne_move_addx_rts_5`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `accumulate_value_and_check_sign`: Clears d1, calls a subroutine to accumulate a value into d1 with extend, then decrements d4 by 1 and branches back if still non-negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_cmpa_bgt_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d2, then compares a2 with a1, then branches if the comparison was greater, then returns.
- `frag_add_bne_move_addx_rts_6`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `loop_call_and_decrement_counter`: Calls a subroutine in a loop, decrementing a byte counter in d4 each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_dbra_cmpa_bgt_rts`: Short code fragment that copies a location in the code to d2, then adds d1 to d2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d2, then compares a2 with a1, then branches if the comparison was greater, then returns.
- `frag_add_bne_move_addx_rts_7`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `accumulate_value_and_check_sign_2`: Clears d1, calls a subroutine to accumulate a value into d1 with extend, then decrements d4 by 1 and branches back if still non-negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_bne_move_addx_rts_8`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bgt_rts`: Short code fragment that compares a2 with a1, then branches if the comparison was greater, then returns.
- `frag_add_bne_move_addx_rts_9`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts_2`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_bne_move_addx_rts_8`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bgt_rts`: Short code fragment that compares a2 with a1, then branches if the comparison was greater, then returns.
- `frag_add_bne_move_addx_rts_9`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts_2`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.
- `check_flag_load_byte_set_two`: Sets data register d0 to 4, calls another routine and branches away if its carry flag is clear; otherwise enters a loop that decrements d0 until it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bsr_addx_subq_bpl_rts_4`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addx_rts`: Short code fragment that adds d3 and the extend flag to d3, then returns.
- `frag_moveq_bsr_addx_subq_bpl_rts_5`: Short code fragment that loads 0 into d1, then calls another routine, then adds d1 and the extend flag to d1, then subtracts 1 from d4, then branches if the last result was not negative, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_bytes_with_table_lookup`: Reads a byte from a table indexed by d2, doubles d2, calls a subroutine, then adds another table entry to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_bytes_against_table`: Adds two index values together, then scans forward through a table of signed bytes looking for a value that is not negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_cmpa_bgt_rts_2`: Short code fragment that copies the memory at a3 (advancing a3) to the memory at a1 (advancing a1), then loops back while counting down d0, then compares a2 with a1, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_suba_move_dbra_cmpa_bgt_rts`: Short code fragment that copies a1 to a3, then subtracts d1 from a3, then copies the memory at a3 (advancing a3) to the memory at a1 (advancing a1), then loops back while counting down d0, then compares a2 with a1, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpa_bgt_rts_2`: Short code fragment that compares a2 with a1, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `expand_run_length_bytes_2`: Copies bytes from an input to an output, expanding bytes that match a specific marker by reading a count and repeating that byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `expand_run_length_bytes_3`: Copies bytes from an input buffer pointed to by a1 to an output buffer at a0 until a0 reaches the end pointer in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `expand_run_length_bytes_loop`: Reads a byte from the input at a1, compares it against a marker in d0, and if equal reads a count byte followed by a data byte, writing that data byte into the output at a0 repeatedly using dbra on the count.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_until_match_expand`: Copies bytes from the input buffer at a1 to the output buffer at a0 until a0 reaches the end pointer in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmpa_bgt_rts`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then compares a2 with a0, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_cmpa_bgt_rts_3`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then loops back while counting down d2, then copies d1 to the memory at a0 (advancing a0) (2 times in a row), then compares a2 with a0, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmpa_bgt_rts`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then compares a2 with a0, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmpa_bgt_rts_2`: Short code fragment that copies d1 to the memory at a0 (advancing a0) (2 times in a row), then compares a2 with a0, then branches if the comparison was greater, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_game_loop_with_exit_check`: Saves all registers, calls an initialization routine and a secondary setup routine, then enters a loop that repeatedly calls another routine while testing the word at offset 142 of the structure in a6; when that word is nonzero it exits the loop, calls a cleanup routine, restores registers, and returns.
- `initialize_interrupts_and_tables`: Loads the Custom chip base address into a5 and clears a word at offset 36 of the structure in a6, then stores two table pointers into fields at offsets 104 and 108 of a sub-structure.
- `clear_counter_and_acknowledge_interrupt`: Saves all registers, clears a word at offset 156 of the structure in a6, then tests a word at offset 36.
- `handle_cia_keyboard_scan`: CIA-A interrupt handler that checks for a keyboard interrupt via bit 3 of the interrupt control register, reads the serial data register, enables shift-key scanning by setting bit 6 of the CIA-A control register, then loops 60 times writing zero to the serial data register to strobe the keyboard matrix.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15359 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `reset_game_state_and_initialize_level`: Clears multiple word fields within the game state structure at offsets 46, 48, 52, 54, 142, 158, and 166, and initializes timers at offsets 40, 42, 44, and 160 to specific constants.
- `initialize_and_compare_nibble_arrays`: Contains multiple code paths: one increments each BCD nibble of d0 by one with rollover; another fills 30 words starting at an absolute address with 4095 and writes pattern data into a second buffer using a loop of 4 iterations.
- `load_level_from_text`: Reads 140 lines of text data, parses each non-space character as a column offset and a corresponding digit from a parallel buffer to compute two memory addresses, then writes those addresses into the display structure at offsets 80 and 84 five times with increasing increments while waiting for the bitris busy flag to clear.
- `frag_tst_bne_btst_beq_cmpi_bcs_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 41, then branches if the carry flag is set, then copies 1 to the memory at an offset from a6, then returns.
- `frag_tst_bne_btst_beq_cmpi_bcs_move_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 54, then branches if the carry flag is set, then copies 1 to the memory at an offset from a6, then returns.
- `frag_lea_move_add_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a6 to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a0 to the memory at an offset from a6, then returns.
- `frag_moveq_ori`: Short code fragment that loads 8 into d4, then merges 8 into the memory at a0 (3 times in a row), then does the same 3 steps again, then merges 8 into the memory at a0.
- `advance_and_shift_scroll_table`: Increments a word counter at offset 54 of the structure in a6, wrapping to zero when it reaches 7.
- `initialize_sprite_data_tables`: Fills five separate global memory regions with structured data using loops: two blocks of 32 entries each copy word values from embedded source tables interleaved with incrementing offsets, and three other blocks write pairs of computed words (offsets and packed constants) into eight-word records.
- `decrement_timer_or_fill_table`: If a word at offset 160 of the structure in a6 is non-negative, it decrements that counter and returns.
- `initialize_object_from_base_address`: Reads a long from offset 12 of the structure in a6, adds 480 to it, and if bit 14 of the byte at offset 2 of the structure in a5 is clear, stores that result at offsets 84 and 88 of a5 while clearing several other fields in a5 (offsets 102, 66, 64 set to zero or constants 256 and 6612).
- `initialize_object_and_scale_table`: Adds 4638 to a long at offset 12 of the structure in a6 and stores it into two fields of the object in a5 (offsets 80 and 84), sets several other fields to constants, then separately loops over a local table reading a count and scaling each group of four words by subtracting fixed values and shifting left by 4.
- `update_timers_with_wraparound`: Manages three word counters in the structure pointed to by a6: decrements a counter at offset 42 by 50 (clamping at zero), increments a counter at offset 46 by 2 (wrapping at 360), and when both are zero subtracts a value from offset 50 into offset 48, adding 360 on borrow, then if the result is zero clears offset 50 and sets offset 52 to 1.
- `project_points_with_perspective_divide`: Reads a count from a local table, then loops that many times performing fixed-point matrix multiplication on coordinate pairs using sine and cosine values indexed by a counter in the structure at a6.
- `compute_bitmask_and_fill_object_fields`: Calls another routine to obtain two coordinate pairs from an index list, computes the bounding box between them, derives a bitmask by XOR-ing nibbles of the first coordinate, and builds a control word with orientation bits.
- `reset_object_fields_to_defaults`: If bit 14 of the byte at offset 2 of the structure in a5 is clear, it writes several default values into fields of that object: -1 as a word at offset 114, -1 as a long at offset 68, 40 as words at offsets 96 and 102, and -32768 as a word at offset 116.
- `frag_move_tst_bne_rts`: Short code fragment that copies 64 to a fixed memory address, then copies 65535 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `reset_state_and_run_level_loop`: Clears multiple global word variables and fields at offsets 170, 172, 174, and 86 of the structure in a6, sets audio register pointers to a fixed address and volume to 34528, then enters a loop that waits for a flag at offset 96.
- `process_keyboard_input_buffer`: Reads a byte from offset 184 of the structure in a6 and compares it against characters 'A', 'F', 'D', and 'C' as well as a null-terminated lookup table.
- `oscillate_value_with_direction_flag`: Reads a word at offset 172 of the structure in a6 and adds or subtracts 273 depending on a direction flag at offset 174.
- `swap_directional_global_pairs`: Reads a word from offset 172 of the structure in a6 into d0, then tests flags at offsets 88 and 90 to set or clear a toggle at offset 170.
- `initialize_display_from_char_data`: Loops 100 times reading character codes from two byte tables, skipping entries equal to 32.
- `increment_display_buffers_in_loop`: Loops 16 times, each iteration calling another routine three times then processing 32 words from an absolute address table and 8 additional words at separate addresses, passing each through a transformation routine and storing the result back.
- `increment_bcd_nibbles_with_rollover`: Takes a 16-bit value in d0 and increments each of its three BCD nibbles (low, middle, high) by one, wrapping any nibble that was already at 15 back to zero.
- `populate_global_word_tables`: Fills three global memory regions with structured word data using loops.
- `run_main_game_loop_2`: Initializes game state variables including setting a phase counter to 5 and loading data pointers, then enters a persistent loop that processes game logic based on multiple state flags at offsets 136, 124, 140, and 88 of the structure in a6.
- `randomize_global_word_tables`: Loops 16 times, each iteration calling a random-number routine three times and then transforming 32 pairs of 16-bit words at two global tables (offset by 4 bytes apart) plus 12 additional scattered global words through that routine.
- `increment_bcd_nibbles_duplicate`: Takes a 16-bit value in d0 and increments each of its three BCD nibbles (low, middle, high) by one, wrapping any nibble already at 15 back to zero.
- `initialize_display_grid_layout`: Copies 7 bytes from one table to another, converts two words from the structure in a6 to BCD digits via a subroutine and stores them into a display buffer.
- `clear_structure_word_fields`: Clears fourteen 16-bit fields at specific offsets (76, 78, 82, 80, 98, 118, 116, 84, 124, 138, 136, 140, and 148) within the structure pointed to by a6 by storing zero to each.
- `initialize_chip_memory_tables_and_clear`: Populates four chip memory tables: two loops of 32 entries each write incrementing word offsets paired with values from a PC-relative data table, one loop of 8 entries writes stride-4 word pairs with addresses derived from a global base incremented by 104 per iteration, and one loop of 4 entries writes stride-4 word pairs with addresses incremented by 10240 per iteration.
- `copy_tile_map_rows_pairwise`: Calls another routine once, then loops 52 times copying bytes from a tile map table using indices that start at 0 and 103 respectively, passing each byte and its index to a tile-copy subroutine.
- `frag_lea_moveq_move_lsl_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 left by 7, then adds d0 to a0, then loads 127 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_tile_block_between_buffers`: Computes source and destination addresses from two coordinate words in d0 and d1 using division by 13 and multiplication constants, then copies a block of data.
- `set_flag_and_decrement_counter`: Checks that a word at offset 156 of the structure in a6 is zero, that bit 0 of a byte at offset 5 of the structure in a5 is clear, and that a byte at offset 6 is at least 233.
- `advance_timed_table_entry`: Decrements a countdown word at offset 110 of the structure in a6 and returns if still positive.
- `compute_coordinates_from_grid_position`: If a word at offset 116 of the structure in a6 is zero, multiplies the words at offsets 112 and 114 by 24 respectively, adds constants 132 and 41 to each product, and stores the results at offsets 68 and 72 of the same structure.
- `initialize_position_state_fields`: Stores 14 at offset 64 and 3 at offset 84 of the structure in a6, then computes two screen positions by multiplying values at offsets 76 and 78 by 24 and adding constants 132 and 41 respectively, storing results at offsets 68 and 72.
- `decrement_direction_timer_flags`: Checks four direction flag words at offsets 88 through 94 of the structure in a6; if all are zero it decrements a counter at offset 80 and returns early, otherwise it resets that counter to 5 and clears each active direction flag while adjusting corresponding movement counters at offsets 76 and 78 within bounds.
- `check_and_collect_special_tile`: Checks a state word at offset 96 of the structure in a6, returning early if zero.
- `place_special_tile_on_grid`: Checks flags at offsets 118 and 96 of the structure in a6, returning early if conditions are not met.
- `process_tile_state_machine`: Implements a multi-state machine for tile interaction on a 13-column grid, reading tile data from a lookup table at computed row-major indices.
- `reset_fields_and_shift_pair_values`: Stores d0 into four consecutive words at offsets 100, 102, 104, and 106 of the structure in a6.
- `reset_four_fields_and_swap_pairs`: Stores d0 into four consecutive words at offsets 100, 102, 104, and 106 of the structure in a6.
- `clear_fields_and_configure_state`: Stores d0 into four consecutive words at offsets 100, 102, 104, and 106 of the structure in a6.
- `advance_dialogue_step`: Decrements a countdown at offset 128 of the structure in a6; if still positive it returns, otherwise it reloads the counter to three and reads a word from a table indexed by a step counter at offset 126.
- `decrement_packed_bcd_counters`: If the word at offset 128 of the structure in a6 equals 16 it clears the word at offset 124 and decrements a global byte; otherwise it loops over 4 words starting at an absolute address, extracting three 4-bit BCD nibbles from each word and decrementing any nonzero nibble by its place value (1, 16, or 256), then increments the word at offset 128.
- `update_counters_and_scan_grid_slots`: If a counter at offset 134 of the structure in a6 equals 10 it increments a second counter at offset 136, resets the first, then loops up to 8 times scanning pairs of byte tables for a valid grid position using index masking with 7 and sign checks; if found it stores coordinates into offsets 112 and 114.
- `decrement_counters_advance_phase`: If the word at offset 134 of the structure in a6 equals 16 it increments a counter at offset 140, cycles a direction field at offset 84 modulo 4, and clears the word at offset 134; otherwise it loops over 4 words at an absolute address decrementing each nonzero BCD nibble by its place value (1, 16, or 256) and then increments the word at offset 134.
- `update_counters_from_reference`: If the word at offset 134 of the structure in a6 equals 32 it clears words at offsets 136 and 140; if less than 15 it adds 273 to each of 4 words at an absolute address; otherwise for each of those 4 words it compares three BCD nibbles against a reference table indexed by the direction field at offset 84, decrementing any nibble that differs from its reference counterpart.
- `advance_grid_cursor_and_trigger`: Tests the word at offset 152 of the structure in a6; if non-negative it decrements that counter and returns.
- `pack_and_copy_tile_coordinates`: Reads two pairs of coordinate words at offsets 68/72 and 70/74 from the structure in a6, packs each pair (with an optional offset of 16 added to the first word) via a subroutine call, and stores the resulting packed values into eight pairs of global word variables.
- `pack_coordinates_into_bitfield`: Takes two input words in d0 and d1 and packs selected bits into d2 and d3: d2 receives the right-shifted d0 with d1 shifted left by 8 OR-ed in, while d3 receives bit 0 of d0, bits extracted from d1 at positions 6-7 and 8-9 plus an additional bit after adding 24 to d1, and finally sets bit 7 of d3.
- `frag_move_mulu_lea_adda_moveq_addq_dbra`: Short code fragment that copies the memory at an offset from a6 to d0, then multiplies d0 by 10 (unsigned), then loads the address of a location in the code into a0, then adds d0 to a0, then loads the address of a fixed memory address into a1, then loads 4 into d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `read_joystick_button_states`: Clears five direction flag words at offsets 88 through 96 of the structure in a6, then reads a 16-bit input value from offset 12 of the structure in a5 and tests individual bits to set specific flags; it also reads CIAA_PRA and sets the fire-button flag at offset 96 when bit 7 is clear.
- `convert_byte_to_bcd_digits`: Takes a byte value in d0, looks up its high and low nibbles in two separate PC-relative tables to get BCD-encoded values, adds them with abcd adjustment, then converts the result into two ASCII digit characters (adding 48) placed in d1 and d2.
- `load_display_data_from_table`: Stores 8 at offset 150 and 1 at offset 212 of the structure in a5, calls a polling subroutine, then uses d0 as an index to load a long from offset 208 and three words from offsets 212, 216, and 214 of the structure via four lookup tables.
- `poll_port_and_run_frame_updates`: Loops up to five times reading a byte at offset 6 of the structure in a5 (CIAA_PRA) until it changes, then calls several subroutines for display list initialization, chip table setup, and audio reset.
- `initialize_display_list_entries`: Loops 20 times reading character data from two tables to compute source and destination addresses for five display rows each iteration, writing copper-move values (1025) and address pointers into fields of the structure in a5 at offsets 80, 84, and 88 while advancing through a bitplane display list.
- `update_first_display_table_block`: Loops 16 times, each iteration calling a routine three times then processing 32 consecutive 16-bit entries starting at a global table address by reading each word, passing it through a BCD-increment helper, and writing the result back with a stride of 4 bytes.
- `increment_bcd_nibble_with_rollover`: Takes a 16-bit value in d0 and increments each of its three BCD nibbles (bits 0-3, 4-7, 8-11) by one, rolling over to zero if the nibble was already fifteen.
- `initialize_chip_tables_and_run_frame`: Populates three chip memory tables: a loop of 32 entries writes incrementing word offsets paired with values from a PC-relative data table, a loop of 8 entries writes stride-4 word pairs with fixed high and low words, and a loop of 4 entries writes stride-4 word pairs with addresses incremented by 10240 per iteration.
- `initialize_display_list_pointers_for`: Loops 240 times, reading two byte tables via PC-relative addresses to compute a source address (offset by subtracting 30 and 48 respectively, scaled) and a destination address (using division by 20 for row/column layout).
- `update_second_display_table_block`: Identical structure to R1 but operates on a different global table base address, processing 32 entries with a stride of 4 bytes through its own BCD-increment helper subroutine.
- `increment_bcd_nibble_with_rollover_2`: Identical logic to R1: takes a 16-bit value in d0, independently increments each of its three BCD nibbles by one with rollover at fifteen, then OR-combines the three nibbles and returns the result in d0.
- `populate_chip_memory_word_tables`: Writes word pairs (an incrementing offset and a value from a table) into chip memory starting at address a fixed address for 32 entries, then writes four-word groups with computed offsets and constants to a fixed address for 8 iterations, and finally writes another pattern of offsets and values to a fixed address for 5 iterations, incrementing a base value by 10240 each time.
- `save_hardware_state_and_disable`: Calls FindTask on the current task, waits for and retrieves a message if one is pending, then calls Forbid.
- `restore_hardware_registers_and_reply`: Disables all interrupts and DMA by writing 32767 to INTENA, INTREQ, DMACON, and ADKCON, then restores saved register values from the global structure back into those custom registers and CIAA_CRA/CIAA_SDR. It opens a library to read a coprocessor list address into COP1LCH, clears COP2LCH, closes the library, and if a message was previously retrieved it calls Forbid, ReplyMsg, then Permit.
- `initialize_level_geometry_and_hardware`: Parses 31 level descriptors from a data structure pointed to by a0, extracting tile-map pointers, dimensions, and sprite counts into a global table.
- `reset_audio_channels_and_copy_pointer`: Clears a word at offset 36 of the structure pointed to by a6, writes 15 to offset 150 and 8192 to offset 154 in the custom register base (a5), clears words at offsets 168, 184, 200, and 216 in a5, and copies a long value from a PC-relative address into offset 120 of the structure reached via offset 8 of the global pointer.
- `update_scroll_and_transform_entries`: Increments a global scroll offset clamped to 64, decrements a frame counter, then iterates over four descriptor entries computing scaled values via a jump table and storing results into output structures at offsets 160, 176, 192, and 208 of the base in a5.
- `handle_vblank_interrupt_and_advance`: An interrupt handler (returns with rte) that reads CIAB_ICR to acknowledge the interrupt, writes 25 to CIAB_CRA, restores DMACON from a saved global value, clears the audio interrupt request bit in INTREQ, and advances a pointer at offset 120 of a global structure by 56 bytes.
- `handle_audio_interrupt_reload_dma`: An interrupt handler (returns with rte) that reads CIAB_ICR to acknowledge the interrupt, then loads AUD0LCH, AUD0LEN, AUD1LCH, AUD1LEN, AUD2LCH, and AUD2LEN from a table.
- `initialize_structure_from_event_data`: Reads two bytes from the data in a6 as an event index and a sub-index, then indexes into a 32-byte-per-entry table to copy fields (offsets 12, 6, 10, 36, 40) into the structure at a4.
- `unpack_sprite_entry_fields`: Reads a type byte and an index byte from the structure in a6, storing the type as a word at offset 0 of the structure in a4.
- `copy_clipped_block_with_offset`: Reads a byte at offset 3 of the data in a6, shifts it left by 7 to form a pixel or byte offset in d6, then indexes into a source table using d0.
- `copy_structure_fields_from_source_block`: Reads a sequence of words and longs from a source block pointed to by a0, writing them into fields at offsets 12, 4, 6, 10 of the structure in a4 and copying a long from a0 into a3.
- `copy_block_with_offset_and_clear`: Clears the long at offset 14 of the structure in a4, then tests the sub-index byte d1 and branches out if zero.
- `copy_record_from_source_buffer`: Advances a source pointer by two bytes, copies four bytes from it into the structure pointed to by a3, then copies a word from offset 4 of the source to offset 4 of that structure.
- `frag_subq_add_move_lsl_movea_bra`: Short code fragment that subtracts 1 from d1, then adds d1 to d1, then copies the memory at a4 to d0, then subtracts 1 from d0, then shifts d0 left by 5, then copies an indexed entry from a1 to a1, then copies an indexed entry from a1 to the memory at an offset from a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `initialize_structure_and_set_next_event`: Reads an event index byte from offset 0 of the data in a6 and a sub-index from offset 1, stores the event index at offset 0 of the structure in a4, then indexes into a 32-byte table to copy fields at offsets 12, 6, 10, 36, 40.
- `dispatch_event_or_reset_state`: Tests a word at offset 16 of the structure in a4; if nonzero it branches to a jump table indexed by a byte at offset 2 of the data in a6, after first calling another routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpi_bls_moveq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_tst_bne_moveq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then tests d0, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_addi_addq_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds 63 to d0, then copies d0 to the memory at an offset from a2, then adds 1 to the memory at an offset from a2, then returns.
- `update_structure_pointer`: Checks bit 7 of a byte at offset 3 of a structure in a6; if set, it writes 128 to offset -1 of a structure in a2, calculates a new long value based on a table and stores it at offset 518 of a2, writes 63 to offset 526 of a2, and increments a 16-bit value at offset 4 of a2.
- `compute_scaled_values_for_four_entries`: Repeatedly processes four entries by loading a source descriptor pointer, calling a helper to compute a value, dispatching through a jump table indexed by a byte at offset 4 of the descriptor, multiplying the result by a hardware register value and shifting right by 6, then storing the scaled word at successive offsets (168, 176, 192) in the area pointed to by a5.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_lsr_add_lea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then adds d0 to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `process_overflow_and_pointer`: Checks a value, adds two bytes together, and if an overflow occurs, updates a pointer and modifies a value at that pointer.
- `frag_move_moveq_and_bne_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then branches if the last result was not zero, then returns.
- `advance_step_and_latch_entry`: Advances a step counter and, when it reaches the value passed in a data register, copies a table entry into the output pointer and sets a bit in a shared flag word.
- `load_table_data`: Loads a byte from offset 5 of a structure in a4, masks it with 15, loads a 16-bit value from offset 18 of the same structure, increments it, and compares it with the masked byte.
- `frag_move_moveq_and_addq_cmp_blt_clr_rt`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then compares d1 with d0, then branches if the comparison was less, then clears the memory at an offset from a4 (2 times in a row), then returns.
- `lookup_sprite_frame_data`: Checks that byte 5 of the structure in a4 is nonzero, then reads a byte from a lookup table indexed by a word at (a2) to select one of three paths.

### Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy#unpacked

- `initialize_video_system`: Initializes video hardware registers including DMA control and copper pointers, sets up color registers, and configures interrupt handlers for the graphics system.
- `frag_movem_addi_bsr_moveq_rts_2`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address (2 times in a row), then calls another routine, then restores saved registers from the stack, then loads 1 into d0, then returns.
- `copy_pixel_rows`: Processes 6 rows of pixel data, copying 39 columns per row from a source table to a destination buffer with calculated offsets, then updates a global pointer.
- `copy_buffer_data_2`: Copies data from three different buffers to two output buffers, processing 40 rows of 39 bytes each with specific address increments.
- `initialize_color_registers_2`: Writes specific 16-bit values to multiple global variables using byte-swapped operations and incremental additions based on an initial value.
- `setup_interrupt_handler_2`: Sets up an interrupt server by configuring a structure with pointer values, then calls the system routine to register it as an interrupt handler.
- `call_rem_int_server_2`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `initialize_audio_data`: Initializes audio data structures by copying a pointer to a buffer into a global variable, then sets up a loop to clear and populate memory locations with pointers from a table based on a counter value.
- `mt_end_2`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_registers_2`: Updates audio period registers based on structured data and global state, with conditional logic affecting different audio channels.
- `update_orb_audio`: Processes orb state data based on input values, performs table lookups, updates position and related registers, and handles conditional operations.
- `update_orb_state`: Processes orb state data based on input values, performs table lookups, updates position and related registers, and handles conditional operations including hardware register updates.
- `update_position`: Updates position and state data based on input values and performs conditional operations including table lookups and hardware register updates, then returns.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_state_entry`: Reads a value from a table using an index derived from a structure field, stores the result in another structure field, and performs conditional updates to global variables based on the value read.
- `update_audio_registers`: Updates audio hardware registers with values from a table, modifies a global counter, and performs conditional logic based on byte values to control audio playback parameters.
- `load_and_compare_value`: Loads a word value from a structure, masks it to 12 bits, and branches based on the result.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `calculate_division_result`: Loads a byte value from memory, divides it by 3 using signed division, swaps the word result, and compares it with zero or two to determine branch targets.
- `frag_moveq_move_and_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `lookup_and_compare`: Calculates an address using a multiplier and offset, then performs a loop to compare values at that address with another value, storing the result when a condition is met.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrease_value_with_limit`: Decreases a value in a structure with masking and comparison against a limit, then stores the result back to another location in the structure.
- `increase_value_with_limit`: Increases a value in a structure with masking and comparison against a limit, then stores the result back to another location in the structure.
- `update_position_value`: Loads a word value from a table based on a calculated offset, compares it with a masked value from a structure, and updates a position field in the structure when certain conditions are met.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `adjust_and_clamp_value`: Adjusts a value in a structure based on another value, clamps it to a maximum limit, and updates a global variable with the result of a table lookup operation.
- `subtract_and_clamp_offset`: Subtracts the low word of d0 from the word at offset 16 of the structure in a6, and if that value is at or below the word at offset 24 it copies offset 24 into offset 16 and clears offset 24.
- `combine_byte_values`: Combines nibble values from different locations in a structure using bitwise AND and OR operations, then stores the combined result back to the structure.
- `calculate_shifted_value`: Processes byte values from a structure to calculate a shifted and masked result, then uses conditional logic to determine the final output value based on comparison results.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_and_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `frag_sub_move_lsr_and_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a6, then returns.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `calculate_accumulate`: Processes input data through bitwise operations and table lookups, performs arithmetic calculations with shift operations, and accumulates results into a destination value while applying boundary constraints.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `calculate_and_accumulate`: Loads a byte value from memory, multiplies it by a shifted value, shifts the result right by 6 bits, and accumulates the result into another memory location with conditional addition.
- `clamp_and_accumulate`: Clamps a calculated difference to a maximum value, stores it, and accumulates a shifted byte value into another memory location.
- `update_counter_with_threshold`: Loads a byte value from a structure, performs conditional operations based on that value, and updates a counter with the result of arithmetic operations.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `accumulate_and_limit`: Reads a byte value, shifts it right by four bits, adds it to another byte in the structure, and limits the result to a maximum value using conditional branching.
- `frag_moveq_move_and_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `decrement_and_store_byte`: Reads a byte from offset 3 of the structure in a6, subtracts one from it, and stores the result in a global byte, then clears two subsequent global bytes.
- `clamp_byte_and_store`: Reads a byte from offset 3 of the structure in a6, clamps it to a maximum of sixty-four, stores the clamped value as a byte at offset 19 of that structure, and stores it as a word at offset 8 of a structure in a5.
- `update_and_store_value`: Processes a byte value by shifting and masking its bits, performs arithmetic operations, and stores the result in a global variable with conditional checks.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `process_state_entry`: Reads a nibble from a structure byte at offset 2, uses it as an index to select and execute different code paths, then returns.
- `process_state_machine`: Reads a nibble from offset 3 of a structure, uses it as an index to select and execute different code paths, then returns.
- `frag_move_and_asl_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 1, then shifts d0 left by 1, then masks a fixed memory address with 253, then merges d0 into a fixed memory address, then returns.
- `replace_low_nibble_at_offset`: Clears the low nibble of the byte at offset 31 of a6 and replaces it with the low nibble of the byte at offset 3 of a6.
- `replace_low_nibble_at_offset_2`: Clears the low nibble of the byte at offset 30 of a6 and replaces it with the low nibble of the byte at offset 3 of a6.
- `store_low_nibble_at_offset`: Stores the low nibble of the byte at offset 3 of a6 into the byte at offset 18 of the same structure, then returns.
- `check_and_update_counter`: Checks a byte value at offset 34 of the structure in a6, decrements it if non-zero, and updates two global variables based on the result.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_and_lsl_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then returns.
- `conditionally_write_dma_control`: Tests the low nibble of the byte at offset 3 of the structure in a6 and a global variable modulo that nibble; when the checks pass it writes the DMA control register from offset 20, delays with two countdown loops of 300 iterations, sets bit 15 of the value and writes it again, then copies longwords from offsets 4 and 14 into the structure pointed to by a5.
- `frag_tst_bne_moveq_move_and_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_and_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_and_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_and_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_and_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_and_lsl_andi_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `process_sprite_entry`: Reads a nibble from a structure byte, uses it as an index to add a value from a table to another structure byte, clears that byte if its high bit is set, and updates pointers based on comparisons.

### Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB#unpacked

- `run_game_loop_with_exit_check_2`: Saves all registers, calls an initialization routine and a secondary setup routine, then enters a loop that repeatedly calls another routine while testing the word at offset 142 of the structure in a6; when that word is nonzero it exits the loop, calls a cleanup routine, restores registers, and returns.
- `set_up_interrupt_vectors_and_coprocessor`: Loads the custom chip base address into a5 and a PC-relative data area into a6, clears a word at offset 36 of that data area, loads a pointer from offset 8 of it into a4, stores two code addresses into fields at offsets 104 and 108 of the structure in a4, writes the value 49256 to offset 154 of the custom chip registers (enabling interrupts), then branches to another routine.
- `handle_vblank_interrupt_request`: Saves all registers, loads the custom chip base address into a5 and a PC-relative data area into a6.
- `read_cia_keyboard_data`: Saves registers, checks bit 3 of the CIAA interrupt control register; if set it reads the CIAA serial data register, sets bit 6 of the CIAA control register A, then loops 60 times clearing the serial data register to clock in bits.
- `frag_move_lea_clr_dbra_rts_2`: Short code fragment that copies 15359 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_game_state_and_display`: Clears multiple word fields in the game state structure (offsets 46, 48, 54, 158, 166, 52, 142) and sets initial values at offsets 50, 40, 42, 44, and 160, then calls several subroutines to load graphics and configure the display.
- `initialize_display_and_compare_buffers`: Begins with an inline nibble-increment helper that adds one to each 4-bit nibble not already at its maximum value.
- `load_text_grid_and_set_bitmaps`: Clears counters at offsets 162 and 164 of the structure in a6, then loops over 140 characters from two input buffers (a text table via offset 16 and an attribute table via offset 20), skipping spaces.
- `set_flag_on_joystick_threshold`: Tests a word at offset 156 of the structure in a6; if nonzero it returns.
- `set_flag_on_second_joystick_threshold`: Tests a word at offset 156 of the structure in a6; if nonzero it returns.
- `frag_lea_move_add_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a6 to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a0 to the memory at an offset from a6, then returns.
- `advance_scroll_offset_with_wrap`: Increments a word counter at offset 54 of the structure in a6 and wraps it to zero when it reaches 7.
- `initialize_sprite_position_tables`: Fills several global sprite or object tables using loops: two blocks of 32 entries each are populated with incrementing word values starting at 384 paired with data from a source table, another block of 7 entries is filled with pairs starting at 288 and a fixed pattern, and two more blocks of 4 entries each receive position and pointer data with a stride of 5120.
- `decrement_timer_and_update_scroll_table`: Tests a word at offset 160 of the structure in a6; if non-negative it decrements that counter and returns.
- `initialize_object_state_fields`: Computes a value by adding 480 to the long at offset 12 of the structure in a6 and stores it at offset 84 of the structure in a5, unless bit 14 of the byte at offset 2 of a5 is set.
- `initialize_object_and_scale_tables`: Computes a value by adding 4638 to the long at offset 12 of the structure in a6 and stores it at offsets 78 and 82 of the structure in a5, sets the long at offset 66 to -1, clears words at offsets 98 and 100, stores 2544 at offset 62 and 18 at offset 64, and writes 6612 at offset 86, unless bit 14 of the byte at offset 2 of a5 is set.
- `decrement_animation_frame_counters`: Loads 360 into d0 and checks the word at offset 40 of the structure in a6; if nonzero it subtracts 50 from that word, clearing it when negative.
- `project_points_to_screen`: Projects an array of 3-word entries (read from a source pointer, count taken from offset 46 of the structure in a6) through a perspective divide using two lookup tables indexed by a mode value at offset 46 or 48 of the structure, writing each projected pair of screen coordinates to a destination buffer.
- `process_pair_coordinates_and_update_state`: Reads pairs of coordinate words from a table indexed by offsets from a data stream, computes a bitmap address and a direction bitmask from the coordinates, then stores the resulting pointer, control word, and size fields into the structure at a5 after XORing a bit pattern into the computed bitmap location.
- `reset_state_fields_on_flag`: Tests bit 14 of a byte at offset 2 in the structure pointed to by a5, and if clear, writes -1 as a word at offset 72, -1 as a longword at offset 68, 40 as words at offsets 96 and 102, and -32768 as a word at offset 116.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies 64 to a fixed memory address, then copies 65535 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `reset_state_and_verify_display`: Clears ten global word variables and several fields at offsets 86, 170, 172, and 174 of the structure in a6, initializes audio pointers and a volume value in the structure in a5, then calls multiple subroutines.
- `process_text_field_input`: Processes keyboard input for an eight-character text field stored at offset 176 of the structure in a6, using a lookup table to map key codes to characters and writing them into the buffer.
- `cycle_counter_with_direction`: Reads a word counter at offset 172 in the structure pointed to by a6 and a direction flag at offset 174.
- `distribute_counter_to_global_pairs`: Reads a word from offset 172 in the structure pointed to by a6 and selects between two pairs of global word variables based on flags at offsets 88, 90 and 170.
- `initialize_display_from_map_data`: Loops 100 times reading a character from a map table and a digit from a second table, computes source offsets for two graphics tables using the character index and row/column arithmetic (modulo 20, multiply by 640 and 1904), then stores computed pointers at offsets 80 and 84 in the structure pointed to by a5 and writes the value 1025 as a word at offset 88.
- `randomize_tables_and_initialize_state`: Loops 16 times, each iteration calling a random-number routine three times then stepping through 32 word entries in two global tables and replacing each with its incremented-nibble value via another subroutine; after the loop it calls a reset routine, stores pointers and constants into the structure at a5, and runs a final countdown loop that repeatedly draws random values until one is below 273.
- `increment_non_f_nibbles`: Takes a 16-bit value in d0 and increments each of its three nibble fields (bits 0-3, 4-7, 8-11) by one unless the field already equals 15, then ORs the three results together and returns the combined value in d0.
- `populate_display_list_tables`: Fills three global display-list tables using dbra loops.
- `run_main_game_loop_3`: Initializes game state by setting flags at offsets 38, 150, and 154 of structures in a6 and a5, clearing counters, and calling several setup routines.
- `randomize_second_table_set_and_init`: Similar to R2 but operates on two interleaved global tables starting at different base addresses; loops 16 times calling a random routine three times per iteration, then steps through 32 paired word entries and 12 additional standalone words replacing each with an incremented-nibble transform, followed by the same pointer-store and countdown initialization sequence into the structure at a5.
- `increment_non_f_nibbles_copy`: Takes a 16-bit value in d0 and increments each of its three nibble fields (bits 0-3, 4-7, 8-11) by one unless the field already equals 15, then ORs the three results together and returns the combined value in d0.
- `build_display_list_from_grid_data`: Copies 7 bytes from one table to another, converts two BCD values from the structure at a6 into ASCII digits stored in a buffer, then loops 40 times computing source addresses for character and color data from the grid using row-column division by 20, and writes display-list move commands with those addresses into a command buffer while updating pointer fields at offsets 80 and 84 of the structure at a5.
- `clear_multiple_state_words`: Clears fourteen 16-bit fields scattered across the structure pointed to by a6, writing zero to offsets 76, 78, 80, 82, 84, 98, 116, 118, 124, 136, 138, 140 and 148, then returns.
- `initialize_bitfield_and_sprite_tables`: Populates four sets of global tables with incrementing word offsets and source addresses using loops of 32, 7, and 4 iterations respectively, then stores constant pattern words at several fixed global offsets, clears four words at offsets 68 through 74 of the structure in a6, and calls another routine before returning.
- `copy_grid_pairs_and_clear_fields`: Loops 52 times copying byte entries from two positions in a global table (one ascending from index 0, one descending from index 103) into grid cells via a copy subroutine using the loop counter as column; after the loop it writes the value 25 to words at offsets 64 and 66 of the structure at a6 and clears four consecutive words starting at offset 68.
- `copy_128_byte_record`: Reads a word from offset 86 in the structure pointed to by a6, multiplies it by 128 to index into a global table, and copies 128 bytes from that indexed location to another global buffer using a dbra loop.
- `copy_grid_block_data`: Computes two source and destination addresses from a chipbase table using row and column indices with division by 13, then copies a block of 4 rows by 24 columns of 3-byte elements with stride 40 bytes for the destination and 6720 bytes for the source.
- `set_flag_and_decrement_counter_2`: Checks that a word at offset 156 in the structure is zero, bit 0 of a byte at offset 5 is clear, and a byte at offset 6 is at least 233; if all conditions pass it sets the word at offset 156 to 1 and decrements a counter at offset 168, clamping it to zero when negative.
- `step_timed_table_sequence`: Decrements a countdown word at offset 110 and returns if still positive; otherwise resets it to 1, reads a signed word from a table indexed by an index at offset 108, wraps the index to zero on a negative entry, stores the value at offset 64, and increments the index.
- `compute_grid_pixel_coordinates`: If a flag word at offset 116 is zero, multiplies the grid column at offset 112 by 24 and adds 132 to store the horizontal pixel coordinate at offset 68, then multiplies the grid row at offset 114 by 24 and adds 41 to store the vertical pixel coordinate at offset 72.
- `initialize_position_and_coordinates`: Sets a direction word at offset 64 to 14 and a counter at offset 84 to 3, then computes horizontal and vertical pixel coordinates by multiplying the grid column at offset 76 and row at offset 78 by 24 with offsets 132 and 41 respectively, storing them at offsets 68 and 72.
- `process_direction_and_move`: If any of four direction flags at offsets 88 through 94 are nonzero, decrements a countdown at offset 80 and returns if still positive; otherwise resets it to 5, then for each active flag clears it and adjusts a vertical counter at offset 78 or horizontal counter at offset 76 within bounds of 0 to 7 or 0 to 12.
- `check_pickup_grid_tile`: If the flag at offset 96 of the a6 structure is nonzero and the flag at offset 98 is zero, sets it to one, computes a linear index from row and column (column times 13 plus row), reads a byte from a table, and if that value is between 9 and 12 stores the difference minus 9 into offset 84, clears the table entry, then calls two subroutines and resets grid pixel coordinates and timers.
- `reset_entity_and_mark_grid`: When two state flags at offsets 118 and 96 are both zero, clears a grid table entry using row and column from offsets 112 and 114 with multiplication by 13, zeroes multiple fields in the structure, copies coordinates to offsets 76 and 78, calls copy_grid_block_data, then tail-calls initialize_position_and_coordinates.
- `process_grid_movement_and_collisions`: Checks four directional flags at offsets 88 through 94 of the structure in a6 to set corresponding movement states, then calculates a grid index using row and column values multiplied by thirteen.
- `reset_four_fields_and_swap_pairs_3`: Stores the 16-bit value in d0 into four consecutive words at offsets 100, 102, 104, and 106 of the structure in a6, then returns.
- `reset_four_fields_and_swap_pairs_2`: Stores d0 into four consecutive words at offsets 100, 102, 104, and 106 of the structure in a6.
- `set_sprite_frame_and_state`: Stores a frame index into four consecutive word fields at offsets 100, 102, 104 and 106 of the structure in a6, then returns.
- `advance_dialogue_line_timer`: Decrements a countdown at offset 128 of the structure in a6; when it reaches zero, loads the next word from a table indexed by offset 126 into offset 66 and increments the index, then computes two values from offsets 130 and 132 multiplied by 24 with added constants.
- `decrement_packed_digit_counters`: If a phase counter at offset 128 equals 16, clears a counter at offset 124 and decrements a global byte; otherwise it loops over four packed words in a global table, decrementing each nonzero nibble by 1, 16, or 256 depending on its position, then increments the phase counter.
- `decrement_counters_and_find_empty_cell`: If a counter at offset 134 equals 16 it increments a second counter at offset 136, resets the first to zero, then tries up to 8 times to find an empty grid cell using direction tables indexed by offset 138 masked to 3; if no empty cell is found it tail-calls another routine.
- `decrement_digits_and_cycle_direction`: If a phase counter at offset 134 equals 16, increments a counter at offset 140, cycles a direction index at offset 84 modulo 4, and clears the phase counter; otherwise it loops over four packed words in a global table, decrementing each nonzero nibble by 1, 16, or 256, then increments the phase counter.
- `fill_and_match_packed_digits`: If a phase counter at offset 134 equals 32, clears counters at offsets 136 and 140; if below 15 it adds 273 to each of four packed words in a global table; otherwise it compares nibbles of those words against a reference pattern selected by an index at offset 84, decrementing mismatched nibbles and storing the result back.
- `advance_animation_frame_timer`: Decrements a 16-bit delay counter at offset 152 of the structure in a6 when it is non-negative; otherwise scans forward through a byte table indexed by a frame counter at offset 150, skipping entries whose value minus one exceeds seven, wrapping back to zero after reaching index 104 and clearing the field at offset 148.
- `compute_bitfield_and_copy_tiles`: Calls a bit-packing routine four times using word offsets 68/72 and 70/74 from the structure in a6 (with an additional offset of 16 for two of the calls), storing each pair of results into two pairs of global word locations.
- `pack_bitfield_word_pair`: Combines bits from two input words into two output words by shifting and masking: d2 receives bit 1 of d0 shifted right plus the high byte of d1, while d3 accumulates bit 0 of d0, a masked portion of d1 shifted right by 6, the low byte of d1 after adding 24 to it, and bit 7 of d1 shifted right by 7 masked to bit 1, then sets bit 7 of d3 before returning.
- `copy_four_words_from_table`: Reads a 16-bit index from offset 84 of the structure in a6, multiplies it by 10 to compute an offset into a table addressed via PC-relative lea, then copies four consecutive 16-bit words from that table location into a fixed global buffer using a dbra loop.
- `decode_joystick_fire_buttons`: Clears five 16-bit fields at offsets 88 through 96 of the structure in a6, then selectively sets them to 1 based on individual bits tested from a word at offset 12 of the structure in a5 and from bit 7 of CIAA_PRA, using shifted and XORed copies of the input word to isolate each button bit.
- `convert_bcd_digit_to_ascii`: Takes a byte value in d0, splits it into two nibbles, looks up each nibble in separate PC-relative tables via indexed byte reads, performs an abcd (add with extend BCD) operation between the two looked-up values after setting carry, then converts the resulting low and high nibbles to ASCII by ORing with 48, returning the high digit in d2 and the low digit in d1.
- `load_sprite_frame_from_table`: Takes a frame index in d0, writes value 8 at offset 150 and value 1 at offset 212 of the structure in a5, then calls another routine.
- `poll_fire_button_reset_state`: Loops up to five times comparing byte at offset 6 of the structure in a5 with itself, returning early if they match.
- `initialize_scroll_pointers_20_rows`: Loops 20 times using a counter in d4, reading two character data tables indexed by the loop counter to compute source and destination addresses into two global planes, then stores those addresses at offsets 80 and 84 of the structure in a5 along with value 1025 at offset 88, advancing both pointers by fixed increments each iteration; on the first pass it also writes initial values to offsets 64, 68, and 100.
- `refresh_bcd_table_and_initialize_state`: Calls a helper routine three times per outer iteration (16 iterations) and, for each of 32 entries in a table starting at a global address, reads a 16-bit word, passes it through a BCD-nibble increment subroutine that increments each nibble unless it equals 1, and writes the result back.
- `increment_bcd_nibbles_with_carry`: Takes a 16-bit value in d0 and increments each of its three BCD nibbles (bits 0-3, 4-7, and 8-11) by one, unless the nibble already equals 15 (15), then ORs the three results together and returns the combined value in d0.
- `initialize_tables_and_check_input`: Populates three sets of global tables with incrementing word offsets and source addresses using loops of 32, 7, and 4 iterations, then returns; a second entry point calls several subroutines, stores values at offsets 150, 128, 136 in a5 and offset 168 in a6, tests the word at offset 168 of a6, reads bit 7 of the CIAA PRA register to branch, and conditionally calls three more subroutines.
- `initialize_scroll_pointers_240_rows`: Loops 240 times using a counter in d4, reading two character data tables indexed by the loop counter to compute source and destination addresses into two global planes, then stores those addresses at offsets 80 and 84 of the structure in a5 along with value 1025 at offset 88, advancing both pointers by fixed increments each iteration; on the first pass it also writes initial values to offsets 64, 68, and 100.
- `refresh_second_bcd_table_and_initialize`: Calls a helper routine three times per outer iteration (16 iterations) and, for each of 32 entries in a table starting at a different global address than the first routine, reads a 16-bit word, passes it through a BCD-nibble increment subroutine that increments each nibble unless it equals 15, and writes the result back.
- `increment_bcd_nibbles_duplicate_2`: Takes a 16-bit value in d0 and increments each of its three BCD nibbles (bits 0-3, 4-7, and 8-11) by one unless the nibble already equals 15, then ORs the three results together and returns the combined value; this is a duplicate copy of the same logic at a different address.
- `build_sprite_offset_tables`: Populates three tables with word-sized offset values using incrementing counters, copying words from a source table in the first loop and writing paired offsets with stride increments in the second and third loops.
- `initialize_amiga_hardware_state`: Reads custom chip registers, saves them with DMA/interrupt enable bits set, then disables all DMA and interrupts, clears color zero and display control, sets copper pointers to a table, and stores the current task's memory pointer.
- `initialize_hardware_and_open_library`: Temporarily masks all interrupts and DMA by writing 32767 to INTENA, INTREQ, DMACON, and ADKCON, then restores their saved values from a global table.
- `parse_level_data_and_init_hardware`: Parses 31 level entries from a packed data structure at offset 20 of the main game state, extracting tile-map pointers, dimensions, and object counts into a global table of 32-byte records.
- `reset_audio_channel_state`: Clears a word at offset 36 of a global variable, sets the word at offset 150 of the structure in a5 to 15 and the word at offset 154 to 8192, clears words at offsets 168, 184, 200, and 216 of that structure, and stores a constant long from a PC-relative table into offset 120 of the structure pointed to by a5+8.
- `frag_lea_move_add_cmpi_bls_bgt_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to d0, then adds d0 to the memory at a0, then compares the memory at a0 with 64, then branches if the comparison was lower or same (unsigned), then branches if the comparison was greater, then clears the memory at a0, then clears the memory at an offset from a0, then returns.
- `frag_move_clr_lea_subq_beq_bra`: Short code fragment that copies 64 to the memory at a0, then clears the memory at an offset from a0, then loads the address of a location in the code into a2, then subtracts 1 from the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_blt_bsr_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the comparison was less, then calls another routine, then jumps to another point in the code.
- `process_object_templates_and_update_timer`: Iterates over four object template entries from a table, calling a handler for each via a jump table indexed by a type byte, then stores the template's position word and a scaled value (template field multiplied by a global factor and shifted right by 6) into successive 16-byte slots in the structure at a5.
- `update_counter_and_position`: Clears the word at offset 4 of the structure in a2, decrements the word at offset 2 if nonzero, then adds 16 to the long at offset 522.
- `handle_cia_b_interrupt`: Acknowledges a CIA-B interrupt by reading CIAB_ICR, sets CIAB_CRA to 25, writes DMACON from a constant in a PC-relative table, clears the external interrupt request bit by writing 8192 to INTREQ, and advances a long at offset 120 of the structure pointed to by a global pointer by 56.
- `handle_audio_interrupt_dma`: Acknowledges an interrupt by reading CIAB_ICR, then copies audio DMA register values from a PC-relative table into AUD0LCH, AUD0LEN, AUD1LCH, AUD1LEN, AUD2LCH, and AUD2LEN at the custom chip base in a5.
- `initialize_object_entry_from_template`: Sets flag bits on the preceding bytes of the structure pointed to by a0, then branches on a type byte read from the table in a6.
- `copy_object_entry_from_template`: Stores d7 into a global word at offset 150 of the structure in a5 and ORs it into a global word at offset 752 of the structure in a2, then indexes a template table by (d0 - 1) times 32 to get a source pointer.
- `copy_object_entry_from_table`: Clears four bytes at offset 14 of the structure in a4, then if d1 is nonzero reads a word from offset 0 of that structure, decrements it by one, multiplies by 32 and uses the result as an index into a table pointed to by a0.
- `parse_entry_from_field_table_2`: Reads two bytes from the structure in a6 as an index and a sub-index; if the first byte is zero it stores zero into offset 14 of the structure in a4, otherwise it stores the index as a word at offset 0 of a4.
- `copy_record_entry_with_offset`: Stores d7 into two global fields, computes a row offset by multiplying a byte at offset 3 of the structure in a6 by 128, then indexes into a 32-byte-per-entry table pointed to by a0 using (d0 minus 1).
- `copy_fields_from_source_record`: Copies a word from the source in a0 to offset 12 of the structure in a4, stores a long from a0 into a3 and copies a word at offset 4, then loads a long into d2 and stores it at offsets 6, 36, and 40 of the structure in a4.
- `parse_entry_from_field_table`: Clears a long at offset 14 of the structure in a4, then if the index in d1 is nonzero reads a 32-byte entry from a table pointed to by a0 using the word at offset 0 of a4 as an index, computes a byte offset from a value at offset 3 of the structure in a6 shifted left by 7, and either adjusts the source pointer and size or copies them directly into the buffer in a3.
- `copy_fields_skipping_two_bytes`: Advances a0 by 2, then copies a long from a0 into a3 and a word at offset 4, loads a long into d2 and stores it at offsets 6, 36, and 40 of the structure in a4.
- `decrement_index_and_copy_word`: Decrements a 16-bit index in d1 by one, doubles it via an add of d1 to itself as a byte, then reads a 16-bit value from the address in a4 and subtracts one.
- `init_object_from_template`: Reads an object index from offset 0 of the structure in a6 and, if nonzero, copies fields (a word at offset 12, a long value to offsets 6, 36, and 40, and a word at offset 10) from a 32-byte entry in a template table into the object structure pointed to by a4.
- `frag_tst_bne_clr_move_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then clears the memory at an offset from a4 (2 times in a row), then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bsr_moveq_move_add_lea_jmp`: Short code fragment that calls another routine, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `initialize_sprite_parameter_blocks`: Repeatedly processes four data blocks by copying a word from offset 12 of each descriptor into offset 54, calling a scaling routine, dispatching through a function-pointer table indexed by a byte at offset 4, multiplying the result by a hardware register value and shifting right by 6, then storing the scaled word at offset 8 of successive structures in a5.
- `increment_byte_with_overflow_check`: Reads a word from offset 32 of the structure in a4 and returns if it is zero.
- `toggle_byte_via_pointer`: Clears a byte through a pointer and, if a pointer through the pointer is non-null, computes a bounded pointer using a word offset and a limit pointer, stores the chosen pointer back, and toggles the byte at that pointer by adding -1.
- `frag_move_moveq_and_bne_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then branches if the last result was not zero, then returns.
- `advance_step_and_latch_entry_2`: Advances a step counter and, when it reaches the value passed in a data register, copies a table entry into the output pointer and sets a bit in a shared flag word.
- `load_table_data_on_counter_match`: Loads a byte from offset 5 of the structure in a4, masks it with 15, loads a 16-bit value from offset 18 of the same structure, increments it, and compares it with the masked byte.
- `increment_counter_and_clear_on_limit`: Loads a byte from offset 5 of the structure in a4, masks it with 15, increments the 16-bit word at offset 18 of the same structure, and compares the new value with the masked limit.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_lea_beq_cmpi_moveq_lsr_bra`: Short code fragment that copies the memory at a2 to d0, then loads the address of a location in the code into a1, then copies an indexed entry from a1 to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a3, then returns.
- `search_table_for_matching_entry`: Masks a byte from offset 5 of the structure in a4 with 15, doubles it, then uses the word at offset 0 of that structure to index into a pointer table and load a base address.
- `frag_subq_move_rts`: Short code fragment that subtracts 2 from a0, then copies an indexed entry from a0 to the memory at an offset from a3, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d2, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_cmp_bgt_blt_cmpi_beq_rts`: Short code fragment that compares d1 with d0, then branches if the comparison was greater, then branches if the comparison was less, then compares the memory at a2 with 1, then branches if the last result was zero, then returns.
- `clamp_value_against_upper_bound`: Adds d2 to d0 and compares the result with d1; if the sum exceeds d1 it replaces d0 with d1.
- `clamp_value_against_lower_bound`: Subtracts d2 from d0 and compares the result with d1; if the difference is less than d1 it replaces d0 with d1.
- `frag_move_tst_bne_cmpi_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a4 (2 times in a row), then tests the memory at an offset from a4, then branches if the last result was not zero, then copies d0 to the memory at an offset from a3, then compares the memory at a2 with 1, then branches if the last result was zero, then returns.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `find_entry_and_store_to_offset_six`: Uses the word at offset 0 of the structure in a4 to index a pointer table and load a base address, then reads a byte from a second table indexed by d0, doubles it, and adds it to the base.
- `adjust_position_with_bounds_check`: Reads a byte from offset 5 of the structure in a4, extracts the upper nibble as an increment and the lower nibble as a decrement.
- `clamp_word_at_offset_twelve`: Masks d0 with 15, subtracts it from the 16-bit word at offset 12 of the structure in a4, and tests bit 15 of the result.
- `frag_move_rts_6`: Short code fragment that copies d0 to the memory at an offset from a4 (2 times in a row), then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then returns.
- `add_byte_step_capped_at_ceiling`: Adds the unsigned byte at offset 5 of a4 to the word at offset 2 of a4, limits that word to a maximum of 907, then stores it at offset 6 of the structure in a3 and returns.
- `subtract_clamp_and_copy_word`: Subtracts the byte at offset 5 of the structure in a4 from the word at offset 2 of that structure, raises the result to 108 if it is below that value, and copies it to offset 6 of the structure in a3.
- `frag_bsr_moveq_move_bra`: Short code fragment that calls another routine, then loads 0 into d0, then loads 0 into d1, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then jumps to another point in the code.
- `frag_move_lsr_andi_beq_btst_bne_bra`: Short code fragment that copies the memory at an offset from a4 to d2, then shifts d2 right by 2, then masks d2 with 31, then copies the memory at an offset from a4 to d3, then branches if the last result was zero, then tests bit 0 of d3, then branches if the last result was not zero, then copies 255 to d3, then jumps to another point in the code.
- `frag_lsl_tst_bpl_move_sub_bra`: Short code fragment that shifts d2 left by 3, then tests the memory at an offset from a4, then branches if the last result was not negative, then copies 255 to d3, then subtracts d2 from d3, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d2 to d3, then jumps to another point in the code.
- `frag_lea_moveq_move_mulu_lsr_tst_bmi_ad`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d3, then copies an indexed entry from a0 to d3, then multiplies d3 by d0 (unsigned), then shifts d3 right by 7, then copies the memory at an offset from a4 to d2, then tests the memory at an offset from a4, then branches if the last result was negative, then adds d3 to d2, then jumps to another point in the code.
- `subtracts_and_adds_shifted_byte`: Subtracts d3 from d2 and stores the 16-bit result at offset 6 of the structure in a3, then adds d1 shifted left by 2 to the byte at offset 19 of the structure in a4, then returns.
- `compute_scaled_velocity_offset`: Reads two nibbles from a byte at offset 5 of the structure in a4, substituting bytes at offsets 31 and 30 when either nibble is zero.
- `frag_lsl_tst_bpl_move_sub_bra_2`: Short code fragment that shifts d2 left by 3, then tests the memory at an offset from a4, then branches if the last result was not negative, then copies 255 to d3, then subtracts d2 from d3, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d2 to d3, then jumps to another point in the code.
- `compute_scaled_offset_and_clamp`: Looks up a byte from a table indexed by d2, multiplies it by d0, shifts right by 6 to produce a scaled value.
- `frag_sub_btst_beq_moveq_move_lsl_add_rt`: Short code fragment that subtracts d3 from d2, then tests bit 15 of d2, then branches if the last result was zero, then loads 0 into d2, then copies d2 to the memory at an offset from a4, then shifts d1 left by 2, then adds d1 to the memory at an offset from a4, then returns.
