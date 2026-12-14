# Game 384 (F17 Challenge): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00384). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802250 top-level bytes in 155 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 1 of 1 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 1 of 1 named (0 author symbols), 1 of 1 described (1 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2 of 2 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2 of 2 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 6 |
| data | 1764868 |
| unused | 37376 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |

## Cases handled

- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: custom-format (non-DOS) disk, 1722 non-empty blocks: matched against track-loaded segments
- f17 challenge (1993)(team 17)(disk 2 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 2 of 2)[a].adf: custom-format (non-DOS) disk, 1721 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121291 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121291 PCs the canonical run never executed (not a prefix of it)
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 4 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.027, entropy 5.41)
- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: blocks 7-8 (bytes 3584-4608) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.74)
- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: blocks 24-319 (bytes 12288-163840) hold a IMP: File Imploder stream (151552 -> 40320 bytes)
- f17 challenge (1993)(team 17)(disk 1 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 1 of 2)[a].adf: blocks 328-1739 (bytes 167936-890880) hold 75 packed streams (C: Compact, F: Freeze/Melt 1.x, IMP: File Imploder) found by scanning, 85% of the bytes
- f17 challenge (1993)(team 17)(disk 2 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 2 of 2)[a].adf: blocks 7-8 (bytes 3584-4608) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- f17 challenge (1993)(team 17)(disk 2 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 2 of 2)[a].adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- f17 challenge (1993)(team 17)(disk 2 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 2 of 2)[a].adf: blocks 24-319 (bytes 12288-163840) hold a IMP: File Imploder stream (151552 -> 40320 bytes)
- f17 challenge (1993)(team 17)(disk 2 of 2)[a]/F17 Challenge (1993)(Team 17)(Disk 2 of 2)[a].adf: blocks 328-1739 (bytes 167936-890880) hold 75 packed streams (C: Compact, F: Freeze/Melt 1.x, IMP: File Imploder) found by scanning, 85% of the bytes

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_rts`: Short code fragment that jumps to another point in the code, then returns.
