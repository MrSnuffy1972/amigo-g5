# Game 6322 (little puff in dragonland (1989)(codemasters)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06322). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909208 top-level bytes in 73 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 45 of 45 units identical (bytes and relocations), 122 raw-word lines |
| Functions named and described | pass, 96 of 96 named (0 author symbols), 96 of 96 described (29 by rule, 57 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1285 of 1285 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 47580 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2040 of 2040 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 558785 |
| code | 7630 |
| data | 58348 |
| padding | 8477 |
| unused | 275968 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:PUFF | 7 | 337 | 11 |
| Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 88 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 207 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 71 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 898 | 30 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:PUFF#unpacked | 1 | 0 | 0 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 83 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 173 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 46 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 594 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- little puff in dragonland (1989)(codemasters)[cr csl]/Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:PUFF: crunched executable unpacked with ancient scan (Vice: Huffman compressor with RLE, 28672 -> 47580 bytes), 17 of 17 windows confirmed in reference RAM, loaded at $-396: recovered as u44
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- little puff in dragonland (1989)(codemasters)[cr csl]/Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- little puff in dragonland (1989)(codemasters)[cr csl]/Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:PUFF: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 47580 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:PUFF

- `frag_movem_jsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `decompress_with_pointer_patching`: Calls a function pointer in a4 multiple times to set up buffers, then enters a loop that reads bytes via a helper subroutine.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_lz_data_block`: Decompresses a block of data from a source buffer pointed to by a0 into a destination buffer pointed to by a1, using a circular output window of size d4.
- `frag_moveq_ori_move_movem_bra`: Short code fragment that loads 0 into d0, then merges 247 into d0, then copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_hardware_and_copy_boot_code`: Disables DMA and interrupts by writing the value 32767 to the custom chip DMACON and INTENA registers, clears COLOR00, then toggles bits in CIAB port B. It stores the address of chip RAM at decimal an address into a global variable, then copies 256 bytes from a local code table into that chip RAM location byte by byte using a loop with dbra, and finishes with a trap zero instruction.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then calls another routine, then jumps to another point in the code.
- `copy_words_and_init_traversal`: Advances the source pointer in a6 by 4 bytes, then copies 256 consecutive longwords from the source into a local buffer via a dbra loop.
- `traverse_binary_tree_nodes`: Walks a binary search tree by testing bits of a 32-bit value in d6 shifted right one bit at a time to decide left or right branches.
- `free_memory_blocks_in_loop`: Frees memory through exec in a loop of three passes, calling another routine on each pass, then clears a longword just before a pointer it was given.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.

### Little Puff in Dragonland (1989)(Codemasters)[cr CSL].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_jmp_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_arrays`: Calls several subroutines, stores a constant into a global variable, then loops 16384 times zeroing any word greater than 1012 in an array starting at a fixed address; afterwards it performs two separate 16-iteration loops that double each word from source arrays into destination arrays, interleaved with additional subroutine calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_registers_and_trap`: Saves all general purpose and address registers to the stack, loads a program-counter-relative address into a6 and stores it to a fixed global memory location, then executes system trap 0 before restoring all registers and returning zero in d0.
- `frag_move_lea_eori_subi_bne_rts`: Short code fragment that copies 607 to d0, then loads the address of a location in the code into a0, then exclusive-ors an address into the memory at a0 (advancing a0), then exclusive-ors an address into the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `double_words_and_call_handlers`: Loops sixteen times reading a word from the source buffer in a0, doubling it, and writing the result to the destination buffer in a1, advancing both pointers by one word each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_trap_zero_handler`: Executes a software trap with vector zero, restores all data and address registers from the supervisor stack using movem, zeroes d0, and returns.
- `frag_move_lea_eori_subi_bne_rts_2`: Short code fragment that copies 607 to d0, then loads the address of a location in the code into a0, then exclusive-ors an address into the memory at a0 (advancing a0), then exclusive-ors an address into the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_buffer_then_call_cleanup_routines`: Loops writing the 16-bit value in d1 into successive word positions of a buffer pointed to by a1, decrementing a counter in d0 until it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `xor_decrypt_memory_block`: XOR-decrypts 607 longwords of data starting at a global variable by applying two alternating 32-bit masks, decimal values corresponding to the hex constants in the eori instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_display_and_wait_for_start`: Resets display state by clearing a global variable, calling several sub-routines, and conditionally initializing sprite pointers and DMA/IRQ control registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 236 into d1, then returns.
- `save_state_enable_interrupts`: Saves the status register and two custom chip registers (at offsets 2 and 28) into a local structure pointed to by a6, then raises the supervisor state to level 7 with interrupt priority mask 3, enables all bits in Intenar and Dmaconr, clears Vposr, and sets bit 5 of Bplcon1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_pointers_copy_display_data`: Calls another routine, then stores pairs of 16-bit halves of computed addresses (derived from offsets within the structure in a6) into consecutive word slots starting at offset 2586.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 236 into d1, then returns.
- `save_state_enable_interrupts`: Saves the status register and two custom chip registers (at offsets 2 and 28) into a local structure pointed to by a6, then raises the supervisor state to level 7 with interrupt priority mask 3, enables all bits in Intenar and Dmaconr, clears Vposr, and sets bit 5 of Bplcon1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_pointers_copy_display_data`: Calls another routine, then stores pairs of 16-bit halves of computed addresses (derived from offsets within the structure in a6) into consecutive word slots starting at offset 2586.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_state_and_init_game`: Saves the status register and two words from the game-state structure into a save area, raises the processor interrupt mask to level 7, then initializes several fields in the game-state structure by setting two word fields to 32767, clearing one word field, setting another to 32, and storing pointers to tables relative to both the state base and the work base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_display_and_wait_input`: Resets display state by writing values to structures pointed to by a5 and a6, then enters a loop waiting for a specific character input or a button press on port A. Upon exit, it reconfigures the custom chips' display window, DMA, and interrupt settings.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_state_and_init_game`: Saves the status register and two words from the game-state structure into a save area, raises the processor interrupt mask to level 7, then initializes several fields in the game-state structure by setting two word fields to 32767, clearing one word field, setting another to 32, and storing pointers to tables relative to both the state base and the work base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_disk_drive_and_reset`: On the zero-flag branch, stores pointer offsets into fields at offsets 2618 through 2646 of the structure in a6 and copies ten longwords from offset 23352 onward into a global table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_display_and_await_keypress`: Initializes display parameters by setting scroll values at offsets 150 and 154 of the structure in a5 to 32767, clears offset 322, sets offset 156 to 32, and configures pointer fields at offsets 132, 332, 2176, and 2288.
- `decrement_timer_and_fill_display_buffer`: Decrements a word counter at offset 336 of the structure in a6 and returns if it is nonzero; otherwise reads a 16-bit value from a pointer at offset 332, resets the counter to 350 when that value equals 4095, and calls a function pointer stored at offset 2176 when the value equals 65535.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_game_state_and_run_frame`: Clears DMA, plays a short audio tone via AUD0LCH/AUD0LEN/AUD0VOL, zeroes sprite data at offset 680ac in chip RAM, copies a 16384-word block from one chip-RAM region to another, initializes several game-state fields, then enters a main loop that calls numerous sub-routines for game logic and rendering each frame.
- `copy_interleaved_word_blocks`: Copies eight 16-bit words per iteration from a source region starting at offset 258 of the global structure to a destination region, advancing both pointers by 20 bytes each pass.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_tile_map_data`: Stores a function pointer at offset 2176 and an output pointer at offset 2288 in the structure pointed to by a6, then loops 19 times reading 40 bytes each from a source table at offset 656 through a subroutine call.
- `frag_subi_beq_asl_lea_adda_movea_bsr_mo`: Short code fragment that subtracts 32 from d0, then branches if the last result was zero, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a1, then adds d0 to a1, then copies the memory at an offset from a6 to a0, then calls another routine, then copies a0 to the memory at an offset from a6, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (8 times in a row), then adds 1 to a0, then returns.
- `poll_joystick_via_cia_registers`: Tests bit 3 of a word at offset 30 of the structure in a5; if set, reads CIAA_SDR into d0, sets bit 6 of CIAA_CRA, waits for 1536 iterations, then clears bit 6 of CIAA_CRA. The value read from CIAA_SDR is rotated right by one bit but not stored before the register write.
- `store_chip_memory_addresses`: Stores the high and low 16-bit halves of five computed addresses into word-sized fields at offsets 2698, 2618, 2626, 2634, and 2646 of the structure in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_ten_longs_to_fixed_buffer`: Copies ten consecutive longwords from the source pointer in a0 into a fixed destination at address 29208, advancing both pointers with post-increment addressing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_addresses_and_copy_longs`: Stores the high and low halves of four addresses derived from a0 (spaced by 2400 bytes) into word fields at offsets 2618 through 2652 of the structure in a6, then copies ten longwords from offset 7168 relative to a0 into a fixed buffer starting at address 29208.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_ten_longs_to_fixed_buffer`: Copies ten consecutive longwords from the source pointer in a0 into a fixed destination at address 29208, advancing both pointers with post-increment addressing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_addresses_and_copy_longs`: Stores the high and low halves of four addresses derived from a0 (spaced by 2400 bytes) into word fields at offsets 2618 through 2652 of the structure in a6, then copies ten longwords from offset 7168 relative to a0 into a fixed buffer starting at address 29208.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_ten_longs_to_fixed_buffer`: Copies ten consecutive longwords from the source pointer in a0 into a fixed destination at address 29208, advancing both pointers with post-increment addressing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_three_address_pairs`: Advances a0 by 2400 bytes and stores the high and low halves of three successive addresses (spaced 2400 bytes apart) into word fields at offsets 2626, 2634, 2646, and 2642 of the structure in a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_3`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (5 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_three_address_pairs`: Advances a0 by 2400 bytes and stores the high and low halves of three successive addresses (spaced 2400 bytes apart) into word fields at offsets 2626, 2634, 2646, and 2642 of the structure in a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_3`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (5 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_partial_pointer_coordinates`: Stores only the high word of d0 into the field at offset 2626 of the structure in a6, then advances a0 by 2400 decimal and stores the low and high words of that address at offsets 2634 and 2638, and advances a0 again by 2400 to store the result at offsets 2642 and 2646.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_sprite_and_store_coordinates`: Checks whether a global pointer is zero; if so it calls another routine to allocate a structure, initializes the field at offset 26 of that structure to negative 4, and clamps the sum of offsets 26 and 2 to a minimum of 34 by setting offset 26 to 4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_swap_adda_rts`: Short code fragment that copies a0 to d0, then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then adds 2400 to a0, then copies a0 to d0, then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_sprite_clamp_store_coordinates`: Calls another routine to obtain a structure pointer; if the result is zero it sets offset 26 to negative 4, clamps the sum of offsets 26 and 2 between 34 and 117 by adjusting offset 26 and optionally setting offset 0 to 96, then stores the low word of the returned value into offset 2642 of the structure in a6 and stores the pointer plus 2400 at offsets 2650 and 2654.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_swap_rts`: Short code fragment that copies a0 to d0, then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_sprite_clamp_store_coordinates`: Calls another routine to obtain a structure pointer; if the result is zero it sets offset 26 to negative 4, clamps the sum of offsets 26 and 2 between 34 and 117 by adjusting offset 26 and optionally setting offset 0 to 96, then stores the low word of the returned value into offset 2642 of the structure in a6 and stores the pointer plus 2400 at offsets 2650 and 2654.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_swap_move_rts`: Short code fragment that swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clamp_position_compute_remainder_inline`: Adds the word at offset 26 of the structure in a1 to d2, clamps the result between 34 and 117 by setting offset 26 to 4 or 0 and writing 96 into offset 0 when the upper bound is exceeded.
- `loop_bounce_clamp_two_objects`: Loops twice over two consecutive 36-byte structures starting at a fixed address.
- `advance_entity_state_machine`: Manages a multi-phase state machine: when active, it increments a frame counter up to eight ticks then resets and calls another routine; when inactive, it decrements a global timer and upon reaching zero checks two entity structures at fixed addresses for position bounds before activating the state.
- `handle_multi_phase_object_lifecycle`: When the field at offset 34 of the structure in a0 is negative and a global counter is non-negative, it scans up to 128 entries starting at a fixed address looking for one with type 65 at offset 6 and matching layer at offset 34.
- `process_level_33_object_sequence`: Checks whether a global variable equals 33.
- `process_level_object_sequence`: Checks whether a global variable equals 1 and another countdown timer is negative, then scans up to 128 entries at a fixed address for one with type 80 at offset 6 and layer 1 at offset 34; on match it sets a flag at offset 16, increments the global counter, and adjusts direction or velocity fields at offsets 8, 22, and 23 depending on whether the counter is below 5 or reaches zero.
- `check_global_flag_and_spawn_entities`: Tests a global word and if it is positive, checks the entity in a6 (word at offset 34 must be zero, word at offset 0 must not exceed 80) and a byte flag; when all conditions pass it sets a global word to 1.
- `clear_entity_states_and_advance_counter`: Calls the lookup routine with id 47, saves d2 into d3, then calls it again with id 42; on success clears the byte at offset 16 of both found entity structures via a6.
- `advance_global_state_machine`: Loads a global structure into a1 and reads the signed word at offset 16; if zero it calls the lookup routine with ids 37 and 38, clears the byte at offset 16 of the second found entity, and writes 44 into the word at offset 6 of the first result.
- `frag_moveq_bsr_bne_move_clr_rts`: Short code fragment that loads 48 into d0, then calls another routine, then branches if the last result was not zero, then copies d2 to d3, then loads 45 into d0, then calls another routine, then branches if the last result was not zero, then clears an indexed entry from a6, then copies 39 to an indexed entry from a0, then returns.
- `search_entity_table_by_id`: Loads the base of an entity table into a0 and checks up to three entries by reading index bytes from offsets 16, 17, and 18 of the structure in a6, multiplying each by 36 to form an offset into the table, and comparing the word at offset 6 of each candidate slot against d0; returns when a match is found or all three are exhausted.
- `increment_counter_on_position_match`: Checks that a global counter is below 15 and non-positive, then verifies type and coordinate fields of the structure in a6 against specific bounds (type 32, horizontal between 84-180, vertical between 148-180); if those fail it checks a second entity at a fixed address with similar bounds before incrementing the global counter.
- `initialize_table_entry_flags`: Loops 64 times over a table starting at a fixed chip-memory address, stepping by 36 bytes each iteration; for each entry it checks whether the word at offset 16 equals 1 and the signed word at offset 6 is less than 30, and if both are true it writes the value 128 as a longword to offset 0 of that entry.
- `update_sixty_four_object_positions`: Increments a global counter masked to two bits, reads a word from a fixed address clamping it to five, stores related values at two fixed addresses, then loops sixty-four times over a structure array with stride 36 bytes; for each active entry matching the counter and having a non-negative coordinate, it updates position fields, adjusts an animation counter, and calls another routine.
- `update_entity_state_machine`: Updates an entity's animation state by reading its type from offset 34 of the structure, advancing a frame counter at offset 26, and modifying position fields at offsets 0 and 2 using direction-dependent lookup tables.
- `check_trigger_zone_overlap`: Checks whether a trigger zone at offset 0 or 36 of a table overlaps a bounding box derived from coordinates in a6, returning 1 for the first match, -1 for the second (when a global equals 32), or 0 otherwise.
- `copy_palette_data_to_hardware`: Clears a global word, calls another routine, then copies 200 words from a chip-RAM table through a source pointer into the COLOR00 hardware register in two passes of 100 words each; after each pass it increments and masks a counter, and when both passes complete it decrements a frame counter, checking a joystick port bit to decide whether to continue or return.
- `add_bcd_bytes_to_structure_fields`: Saves a6, points it at a fixed address in chip RAM, clears the carry flag via writing zero to the condition code register, then performs four successive abcd.b additions from consecutive bytes below a5 into the four bytes at offsets 0 through 3 of the structure in a6, restoring a6 before returning.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 55636, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_movea_move_clr_dbra_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_clr_movem_jsr_rte`: Short code fragment that copies 16416 to a fixed memory address, then clears a fixed memory address, then saves registers on the stack, then copies several registers to or from memory (2 times in a row), then calls another routine, then restores saved registers from the stack, then copies 16416 to a fixed memory address, then copies 49184 to a fixed memory address, then returns from the exception.
- `initialize_display_and_interrupts`: Writes 16416 to INTENA to disable interrupts, clears a global word, copies eight words from chip RAM addresses starting at 1292 into the bitplane pointer area at a fixed address through a fixed address, calls another routine, then conditionally calls one of two other routines based on whether the global word is zero, and finally writes 16416 to INTREQ and 49184 to INTENA to acknowledge interrupts and re-enable them.
- `frag_move_tst_bne_rts`: Short code fragment that copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_movea_dbra_rts_2`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_dbra_rts`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_entity_array_from_template`: Loops 64 times to initialize each 36-byte entity slot in a global array by writing sentinel value 64537 at offset 0 and an incrementing index at offset 18.
- `initialize_entity_fields_by_type`: Compares the word at offset 6 of the structure in a4 against nine different constant values (16, 22, 25, 30, 33, 89, 65, 88, 80) and for each match sets specific words within the entity at offsets 4, 8, 14, 24, and 26 to type-dependent constants, or clears a global variable when the type is 80.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 6499 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_lea_jmp`: Short code fragment that copies d0 to d0, then loads the address of a fixed memory address into a7, then jumps to another point in the code.
- `frag_btst_bne_nop_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then pauses for one no-operation step (5 times in a row), then tests bit 14 of a fixed memory address, then branches if the last result was not zero, then returns.
