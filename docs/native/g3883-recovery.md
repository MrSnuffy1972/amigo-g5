# Game 3883 (haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03883). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910982 top-level bytes in 88 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 92 of 92 units identical (bytes and relocations), 85 raw-word lines |
| Functions named and described | pass, 152 of 152 named (0 author symbols), 152 of 152 described (33 by rule, 116 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1947 of 1947 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 8 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4679 of 4679 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1446 |
| code | 18356 |
| data | 851236 |
| padding | 8 |
| unused | 39936 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf:bootblock | 1 | 132 | 6 |
| logged disk load from Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf boot-block load | 1 | 661 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 47 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 506 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 389 | 6 |
| logged disk load from Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf | 1 | 1069 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf bytes 108544-109568 (code never loaded by a reference run) | 1 | 0 | 0 |
| Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf bytes 303104-306176 (code never loaded by a reference run) | 1 | 693 | 8 |

## Cases handled

- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: custom-format (non-DOS) disk, 1680 non-empty blocks: matched against track-loaded segments
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: the boot block reads 4096 bytes from disk offset 2560 to an address (found statically); recovered as a unit
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 242 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc10): 110 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: 879 executed PCs whose RAM was overwritten before any snapshot match its bytes 5632-9744: recovered as a unit run at an address
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: bytes 108544-109568 look like code no run loaded: recovered position-independently (load address unknown)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: bytes 303104-306176 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address (play-lgpc10) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (57 bytes change between runtime segment an address and runtime segment an address (play-lgpc10)): both forms recovered; writer: not identified statically (indirect store)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: 4 logged loads cover 11280 bytes of the image
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: 5 track-loaded blocks found in recovered runtime segments and classified through them
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.69)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 4-4 (bytes 2048-2560) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.86)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 20-101 (bytes 10240-52224) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.72)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 103-111 (bytes 52736-57344) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.28)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 114-122 (bytes 58368-62976) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.27)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 124-192 (bytes 63488-98816) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.03)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 194-208 (bytes 99328-107008) outside the filesystem hold data, not code (opcode density 0.019, entropy 3.60)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 216-297 (bytes 110592-152576) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.12)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 301-333 (bytes 154112-171008) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 336-355 (bytes 172032-182272) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.81)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 377-431 (bytes 193024-221184) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.32)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 433-433 (bytes 221696-222208) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.10)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 435-587 (bytes 222720-301056) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.10)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 598-627 (bytes 306176-321536) outside the filesystem hold data, not code (opcode density 0.008, entropy 2.07)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 631-1027 (bytes 323072-526336) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.39)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 1032-1124 (bytes 528384-576000) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.65)
- haegar (1991)(kingsoft)(disk 1 of 3)[cr nemesis]/Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf: blocks 1452-1759 (bytes 743424-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.25)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 150528 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_disk_io` (bootblock): Allocates memory, opens a disk device, and performs multiple I/O operations with different command codes while setting up data structures for disk access. Kind: trackdisk.device I/O with sync/checksum validation. Pass path: The routine executes successfully through all DoIO calls and reaches the final `(*pcVar1)()` which likely jumps to the actual boot code after passing the disk integrity check..
- `initialize_hardware` (Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf boot-block load +an address to an address (4096 bytes)): Initializes hardware registers and system resources by clearing memory, setting up ports, opening devices, and configuring DMA control registers before proceeding with further operations. Kind: trackdisk.device I/O check. Pass path: The loop at `u1__l0_00F4` continues until `exec_DoIO` returns success (float value 0.0), indicating the disk read was successful. The check passes when the disk I/O operation completes without error, allowing execution to proceed past the i.

## Functions


### Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf:bootblock

- `initialize_disk_io`: Allocates memory, opens a disk device, and performs multiple I/O operations with different command codes while setting up data structures for disk access.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a2, then copies 1024 to d0, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then jumps to another point in the code.
- `copy_and_setup_dma`: Copies 72 bytes from a fixed location to a memory area, then configures DMA registers including interrupt and display control settings before waiting for a specific hardware status bit.
- `frag_move_movea_addq_movem_rts`: Short code fragment that copies 32800 to the memory at an offset from a3, then copies 256 to the memory at an offset from a3, then copies the top of the stack to a0, then adds 4 to a7, then restores saved registers from the stack, then copies a0 to the stack, then returns.
- `clear_memory_and_call_libraries`: Zeroes longwords from address an address up to an address, stores an address into a global variable, calls two library routines through a6-relative offsets, stores an address into another global variable, calls a third library routine, then loops over records starting at a global variable and calls another routine twice per record until the first byte of each record is zero.
- `frag_movea_move_jsr_moveq_rts`: Short code fragment that copies a4 to a1, then copies d3 to d0, then copies d4 to d1, then calls another routine, then copies a4 to a1, then copies a5 to a0, then loads 31 into d0, then calls another routine, then returns.

### logged disk load from Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf boot-block load

- `initialize_hardware`: Initializes hardware registers and system resources by clearing memory, setting up ports, opening devices, and configuring DMA control registers before proceeding with further operations.
- `frag_lea_clr_tst_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `frag_move_btst_beq_lea_movea_rte`: Short code fragment that copies a0 to the stack, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies 65535 to the memory at a0, then copies 112 to a fixed memory address, then copies the top of the stack to a0, then returns from the exception.
- `wait_for_dma_completion_2`: Waits for DMA completion by polling a hardware register until a specific bit clears, then configures multiple hardware registers including interrupt and DMA control with values loaded from a table, and repeats this process a calculated number of times before returning.
- `setup_io_request_1`: Sets up an I/O request structure with a specific command code and clears a memory location, then calls a library routine to execute the request.
- `animate_color_loop`: Configures color registers in a loop with alternating color values, waits for specific timing periods between each color change, and repeats this pattern multiple times.
- `setup_io_requests`: Initializes an I/O request structure with command code 0, executes it, checks for errors, and if no error occurs, initializes the same structure with command code 1 and executes it again.
- `setup_io_request_2`: Sets up an I/O request structure with a different command code, then calls a library routine to execute the request without any conditional branching.
- `setup_io_request`: Configures an I/O request structure with command code 2, sets up device and buffer pointers, and executes a library routine.
- `initialize_display_dma`: Initializes bitplane DMA configuration and display registers including DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, BPLCON0 through BPLCON2, BPL1MOD, BPL2MOD, DMACON, and COP1LCH with specific values.
- `update_counter_and_lookup`: Updates a counter value and uses it as an index to read from a lookup table, storing the result in another memory location before incrementing the counter.
- `copy_and_configure_dma_data`: Copies data from one memory area to another in a loop, then configures multiple DMA control registers with specific values based on input parameters and waits for hardware status bits.
- `clear_and_process_memory`: Clears a large memory block, copies data from a fixed location to another area, then performs bitwise OR operations on multiple data sets before storing the results back to memory.
- `initialize_data_table`: Initializes a table of memory addresses by calculating offsets from a base address and storing these calculated values in sequential memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `init_display_and_wait_blit`: Calls several setup routines, then writes display window positions, data fetch start/stop, color registers, and bitplane modulo values to custom chip registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_audio_filter_coefficients`: Reads two words from the source buffer at a0 indexed by d0 and stores them at offsets negative-82 and negative-84 of a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_entity_structure`: Calls four subroutines in sequence, then writes several 16-bit constants into fields at offsets 71, 72, 73, 74, 128, 129, and 130 of the structure pointed to by a6, and stores the value 120 as a byte at offset 0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_word_pairs_to_stack_frame`: Copies two words from offsets minus 82 and minus 84 of a4 to offsets minus 86 and minus 88, then writes six immediate word constants (179, 90, 179, 90, 5, 6) at successive negative offsets, clears the word at offset minus 104, and loads d0 with 31.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_subroutines_and_write_hardware`: Calls three other routines sequentially via bsr, then writes four 16-bit constants to offsets 142, 144, 146, and 148 from a6, followed by storing 16384 at offset 256 and clearing the two words at offsets 258 and 260.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_channel_registers`: Writes a series of word constants into negative offsets from a4 to configure hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_registers`: Calls another routine via bsr, then writes several immediate values to offsets in the structure pointed to by a6: 18051 at offset 142, 3780 at offset 144, 56 at offset 146, 208 at offset 148, 16384 at offset 256, clears offsets 258 and 260, writes 120 to offsets 264 and 266.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_level_and_audio_state`: Stores a sequence of byte constants into the structure pointed to by a4, then calls another routine twice, resets two words in that structure to -1 and 0, and calls a third routine three times.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_channels`: Writes immediate values to several offsets in the structure pointed to by a6, including decimal 208 at offset 148, decimal 16384 at offset 256, clears offsets 258 and 260, sets offsets 264 and 266 to decimal 120 each, stores the word at offset 2 of a6 through the pointer in a4, and writes decimal 34288 at offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_audio_channels_and_sync_dma`: Clears fields in a structure pointed to by a4 and resets several 16-bit fields at offsets 258, 260, 264, and 266 of the structure in a6, copies a word from offset 2 of that structure into the first target, sets a word at offset 150 to 34288, stores an address into a global variable, calls another routine, then polls bit 6 of the disk control register until it clears.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_modulo_and_poll_dma_stop`: Sets both bitplane modulo registers at offsets 108 and 10a to 120, copies a word from offset 2 of the structure in a6 into the buffer pointed by a4, writes 34288 to AUD0LEN, stores a PC-relative address into a global variable, calls another routine, then polls DMACONR bit 6; if set it branches forward, otherwise it clears a byte at offset 2 of the buffer and tests that same byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_subroutine_set_flag`: Calls another routine three times in succession, then stores the constant 767 as a 16-bit value at offset 150 of the structure pointed to by a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_dma_idle_copy_audio_params`: Waits in a loop until bit 6 of the first byte at the custom chip DMA control register address is clear, then clears a flag byte pointed to by a4 and spins until that same byte becomes nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_audio_sample_and_set_loop`: Calls two routines, increments two 16-bit values at offsets -18 and -16 from a4 by 2 each, calls another routine, stores a word from a5 offset 4 into a global variable, calls a routine that returns a flag in d0, copies two words from the pointer stored at offset -6 of a4 to offsets 384 and 388 of the structure in a3, then loops while the flag is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `restore_state_from_a5_struct`: Restores a 32-bit value from offset 4 of the structure pointed to by a5 into a global variable at offset 108, then loads the base pointer from offset 0 of that structure into a0 and copies the word at offset 38 of the pointed-to data into offset 128 of the state area in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `toggle_least_significant_bit`: Exclusively ORs the value in d0 with 1, flipping the least significant bit, and returns the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addi_move_rts`: Short code fragment that adds 5760 to d0, then copies d0 to the memory at a0 (advancing a0), then adds 32000 to d0, then copies d0 to the memory at a0 (advancing a0), then adds 2112 to d0, then copies d0 to the memory at a0 (advancing a0), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_parameters_and_call_handler`: Writes 600 to a word at offset 166 of the structure in a3, sets AUD0LEN to 32769, calls another routine three times, writes 32767 to AUD0LEN, ORs a word from offset negative 78 of a4 with 32768 and writes it to AUD0LEN, polls DMACONR until bit 6 clears, calls the function at index 5 of the table in a5, copies a longword from the address stored at a5 into the structure in a3, and returns the result XORed with 1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a0)+, then returns.
- `or_fill_blocks_from_source`: Loops d0 times, reading four 32-bit words and four 16-bit words from the source at a0 (advancing by 24 bytes per iteration), OR-ing them into two accumulators in d1 and d2, then writing the combined 32-bit and 16-bit results four times consecutively to the destination at a1 (advancing by 24 bytes).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_control_and_stop_dma`: Writes 32767 to a word at offset 150 of the structure in a3, then ORs a word from offset negative-78 of a4 with bit 15 set and writes the result back to the same offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_blocks_no_prologue`: Loops d0 times, reading four 32-bit words and four 16-bit words from the source at a0 (advancing by 24 bytes per iteration), OR-ing them into accumulators in d1 and d2, then writing the combined results four times to the destination at a1 (advancing by 24 bytes).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_control_and_stop_dma_full`: Reads a word from offset negative-78 of a4, sets bit 15 in it, and writes the result to offset 150 of a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_blocks_with_seed`: Loops d0 times, OR-ing a 32-bit word and a 16-bit word from the source at a0 (advancing by 12 bytes per iteration after the first pass) with preloaded values in d1 and d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_control_and_stop_dma_full`: Reads a word from offset negative-78 of a4, sets bit 15 in it, and writes the result to offset 150 of a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_blocks_with_seed`: Loops d0 times, OR-ing a 32-bit word and a 16-bit word from the source at a0 (advancing by 12 bytes per iteration after the first pass) with preloaded values in d1 and d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_control_and_stop_dma_full`: Reads a word from offset negative-78 of a4, sets bit 15 in it, and writes the result to offset 150 of a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_blocks_with_seed`: Loops d0 times, OR-ing a 32-bit word and a 16-bit word from the source at a0 (advancing by 12 bytes per iteration after the first pass) with preloaded values in d1 and d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_control_and_stop_dma_full`: Reads a word from offset negative-78 of a4, sets bit 15 in it, and writes the result to offset 150 of a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts_2`: Short code fragment that copies d1 to the memory at a1 (advancing a1), then copies d2 to the memory at a1 (advancing a1), then copies d1 to the memory at a1 (advancing a1), then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d0, then copies the top of the stack to d2, then returns.
- `or_fill_word_block`: Loops d0 times, each iteration OR-ing eight 32-bit words from the source at a0 into two accumulators (d1 and d2), then writing the pair of results alternately as four repeated 8-byte blocks to the destination at a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_and_call_handler`: Branches conditionally backward by two bytes, then calls a routine through a pointer at offset 10 of a structure in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_word_block_saved`: Identical logic to R1: saves d2 on the stack, loops d0 times OR-ing eight source words from a0 into two accumulators d1 and d2, writes each accumulator four times as alternating 8-byte blocks to a1, then restores d2 and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_unlk_movem_rts`: Short code fragment that clears the memory at an offset from a3, then copies the memory at an offset from a5 to a fixed memory address, then removes the stack frame held in a4, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_word_block_saved`: Identical logic to R1: saves d2 on the stack, loops d0 times OR-ing eight source words from a0 into two accumulators d1 and d2, writes each accumulator four times as alternating 8-byte blocks to a1, then restores d2 and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_unlk_movem_rts`: Short code fragment that clears the memory at an offset from a3, then copies the memory at an offset from a5 to a fixed memory address, then removes the stack frame held in a4, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `or_fill_word_block_saved`: Identical logic to R1: saves d2 on the stack, loops d0 times OR-ing eight source words from a0 into two accumulators d1 and d2, writes each accumulator four times as alternating 8-byte blocks to a1, then restores d2 and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_accumulated_pairs_loop`: Entered mid-loop: writes the current values of d1 and d2 alternately as four 8-byte blocks to a1, then branches back two bytes backward via dbra d0 to repeat.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_pointer_chain_offsets`: Loads a base address from a PC-relative table into a0, stores it at offset negative 8 of the structure pointed to by a4, then successively adds decimal constants (39544, 64, 40960, 9600, 16820) and stores each resulting value at offsets negative 12, negative 20, negative 16, and negative 24 of the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_accumulated_pairs_loop`: Entered mid-loop: writes the current values of d1 and d2 alternately as four 8-byte blocks to a1, then branches back two bytes backward via dbra d0 to repeat.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_pointer_chain_offsets`: Loads a base address from a PC-relative table into a0, stores it at offset negative 8 of the structure pointed to by a4, then successively adds decimal constants (39544, 64, 40960, 9600, 16820) and stores each resulting value at offsets negative 12, negative 20, negative 16, and negative 24 of the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_accumulated_pairs_loop`: Entered mid-loop: writes the current values of d1 and d2 alternately as four 8-byte blocks to a1, then branches back two bytes backward via dbra d0 to repeat.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_sound_parameter_table`: Writes six 32-bit constants into consecutive negative offsets from a4, each value derived by adding an immediate constant to the previous result, populating a table of sound or audio parameters in the structure pointed to by a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_dbra_move_rts`: Short code fragment that loops back while counting down d0, then copies the top of the stack to d2, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_offset_table_in_stack`: Stores the value in d0 into seven consecutive longword slots on the stack below a4, each slot holding d0 plus an increasing cumulative offset (starting at 40960 and growing by 9600, 7284, 1280, 5120, and 11520).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_sprite_data_wait_dma`: Copies 72 records of ten bytes each (two longs and one word) from a source table pointed to by a0 plus an offset in d0.w into chip memory at offset 11696 of the structure referenced via a4+14, advancing both pointers by ten bytes per record.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_cumulative_offset_table`: Repeatedly adds a constant to d0 and stores the running total as a long at successive negative offsets from a4, building a table of seven cumulative values starting with the initial d0 at offset minus 16.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_records_and_configure_audio`: Loops for the count in d0, copying 10-byte records from a0 to a1 (two longs and one word each iteration), then polls bit 6 of DMACONR until clear before writing four values into offsets 64 through 88 of the structure pointed to by a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_second_offset_table_segment`: Adds successive constants (16820, 1280, 5120, 11520, 11520, 11520, 26696) to d0 and stores each running total as a long at negative offsets from minus 32 through minus 64 relative to a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_dma_and_set_audio_registers`: Polls bit 6 of DMACONR until it is clear, then copies a long from offset 14 of a4 to offset 72 of a6, clears the word at offset 96, copies a long from offset 50 of a4 to offset 84, clears the word at offset 102, writes 938 to offset 64, clears the word at offset 66, and writes 51220 to offset 88.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_third_cumulative_offset_table`: Repeatedly adds constants (11520 three times, 26696, 53576, 39944, 1280, 5120) to d0 and stores each running total as a long at various negative offsets from a4, producing ten table entries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_movea_moveq_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then copies the memory at an offset from a4 to a0, then loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_partial_offset_table_segment`: Stores the initial d0 value at offset minus 64 of a4, then adds successive constants (53576, 39944, 16840, 1280, 5120) to d0 and stores each running total at negative offsets from minus 4 through minus 68.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `fill_audio_tone_table_entries`: Loops four times writing a pair of words (low and high halves of d0 incremented by 40 each iteration) into successive 8-byte slots at a0, then loops seven more times writing the constants 12990 and 256 into another set of 8-byte slots, and finally stores a pointer to a local table at offset 128 of a6 while clearing offset 136.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_longs_then_zero_fill_buffer`: Stores two cumulative values from d0 into negative offsets of a4, loads source and destination pointers from the stack frame, copies 9949 longs from source to destination in a loop, then clears 49 longs at the destination in a second loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_seven_tone_table_entries`: When d1 is zero, loops eight times writing the constants 13454 and 256 into successive 8-byte slots starting at a0, then stores a pointer to a local table at offset 128 of a6 and clears the word at offset 136.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_dbra_clr_rts`: Short code fragment that copies the memory at an offset from a4 to a1, then copies 9949 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies 49 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a6, then clears the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_block`: Clears a block of memory starting at the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `expand_source_words_to_destination_buffer`: Loops d0 times, reading pairs of 32-bit words from the source pointed to by a0 (ten words per iteration in the first path, five in the second), OR-folding them into one or two accumulator registers, then writing those accumulators repeatedly into the destination buffer at a1.
- `frag_move_lea_rts`: Short code fragment that copies a fixed memory address to the memory at an offset from a4, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49192 to the memory at an offset from a3, then returns.
- `frag_move_ori_rts`: Short code fragment that copies the memory at an offset from a4 to a fixed memory address, then copies the memory at an offset from a4 to d0, then merges 49152 into d0, then copies 16383 to the memory at an offset from a3, then copies d0 to the memory at an offset from a3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_vertical_blank_interrupt_counter`: Reads the CIA interrupt request register and if bit 5 is clear, writes a mask to the interrupt request register and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_rts`: Short code fragment that merges 49152 into d0, then copies 16383 to the memory at an offset from a3, then copies d0 to the memory at an offset from a3, then returns.
- `check_joystick_fire_button_state`: Reads a global flag byte and if nonzero clears it, then reads a 16-bit value from a table and compares its low byte to the saved flag; on match it returns the high byte shifted right by eight.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_frame_and_setup_dma`: Increments a 16-bit frame counter at offset 6 of a structure pointed to by a4, triggers animation state changes at counts 30 and 59 on a global object in a6, then cycles through sprite frame indices using modular arithmetic with boundaries at 103 and 113.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_beq_moveq_rts`: Short code fragment that tests bit 7 of d0, then branches if the last result was zero, then loads 255 into d0, then returns, then loads 44 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_frame_and_blit`: Updates a frame counter stored at offset 6 of a structure in a4, cycling it between 0 and 112 with direction controlled by a flag at offset 3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_sprite_pointer_table`: Reads a 32-bit value from offset minus four of the global base pointer in a4, then loops five times writing that value as two 16-bit halves into consecutive eight-byte entries starting at a table, incrementing the source value by forty each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_blitter_list_and_wait_dma`: Waits for the blitter by polling bit 6 of DMACONR, then writes coprocessor instruction words (including values 15190, 256, 15686 and a rotating pattern seeded from a fixed address) into a command buffer pointed to by a0, advancing eight bytes per entry.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_sprite_pointer_table`: Reads a 32-bit value from offset minus four of the global base pointer in a4, then loops five times writing that value as two 16-bit halves into consecutive eight-byte entries starting at a table, incrementing the source value by forty each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `program_audio_playback_parameters`: Waits for the DMA bit in DMACONR to clear, then stores values from a source structure into an audio channel structure at offsets 80, 100, 68, 70, 76 and 98.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_audio_entry_terminators`: Loops writing the upper word of d0 into offset 6 of eight-byte entries at a0, advancing by 8 each time and OR-ing bit 1 into the address value, until a counter in d1 reaches -1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_hunk_segment_table_entries`: Loops writing source and destination address pairs (computed by adding a base register to two offsets in a table at a4) into a segment descriptor structure pointed to by a6, setting type code 34 and clearing padding fields, advancing the pointer by 8 bytes each iteration until the second computed value equals zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_audio_list_end_marker`: Loops seven times writing constants 16182 and 256 into offsets 2 and 6 of eight-byte entries at a0, advancing by 8 each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_audio_channel_sequence`: Writes playback parameters into an audio channel structure at offsets 76, 98, 72, 96, 64, 66, 88 and 90.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then clears the memory at an offset from a3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `play_audio_sample_and_poll_input`: Writes parameters into an audio channel structure, increments a counter at offset 8 of a source structure wrapping at 60, then checks a flag at offset 26 of another structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `trigger_audio_and_scan_joystick`: Checks a word at offset 26 of the structure in a5; if zero it returns immediately.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_interrupt_audio_playback`: Clears a word at offset 8 of the structure in a4, selects one of three values based on comparisons with 10, 20 and 30, waits for DMA to clear, then programs an audio channel using offsets from the source structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_joystick_and_update_flags`: Calls another routine, then loops 50 times invoking a function pointer at offset 20 of the structure in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_st_move_movem_rte`: Short code fragment that sets the memory at an offset from a4 to all ones, then copies 112 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_branch_on_flags`: Loads a longword from the buffer pointed to by a0 (post-increment), compares it against d1, and branches if not equal.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_btst_beq_bne_rts`: Short code fragment that copies 64 to the memory at an offset from a6, then copies 532 to the memory at an offset from a6, then copies 33282 to the memory at an offset from a6, then copies a fixed memory address to d0, then tests bit 6 of d0, then branches if the last result was zero, then tests bit 7 of d0, then branches if the last result was not zero, then copies 3 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `adjust_vertical_position_by_flags`: Tests bit 0 of d0; if set and a signed word at offset -84 from a4 is greater than 14, subtracts 2 from that word.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies 3 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `adjust_position_and_set_mode`: Decreases a signed word at offset -84 from a4 by 2 if it exceeds 14.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies 3 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_joystick_input_and_adjust`: Loops reading CIAA_PRA for joystick/mouse input, adjusting two 16-bit values at offsets negative 84 and negative 82 of the structure in a4 by plus or minus 2 based on flag bits from the input word.
- `update_blitter_channel_registers`: Updates Amiga blitter channel registers (A1/ADCON/BHR/BMOD/AHR/AMOD/DENYBLiT) for a given audio channel structure, computing source addresses from row and column offsets scaled by 200 bytes per row, waiting for the blitter to become idle via DMACONR bit 6 before writing.
- `count_set_bits_in_channel_flags`: Computes a byte offset into a data table using two word values from negative offsets of the structure in a4, then tests four consecutive 40-byte records for individual bit flags.
- `advance_audio_channel_sequence`: Advances an audio channel's sequence by reading command words from a data table pointed to via a jump table indexed by d0, updating sub-state fields at offsets -98 and -94 of the channel structure in a4, calling a blitter-update subroutine multiple times per state transition, and storing the final table pointer back to offset -72 before returning.
- `advance_audio_channel_state`: Reads a 16-bit counter at offset negative 98 from the structure in a4, sets it to 2 if it was 6 or more (otherwise selects an increment of 0), adds the selected value back, and decrements a second 16-bit counter at offset negative 96 by one.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_sprite_from_coords`: Computes a linear offset from two 16-bit coordinate fields in d0, waits for DMA bit 6 in DMACONR to clear, then writes base addresses at offsets 72, 76, and 80 of the structure pointed to by a3 using pointers from negative offsets of a4.
- `parse_serial_command_stream`: Reads bytes one at a time from a serial input routine, accumulating them into a local buffer of up to six entries initialized to 42.
- `compare_entry_against_table`: Computes an offset from a value in d4 by subtracting one and multiplying by six, then adds it to a table address loaded via PC-relative lea.
- `call_dispatch_function_repeatedly`: Sets d0 to zero and calls the routine at offset 20 of the structure in a5 exactly twenty times in sequence, then restores registers d2 through d5 and a2 from the stack and returns.
- `copy_entry_and_write_registers`: Copies a six-byte entry (one long and one word) from a PC-relative table indexed by a value in d0 into a global buffer at offset 5600 of the structure in a4.
- `configure_and_start_ride`: Selects a ride configuration from a table based on d0, writes parameters (speed 938, duration 10400ms, etc.) to the structure at a3+64, starts DMA, then waits for joystick fire button via CIAA_PRA before calling a serial command parser and sending repeated commands.

### logged disk load from Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf

- `initialize_audio_display_and_wait`: Calls five subroutines, configures audio DMA registers at offsets 142 through 148 of the structure in a6 with values 18051, 3780, 56, and 208, sets up additional parameters at offsets 256 through 266, stores a copper list address into a global variable, then calls another routine.
- `expand_and_replicate_source_pattern_data`: Reads 80 bytes (twenty longwords) from the source buffer at offset 4 of the structure in a4, OR-folds them into four accumulator registers by column, then writes each set of four longwords to the destination at offset 28 of that structure five times.
- `fill_eight_byte_descriptor_table_entries`: Loops eight times writing two word values (21394 at offset 2 and 256 at offset 6) into consecutive eight-byte slots starting from a local table.
- `copy_block_and_configure_two_audio`: Copies 10000 longwords from the source at offset 12 of the structure in a4 to the destination at offset 16.
- `clear_and_fill_chip_memory`: Clears 11967 longwords at the address stored in offset 20 of the structure in a4 to zero.
- `initialize_data_pointer_table`: Computes a base address by adding a large PC-relative offset to a local code address, clears a word and a byte at that base, then stores ten absolute addresses (each computed as the code base plus a distinct constant offset) into consecutive longword fields from offset 4 through offset 40 of the structure.
- `initialize_display_and_load_copper`: Checks bit 5 of the interrupt request register and exits early if clear.
- `program_multi_channel_audio_playback`: Computes byte offsets from d0 and d1 multiplied by constants 80 and 5600, then programs two groups of audio registers through a6.
- `reprogram_audio_channels_with_new`: Waits for DMA bit 6 to clear, then selects a base pointer from either offset 12 or offset 16 of the structure in a4 depending on bit 1 at offset 2.
- `play_audio_frames_with_dma_wait`: Iterates through a sequence of audio playback steps by repeatedly clearing bit 0 at offset 2 of the structure in a4, spinning until bit 0 is set again, calling an audio playback subroutine with a frame counter in d0 and a channel index in d1, then toggling bit 1 at offset 2.
- `initialize_audio_playback_state_and`: Stores a computed address into a global variable, calls a routine at offset 14 of the structure in a5, then scans 127 bytes from offset 952 of a data block looking for a value greater than a threshold.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `update_audio_channel_playback`: Increments a frame counter in a global structure, resets it when it reaches a limit, and selects one of four audio channels by dividing the counter by 3.
- `process_display_command_entry`: Reads a 4-byte command entry from a table indexed by a counter in d1, combines high and low nibbles of the second word into an index, looks up a record in a table at a3 with stride 30 bytes, and computes a playback position by adding a signed offset.
- `update_playback_position_with_clamping`: Reads a 12-bit value from the word at a6, compares it against the current position at offset 16, and sets a direction flag at offset 22 if the new value is smaller.
- `dispatch_camera_command`: Dispatches on a 4-bit command nibble at offset 2 of the structure in a6: updates a clamped playback position, scrolls a vertical coordinate at offset 18 with bounds at 0 and 64, adjusts a horizontal position at offset 16 with wrap-around constants 113 and 856, or toggles bit 1 of the CIAA Parallel Register A. Each branch writes resulting coordinates back to output fields in a5 before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.

### Haegar (1991)(Kingsoft)(Disk 1 of 3)[cr Nemesis].adf bytes 303104-306176 (code never loaded by a reference run)

- `initialize_graphics_display_system`: Loads file data into chip memory via disk I/O operations, validates a specific signature at offset 1020 of the loaded block, then initializes custom chip registers for display dimensions and control.
- `frag_lea_clr_tst_beq_rts_2`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `compute_sprite_position_from_tile`: Computes pixel coordinates from tile indices passed in d0 (high word for column, low word for row) by multiplying the row by 200 and combining shifted bit fields for the column, then waits until bit 6 of the custom DMA control register is clear before writing the resulting x and y positions plus width and height values into a sprite structure at offsets 72 through 102 of the object pointed to by a3.
- `handle_keyboard_interrupt`: Reads the interrupt request register and writes it back to acknowledge the interrupt, then reads the CIAA serial data register (keyboard data), clears it, and sets bit 6 of the CIAA control register A. It inverts the serial byte and rotates it right through carry; if carry is clear it stores the result into a global byte variable.
- `scan_keyboard_code_table`: Reads a global byte variable; if it is zero the routine returns -1.
- `initialize_sprite_display_entry`: Calls another routine, then polls bit 6 of the disk-in-use register until it clears.
- `enter_four_digit_code_entry`: Initializes a four-byte buffer with asterisk markers and reads keyboard scan codes from a global variable.
- `allocate_audio_channel_data`: Computes an address by adding a large offset to its own PC and stores it into a global pointer.
