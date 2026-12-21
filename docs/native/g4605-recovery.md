# Game 4605 (orb (19xx)(u. anfang)(de)[cr avantgarde]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04605). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913472 top-level bytes in 89 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 87 of 87 units identical (bytes and relocations), 132 raw-word lines |
| Functions named and described | pass, 221 of 221 named (0 author symbols), 221 of 221 described (74 by rule, 115 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 856 of 856 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3872 of 3872 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2627 |
| code | 8936 |
| data | 352859 |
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
| Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy#unpacked | 1 | 945 | 72 |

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
- orb (19xx)(u. anfang)(de)[cr avantgarde]/Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:pUSSy: crunched executable decrunched by XFDMaster (Spike Cruncher (xfd), 38036 -> 96296 bytes), 29 of 29 windows confirmed in reference RAM: recovered as a hunk executable
- orb (19xx)(u. anfang)(de)[cr avantgarde]/Orb (19xx)(U. Anfang)(De)[cr Avantgarde].adf:ORB: Titanics Cruncher 1.2 (xfd) stream found by ancient scan (287960 -> 413228 bytes) but only 1 of 167 sampled windows are in reference RAM: not used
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
