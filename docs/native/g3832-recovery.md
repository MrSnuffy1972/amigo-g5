# Game 3832 (Goldrunner2 v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03832). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1344850 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 270 of 270 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 269 of 269 named (0 author symbols), 269 of 269 described (135 by rule, 131 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1798 of 1798 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4173 of 4173 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 214799 |
| code | 15568 |
| data | 1099032 |
| padding | 1627 |
| unused | 13824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 159 | 12 |
| logged disk load from Disk.1 | 1 | 56 | 5 |
| logged disk load from Disk.1 | 1 | 402 | 24 |
| logged disk load from Disk.1 | 1 | 109 | 9 |
| logged disk load from Disk.1 | 1 | 99 | 12 |
| logged disk load from Disk.1 | 1 | 758 | 48 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 307 | 12 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 2 | 1 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1798 | 90 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 397 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 42 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 44 | 23 |

## Cases handled

- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/Disk.1: raw disk image (112640 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.2: raw disk image (131072 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: raw disk image (340992 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0.hdf: hard-disk image (AmigaDOS OFS, 1440 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree Goldrunner2_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 265 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1273 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 360 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/Disk.1: 19 logged loads cover 107008 bytes of the image
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/Disk.1: chunks 418-439 (bytes 107008-112640) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.2: 246 logged loads cover 125952 bytes of the image
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.2: chunks 496-511 (bytes 126976-131072) outside the filesystem hold data, not code (opcode density 0.000, entropy -0.00)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 0-13 (bytes 0-3584) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.57)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 16-31 (bytes 4096-8192) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.78)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 34-49 (bytes 8704-12800) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.66)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 52-67 (bytes 13312-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.65)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 70-85 (bytes 17920-22016) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.63)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 88-103 (bytes 22528-26624) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.21)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 106-121 (bytes 27136-31232) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.74)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 124-139 (bytes 31744-35840) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.71)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 142-157 (bytes 36352-40448) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.81)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 160-175 (bytes 40960-45056) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.72)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 178-193 (bytes 45568-49664) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.76)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 196-211 (bytes 50176-54272) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.04)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 214-229 (bytes 54784-58880) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.10)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 232-247 (bytes 59392-63488) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.68)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 250-265 (bytes 64000-68096) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.81)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 268-283 (bytes 68608-72704) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.65)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 286-1156 (bytes 73216-296192) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.86)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 1168-1322 (bytes 299008-338688) outside the filesystem hold data, not code (opcode density 0.005, entropy 3.84)
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: chunks 1330-1331 (bytes 340480-340992) outside the filesystem hold data, not code (opcode density 0.000, entropy -0.00)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_audio_registers` (runtime segment an address): Sets up audio hardware registers by writing specific values to multiple DMA and interrupt control locations, then clears several fields in a data structure and populates them with calculated values from a buffer. Kind: disk hardware check. Pass path: The routine initializes audio registers and sets up ADKCON, which is typical of a disk drive hardware check. The call from sub_000A suggests this is part of a boot or loader routine that verifies the presence or integrity of the disk hardwa.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `update_game_state`: Updates game state variables based on a counter value and writes specific values to a memory location, then calls hardware initialization routines.
- `setup_render_call`: Saves all general-purpose and address registers on the stack, sets up parameters for a graphics or rendering call, and then restores the registers before returning.
- `initialize_hardware_registers`: Writes fixed 16-bit values to several hardware register locations and sets up jump table entries for later execution.
- `handle_video_sync`: Checks video synchronization conditions and performs memory operations including multiplication and subtraction before calling another routine.
- `frag_cmpi_bne_move_pea_rts`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was not zero, then copies 20153 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then returns.
- `copy_word_to_masked_addresses`: Reads a 16-bit value from one memory location and writes it to two different memory locations after applying a bitmask operation to their addresses.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_movem_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `setup_and_execute_render`: Prepares for a rendering operation by setting up source and destination pointers, configures parameters, and calls a graphics routine with specific values.

### logged disk load from Disk.1

- `update_dma_table`: Updates a table entry with a pointer to another routine, then enters an infinite loop modifying DMA control registers.
- `initialize_dma_and_interrupts`: Sets up DMA and interrupt control registers, copies a block of code bytes, then enters an infinite loop that modifies jump table entries.
- `copy_memory_block`: Copies a block of memory from one location to another using a loop that processes 4-word chunks, then modifies addresses in a jump table.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (nop) and then falls through into the code that follows, with no return of its own.
- `execute_io_operation`: Sets up an I/O request structure with specific parameters and executes a device I/O operation, returning immediately if it succeeds or triggering an alert if it fails.

### logged disk load from Disk.1

- `frag_bsr_btst_beq_movea_jsr_addi_movem`: Short code fragment that calls another routine, then tests bit 1 of d1, then branches if the last result was zero, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then adds 1 to a fixed memory address, then restores saved registers from the stack, then copies 8 to a fixed memory address, then returns from the exception.
- `frag_moveq_move_ori_sub_tst_rts`: Short code fragment that loads 0 into d0, then copies the status register to the stack, then merges 1792 into the status register, then copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then copies the top of the stack to the status register, then tests d0, then returns.
- `multiply_value_by_power_of_seventy`: Stores 60 into a global word, reads CIAA interrupt control register into d0, sets bit 6 of CIAA control register A, then multiplies d0 by 70 repeatedly sixteen times (equivalent to multiplying by 70^16 modulo 65536), clears bit 6 of the control register, and returns.
- `read_joystick_and_update_position`: Checks a global flag for value 63, saves registers, increments a frame counter, and decrements a timer that when negative calls a helper routine.
- `handle_interrupt_with_range_check_2`: Compares d3 against thresholds 2, -2, and -127 to decide a branch path; in the main path it computes an offset from d3 doubled and subtracts it, then compares the result against 127 and branches to another routine if less, otherwise negates the value.
- `handle_interrupt_with_range_check`: Compares d3 against thresholds 2, -2, and -127 to decide a branch path; in the main path computes an offset from d3 doubled and subtracts it from a global word, stores d0 into another global variable, calls a routine via a pointer loaded from a global address, sets a flag to 1, restores registers from stack, writes 112 to the custom chip interrupt request register, and returns from exception.
- `acknowledge_selected_custom_interrupts`: Saves all registers, reads the custom chip interrupt request register at offset 30 of the custom base in a6, tests bits 7 through 10 individually, builds a mask in d7 from those that are set, writes that mask back to the interrupt request register at offset 156 to acknowledge them, restores registers, and returns from exception.
- `frag_move_tst_beq_rts`: Short code fragment that copies the memory at a6 to d4, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_rte`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `frag_move_lea_cmp_beq_clr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then compares d0 with an address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies the top of the stack to a0, then returns.
- `wait_for_ciaa_fire_button_state`: Loads two pointers from global variables into a0 and a1, increments both pointed-to words by 1, then reads CIAA peripheral data register A; waits in one loop while bit 6 is clear (incrementing the counters each iteration), then waits in a second loop while bit 6 is set, before restoring registers and returning.
- `frag_move_bsr_2`: Short code fragment that copies 13 to d0, then calls render_fragment_sprite_rows, then copies 10 to d0.
- `render_fragment_sprite_rows`: If the low byte of d0 equals 10, resets a column counter to zero and increments a row counter.
- `frag_move_beq_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `pulse_ciaab_data_lines`: Writes 16384 to offset 36 of the structure in a6 (CIAA interval timer load), sets bit 3 and bit 7 of CIAA peripheral data register B, executes three nop delays, clears bit 3, executes five nops, then sets bit 3 again before returning.
- `frag_move_andi_btst_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 127, then tests bit 3 of d0, then returns.
- `step_ciaab_motor_with_loop`: Sets bit 1 of CIAA peripheral data register B, compares a global word at offset 4304 against another at offset 4310; if equal branches away, otherwise clears bit 1, adjusts the second counter by adding 2 then subtracting 1 (net +1), clears and re-sets bit 0 of the data register with nop delays between, loads 5000 into d7 as a delay count, calls another routine via bsr, and branches back to repeat.
- `frag_move_subq_bmi_btst_beq_moveq_rts`: Short code fragment that copies an address to d7, then subtracts 1 from d7, then branches if the last result was negative, then copies the memory at an offset from a6 to d0, then tests bit 1 of d0, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then loads 0 into d0, then returns.
- `poll_ciaab_interrupt_flag_transitions`: Loads an address into d7 as a countdown, decrements it and checks for negative (timeout); reads CIAA interrupt control register and tests bit 4, branching if set; then decrements again and re-reads the same register testing bit 4, branching if clear; returns zero if neither transition completes before timeout.
- `deinterleave_sprite_planes_2`: Calls pulse_ciaab_data_lines three times to configure the CIAA interval timer and data direction, then deinterleaves 6144 words of planar sprite data into a packed byte buffer.
- `deinterleave_sprite_planes`: When a global counter equals 32000, copies eight bytes from a source table into four planar bitmaps spaced 8000 bytes apart in the display buffer, advancing the destination by two bytes and decrementing the counter by eight each iteration.
- `initialize_a6_display_registers`: Writes 2 to offset 156 of the structure in a6, stores an absolute address into the pointer at offset 32, then writes five consecutive values (24576, 36864, 1024, 512, 33024) to offset 158 as coprocessor commands, and finally writes 33296 to offset 150 before returning.

### logged disk load from Disk.1

- `validate_coordinate_range_clear_flag`: Checks four global word variables against threshold constants: requires the first to be at least 26, the second non-negative, and the third at least 84.
- `frag_move_rts_2`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `reset_global_state_and_fill_table`: Decrements a global word by 1, sets several global variables to fixed values including 65535, 0, and 100, then fills 16 pairs of longwords starting at address 5cdc with alternating all-ones and zero patterns.
- `copy_word_data_to_bitplane_buffers`: Copies four words per inner iteration from a source table into two destination bitplane buffers, writing each word at offsets 0, 8000, 16000, and 24000 bytes from the current pointer.
- `copy_word_data_to_second_bitplane_pair`: Same structure as the previous routine but uses a different base offset of 5832 into the global pointer and a second bitplane buffer at offset 32000 from that base.
- `frag_move_addq_andi_rts`: Short code fragment that copies 65408 to a fixed memory address, then copies a fixed memory address to d0, then adds 4 to d0, then masks d0 with 28, then copies d0 to a fixed memory address, then returns.

### logged disk load from Disk.1

- `check_coordinate_bounds_return_flag`: Tests whether the value in d2 falls within a range derived from a global variable (offset -12 to +12) and whether d1 falls within another range (offset -3 to +7).
- `frag_btst_neg_move_rts`: Short code fragment that tests bit d1 of d0, then negates the memory at an offset from a1, then copies 34 to a fixed memory address, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `compute_grid_byte_offset`: Takes two 16-bit coordinates in d1 and d2, adds small offsets of 2 and 7 respectively, then divides each by a power of two via right shifts (by 2 and by 4).
- `frag_move_add_ror_sub_not_rts`: Short code fragment that copies a fixed memory address to d0, then adds a fixed memory address to d0, then rotates d0 right by 4, then subtracts a fixed memory address from d0, then rotates d0 right by 3, then adds a fixed memory address to d0, then subtracts a fixed memory address from d0, then inverts d0, then copies d0 to a fixed memory address, then returns.
- `add_bcd_values_from_globals`: Clears the extend flag by writing zero to the condition code register, then performs two successive BCD addition operations (abcd) on bytes fetched downward from two global memory locations at 23584 and 23582.
- `convert_number_to_decimal_string`: Converts the unsigned 16-bit value in d0 to its decimal ASCII representation, writing one digit character at a time through the pointer in a0.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_rol_move_andi_addi_dbra_movem_rts`: Short code fragment that rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_rol_move_andi_addi_dbra_movem_rts_2`: Short code fragment that rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_rol_move_andi_addi_dbr`: Short code fragment that saves registers on the stack, then loads 7 into d4, then rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.

### logged disk load from Disk.1

- `compare_and_copy_platform_string_2`: Compares seven bytes from a1 against a reference string in the program's data area; if all match it copies another seven-byte string from a different data location into the buffer at a1.
- `frag_move_andi_bne_eori_btst_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then copies a fixed memory address to d0, then exclusive-ors 128 into d0, then tests bit 7 of d0, then returns.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 3999 to d4, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d4, then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 6 of the memory at an offset from a3, then branches if the last result was not zero, then returns.
- `initialize_blitter_dma_channels`: Sets up three blitter DMA channels by writing mask registers to all-ones, control register to 2544, and then storing source pointer, destination pointer, and size for each channel into the hardware structure at chip memory offset 64.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 13247 to d4, then clears the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d4, then returns.
- `blit_sprite_rows_with_clipping`: Reads a sprite X position from a global variable, selects one of four source sprite data blocks based on the low two bits, and blits 16 rows of 5-word-wide encoded sprite data into all four bitplanes using OR-then-XOR compositing.
- `decode_bitplane_graphics_data`: Reads five words of source data from the pointer in a0 and writes them into chip memory via a computed destination pointer derived from d1 and d2 offsets.
- `apply_or_xor_mask_to_bitplanes_2`: Reads a tile position from two global word variables, selects one of two source pattern tables (offset by 9600 bytes if a mode flag is nonzero), and computes a destination pointer into the bitplane memory pointed to by a global pointer.
- `apply_or_xor_mask_to_bitplanes`: Reads five words from a source table pointed to by a0, then for each of 16 inner iterations applies an OR with the first word followed by an XOR with the corresponding mask word at four bitplane offsets (0, 8000, 16000, 24000) from pointer a1.
- `blit_masked_words_to_bitplanes`: Loops 16 times, each iteration reading four 16-bit words from the source buffer in a0 and writing them into four chip-memory bitplane regions (at byte offsets 0, 8000, 16000, and 24000) of a display structure pointed to by a global variable.
- `blit_xor_masked_words_to_bitplanes`: Computes a vertical offset by subtracting a global variable from d2, clamps it into range (branching to separate handlers for negative or too-large values), then loops 16 times reading five 16-bit words per iteration from the source in a0.
- `frag_cmp_blt_neg_moveq_sub_mulu_adda_cl`: Short code fragment that compares d2 with 65521, then branches if the comparison was less, then negates d2, then loads 15 into d5, then subtracts d2 from d5, then multiplies d2 by 10 (unsigned), then adds d2 to a0, then clears d2, then jumps to another point in the code.
- `frag_cmp_bgt_move_sub_mulu_bra`: Short code fragment that compares d2 with 183, then branches if the comparison was greater, then copies 183 to d5, then subtracts d2 from d5, then multiplies d2 by 160 (unsigned), then jumps to another point in the code.
- `blit_sprite_rows_to_bitplane`: Computes a clamped row offset from a global variable, selects one of four source sprite data blocks based on the low two bits of d1, and blits up to 16 rows of 5 words each into a chip memory bitplane at the computed destination.
- `frag_cmp_blt_neg_moveq_sub_mulu_adda_cl_2`: Short code fragment that compares d2 with 65521, then branches if the comparison was less, then negates d2, then loads 15 into d5, then subtracts d2 from d5, then multiplies d2 by 10 (unsigned), then adds d2 to a0, then clears d2, then jumps to another point in the code.
- `frag_cmp_bgt_move_sub_mulu_bra_2`: Short code fragment that compares d2 with 183, then branches if the comparison was greater, then copies 183 to d5, then subtracts d2 from d5, then multiplies d2 by 160 (unsigned), then jumps to another point in the code.
- `decode_and_dispatch_sprites`: Reads a type byte from the buffer in a0 and selects one of three handler addresses based on whether it is 1, 2, or another value.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_moveq_clr_lea_dbra_movem_rts`: Short code fragment that loads 15 into d4, then clears the memory at a1, then clears the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `fill_bitplane_from_source`: Computes a source address from two coordinate arguments and a destination address in a bitplane structure, then copies 8 bytes per row for 8 rows.
- `set_bitplane_control_registers`: Calculates an offset into a hardware register block using a global scroll value and writes specific bit patterns to two sets of control registers.
- `mask_bitplane_word_pairs`: Loops 137 times, reading two base pointers from a global variable offset by 1148 and 32000 bytes respectively.
- `copy_registers_to_buffer`: Copies 68 iterations of eight 16-bit hardware registers into a contiguous buffer in memory starting at a fixed address.
- `copy_buffer_to_registers`: Copies 68 iterations of eight 16-bit words from a source buffer in memory into hardware registers.
- `scroll_bitplane_and_update_counters`: Checks a global flag and if clear, copies four 16-bit words from a source table into a bitplane area at a calculated offset.
- `blit_tiles_to_bitplanes`: Reads a global index to select a source block and copies 16 rows of data across 8 columns into two bitplane areas.
- `set_clear_bit_flag`: Stores d2 into a global word, then sets or clears a bit in a table at offset 8188 based on the low byte of d2; bit 7 determines set versus clear.
- `process_object_data`: Reads object state data and updates multiple game object fields based on byte values from a table, including position, status, and audio settings, then increments counters.
- `update_object_state_2`: Updates object state based on a byte value loaded from a table, stores the value to multiple locations, and increments counters.
- `update_audio_channels_2`: Updates audio channel settings based on object data and interrupt flags, then configures sound registers for multiple audio channels.
- `calculate_object_coordinates`: Computes object position coordinates by scaling and clamping values, then stores the results in memory structures with specific offset calculations.
- `frag_subi_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lsl_bra`: Short code fragment that copies an indexed entry from a1 to d5, then shifts d5 left by 8, then copies an indexed entry from a1 to d5, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subq_addi_bra`: Short code fragment that copies an indexed entry from a1 to d5, then subtracts 1 from d5, then copies d5 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `bit_field_operations`: Performs bit testing and setting operations on data values, updating counters and modifying register bits based on conditional branches.
- `frag_bclr_bra`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_bclr_bra_2`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_subi_bra_2`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_bra`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then shifts d5 left by 1, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subq_move_addi_bra`: Short code fragment that subtracts 1 from d6, then copies d6 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies d6 to the memory at an offset from a3, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_move_bra`: Short code fragment that masks d5 with 15, then copies d5 to the memory at an offset from a0, then copies d6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_sub_bra`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then subtracts d5 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_add_addi_bra`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then adds d5 to the memory at an offset from a0, then masks d2 with 15, then copies the memory at an offset from a0 to an indexed entry from a3, then masks d3 with 15, then copies the memory at an offset from a0 to an indexed entry from a3, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `store_structure_data`: Writes multiple data fields including pointers and zero values into a table at an offset calculated from a register value.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 255 to the memory at an offset from a1, then clears the memory at an offset from a1 (3 times in a row), then returns.
- `frag_moveq_lea_bsr_dbra_rts`: Short code fragment that loads 2 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loops back while counting down d0, then returns.

### logged disk load from Disk.1

- `tiny_or_rts`: Small routine of 2 instructions that merges (a0)+ into d0, then returns.
- `configure_audio_channels`: Initializes audio channel registers based on interrupt request flags, writing addresses and lengths to hardware registers for sound playback.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `update_audio_parameters`: Updates audio channel parameters based on global state values and modifies timer counters, then returns.
- `frag_addq_move_subq_bne_movea_clr_jmp`: Short code fragment that adds 1 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then clears d0, then copies the memory at a1 (advancing a1) to d0, then jumps to another point in the code.
- `decrement_and_branch`: Decrements an 8-bit value at offset 56 of a structure and branches if not zero.
- `update_position_and_clamp`: Reads a word value from offset 42 of a structure, adds it to a word at offset 46, stores the result at offset 50, then reads another word from offset 42 and subtracts a word from offset 18 of another structure, storing the final result at offset 50.
- `clamp_and_update_position`: Clamps a word value to 64 or less, stores it at an offset, adds a long value from another location to a position field, and decrements a counter at a specific offset.
- `update_position_and_state`: Updates a position value in a structure and modifies a state byte, then stores a computed value in another structure before decrementing a counter and returning.
- `compute_scaled_value`: Executes a series of arithmetic operations and bit manipulations to calculate and return a scaled value from a lookup table.
- `frag_move_bne_lsl_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then copies the memory at a1 (advancing a1) to d0, then shifts d0 left by 8, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_lsl_lea_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then shifts d0 left by 4, then loads the address of a location in the code into a2, then copies the memory at a2 (advancing a2) to the memory at an offset from a0 (6 times in a row), then jumps to another point in the code.

### logged disk load from disk.2

- `frag_sub_bra`: Short code fragment that subtracts d7 from the memory at a0 (advancing a0), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_event_with_coordinate_check`: Tests the low two bits of d0 and exits if nonzero, otherwise calls a coordinate-computation routine with d6 and d7.
- `configure_event_and_toggle_flag`: Sets bit 15 of d5, writes the value 32768 at offset minus 6 and 32 into the structure pointed by a1, then stores a global value shifted right by 1 into offset 4.
- `configure_event_with_aligned_offset`: Writes 3 at offset minus 6 of the structure in a1, reads the word at offset minus 4, adds 2, masks off the low two bits with an AND against 65532, and writes it back.
- `frag_moveq_lea_bra`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `fill_coordinate_table_with_loop`: Writes 32768 at offset minus 6 and 32 into the structure in a1, shifts the word at offset 4 right by 1, then increments d6 by 1 and d7 by 6.
- `frag_neg_move_rts`: Short code fragment that negates the memory at an offset from a1, then copies 34 to a fixed memory address, then returns.
- `configure_event_and_set_timer`: Writes 32768 at offset minus 6 and 32 into the structure in a1, copies a global value into offset 4 then shifts that field right by 1.
- `configure_event_with_bit3_check`: Calls a routine whose result is masked with 3; if the result is nonzero it branches away.
- `frag_move_moveq_lea_bra`: Short code fragment that copies 1092 to a fixed memory address, then loads 1 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `configure_event_and_fill_coordinates`: Writes 32768 at offset minus 6 and 32 into the structure in a1, clears the word at offset 4, stores 64 into a global variable, calls a data-copy routine with two source-destination pairs, sets a BCD timer to 3, and branches to another routine.
- `frag_moveq_lea_bsr_move_rts`: Short code fragment that loads 1 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads 2 into d0, then loads the address of a fixed memory address into a1, then calls another routine, then copies 801 to a fixed memory address, then returns.
- `decrement_counter_and_configure_event`: Decrements the word at a1 by 1 and exits if the result is not zero.
- `frag_moveq_lea_bra_2`: Short code fragment that loads 1 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `check_sign_and_bit0_then_configure`: Tests the word at a1 and exits if it is negative.
- `frag_moveq_lea_bra_3`: Short code fragment that loads 1 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `process_event_with_flag_checks`: Calls a coordinate-computation routine, then checks three words in the structure at a2 for bit 15 being clear.
- `compute_bitplane_address_from_coordinates`: Adds 2 to d1 into d6 and adds 7 to d2 into d7, shifts d6 right by 2 and d7 right by 4 to derive tile coordinates, saves both on stack, doubles d6, multiplies d7 by 24 and adds d6 to form a byte offset, adds that offset to the base address at global label a fixed address in a2, restores d6 and d7 from stack, and returns with the computed address in a2.
- `update_checksum_accumulator`: Reads a 16-bit global variable, adds another global to it, rotates right by 4 bits, subtracts a third global, rotates right by 3 bits, adds a fourth global, subtracts a fifth global, then complements the result and stores it back into the first global variable.
- `add_two_bcd_words`: Clears the carry flag, then adds two 16-bit BCD numbers using four successive BCD addition operations on pre-decremented byte pointers loaded from fixed memory locations, storing results back into those same locations.
- `convert_binary_to_decimal_digits`: Converts the 16-bit unsigned value in d0 into ASCII decimal digits stored at the buffer pointed to by a0, dividing repeatedly by the divisor in d3 and storing each remainder plus 48 as a byte.
- `frag_movem_moveq_rol_move_andi_addi_dbr_2`: Short code fragment that saves registers on the stack, then loads 3 into d4, then rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `print_five_hex_nibbles`: Shifts the value in d0 left by 8 bits, then loops 5 times rotating left by 4 bits and storing the low nibble plus 48 as an ASCII character into the buffer at a0.
- `print_seven_hex_nibbles`: Loops 7 times, each iteration rotating d0 left by 4 bits and storing the low nibble plus 48 as an ASCII character into the buffer at a0.
- `frag_move_subq_bsr_dbra_rts`: Short code fragment that copies d4 to the stack, then copies d0 to d4, then subtracts 1 from d4, then calls another routine, then loops back while counting down d4, then copies the top of the stack to d4, then returns.
- `initialize_display_and_load_table`: Calls several subroutines including checksum update, decimal conversion, hex nibble printing, platform string comparison, scroll offset blending, frame command processing, blitter setup, sprite dispatching, chip memory masking, and palette transformation.
- `compare_and_copy_platform_string`: Compares 7 bytes at the address in a1 against a global string; if they match, it copies 7 bytes from that global string into the buffer at a1.
- `frag_movem_move_bsr_movea_rts`: Short code fragment that saves registers on the stack, then copies d0 to a fixed memory address, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `update_scroll_offsets_and_blend_rows`: Loops up to ten times, incrementing a vertical scroll counter at one global address and wrapping it to negative thirty-two when it exceeds thirty-five, then derives a horizontal offset by shifting that value right by two and adds it to a second global accumulator.
- `frag_move_andi_bne_eori_btst_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then copies a fixed memory address to d0, then exclusive-ors 128 into d0, then tests bit 7 of d0, then returns.
- `process_frame_command_list`: Saves register a2, clears a global word, then iterates over a command list pointed to by a2 until a sentinel value of negative one is found; for each valid entry it loads a table base address plus an offset from the first word and passes two additional words as arguments to a handler routine.
- `set_color_register_and_advance_frame`: Reads a 16-bit value from a global variable, stores it to another global word, shifts it left by one bit, and writes the result to the COLOR00 hardware register.
- `frag_move_bsr`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 3999 to d4, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d4, then returns.
- `frag_lea_move_addi_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to d0, then copies d0 to a fixed memory address (2 times in a row), then adds 32000 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `setup_blitter_for_sprite_display`: Configures the Amiga custom chip blitter registers (BLTAFWM, BLTALWM, BLTADAT, BLTDMOD, BLTCON0, BLTCON1) and then loops 3 times setting BLTDPTH and BLTSIZE to 11788 for each iteration, advancing the destination pointer by 8000 each time.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a3, then branches if the last result was not zero, then returns.
- `setup_blitter_with_clamped_scroll`: Clamps a global scroll value between 0 and 2024, multiplies it by 24 to compute a source offset into chip memory at a fixed address, then configures the blitter with BLTAFWM, BLTALWM, BLTAMOD, BLTDMOD set to 16, BLTCON0 set to 2544, and loops 3 times setting BLTAPTH, BLTDPTH, and BLTSIZE while advancing pointers by 52992 and 8000 respectively.
- `setup_blitter_for_reverse_copy`: Reads a global scroll value, multiplies it by 24 to offset into chip memory at a fixed address, then configures the blitter with BLTAMOD set to 16 and BLTDMOD set to 0 (reversed direction compared to other blitter routines), BLTCON0 set to 2544.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 13247 to d4, then clears the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d4, then returns.
- `setup_blitter_for_status_display`: Configures the blitter with BLTAMOD set to 6, BLTDMOD set to 22, and BLTCON0 set to 2544, then computes source addresses from two chip memory bases (a fixed address or a fixed address depending on bit 15 of a word at a2) and a destination offset from d6 and d7.
- `blit_sprite_to_bitplanes`: Reads a sprite pixel word from a source buffer at a fixed address, computes a destination offset in the four bitplanes using horizontal and vertical scroll globals with modulo-4 wrapping, then loops over two rows of sixteen 10-byte chunks, applying each chunk to all four bitplanes via OR for masking and XOR for color inversion.
- `blit_sprite_mask_to_bitplane`: Reads five 16-bit mask words per sprite row from a source table selected by a global variable, then for each of two rows copies those masks into four bitplanes of the display buffer using OR-then-EOR blending.
- `copy_words_to_bitplanes`: Computes a destination address in the bitplane area from a global base pointer, a row index adjusted by a global offset, and a column value in d1.
- `blend_words_with_mask`: Computes a destination address in the bitplane area using a global base pointer and row/column indices.
- `xor_blend_words_to_planes`: Computes a destination address in the bitplane area from a global base, row index adjusted by a global offset, and column in d1.
- `shift_blend_pattern_to_planes`: Reads a 16-bit pattern from a fixed table and shifts it right by a bit offset derived from d1 while also shifting left by the complement amount.
- `dispatch_sprite_draw_commands`: Reads a command byte from the buffer in a0 and selects one of three drawing subroutines by comparing it against 1 or 2.
- `write_masked_pattern_to_planes`: Computes a destination in the bitplane area from a global base pointer using row and column indices.
- `and_mask_bytes_to_planes`: Computes a destination in the bitplane area using a global base pointer and row/column indices.
- `copy_bytes_to_alternate_planes`: Computes a destination address using a different global base pointer and offset 188.
- `blend_shifted_mask_to_planes`: Creates a 16-bit mask by right-shifting 16384 by the value in d1.
- `blend_shifted_mask_bounded`: Adjusts d1 by adding 1 then shifting right by 2, and adjusts d2 by adding 7 then shifting right by 4 to form a row index.
- `set_fixed_mask_values`: Computes an address in the bitplane area by shifting a global value right by 4 and multiplying by 40.
- `mask_chip_memory_words`: Loops 137 times, ANDing the constant 32775 into eight words per iteration across two interleaved chip memory regions at offsets 1148 and 32000 from a global pointer, advancing each region by 40 bytes per iteration.
- `copy_chip_memory_to_buffer`: Copies eight words per iteration from the interleaved chip memory structure at offset 1148 into a contiguous buffer at a fixed address, looping 68 times with a 40-byte stride through the source.
- `restore_word_data_from_buffer`: Copies eight words per iteration from the contiguous buffer at a fixed address back into the same chip memory structure used by the copy routine, looping 68 times; after that loop returns, a second section checks a global flag and if clear, copies four words from a source table into two interleaved chip memory destinations while advancing row and column counters with wrap-around.
- `blit_source_table_to_chip_memory`: Reads a global index, rotates it left by 4 bits to compute an offset into a source table at a fixed address, then loops 8 times (outer) by 16 times (inner), reading two longwords per iteration and writing their four constituent words into two interleaved chip memory destinations with byte-swapping.
- `transform_color_palette_entries`: Clears a global flag, calls another routine four times per outer iteration across 8 outer iterations, then for each of 16 entries reads a word from a source table, subtracts a decreasing offset, selectively clears bits 11, 7, and 3 based on bit tests, and writes the result to both a palette array and the hardware color registers shifted left by one.
- `decrement_nonzero_palette_entries`: Checks 16 words masked with 1911 for any nonzero value; if all are zero it skips, otherwise calls another routine four times per outer iteration across 8 iterations and then decrements each of 16 palette entries by subtracting 256, 16, or 1 depending on which bit groups are set, writing results to both a palette array and hardware color registers; after all iterations it sets a global flag to 65535.
- `play_dma_audio_sample`: Loads a sample into chip RAM via another routine, then configures audio DMA channels 0 and 1 with the sample address, length, period of 500, and volume of 64.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `copy_and_convert_color_palette`: Copies 8064 longwords from one global buffer to another in a loop, then calls several subroutines.
- `initialize_and_copy_data_block`: Calls another routine with d1 set to 64 and d2 set to 1, then copies four longwords from a source table at a fixed address into a destination area in chip memory starting at offset 28282.
- `frag_move_moveq_jsr_bmi_lea_rts`: Short code fragment that copies 8 to a fixed memory address, then copies d2 to the stack, then copies d1 to the stack, then copies a fixed memory address to the stack, then copies a0 to the stack, then loads 0 into d0, then calls another routine, then branches if the last result was negative, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_moveq_jsr_bmi_lea_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies d2 to the stack, then copies d1 to the stack, then copies a fixed memory address to the stack, then copies a0 to the stack, then loads 1 into d0, then calls another routine, then branches if the last result was negative, then loads the address of the memory at an offset from a7 into a7, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `set_or_clear_bit_in_table`: Stores the input value from d2 into a global variable, then uses bits 0-6 divided by 8 as a byte index and bit 7 as a set/clear flag to either set or clear the corresponding bit within a byte of a table at a fixed address.
- `process_sound_channel_scripts`: Iterates over two sound channel slots (indices 2 and 1) using an 18-byte stride into a table at a global address, reading each slot's script pointer and opcode stream.
- `dispatch_sound_script_opcode`: Reads an opcode byte from script data indexed by a counter, dispatching on special values (negative two through negative four) to store a word into the structure at a0, decrement a byte at offset 15, or set/clear bits in a sound-enable bitmask based on bit 1 and bit 0 of the operand.
- `update_sound_channel_settings`: Iterates over sound effect slots using a counter in d4, interpreting opcode bytes (-1 through -4) from script data to set or clear bits in a bitmask register d7 and update playback offsets.
- `build_display_list_entry_records`: Loops three times using a counter in d6, reading two bytes from a table indexed by the counter via a3, combining them into a 16-bit value, multiplying by 3, and clamping to a minimum of 125.
- `frag_subi_bra_3`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lsl_bra_2`: Short code fragment that copies an indexed entry from a1 to d5, then shifts d5 left by 8, then copies an indexed entry from a1 to d5, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subq_addi_bra_2`: Short code fragment that copies an indexed entry from a1 to d5, then subtracts 1 from d5, then copies d5 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `test_bits_and_set_flags`: Reads a byte from memory at a1 plus an index in d1, then tests bit 1 and bit 0 of that byte.
- `frag_bclr_bra_3`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_bclr_bra_4`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_subi_bra_4`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_bra_2`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then shifts d5 left by 1, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subq_move_addi_bra_2`: Short code fragment that subtracts 1 from d6, then copies d6 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies d6 to the memory at an offset from a3, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_move_bra_2`: Short code fragment that masks d5 with 15, then copies d5 to the memory at an offset from a0, then copies d6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_sub_bra_2`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then subtracts d5 from the memory at an offset from a0, then jumps to another point in the code.
- `store_sprite_tile_indices`: Adds a masked 12-bit value from d5 to the word at offset 6 of the structure pointed to by a0, then stores bytes from offsets 13 and 6 of that structure into a lookup table in a3 indexed by the low nibbles of d2 and d3 respectively.
- `register_entry_in_table`: Multiplies the index in d0 by 18 to compute an offset into a global table, stores the pointer from a0 at offset 0, clears the word at offset 4, stores the pointer from a1 at offset 6, and clears the word at offset 10 plus two bytes at offsets 15 and 16.
- `frag_lea_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 255 to the memory at an offset from a1, then clears the memory at an offset from a1 (3 times in a row), then returns.
- `frag_moveq_lea_bsr_dbra_rts_2`: Short code fragment that loads 2 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loops back while counting down d0, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware`: Sets up hardware registers including interrupt enable, DMA control, and custom chip registers with specific values for display and audio configuration.
- `update_object_attributes`: Updates object attributes by copying data from source structures to target locations, performing conditional operations based on comparison results.
- `initialize_audio_registers`: Sets up audio hardware registers by writing specific values to multiple DMA and interrupt control locations, then clears several fields in a data structure and populates them with calculated values from a buffer.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `update_audio_channels`: Waits for a brief period by decrementing a counter, reads the interrupt request register, updates interrupt enable and request registers based on specific bits, and copies audio channel data to hardware registers when corresponding bits are set.
- `update_audio_parameters_2`: Updates audio channel parameters including volume and frequency based on object state data, and manages timing counters for audio effects.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_subq_bne_movea_move_cmp_bcs_jm`: Short code fragment that jumps to another point in the code, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a2, then copies the memory at a2 (advancing a2) to d0, then compares d0 with 65512, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a0, then copies the memory at a2 to the memory at an offset from a0, then copies the memory at a2 (advancing a2) to the memory at an offset from a0, then jumps to another point in the code.
- `update_collision_mask_2`: Reads word values from a data stream and updates collision mask parameters in a structure, with specific handling for different control codes and memory offsets.
- `update_object_state_3`: Updates object state data including position and parameters based on a table lookup, then continues execution with a jump to another routine.
- `update_object_position`: Updates object position coordinates by decrementing timers and adjusting values based on conditional checks, then stores the final computed position in the structure.
- `set_bit_and_update_pointer`: Sets bit 3 of a structure's status byte, updates two pointers in the structure based on data from a lookup table, and then calls another routine using a value from the input buffer.
- `calculate_offset`: Performs arithmetic operations on values from a structure and applies bit shifting to compute a final result, returning the adjusted value.
- `load_object_data`: Reads byte values from a source buffer and loads them into object attributes at specific offsets in a structure, using either direct assignment or table lookup based on the first byte value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_chip_and_copy_boot_code`: Sets DMACON to 1023 and INTENA to 32767 at the custom chip base, then copies 100 bytes from a source location in ROM into chip RAM at address 256 using a byte-copy loop.
- `fill_chip_memory_block`: Fills a region starting at address 1024 in chip RAM with the repeating 32-bit pattern 6335 by copying four longwords from a source structure (base in d7 plus offset 20) per iteration, looping 6325 times via dbra.
- `frag_nop_jmp`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `invoke_exec_do_io_dispatch`: Sets bit 6 of the byte pointed to by a4, writes zero into d0 and stores it at offset 44 of the structure in a1, then loads the Exec base from library offset 4 into a6 and calls DoIO through a negative offset from that base.
- `frag_move_movea_jsr_bra`: Short code fragment that copies an address to d7, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_nop_rts_bra`: Short code fragment that pauses for one no-operation step, then returns, then jumps to another point in the code.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_nop_rts_bra_2`: Short code fragment that pauses for one no-operation step, then returns, then jumps to another point in the code.
