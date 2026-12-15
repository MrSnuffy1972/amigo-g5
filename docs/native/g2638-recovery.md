# Game 2638 (aladdin (1994)(virgin)(aga)(beta)[cr dc]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02638). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 1 of 1 named (0 author symbols), 1 of 1 described (0 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 43 of 43 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 356472 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 55 of 55 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 198 |
| data | 1121082 |
| unused | 680960 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf:bootblock | 1 | 55 | 1 |
| Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf bytes 1024-6656 (code never loaded by a reference run) | 1 | 0 | 0 |
| Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf:blocks 22-1748 (bytes 11264-895488)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 1 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1738 non-empty blocks: matched against track-loaded segments
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 2 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 2 of 2).adf: custom-format (non-DOS) disk, 448 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 24 of the 46 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 121272 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121272 PCs the canonical run never executed (not a prefix of it)
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 1 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf: bytes 1024-6656 look like code no run loaded: recovered position-independently (load address unknown)
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 1 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf: 1 logged loads cover 5632 bytes of the image
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 1 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf: blocks 22-1748 (bytes 11264-895488) hold a RNC1: Rob Northen RNC1 Compressor stream (884224 -> 350840 bytes)
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 1 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf:blocks 22-1748 (bytes 11264-895488)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- aladdin (1994)(virgin)(aga)(beta)[cr dc](disk 2 of 2)/Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 2 of 2).adf: blocks 22-469 (bytes 11264-240640) hold a RNC1: Rob Northen RNC1 Compressor stream (229376 -> 45432 bytes)
- 2 never-loaded region(s), 356472 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Aladdin (1994)(Virgin)(AGA)(beta)[cr DC](Disk 1 of 2).adf:bootblock

- `initialize_system_resources`: Clears the color register, allocates an address bytes of chip memory via AllocMem (retrying with any address if the first allocation exceeds one megabyte), stores the masked base address into a global variable, and frees the initial block.
