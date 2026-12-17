# Game 2052 (speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02052). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (924582 top-level bytes in 41 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 44 of 44 units identical (bytes and relocations), 104 raw-word lines |
| Functions named and described | pass, 218 of 218 named (0 author symbols), 218 of 218 described (46 by rule, 37 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2406 of 2406 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1536 bytes, 7 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4296 of 4296 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 24162 |
| code | 17604 |
| data | 875440 |
| padding | 208 |
| unused | 7168 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf:bootblock | 1 | 65 | 3 |
| logged disk load from Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf boot-block load | 1 | 89 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 468 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1853 | 106 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 978 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 340 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 24 | 0 |
| Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 3584-4096 (code never loaded by a reference run) | 1 | 83 | 7 |

## Cases handled

- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 372 of the 733 PCs the canonical run logged (121382 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: the boot block reads 17920 bytes from disk offset 883200 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 131 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 898 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 890 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-joy): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 288 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: bytes 3584-4096 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-long-joy)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-long-joy) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: 3 logged loads cover 19456 bytes of the image
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- speedball 2 - brutal deluxe (1990)(imageworks)[cr cls - rzr]/Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf: blocks 22-1724 (bytes 11264-883200) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.68)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `read_port_into_status_byte_2` (Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 3584-4096 (code never loaded by a reference run)): It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable. Kind: disk hardware check. Pass path: The routine reads from CIAB_PRB (port B) to check disk hardware status, likely verifying a specific hardware state or presence of a protection device. When the check passes, it would continue execution normally, with the branch taken being .
- `frag_bsr_move_rts_2` (Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 3584-4096 (code never loaded by a reference run)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: CIAB_PRB is set with value from u17__sub_00A6().
- `compute_ciab_mask_from_table_2` (Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 3584-4096 (code never loaded by a reference run)): It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB based on a lookup table and a condition; if the check passes (i.e., the bit test in the table is clear), the routine returns a modified mask that likely gets used to enable or disable certain hardware features,.

## Functions


### Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf:bootblock

- `call_two_boot_routines`: A six-instruction boot-block entry that only calls two unnamed routines.
- `run_boot_io_with_dma`: Issues an exec DoIO request, makes further library calls, and writes the background color register and the DMA control register with the enable bit set.
- `configure_hardware_registers`: Writes specific values to three consecutive memory-mapped hardware registers and then executes a function via a pointer stored in a library structure.

### logged disk load from Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf boot-block load

- `decode_bit_pattern`: Processes bit patterns from a buffer, shifts bits into a word, and writes bytes to a destination address based on control flags read from the input stream.
- `write_packed_byte_pair`: Reads the longword just before its input pointer and writes a two-byte value into the output, combining the low byte of that longword with the high byte of a register.
- `shift_bit_buffer_by_count`: Shifts a 32-bit working value right repeatedly for a count held in a register, calling a refill helper whenever the value reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block`: Copies a block of data from a source address to a destination address using a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_system_tables`: Populates various data structures through large memory copies, initializes byte and word tables with arithmetic values, and enters an infinite loop if certain memory conditions are met.
- `initialize_game_data_tables`: Performs a series of large memory block copies to populate various data structures and tables from source locations to destination offsets.
- `copy_data_to_global_offset`: It copies a block of data from a source to a fixed destination, and then copies another block of data to a destination calculated by adding a global variable to a base address.
- `copy_and_clear_memory`: Copies a block of data from one memory location to another and subsequently clears a series of words in a different memory block.
- `clear_memory_table`: It performs a calculation on a global variable and then fills a table with zeros.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_two_data_blocks`: If a global variable is non-zero, it copies a block of data to a fixed destination and then copies a second block of data to a destination offset by that same global variable.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `assign_register_to_global_recursively`: Repeatedly assigns a value from a register to a global variable while calling itself recursively until the register value is less than zero.
- `assign_constant_sequence`: Stores a sequence of large constant values into a global variable and then calls another routine.
- `initialize_data_tables`: Fills a byte table with divided values, a short table with multiplied values, and copies data from one table to another.
- `populate_scaled_table`: Fills a table with values calculated by multiplying an incrementing index by a constant, repeating this process several times.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 2 to a7, then adds 2 to (a7), then returns.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 18 into d7, then jumps to another point in the code.
- `average_structure_fields`: Iterates through a list of structures to calculate the average of two word fields and stores the result in a third field.
- `nested_loop_with_calls`: It executes a series of nested loops that perform bitwise operations and call another routine multiple times.
- `process_bit_depth_table`: It iterates through a table, performing bitwise checks and subtractions on values based on their bit patterns, while calling another routine.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 254 to a fixed memory address, then returns.
- `execute_infinite_loop_2`: Contains an infinite loop that repeatedly performs bitwise operations and calls other routines without ever returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `poll_interrupt_status`: Enters a nested loop structure that checks specific bits in a memory location and calls another routine if corresponding bits are set in a different memory location.
- `update_table_entry`: Calculates an offset into a table based on input values, updates a byte, and either performs a series of conditional data merges or inserts a new entry into a list.
- `update_coordinate_data`: Updates 32-bit values and 16-bit values in various memory locations based on conditional checks of a structure.
- `conditionally_call_routine`: checks a global word value and calls another routine if that value is zero.
- `load_addresses_and_execute_subroutines`: The routine loads three specific memory addresses into a register and executes a subroutine after each load, followed by loading a fourth address into the same register.
- `update_hardware_configuration`: Updates several fields in a structure and modifies hardware registers related to interrupts and DMA based on conditional logic.
- `load_addresses_and_call`: Loads four different addresses into a register and calls another routine after each load.
- `check_and_decrement_byte`: The routine tests a long value and a byte value, potentially decrementing the byte and calling another routine if certain conditions are met.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Clears several memory blocks, sets bit 1 of a CIA register, and populates four distinct audio control structures with hardware register pointers, volume, period, and channel settings.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `update_game_state_and_hardware`: Updates hardware registers for interrupts and DMA while managing state counters and structure fields.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `calculate_scaled_sum`: iterates through a list of bytes to calculate a sum, multiplies the sum by a value from a pointer, and stores the result at an offset from a pointer before branching.
- `parse_and_execute_bytecode`: Reads a sequence of bytes from a data stream to update various internal state structures.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `process_event_queues`: Iterates through two separate decrementing timer queues to trigger specific state updates or recursive calls.
- `fetch_and_index_table`: Pops a byte from a pointer into a register, performs arithmetic on it, and uses the result to fetch a longword from a table located at a fixed memory address.
- `frag_movea_bra`: Short code fragment that copies the memory at a3 (advancing a3) to a2, then jumps to another point in the code.
- `frag_move_beq_ext_add_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then sign-extends d0, then adds d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then copies a2 to the memory just below a3 (moving a3 down), then copies d0 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory just below a3 (moving a3 down) (2 times in a row), then jumps to another point in the code.
- `check_and_update_stack_pointer`: Tests a long value on the stack, branches based on the result, updates a pointer on the stack, and stores a value to the stack.
- `frag_addq_bra`: Short code fragment that adds 6 to a3, then jumps to another point in the code.
- `frag_move_asl_addi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then shifts d0 left by 3, then adds 81076 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `load_entity_attribute_data`: Calculates an offset into a table to load entity properties and pointers into a structure.
- `assign_global_pointer`: Assigns the address of a global variable to a pointer located at an offset within a structure.
- `fetch_and_branch_table_entry`: Pops a byte from a pointer, performs arithmetic on it, fetches a value from a table using a pointer and an offset, and branches to another routine.
- `copy_word_field_triples`: Copies two word fields to two other offsets in a structure, advancing the base pointer two bytes per pass, and repeats for three passes.
- `copy_word_field_pairs`: Copies two word fields to two other offsets in a structure, advancing the base pointer two bytes per pass, and repeats for two passes.
- `perform_arithmetic_operations`: Saves two registers on the stack, loads data from a memory location, performs several arithmetic operations including shifts and additions, stores the results back to memory locations, and then restores the saved registers before returning.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `initialize_hardware_registers`: Disables interrupts by setting the status register, writes a value of 56 to eight consecutive memory locations starting at offset 0 of the custom chip address space, and writes 32767 to three specific hardware registers.
- `call_five_subroutines`: Jumps to five fixed subroutines in sequence via absolute addresses, then returns without modifying any registers or memory locations.
- `setup_interrupt_handlers`: Stores a routine address in memory, sets up interrupt handlers for polling and updating global words, configures hardware registers, and calls another routine.
- `execute_trap`: Executes a system trap instruction and returns the contents of registers D0 and D1.
- `execute_infinite_loop`: Enters an infinite loop that performs no other actions.
- `modify_global_and_call`: Performs a bitwise XOR on a global variable and calls another routine if a specific bit in a global variable is set.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `mask_and_distribute_words`: Copies a sequence of words to a destination while simultaneously masking the lower twelve bits of each word and storing the result into three separate memory locations via incrementing pointers.
- `copy_and_mask_words`: Copies words from a source to a destination while simultaneously storing a masked version of each word into three different memory locations.
- `update_memory_and_fill_table`: Clears specific bits of a global variable, loads several 32-bit values into global variables, calls another routine three times with different parameters, and fills a table with incrementing word values.
- `initialize_structure_data`: Writes byte values from registers to specific offsets within a structure, then performs a loop that writes word values to memory locations with incrementing addresses.
- `set_global_variables`: Loads immediate 16-bit and 32-bit values into several global variables located at fixed offsets.
- `initialize_dma_and_coprocessor`: Clears a global variable, loads values from memory locations into registers, sets up pointers to various data structures, calls another routine three times with different parameters, and configures custom hardware registers including COP1LCH, COPJMP1, and DMACON.
- `process_data_and_update_pointers`: Copies data from one memory location to multiple locations, performs a loop that copies word values from a table to two pointers, and then writes specific values to memory locations.
- `manage_interrupts`: Saves the current interrupt enable register value, enables specific interrupts, calls another routine, and restores the original interrupt enable register value with additional bits set.
- `set_hardware_registers`: Writes 0 to an offset of the CIAA port, writes 136 to another offset of the CIAA port, and stores a pointer into a global variable.
- `check_joystick_input`: Saves registers on the stack, reads a word from a hardware register, masks specific bits, writes the result to another hardware register, loads a pointer to a memory location, reads a byte from that location, checks specific bits in the byte, and branches based on those bit values before restoring registers and returning via rte.
- `write_multiple_word_values`: If a value is non-negative, it writes that value to a specific offset in a structure and then performs multiple consecutive writes of the same value to another offset in a global structure.
- `swap_global_values`: Swaps the contents of a global variable with a temporary value based on conditional checks of the variable's sign.
- `wait_for_signature`: Polls two memory locations in a loop until they match specific constant values.
- `reset_global_variable`: Sets a global variable to zero and then calls another routine.
- `validate_version_string`: Clears two global variables, calls another routine to perform a scaled division calculation, compares the result against specific constant values, and returns a negative value when the comparison fails or a success indicator when it passes.
- `perform_calculation_and_clear`: Loads a value from memory, performs a scaled division calculation, and clears two global variables.
- `perform_scaled_division_and_store`: Calls a routine to perform a scaled division and stores the resulting value into a memory location.
- `calculate_scaled_division`: Performs a division-like calculation using a loop and arithmetic operations to determine a value based on input parameters.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Clears two words in a buffer, then enters a loop that updates several global variables and hardware registers while polling a global flag and a table value until a counter underflows or the flag clears.
- `render_park_view`: The routine writes a constant to a memory location derived from a pointer, then repeatedly calls other routines to update a flag, toggle a flag, and compute a checksum using a decrementing counter.
- `validate_input_with_retry`: Repeatedly calls helper functions to check a flag and decrement a counter, returning early if the flag is clear or the counter expires.
- `validate_object_state`: Performs complex conditional checks on structure fields, validates input with retries, and updates object transforms and timers based on various bitwise and arithmetic results.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `clear_table_entries`: It clears a table by writing zero to successive entries.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `interleave_word_bits`: It reads two consecutive words from a pointer and returns a value formed from their low bits.
- `process_and_pass_value`: It calls a routine to produce a 32-bit value, passes that value to another routine, and then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `compute_xor_checksum`: It iterates through a sequence of words pointed to by an input pointer, XORing each into an accumulator.
- `fill_memory_pattern`: The routine clears a block of memory by writing a repeated 32-bit pattern to each word.
- `initialize_object_state`: Calls another routine and uses its result to compute three integers stored at fixed offsets in a structure, then writes two constant words and a derived word into it.
- `set_object_transforms`: Writes several fields of a structure from the results of unnamed routines, storing constant words and copying values between the results, and calls a routine that waits for the blitter to finish.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `call_then_store_constants`: It calls another routine, then stores a sequence of constant values into global variables before returning.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `clear_flag_byte`: Reads a byte pointed to by a pointer and a flag from the preceding byte.
- `bitwise_mix_store_word`: The routine mixes the input word with a transformed mask derived from the low bits of the input, optionally clears the sign bit based on a flag byte before the output pointer, and stores the resulting word through the pointer.
- `set_audio_dma_control`: The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable.
- `check_hardware_status`: Calls a routine, tests a bit in a hardware register, and branches to either call another routine or move a constant into a register.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `set_bit_in_global_variable`: It reads a 16-bit value from a table pointed to by a register, adds a constant, and masks the result to 5 bits to use as a bit index.
- `set_flag_and_call_twice`: It stores a constant byte into a global variable, then calls another routine twice in sequence.
- `update_table_entry_2`: Reads a 16-bit value from a table via an index in a structure, calls another routine when the value is negative, then spins a number of times derived from the difference between two 16-bit fields before writing a value from a register back into the table and calling another routine.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `wait_ciab_timer`: Waits until a global variable's low bit clears, then waits until another routine stops returning one, using the CIAB timer channel A to pace the busy-wait loops.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `call_unpack_resource_chunk`: Calls a routine that parses a structured data block to extract and decompress embedded data.
- `unpack_resource_chunk`: Parses a structured data block identified by specific magic markers to extract and decompress embedded data.
- `copy_variable_length_data`: Performs a conditional memory copy operation that handles signed length values and uses a loop to move bytes between memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `setup_dma_and_wait`: Configures DMA control registers and waits for a specific bit to be set in the DMA status register before continuing with further setup operations.
- `enable_interrupts_and_wait`: Sets a bit in a hardware port, reads and stores values from custom registers, enables interrupts, waits for a specific interrupt flag to be set, then enables DMA channels.
- `initialize_graphics_data`: Initializes a graphics data table by copying values from a source table, setting specific word values at designated offsets, and populating subsequent entries with calculated values based on incrementing and decrementing operations.
- `initialize_dma_table`: Initializes a DMA table by copying word values from one memory location to another, then stores addresses of several routines into the table structure.
- `configure_graphics_dma`: Sets up graphics data tables by processing sequences of values with arithmetic operations, configures DMA control registers, and waits for specific interrupt conditions before enabling interrupts.
- `process_joystick_input`: Processes joystick input data by applying bitwise operations and range adjustments to raw input values, then stores the resulting 16-bit values into a buffer.
- `clear_collision_data`: Processes a sequence of word pairs from memory, using the first word as an index to clear bytes in a target buffer.
- `update_position_and_collision`: Processes position and velocity data for an object, updates collision masks based on calculated values, and performs arithmetic operations on word-sized data.
- `initialize_graphics_data_2`: Initializes graphics-related data by setting up pointers and calculating coordinate values based on input parameters, then stores these calculated values into a structure at a specified memory location.
- `normalize_coordinates`: Adjusts coordinate values in a structure to keep them within a specific range by adding or subtracting a constant, then stores the modified coordinates into another data structure.
- `process_vector_math`: Performs vector mathematics operations including multiplication, addition, subtraction, and division on coordinate data, then stores the results into a memory buffer while handling overflow conditions.
- `calculate_vector_components`: Computes vector components from two coordinate pairs and stores the results into structure fields at offsets 64, 66, 72, 84, 88, 100, 52, and 58 of the structure pointed to by a0.
- `calculate_weighted_sum`: Performs multiple multiplication and addition operations on word-sized values from various memory locations, then applies arithmetic right shifts and conditional increments to the results before returning.
- `initialize_game_state`: Reads two long values from fixed memory addresses, adds them together, stores the result at offset 84 of a structure, sets multiple word-sized fields in that structure to specific values, then returns.
- `update_counters`: Decrements a global counter and returns immediately if it's not zero, otherwise processes a sequence of word values from multiple memory locations.
- `parse_string_data`: Parses a string to extract specific characters or sequences, updating a global pointer and writing multiple bytes to a destination based on the characters found.
- `process_string_data_entry`: A 42-instruction routine whose address is taken via a PC-relative LEA and called by parse_string_data.
- `setup_interrupts`: Configures custom hardware registers by setting interrupt request values, calls multiple routines to initialize graphics data, and manages interrupt enable flags before returning.
- `frag_move_rte`: Short code fragment that copies 7 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8 to a fixed memory address, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `frag_move_rte_5`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, movea.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_bit_and_call_subroutines`: Clears bit 6 of a global byte at an absolute address, loads a pointer into a5 and a6 from globals, then calls three sub-routines via jsr and bsr.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_display_and_dma`: Calls a routine to configure display registers, enables interrupts and DMA channels, copies data from one memory region to another, clears a bit in a global variable, then calls several other routines before ending.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bit_and_call`: Clears bit 6 of a global variable and then calls two routines located at fixed addresses, writing a byte value to another global variable before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_display_and_dma`: Calls a routine to configure display registers, enables interrupts and DMA channels, copies data from one memory region to another, clears a bit in a global variable, then calls several other routines before ending.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bit_and_call`: Clears bit 6 of a global variable and then calls two routines located at fixed addresses, writing a byte value to another global variable before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_copy`: Initializes several fields in a structure with maximum word values, copies data from a table to another location, and updates control registers while calling library functions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_and_set_flag`: Calls multiple routines, sets a global flag to 1, then calls additional routines before setting up memory locations and calling another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_copy`: Initializes several fields in a structure with maximum word values, copies data from a table to another location, and updates control registers while calling library functions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_and_set_flag`: Calls multiple routines, sets a global flag to 1, then calls additional routines before setting up memory locations and calling another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_copy`: Initializes several fields in a structure with maximum word values, copies data from a table to another location, and updates control registers while calling library functions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_and_set_flag`: Calls multiple routines, sets a global flag to 1, then calls additional routines before setting up memory locations and calling another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_coprocess_registers_and_close`: Copies a long from offset 38 of a structure in a6 to offset 128 of the structure in a0, then copies eight longs from a table into chip RAM starting at address 100.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_flag_call_helpers_twice`: Sets a global byte at offset 235 to 1, calls two helper routines in sequence, loads a pointer to a data table and another global pointer into address registers, then makes two far calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_coprocess_registers_and_close`: Copies a long from offset 38 of a structure in a6 to offset 128 of the structure in a0, then copies eight longs from a table into chip RAM starting at address 100.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_flag_call_helpers_twice`: Sets a global byte at offset 235 to 1, calls two helper routines in sequence, loads a pointer to a data table and another global pointer into address registers, then makes two far calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_coprocess_registers_and_close`: Copies a long from offset 38 of a structure in a6 to offset 128 of the structure in a0, then copies eight longs from a table into chip RAM starting at address 100.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_flag_call_helpers_twice`: Sets a global byte at offset 235 to 1, calls two helper routines in sequence, loads a pointer to a data table and another global pointer into address registers, then makes two far calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_coprocess_registers_and_close_2`: Copies eight longs from a table into the buffer pointed to by a1 using a loop, then ORs two words with 49152 and stores them at offsets 154 and 150 of the structure in a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_resources_and_check_flag_byte`: Loads a data address into a5 and a pointer from a global variable into a6, calls two routines with those pointers, sets a global byte at offset 235 to one, and calls two sub-routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_coprocess_registers_and_close_2`: Copies eight longs from a table into the buffer pointed to by a1 using a loop, then ORs two words with 49152 and stores them at offsets 154 and 150 of the structure in a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_resources_and_check_flag_byte`: Loads a data address into a5 and a pointer from a global variable into a6, calls two routines with those pointers, sets a global byte at offset 235 to one, and calls two sub-routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `teardown_and_close_library_alt`: ORs decimal 49152 into d0 and stores it at offset 154 of the structure in a0, then ORs the same value into a global word and stores the result at offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `cleanup_and_close_libraries`: Enters an infinite loop, then sets a global variable to 1 and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `teardown_and_close_library_alt`: ORs decimal 49152 into d0 and stores it at offset 154 of the structure in a0, then ORs the same value into a global word and stores the result at offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `cleanup_and_close_libraries`: Enters an infinite loop, then sets a global variable to 1 and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `teardown_and_close_library_alt`: ORs decimal 49152 into d0 and stores it at offset 154 of the structure in a0, then ORs the same value into a global word and stores the result at offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `cleanup_and_close_libraries`: Enters an infinite loop, then sets a global variable to 1 and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_st_movea_jsr_moveq_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then sets a fixed memory address to all ones (2 times in a row), then copies a fixed memory address to a6, then copies a location in the code to a1, then calls another routine, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_until_flag_then_close_minimal`: Loops calling two sub-routines until a global variable equals decimal 64 or has bit 7 set, then spins while the global equals decimal 64.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_st_movea_jsr_moveq_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then sets a fixed memory address to all ones (2 times in a row), then copies a fixed memory address to a6, then copies a location in the code to a1, then calls another routine, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_until_flag_then_close_minimal`: Loops calling two sub-routines until a global variable equals decimal 64 or has bit 7 set, then spins while the global equals decimal 64.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_flag_clear_bit_and_close`: Loops calling another routine while a zero flag is clear and bit 7 of a global variable is clear, then spins until the global is not decimal 64 and bit 7 is clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_and_process_data`: Waits until a global variable is not decimal 64 and bit 7 is clear, calls two sub-routines, clears bit 1 of a global flag byte, then copies 2000 longwords from a source buffer pointed to by offset 154 of a table entry to a destination buffer pointed to by offset 164 of the same table.
- `frag_lea_movea_jsr_bsr`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `execute_sequential_tasks`: Performs a series of conditional checks on a global variable and executes a sequence of subroutines, including data merging and memory clearing operations.
- `execute_conditional_loop`: Checks a global variable against specific bit patterns and characters before executing a subroutine twice and entering a loop that runs for sixteen iterations.
- `run_conditional_loop`: Checks a global variable against specific bit patterns and characters before executing a subroutine twice and entering a loop that calls another routine multiple times.
- `execute_fixed_loop`: Verifies a global variable's status and then executes a subroutine twice followed by a loop that runs for fifteen iterations.
- `run_variable_loop`: Verifies a global variable's status and then executes a subroutine twice followed by a loop that runs for a fixed number of iterations.
- `call_other_routine_twice`: This routine calls another routine two times.
- `validate_and_update_global_variable`: Performs conditional checks on a global variable based on specific bit patterns and values, returning early if certain conditions are met.
- `process_string_data`: Iterates through a buffer, performing conditional indirect calls and data merging based on the contents of the buffer and a global variable.
- `execute_indirect_routine`: This routine calls another routine using a pointer stored in a register.
- `merge_data_into_tables`: It iterates through a source table and merges five 16-bit values into specific offsets of a destination table using bitwise operations.
- `copy_data_to_tables`: It iterates through a source table and copies five 16-bit values into specific offsets of a destination table.
- `copy_data_from_tables`: It iterates through a source table and copies five 16-bit values from specific offsets of a destination table into the source.
- `clear_memory_block`: It clears a large block of memory by writing zero to successive 32-bit words in a loop.
- `execute_infinite_loop_2_2`: The routine enters an unconditional infinite loop, preventing further execution of the calling thread.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.

### Speedball 2 - Brutal Deluxe (1990)(ImageWorks)[cr CLS - RZR].adf bytes 3584-4096 (code never loaded by a reference run)

- `process_directional_input`: Calls another routine to get input values, performs bit shifting and subtraction operations on word-sized registers, handles conditional logic based on comparison results, updates a memory location with a value from a table, then returns.
- `poll_status_with_timeout`: Repeatedly polls a global status byte up to eighty-five times, clearing a word in a table indexed by a value from the caller's stack frame if a specific bit is set, and returns a fixed non-zero value if the loop completes without success.
- `read_port_into_status_byte_2`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table_2`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `wait_for_timer_and_routine`: Repeatedly calls another routine and performs a busy-wait loop until the lowest bit of a global variable is cleared, continuing until the called routine returns a non-one value.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
