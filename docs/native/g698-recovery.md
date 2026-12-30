# Game 698 (zool (1992)(gremlin)[cr csl][t +1 dc]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00698). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1810128 top-level bytes in 76 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 78 of 78 units identical (bytes and relocations), 251 raw-word lines |
| Functions named and described | pass, 119 of 119 named (0 author symbols), 119 of 119 described (46 by rule, 64 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 560 of 565 (99.12%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1862 of 1890 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 12656 |
| code | 5806 |
| data | 1715820 |
| padding | 70 |
| unused | 75776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf:bootblock | 1 | 168 | 3 |
| logged disk load from Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf boot-block load | 1 | 163 | 2 |
| logged disk load from Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| logged disk load from Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 250 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 240 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 44 | 4 |

## Cases handled

- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1651 non-empty blocks: matched against track-loaded segments
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1717 non-empty blocks: matched against track-loaded segments
- 195 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: the boot block reads 5632 bytes from disk offset 512 to an address (found statically); recovered as a unit
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: the boot block reads 6144 bytes from disk offset 12288 to an address (found statically); recovered as a unit
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: the boot block reads 1536 bytes from disk offset 897024 to an address (found statically); recovered as a unit
- runtime segment an address: 195 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 233 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr302025-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 36 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (18 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (33 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr302025-unpk00) and runtime segment an address (play-deep-nr302025)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-deep-nr302025) and runtime segment an address (play-deep-nr302025-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: 3 logged loads cover 13312 bytes of the image
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 12-23 (bytes 6144-12288) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.04)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 36-36 (bytes 18432-18944) outside the filesystem hold data, not code (opcode density 0.020, entropy 4.55)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 568-570 (bytes 290816-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.31)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 572-580 (bytes 292864-297472) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.01)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 582-586 (bytes 297984-300544) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 588-820 (bytes 301056-420352) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.01)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1612-1616 (bytes 825344-827904) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.01)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1622-1630 (bytes 830464-835072) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.24)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1632-1635 (bytes 835584-837632) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.13)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1642-1651 (bytes 840704-845824) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.18)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1659-1663 (bytes 849408-851968) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.06)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1679-1683 (bytes 859648-862208) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.05)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1699-1702 (bytes 869888-871936) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1738-1751 (bytes 889856-897024) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.99)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 1 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf: blocks 1755-1759 (bytes 898560-901120) hold ASCII text
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: blocks 2-41 (bytes 1024-21504) hold ASCII text
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: blocks 1098-1100 (bytes 562176-563712) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.17)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: blocks 1102-1112 (bytes 564224-569856) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.83)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: blocks 1118-1118 (bytes 572416-572928) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.02)
- zool (1992)(gremlin)[cr csl][t +1 dc](disk 2 of 2)/Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 2 of 2).adf: blocks 1146-1759 (bytes 586752-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.39)
- 3 packed track region(s), 1203200 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `clear_memory_and_transfer_data` (runtime segment an address): Clears a block of memory, configures custom hardware registers, and enters a loop that calls a subroutine to transfer data from one location to another. Kind: disk track/sector loader with hardware sync check. Pass path: The loop continues to `u4__sub_0124` and the subsequent data transfer loop `u4__l0_00B6` which populates memory via `u4__sub_0238` (likely a DMA/Disk read) until the sector/track count is satisfied..
- `frag_lea_rts` (runtime segment an address): Short code fragment that loads the address of a fixed memory address into a6, then returns. Kind: disk hardware/track check. Pass path: the instruction immediately following the call (the code continues execution normally).

## Functions


### Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf:bootblock

- `load_stages_and_unpack_bootblock`: Reads three disk segments into memory with device I/O and copies a block of boot code to its destination.
- `unpack_and_shift`: Loads a long value from memory, extracts a byte from it, stores the word portion in a global variable, sets a condition code register to a specific value, and performs a right rotate operation on the long value.
- `shift_and_accumulate`: Shifts a long value right by one bit in a loop, accumulates results in a register, and calls another routine when the shift operation completes.

### logged disk load from Zool (1992)(Gremlin)[cr CSL][t +1 DC](Disk 1 of 2).adf boot-block load

- `emit_word_and_shift_bitstream`: Reads a longword from the stream behind the input pointer, stores a 16-bit word combining its low byte with the high byte of a register, and returns the longword shifted right with its top bit set.
- `shift_bit_buffer_by_count`: Shifts a bit buffer right one bit per loop iteration for the count held in a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `increment_color_register`: Compares a word in d0 to a constant; if it is less than that constant, it calls another routine, otherwise it enters an infinite loop that increments a color register.
- `frag_movem_movea_lea_cmpi_blt_addq_bra`: Short code fragment that saves registers on the stack, then copies a4 to a1, then loads the address of the memory at an offset from a4 into a0, then compares d0 with 146, then branches if the comparison was less, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_mulu_move_bsr_movem_rts`: Short code fragment that multiplies d0 by 12 (unsigned), then copies 12 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_memory_and_transfer_data`: Clears a block of memory, configures custom hardware registers, and enters a loop that calls a subroutine to transfer data from one location to another.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_bsr_move_addq_bclr`: Short code fragment that calls another routine, then copies d1 to the memory at a6, then copies a location in the code to d2, then adds 3 to d2, then clears bit d2 of d1, then copies d1 to the memory at a6.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a6, then returns.
- `clear_bit_poll_status`: Calls a subroutine to get a bit index, clears that bit in a byte at the address register, then calls two more subroutines.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of the memory at a6, then jumps to another point in the code.
- `modify_status_and_loop_data`: Sets and clears bits in a byte at a6, then enters a loop that compares a byte from a memory offset with itself and calls another routine.
- `process_object_collision_and_update`: Iterates through a list of data structures, clearing word-sized fields and checking for a specific marker, then performs bitwise comparisons and rotations on values to determine if a secondary routine should be called to update object states or clear remaining slots in a buffer.
- `clear_slots_when_ready`: Counts down a data register while a word after a pointer stays zero, then clears four longword slots, three through separate address registers and one just after the third.
- `frag_lea_bsr_movea_tst_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a6, then calls another routine, then copies a6 to a4, then tests d1, then returns.
- `nop_padding`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_copper_and_decode_graphics`: Sets up hardware registers including COP1LCH, DMACON, and INTENA, then copies data into memory and enters a loop that decodes packed nibbles from a source buffer into bitplanes while managing interrupt states.
- `level5_interrupt_handler`: Saves all registers and status, checks INTREQ bit 5, sets the level 5 flag byte and calls the game interrupt routine, then acknowledges INTREQ with 112 and returns from exception.
- `frag_clr_tst_beq`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_packed_nibbles_to_bitplanes`: For each of 16 outer iterations and 30 inner iterations, reads a packed word from the source pointer in a1, extracts three 4-bit nibbles (high byte, middle nibble, low nibble), compares each against the counter in d6, and increments bytes at the destination pointer in a0 by 1 or 16 accordingly to set bitplane values; advances the destination by 4 bytes per entry.
- `decrement_palette_color_components`: For each of 16 outer iterations and 30 inner iterations, reads a packed 12-bit color word from the pointer in a1, extracts three nibbles representing red, green, and blue components, decrements each non-zero nibble by one, repacks the result into a word and stores it back at the same address before advancing the pointer.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decompress_bitstream_data`: Searches for a specific magic signature in memory before performing a bit-shifting decompression algorithm.
- `lz_bitstream_shift_refill_words`: Shifts the d0 bitstream left, refilling from d4-d7 and pulling a longword from -(a0) when it empties, and repeats d1 times before returning.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_misidentified_as_code`: This range consists entirely of sixteen-bit words with the value zero, which decode as no-op ori.b instructions targeting data registers; these are data words, not executable code, and do nothing when run as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_stack_with_self_references`: Repeatedly walks backward through the stack pointed to by a0, storing each successive address into the slot four bytes below it, creating a chain of self-referencing pointers that fills downward from the current stack position.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_and_chain_pointers`: Stores the high byte of d0 at offset 8456 and the low byte at offset 8458 of the structure pointed to by a0, then writes a chain of self-referential long pointers into the memory preceding a0 (from offset -4 down to offset -164).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_backward_pointer_chain_2`: Repeatedly stores a pointer value into successive 4-byte slots at negative offsets from the address in a0, building a backward-linked chain of self-referential pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_register_table`: A block of fourteen no-op word values that changes nothing when executed as code; this range is most likely a data table referenced by address from other code rather than working instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_backward_pointer_chain`: Stores a chain of backward-pointing pointers into memory below the structure base in a0, writing each slot with the address of the preceding slot.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroes_data_registers`: Contains fifteen no-op instructions that OR zero into various data registers, changing nothing; this range is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_backward_pointer_chain`: Stores a chain of backward-pointing pointers into memory below the structure base in a0, writing each slot with the address of the preceding slot.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroed_data_table`: A block of sixteen identical no-op words that changes no register state; this range is most likely a data table referenced by address from other code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clears_memory_below_pointer`: Stores successive pointers into consecutive longword slots at negative offsets from the address in a0, filling a large region of memory below that pointer with chained self-referential values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_register_padding`: Contains seventeen no-op instructions that OR zero into successive data registers, changing no values; this region is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clears_stack_frame_and_delays`: Writes a chain of self-referential pointers into 21 consecutive longword slots below the stack pointer in a0, then enters a loop that decrements a counter from 6000 to zero as a delay while calling another routine each iteration, continuing until a byte derived from d0 becomes zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_data_words`: This range contains fourteen sixteen-bit words of value zero, which decode as no-op ori.b instructions targeting data registers d0 through d6 and do nothing when executed as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_stack_with_self_pointers`: Repeatedly stores a pointer into register a0 at successive negative offsets from a0, writing the previous stored value as the content each time, building a chain of self-referential pointers downward through memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_register_bytes`: Fifteen consecutive no-op instructions that OR zero into successive data registers, each leaving its register unchanged; this region is most likely a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_stack_with_self_pointers`: Repeatedly stores a pointer into register a0 at successive negative offsets from a0, writing the previous stored value as the content each time, building a chain of self-referential pointers downward through memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_as_code`: This range contains sixteen no-op word values that are data, not executable code; they were misinterpreted by the disassembler as ori instructions targeting data registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_stack_region_and_delay`: Writes a descending chain of self-referential pointers across 164 bytes below the stack pointer in a0, then if the low byte of d0 masked with 253 is nonzero enters an infinite loop that repeatedly delays for 6000 iterations while calling another routine; otherwise clears a word at the address in a4 and clears bit 7 of a byte at offset 256 of the structure pointed to by a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroes_data_register_bytes`: Contains seventeen ori.b instructions each with an immediate value of zero applied to data registers d0 through d7, which leaves every register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `writes_constants_and_calls_subroutines`: Writes several immediate values to offsets in the structures pointed to by a4, a6, and a5, including word-sized constants at offsets 126, 158, and 126 of the structure in a6 and byte-sized values at offsets 768 and 4609 of the structure in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_as_code_2`: This range consists entirely of ori.b #0,nop-like instructions that are actually data words misinterpreted as code; it contains no meaningful executable logic and is most likely a data table referenced by address from other code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_stack_and_delay_loop`: Fills 38 consecutive longword slots below the stack pointer in a0 with successive decreasing addresses, then enters an infinite loop that busy-waits through a counter of 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_as_code_3`: This range is not executable code; it consists of fifteen no-op word-sized data values that decode as ori.b #0 to successive data registers, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_stack_and_delay_loop`: Fills 38 consecutive longword slots below the stack pointer in a0 with successive decreasing addresses, then enters an infinite loop that busy-waits through a counter of 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_as_code_4`: This range consists entirely of data words that were incorrectly decoded as instructions; it is not executable code but rather a table referenced by address elsewhere in the program.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_stack_and_delay_loop_2`: Writes the value in a0 backwards down 31 consecutive longword slots below a0, then if the low byte of d0 ORed with 136 is nonzero it enters an infinite loop that busy-waits 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_and_delay_loop`: Stores the high and low bytes of a word from d0 into offsets 8448 and 8450 of the structure in a0, then writes a chain of self-referencing pointers backwards from offset -4 to offset -80.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_pointer_chain_and_delay`: Writes a chain of self-referencing pointers backwards from offset -4 to offset -80 relative to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_short_chain_and_delay`: Writes a chain of self-referencing pointers backwards from offset -4 to offset -40 relative to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_btst_beq_move_dbra_bsr_clr_bcl`: Short code fragment that jumps to another point in the code, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.
- `frag_btst_beq_move_dbra_bsr_bra`: Short code fragment that tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_words_misidentified_as_code`: This range contains fifteen no-op ori.b instructions with immediate value zero targeting data registers d0 through d14 in sequence; these are raw data words that were misinterpreted as code by the disassembler and do not constitute a functional routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_btst_beq_move_dbra_bsr_clr_bcl`: Short code fragment that jumps to another point in the code, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_chain_and_clear_flag`: Writes a chain of self-referencing pointers backwards from offset -4 to offset -32 relative to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_move_dbra_bsr_bra`: Short code fragment that branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_word_spin_and_clear_flag`: Tests whether the low byte of d0 is nonzero; if so it enters an infinite loop that busy-waits 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_move_dbra_bsr_bra`: Short code fragment that branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts_2`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_chain_and_spin_forever`: Writes a chain of self-referencing pointers backwards from offset -4 to offset -36 relative to a0, then unconditionally enters an infinite loop that busy-waits 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_move_dbra_bsr_bra`: Short code fragment that branches if the last result was zero, then copies 6000 to d0, then loops back while counting down d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_bclr_rts_2`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_word_spin_and_clear_flag`: Tests whether the low byte of d0 is nonzero; if so it enters an infinite loop that busy-waits 6000 iterations and calls another routine each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_clr_bclr_rts_3`: Short code fragment that clears the memory at an offset from a4, then clears bit 2 of the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flag_and_return`: Zeroes a global pointer through an unaffiliated address register, then clears bit 2 of the status byte at offset 256 in a5 by ANDing with 247.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `pulse_status_bits_and_wait_blitter`: Calls another routine, sets bit 3 then clears bits 7 and 3 of the status byte at offset 256 in a5, busy-waits approximately 25660 iterations via dbra on d0 loaded with 40000, then polls bit 5 of the byte at offset 4097 in a5 until it is clear before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_data_words_2`: Consists entirely of fifteen ori.b #0,d0 instructions that change no register value; this range is a block of zero-valued data words misidentified as code, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_bclr_move_dbra_btst_bne_rts`: Short code fragment that pauses for one no-operation step, then clears bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_data_words_3`: Consists entirely of seventeen ori.b #0,d0 instructions that change no register value; this range is a block of zero-valued data words misidentified as code, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_bclr_move_dbra_btst_bne_rts_2`: Short code fragment that pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: This range contains fifteen sixteen-bit words of all zeros, which decode as repeated no-op instructions but are actually a data table referenced by address from other code rather than executed as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_data_words_5`: Consists entirely of eighteen ori.b #0,d0 instructions that change no register value; this range is a block of zero-valued data words misidentified as code, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: This range contains fifteen sixteen-bit words of all zeros, which decode as repeated no-op instructions but are actually a data table referenced by address from other code rather than executed as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then tests bit 5 of the memory at an offset from a5, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_data_words_6`: Consists entirely of sixteen ori.b #0,d0 instructions that change no register value; this range is a block of zero-valued data words misidentified as code, not executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_rts`: Short code fragment that branches if the last result was not zero, then returns.
- `frag_bsr_bset_nop_bclr_move_dbra_rts`: Short code fragment that calls another routine, then sets bit 3 of the memory at an offset from a5, then pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_stack_and_delay_loop`: Stores the value in a0 into ten consecutive longwords below a0 at offsets minus 4 through minus 40, then sets bit 7 and clears bit 3 of a byte at offset 256 of the structure pointed to by a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_bset_bclr_move_dbra_rts`: Short code fragment that pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code_2`: Consists entirely of fourteen ori.b #0,d0 instructions that are no-ops; these are data words misinterpreted as code and do not perform any meaningful operation or make any calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_bset_bclr_move_dbra_rts`: Short code fragment that pauses for one no-operation step, then sets bit 7 of the memory at an offset from a5, then pauses for one no-operation step, then clears bit 3 of the memory at an offset from a5, then copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_unreached_block`: Consists entirely of sixteen ori.b #0,d0 instructions that are no-ops; this range was never reached during execution and the words are data misinterpreted as code, performing no operation or making any calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_unreached_block`: Consists entirely of sixteen ori.b #0,d0 instructions that are no-ops; this range was never reached during execution and the words are data misinterpreted as code, performing no operation or making any calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_stack_and_delay_loop_2`: Stores the value in a0 into nine consecutive longwords below a0 at offsets minus 4 through minus 36, then runs a decrement-and-branch loop starting from negative 25536 until the counter reaches negative 1, acting as a delay.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts`: Short code fragment that copies 40000 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_word_at_offset_then_zero_block`: Stores the high and low bytes of a data register as two separate bytes at offsets 8424 and 8426 from a pointer in a0, then writes a chain of self-referencing longwords backward from offset negative four to offset negative eighty relative to that pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_self_pointer_chain_block`: Writes a sequence of twenty longwords backward from offset negative four through offset negative eighty relative to the pointer in a0, each entry pointing to the address of the preceding slot, forming a linked chain of self-references.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_self_pointers_backward`: Writes ten longwords backward starting at offset negative four through offset negative forty relative to the pointer in a0, each slot storing the address of the slot immediately above it (the previous write), producing a chain of self-referencing pointers into the structure pointed to by a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_self_referencing_longword_chain`: Starting from the pointer in a0, writes ten longwords at decreasing offsets from negative four down to negative forty (in steps of four), each storing the value of the previous offset so that every longword points back to the one just before it, forming a self-referencing chain.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_ten_entry_pointer_chain`: Writes ten longwords backward from offset negative four through offset negative forty relative to the pointer in a0, each entry referencing the address of the slot above it, forming a compact self-referencing chain without any return value computation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_self_referencing_longword_chain`: Starting from the pointer in a0, writes ten longwords at decreasing offsets from negative four down to negative forty (in steps of four), each storing the value of the previous offset so that every longword points back to the one just before it, forming a self-referencing chain.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `toggle_led_wait_2000_then_poll_bit5`: Sets bit 0 of the byte at offset 256 in a5, clears it, sets it again, delays 2000 iterations, then waits until bit 5 of the word at offset 4097 in a5 is clear and returns.
- `frag_move_clr_jmp`: Short code fragment that copies 240 to a fixed memory address, then clears the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `load_custom_ciab_and_base_pointers`: Loads the custom chip base into a6, the CIAB base into a5 and the address a fixed address into a4, then returns to the caller.
- `save_register_context`: Stores a series of registers into a table in memory and performs conditional logic based on bits in a global variable.
