# Game 976 (gainforce (1991)(infernal byte systems)[f atx][h triton]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00976). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908180 top-level bytes in 51 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 53 of 53 units identical (bytes and relocations), 915 raw-word lines |
| Functions named and described | pass, 72 of 72 named (0 author symbols), 72 of 72 described (14 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 700 of 702 (99.72%) |
| Recovered without load address (counted in proof 1, flagged) | 1536 bytes, 4 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2324 of 2325 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1121 |
| code | 8028 |
| data | 875970 |
| padding | 21 |
| unused | 23040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf:bootblock | 1 | 157 | 6 |
| logged disk load from Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf boot-block load | 1 | 120 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 920 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 107 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf bytes 1024-2560 (code never loaded by a reference run) | 1 | 122 | 4 |

## Cases handled

- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: custom-format (non-DOS) disk, 1713 non-empty blocks: matched against track-loaded segments
- 486 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: the boot block reads 2048 bytes from disk offset 899072 to an address (found statically); recovered as a unit
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc03): 303 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 85 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 2 not decodable
- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: bytes 1024-2560 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: 2 logged loads cover 3584 bytes of the image
- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: blocks 1287-1294 (bytes 658944-663040) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.59)
- gainforce (1991)(infernal byte systems)[f atx][h triton]/Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf: blocks 1749-1749 (bytes 895488-896000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.80)
- 6 packed track region(s), 868864 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `handle_input_output` (runtime segment an address): Performs input/output operations using hardware registers related to joystick/mouse fire buttons and disk status, with multiple register accesses and potential conditional branches. Kind: disk hardware check. Pass path: lea.l an address.l, a3.
- `decode_mfm_disk_track` (Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf bytes 1024-2560 (code never loaded by a reference run)): Drives the floppy controller to read a track, searching for a sync word and decoding each sector's odd and even bits into a 512-byte buffer, with motor and head control through the CIA port. Kind: disk track sync/check. Pass path: the routine successfully decodes MFM data and loads it into memory, with checks on sync words and track integrity; the pass path is the branch where all sync checks pass and data is loaded.

## Functions


### Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf:bootblock

- `load_and_build_copper_list`: Boot-block entry that loads a block with an exec I/O request, clears a bitplane buffer and writes a copper list pointing at its bitplane rows.
- `control_dma_and_interrupts`: Writes the DMA and interrupt control registers and calls one unnamed routine; the decompiled body was unavailable, so nothing further is claimed.
- `install_interrupt_handler_and_copper`: Disables and re-enables interrupts, stores a handler routine, and sets up copper and DMA state in a loop with three unnamed routine calls.
- `acknowledge_vblank_interrupt`: Calls an unnamed routine when a flag word is set, then writes the vertical-blank bit to the interrupt request register to acknowledge it.
- `call_and_advance_pointer`: Calls one unnamed routine, then advances a global pointer by sixteen bytes.
- `forward_single_call_stub`: A short routine that only calls one unnamed routine before returning.

### logged disk load from Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf boot-block load

- `initialize_display`: Initializes display registers and coprocessor lists, sets up bitplane configurations, and configures DMA control for graphics rendering.
- `wrap_text_into_sixteen_lines`: Walks a text string, skipping spaces and newlines, counting characters per line and starting a new line after thirty-nine characters, returning once sixteen lines are filled or the string ends.
- `calculate_offset_and_call`: Calculates a memory offset using shift, addition, and multiplication operations based on values from global variables, then calls another routine with the computed address.
- `copy_bytes_down_row_stride`: Copies eight consecutive bytes from a source into a destination, advancing the destination by eighty bytes for each one.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_interrupt_and_call_subroutine`: Checks a 16-bit value, calls another routine if non-zero, clears a bit in the interrupt request register, and then uses a structure to load registers before calling a second routine and incrementing a pointer in a global structure.
- `frag_movea_bsr_movem_rts`: Short code fragment that copies a1 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `handle_input_output`: Performs input/output operations using hardware registers related to joystick/mouse fire buttons and disk status, with multiple register accesses and potential conditional branches.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_status`: Updates display status bits based on input conditions and calls other routines in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_status_bits`: Updates several status bits in a global variable based on input conditions and calls other routines in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_graphics_status`: Sets specific bits in a status byte at offset 34 of a structure, clears and sets additional bits in a loop based on a counter derived from input data, and updates multiple global variables with fixed values before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_status_2`: Modifies display status bits based on loop counters and calls another routine multiple times, then updates global variables and sets specific bit patterns in a data structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_graphics_status`: Sets specific bits in a status byte at offset 34 of a structure, clears and sets additional bits in a loop based on a counter derived from input data, and updates multiple global variables with fixed values before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_graphics_flags`: Sets bit 2 of a byte pointer through a register, then clears and sets bits 2 and 0 in a loop based on a counter value, and finally writes specific values to memory locations at offsets 79 and 63 of another pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `synchronize_and_update_structure`: Sets bit 2 of a byte at a pointer in a3, then conditionally clears bit 1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_rendering_state`: Clears bit 2 of a byte pointer through a register, then clears and sets bits 2 and 0 in a loop based on a counter value, and finally writes specific values to memory locations at offsets 79 and 63 of another pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_bit_via_search`: If a register is non-zero, it writes two words to a structure in a5, searches through a list pointed to by a1 for a specific word, and then sets bit 0 of a byte at a calculated address derived from a bit-manipulated value and a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_sync_signal`: Loops decrementing a counter until it reaches zero, then writes specific word values to memory locations at offsets 158 and 126 of a pointer, calls another routine, sets word values at offsets 36 and 36 again, and finally stores a word value at offset 156.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_search_list`: Writes several values to a structure in a5, including a pointer from a1, then enters a loop that waits for bit 1 of a word at offset 30 of the structure to be set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_dma`: Sets up DMA control registers with specific values, waits for a synchronization flag to be set, then copies data from a source table until it encounters a marker value, and finally updates a status byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_search_list_alt`: Writes a pointer from a1 and several words to a structure in a5, waits for bit 1 of a word at offset 30 of the structure to be set, updates a word in the structure, writes two more words to the structure, searches through the list in a1 for a specific word, and sets bit 0 of a byte at a pointer in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_list_with_condition`: Writes a pointer from a6 and several words to a structure in a5, waits for bit 1 of a word at offset 30 of the structure to be set, updates a word in the structure, writes two more words to the structure, searches through the list in a6 for a specific word, and sets bit 0 of a byte at a pointer in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_search_and_modify`: Enters a loop that continues while a bitwise combination of a register and a constant is zero, then writes two words to a structure in a5, searches through a list in a1 for a specific word, and performs a bitwise OR on a longword at a pointer in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_search_list_fixed`: Writes a word to a structure in a5, waits for bit 1 of a word at offset 30 of the structure to be set, updates a word in the structure, writes two more words to the structure, searches through a list in a1 for a specific word, and sets bit 0 of a byte at a pointer in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_search_and_modify`: Enters a loop that continues while a bitwise combination of a register and a constant is zero, then writes two words to a structure in a5, searches through a list in a1 for a specific word, and performs a bitwise OR on a longword at a pointer in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_and_modify`: Validates data by reading words from a buffer until it finds a specific value, then performs bit manipulation on two longwords and stores the result in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `search_and_modify_memory`: Waits for a specific bit condition in a byte, writes two values to offsets 156 and 36 of a structure, iterates through a memory range until a specific word is found, and then performs a bitwise OR operation on a value at a pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_loop`: Initializes a global variable to a fixed value, then processes data by reading words from a buffer until it finds a specific value, finally modifying a global variable with a fixed bitmask.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `modify_longword`: Performs a bitwise OR on a longword at a pointer in a6 using a constant value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `search_and_interleave_bitplane_data`: Searches a memory buffer for a specific 16-bit marker, then calculates a destination address based on a bit-manipulation of two 16-bit words and performs a loop of 128 iterations to interleave bits from source words into the destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_bitstream_to_memory`: Iteratively reads 16-bit words from a source buffer, extracts even and odd bits to reconstruct new 16-bit values, and writes them to a destination buffer calculated from a base address and an offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_and_copy_bitstream`: Reads a bitstream from a source structure, performs bitwise interleaving to reconstruct values, and writes the results to a destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_pixel_data`: Processes pixel data by shifting bits in a loop and updating memory locations based on input parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_buffer`: Updates display buffer contents by performing bit operations on source data and writing the results to memory addresses derived from register calculations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_pixel_data`: Processes pixel data by shifting bits in a loop and updating memory locations based on input parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_bit_interleaved_data`: Loops through a source table to extract bits, interleaves them into a new pattern, and stores the result in a destination table calculated from a pointer and an offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_initial_loop_head`: The routine is the first code of a unit and executes from a loop head, but the specific instructions are unavailable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_rendering_state`: Updates rendering state by performing bit operations on register values and modifying memory flags, calling another routine when specific conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_display_update`: Processes display updates by decrementing a counter, performing bit manipulation operations on a memory location, and calling another routine before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_rendering_completion`: Handles rendering completion by performing bit manipulation operations on a memory location and calling another routine when specific conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_display_update`: Processes display updates by decrementing a counter, performing bit manipulation operations on a memory location, and calling another routine before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_rendering_condition`: Checks rendering conditions by testing bits in a register value and modifying memory flags accordingly, then calls another routine when specific conditions are met.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (moveq, bclr.b, bset.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `modify_byte_via_loop`: Decrements a 16-bit counter in a loop, conditionally performs bitwise operations on a byte through a pointer, and finally applies a series of bitwise masks and sets to that same byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `loop_conditional_bit_manipulation`: Iterates through a loop based on a 16-bit counter, performing bitwise operations on a byte through a pointer if a zero flag is set, and then applies a sequence of bitwise masks and sets to that byte before returning.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_moveq_bclr_bset_move_btst_beq_rts`: Short code fragment that loads 0 into d7, then clears bit d7 of the memory at a3, then sets bit d7 of the memory at a3, then copies 127 to the memory at an offset from a4, then copies 100 to the memory at an offset from a4, then copies 8 to the memory at an offset from a4, then tests bit d7 of the memory at an offset from a4, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_loop_head`: Executes a sequence of instructions at the start of a loop and then branches back to the beginning of the same routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_nop_rts_btst_bne`: Short code fragment that sets bit 3 of the memory at a3, then pauses for one no-operation step (4 times in a row), then returns, then tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `configure_and_wait`: Clears and sets bits in memory, writes specific byte values to memory addresses, and waits for a bit to become set before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_btst_beq_rts`: Short code fragment that copies 100 to the memory at an offset from a4, then copies 8 to the memory at an offset from a4, then tests bit d7 of the memory at an offset from a4, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_beq_rts`: Short code fragment that tests bit d7 of the memory at an offset from a4, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_game_state`: Contains a large sequence of instructions that likely handles game state processing, with multiple memory operations, conditional branches, and potential subroutines calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_process_data`: Copies data from a source buffer to a destination buffer, processes bits from a global variable, and updates a color register with values from the processed data.
- `shift_and_store`: Shifts a long word value right by one bit, stores the least significant byte in a global variable, and returns the shifted value with the most significant bit set.
- `process_data_block`: Processes a data block by reading bytes from a source pointer, writing them to a destination buffer, and updating a global variable with the final byte value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (divu.w) and then falls through into the code that follows, with no return of its own.

### Gainforce (1991)(Infernal Byte Systems)[f ATX][h Triton].adf bytes 1024-2560 (code never loaded by a reference run)

- `call_and_return_stack_pair`: Calls one unnamed routine, then returns an eight-byte value taken from the stack.
- `decode_mfm_disk_track`: Drives the floppy controller to read a track, searching for a sync word and decoding each sector's odd and even bits into a 512-byte buffer, with motor and head control through the CIA port.
- `wait_until_status_bit_clear`: Polls a status register until a fixed bit clears, then returns.
- `write_controls_and_wait_ready`: Pulses a control bit, writes three fixed control values to a device register block, then polls a status byte until its lowest bit is set.
