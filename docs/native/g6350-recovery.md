# Game 6350 (munsters, the (1988)(addictive)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06350). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905450 top-level bytes in 39 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 40 of 40 units identical (bytes and relocations), 50 raw-word lines |
| Functions named and described | pass, 76 of 76 named (0 author symbols), 76 of 76 described (27 by rule, 37 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 535 of 537 (99.63%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1046 of 1063 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 3690 |
| data | 2670 |
| padding | 18 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Munsters, The (1988)(Addictive).adf:bootblock | 1 | 216 | 12 |
| logged disk load from Munsters, The (1988)(Addictive).adf boot-block load | 1 | 135 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 109 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 75 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 47 of the 75 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- munsters, the (1988)(addictive)/Munsters, The (1988)(Addictive).adf: the boot block reads 3584 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 121266 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121266 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-deep-nr6mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed-unpk00): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 80 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr6mixed): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (52 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr6mixed-unpk00) and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address (play-deep-nr6mixed-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (33 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (33 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-deep-nr6mixed) and runtime segment an address): both forms recovered; writer: runtime segment an address (play-deep-nr6mixed) +68, runtime segment an address (play-deep-nr6mixed) +28
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-deep-nr6mixed)): both forms recovered; writer: runtime segment an address (play-deep-nr6mixed) +68, runtime segment an address (play-deep-nr6mixed) +28
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement
- munsters, the (1988)(addictive)/Munsters, The (1988)(Addictive).adf: 1 logged loads cover 0 bytes of the image
- 3 static segment(s), 298 bytes: code static descent found outside every recovered unit (RECOV_STATIC)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Munsters, The (1988)(Addictive).adf:bootblock

- `boot_load_and_copy_code`: Calls a subroutine to perform an initial disk read via DoIO, then reconfigures the IORequest in a1 with length 1024 and command 2 and calls exec.DoIO again.
- `frag_move_jmp`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.
- `load_boot_sector_and_jump`: Releases the joystick fire button via CIAA port A, reads disk track data ten times with a delay loop, waits for the fire button to be released, then enters a counter-driven loop that calls a disk read routine on every other iteration.
- `increment_counter_check_parity`: Calls a disk read routine ten times, incrementing a byte at offset 0 of the structure in a6 each iteration until it reaches 11, then increments a 16-bit word at offset 6.
- `setup_disk_dma_wait`: Clears bit 2 of the global byte at a fixed address using the joystick fire state from offset 6 of the structure in a6, then configures the disk controller by writing the sync word, pointer and control registers and polls the interrupt request register with a countdown timeout before returning or writing the disk length register on failure.
- `scan_sync_word_read_block`: Searches memory from a fixed start address for the disk sync word, skipping repeated sync words, and checks an unnamed routine's result until it matches.
- `frag_move_and_asl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then shifts d0 left by 1, then masks d1 with d7, then merges d1 into d0, then returns.
- `toggle_joystick_fire_button`: Reads the byte at offset 256 of the CIAA port A register, clears bit 0 to release the fire button, then increments and writes it back.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `send_disk_command_and_reset_dma`: Sets command 2 in the IORequest pointed to by a1, stores a callback pointer and values 3584 and 5632 into the message fields, then calls an external I/O function.
- `issue_disk_read_via_doio`: Sets up an IORequest in a1 for command 2 (disk read) with length a fixed address, sector count 3584, and other parameters, then calls exec.DoIO through the executive base.

### logged disk load from Munsters, The (1988)(Addictive).adf boot-block load

- `init_game_and_launch_chip_program`: Disables disk DMA, clears 16384 bytes of chip memory starting at address 40000 decimal, opens graphics.library (referenced by name in a string) and loads a copper list from a table into chip memory, then waits for the disk status to become non-negative and derives a state from a counter.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
- `init_sprite_type_flags`: Stores the constant a fixed address into eleven global memory locations and then stores the constant a fixed address into three additional global memory locations, before branching to another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `traverse_linked_list_initiate_audio`: Traverses a linked list structure using offsets from a base pointer in a6, searching for an entry with a specific status byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `issue_disk_i_o_request`: A 14-instruction routine that calls exec.DoIO to issue a disk input/output operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `traverse_linked_byte_structure`: Reads pointers from offsets 2, 6, and 14 of the structure in a0 to compute a starting address, then walks through a chain of nodes: each node holds a long-word offset and a null-terminated byte sequence; when a byte equals 1 it adjusts a pointer by subtracting 2, and when a byte is 0 it sets bits 3, 5, 6, and 7 of a byte pointed to by a4 before exiting.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_and_jump_chip`: Stores the value 2 at offset 28 of a1, loads an address from a global variable into a6, calls exec.DoIO through that pointer, then copies four bytes from a table in program memory to address 256, compares the destination pointer to 512, and jumps to chip memory at a fixed address.
- `frag_move_jmp_2`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `short_unnamed_routine`: A small routine of seventeen instructions entered from outside the static flow.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_and_jump_chip`: Stores the value 2 at offset 28 of a1, loads an address from a global variable into a6, calls exec.DoIO through that pointer, then copies four bytes from a table in program memory to address 256, compares the destination pointer to 512, and jumps to chip memory at a fixed address.
- `frag_move_jmp_2`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `short_unnamed_routine`: A small routine of seventeen instructions entered from outside the static flow.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_lea_move_cmpa_bne_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a location in the code into a3, then copies the memory at a3 (advancing a3) to the memory at a2 (advancing a2), then compares a2 with 512, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unidentified_runtime_routine`: A 14-instruction routine entered from outside static flow during a reference run; no pseudo-code, instruction listing, hardware register accesses, or calls are available to describe its behavior.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_lea_move_cmpa_bne_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a location in the code into a3, then copies the memory at a3 (advancing a3) to the memory at a2 (advancing a2), then compares a2 with 512, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unidentified_runtime_routine`: A 14-instruction routine entered from outside static flow during a reference run; no pseudo-code, instruction listing, hardware register accesses, or calls are available to describe its behavior.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmpa_bne_jmp`: Short code fragment that copies the memory at a3 (advancing a3) to the memory at a2 (advancing a2), then compares a2 with 512, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jmp_4`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_adda_bra_moveq`: Short code fragment that branches if the last result was not zero, then adds 254 to a0, then jumps to another point in the code, then adds d1 to a0, then loads 0 into d1, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jmp`: Short code fragment that branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jmp_5`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_adda_moveq_bra`: Short code fragment that adds d1 to a0, then loads 0 into d1, then jumps to another point in the code.
- `initialize_amiga_hardware_registers`: Stores values into a global variable at offset 14 and offset 6 of a structure in a0, then copies 9999 longwords from chip RAM address a fixed address to a fixed address in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_op_words`: Contains thirteen sixteen-bit words whose value decodes as a no-operation instruction on each data register, indicating this memory range is a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_move_lea_trap_clr_rts`: Short code fragment that masks d0 with 247, then copies d0 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then raises software trap 1, then clears d0, then copies a fixed memory address to d0, then returns.
- `set_supervisor_mode_and_init_cop`: Raises the processor to supervisor mode by writing 8192 to the status register, sets the stack pointer to chip RAM at a fixed address, calls a subroutine, then branches forward.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `perform_disk_read_with_dma_control`: Sets command 2 at offset 28 of an IORequest in a1, stores address an address at offset 40, length 3584 at offset 36, and 5632 at offset 44.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_lea_bsr_clr`: Short code fragment that copies 16896 to a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then clears a fixed memory address (3 times in a row), then does the same 3 steps again, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_rts`: Short code fragment that restores saved registers from the stack, then copies an address to the memory at an offset from a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_memory_for_marker_pattern`: Saves a global pointer at offset 14, replaces it with 57344, calls a subroutine, then restores the original pointer.
- `frag_lea_move_bsr_clr_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 0 to the memory at an offset from a6, then copies 1 to the memory at an offset from a6 (2 times in a row), then calls another routine (2 times in a row), then clears the memory at an offset from a6, then calls another routine (2 times in a row), then returns.
- `reset_disk_and_wait_interrupt`: Modifies bit 2 of the CIA PRB register based on a flag from offset 6 of the structure in a6, then stores a pointer from offset 14 of that structure into the custom DSKPTH register and sets ADKCON to 1024 and DSKLEN to 16384.
- `toggle_cia_bit_and_delay`: Reads the CIA PRB register at offset 256 from a1, clears bit 0, writes it back, then increments and writes again.
- `frag_move_andi_ori_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_and_delay_loop`: Reads a byte from the address in a2, tests bit 5, and loops decrementing d2 from 255 until that bit is clear.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_assembled_as_nops`: Consists of fifteen ori.b #0,d0 instructions that do not alter any register or memory; this range is a data table decoded as code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_and_delay_loop_b`: Reads a byte from the address in a2, tests bit 5, and loops decrementing d2 from 255 until that bit is clear.
- `decrement_counter_and_update_cia`: Compares two global variables; if they differ, it modifies the CIA PRB register by clearing bit 7 and setting bits 4 and 1, calls another routine nine times in a loop, then enters a second loop that decrements a global counter at offset 92, stores the result to offset 256 of a pointer, calls another routine, and continues until the two global variables match.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_assembled_as_nops_b`: Consists of fifteen ori.b #0,d0 instructions that do not alter any register or memory; this range is a data table decoded as code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_byte_and_loop_with_calls`: Stores a byte from d0 to offset 256 of the structure in a1, calls another routine, then runs a loop calling yet another routine nine times.
- `reset_cia_pra_register`: Modifies the data direction register of a CIA chip through a sequence of read-modify-write operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_assembled_as_nops_c`: Consists of thirteen ori.b #0,d0 instructions that do not alter any register or memory; this range is a data table decoded as code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_andi_ori_rts_3`: Short code fragment that copies d0 to the memory at an offset from a1, then masks d0 with 245, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then masks d0 with 247, then copies d0 to the memory at an offset from a1, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 0 to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_assembled_as_nops_d`: Consists of fourteen ori.b #0,d0 instructions that do not alter any register or memory; this range is a data table decoded as code rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_andi_ori_rts_4`: Short code fragment that copies d0 to the memory at an offset from a1, then masks d0 with 247, then copies d0 to the memory at an offset from a1, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 0 to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_data_table_words`: Consists entirely of sixteen-bit zero-value data words misinterpreted as ori.b instructions; this range is a data table referenced by address, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a1, then copies 0 to d0, then returns.
- `poll_port_and_configure_cia`: Loops up to 400 times polling CIAA_PRA until bit 5 is clear, then reads CIAB_PRB, clears bit 7, writes it back with bits 6 and 4 set and bits 3 through 0 zeroed, calls another routine, and finally loops 10 times calling a third routine with d0 equal to 36308.
- `frag_move_addq_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then adds 1 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zeroed_data_table_block`: This range contains sixteen consecutive no-op ori.b instructions each writing zero to a different data register, which is characteristic of a block of zero-valued data words rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bsr_moveq_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then calls another routine, then loads 9 into d7, then copies 35796 to d0, then calls another routine, then loops back while counting down d7, then returns.
- `frag_move_addq_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then adds 1 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `configure_interrupts_and_read_ports`: A 21-instruction routine that reads CIAA_PRA for joystick or fire button status, reads CIAB_PRA, writes to the INTENA register to enable or disable interrupts, accesses a custom chip register at offset 0, and calls another unidentified routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `calculate_and_setup_blitter`: Computes a chip memory offset from parameters at offsets 0, 2, and 4 of the structure in a5 using multiplication by 6 and bit shifts, then configures the blitter control registers (BLTCON0, BLTCON1, BLTAMOD, BLTDMOD, BLTSIZE) with source pointer from the structure at offset 6, destination pointer computed from a4, and size derived from the parameter at offset 10.
