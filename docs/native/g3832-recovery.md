# Game 3832 (Goldrunner2 v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03832). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1343822 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 270 of 270 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 184 of 184 named (0 author symbols), 184 of 184 described (104 by rule, 78 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1663 of 1663 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2597 of 2597 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 219403 |
| code | 9596 |
| data | 1099371 |
| padding | 1628 |
| unused | 13824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 159 | 12 |
| logged disk load from Disk.1 | 1 | 56 | 5 |
| logged disk load from Disk.1 | 1 | 8 | 3 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 196 | 20 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 149 | 13 |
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
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1584 | 77 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 397 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 44 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |

## Cases handled

- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/Disk.1: raw disk image (112640 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.2: raw disk image (131072 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0_hdf/Goldrunner2/disk.3: raw disk image (340992 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Goldrunner2_v1.0/Goldrunner2_v1.0.hdf: hard-disk image (AmigaDOS OFS, 1440 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree Goldrunner2_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 265 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 360 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 100 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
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

- `frag_move_tst_beq_rts`: Short code fragment that copies the memory at a6 to d4, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_rte`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.

### logged disk load from Disk.1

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
- `frag_btst_beq_tst_bmi_subq_bra`: Short code fragment that tests bit 1 of the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was negative, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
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

- `update_game_state_2`: Updates multiple global variables and calls other routines based on conditional checks involving bit flags and comparison results.
- `calculate_address_offset`: Computes a memory address by scaling and adding register values, then loads the result into a pointer register.
- `frag_move_add_ror_sub_not_rts`: Short code fragment that copies a fixed memory address to d0, then adds a fixed memory address to d0, then rotates d0 right by 4, then subtracts a fixed memory address from d0, then rotates d0 right by 3, then adds a fixed memory address to d0, then subtracts a fixed memory address from d0, then inverts d0, then copies d0 to a fixed memory address, then returns.
- `bcd_add_subtract`: Performs two binary-coded decimal adjustments on values stored at specific memory locations, updating them sequentially.
- `convert_number_to_ascii`: Converts a number into its ASCII representation by repeatedly dividing by powers of ten and storing digits in memory.
- `frag_movem_moveq_rol_move_andi_addi_dbr`: Short code fragment that saves registers on the stack, then loads 3 into d4, then rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `encode_hex_digits`: Encodes a 32-bit value into four hexadecimal digits stored in memory, processing each digit through bit rotation and masking.
- `frag_movem_moveq_rol_move_andi_addi_dbr_2`: Short code fragment that saves registers on the stack, then loads 7 into d4, then rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_move_subq_bsr_dbra_rts`: Short code fragment that copies d4 to the stack, then copies d0 to d4, then subtracts 1 from d4, then calls another routine, then loops back while counting down d4, then copies the top of the stack to d4, then returns.
- `initialize_sound_channels`: Initializes sound channel parameters by setting up a loop that configures multiple global variables with specific values, including a counter and audio-related data.
- `compare_and_copy_string`: Compares two strings byte by byte and copies one string to another if they match, using a loop that processes seven bytes.
- `frag_movem_move_bsr_movea_rts`: Short code fragment that saves registers on the stack, then copies d0 to a fixed memory address, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `process_animation_data`: Processes animation-related data by loading word values from memory locations, performing arithmetic operations including shifts and additions, and updating memory locations with computed results.
- `frag_move_andi_bne_eori_btst_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then copies a fixed memory address to d0, then exclusive-ors 128 into d0, then tests bit 7 of d0, then returns.
- `initialize_graphics_system`: Initializes graphics system components by clearing memory locations, loading values from memory, calling multiple routines in sequence, and performing loop operations with decrementing counters.
- `handle_color_registers`: Loads a word value from a memory location, stores it in another location, shifts it left by one bit, and writes the result to a color register.
- `frag_move_bsr`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 3999 to d4, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d4, then returns.
- `frag_lea_move_addi_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to d0, then copies d0 to a fixed memory address (2 times in a row), then adds 32000 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `setup_blitter_parameters`: Initializes multiple blitter control registers with specific values for graphics operations, then performs a loop of blitter setup calls.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a3, then branches if the last result was not zero, then returns.
- `configure_blitter_with_limits`: Sets up blitter parameters based on a value from memory, clamps it to a range, and executes multiple blitter operations with specific configurations.
- `initialize_blitter_with_offset`: Configures blitter registers for graphics operations using values from memory, then performs a loop of blitter setup calls with specific parameters.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 13247 to d4, then clears the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d4, then returns.
- `setup_blitter_with_conditional_offset`: Initializes blitter control registers and performs conditional address calculations based on bit testing before executing multiple blitter operations.
- `xor_or_pixel_operations_2`: Performs XOR and OR operations on 16-bit pixel data from a source buffer, writing results to multiple memory locations with specific offset calculations.
- `draw_sprite_pattern`: Reads sprite pattern data from a table and writes modified values to memory locations calculated from global variables, performing bitwise OR and EOR operations on multiple memory offsets.
- `copy_pixel_data`: Copies pixel data from a source buffer to a destination area, performing bit manipulation and addressing calculations based on input parameters.
- `frag_cmp_blt_neg_moveq_sub_lsl_ext_adda`: Short code fragment that compares d2 with 65521, then branches if the comparison was less, then negates d2, then loads 15 into d5, then subtracts d2 from d5, then shifts d2 left by 3, then sign-extends d2, then adds d2 to a0, then clears d2, then jumps to another point in the code.
- `frag_cmp_bgt_move_sub_mulu_bra`: Short code fragment that compares d2 with 183, then branches if the comparison was greater, then copies 183 to d5, then subtracts d2 from d5, then multiplies d2 by 160 (unsigned), then jumps to another point in the code.
- `bitwise_and_or_operation`: Performs bitwise AND and OR operations between source data and destination pixels, applying mask patterns through multiple memory locations.
- `xor_or_pixel_operations`: Executes XOR and OR operations on pixel data from a source buffer, writing results to multiple memory locations with specific offset calculations.
- `bit_shift_and_combine`: Shifts bits left and right using variable amounts, combines shifted values with existing data in memory through OR and XOR operations.
- `dispatch_action`: Reads a byte from a buffer and uses it as an index to select and call a routine from a table, with special handling for end markers.
- `conditional_pixel_write`: Writes pixel data to memory locations based on conditional checks, applying bit masking operations to modify destination values.
- `bitwise_and_operations`: Performs bitwise AND operations between source data and destination pixels, clearing specific bits in multiple memory locations with a loop counter.
- `byte_copy_loop`: Copies single bytes from a source buffer to multiple memory locations using a loop, advancing the source pointer by two bytes each iteration.
- `bitwise_or_xor_operations`: Applies bitwise OR and XOR operations between shifted values and data from a lookup table with destination pixels in memory.
- `conditional_bit_operations`: Performs conditional bitwise OR and XOR operations based on input parameters, applying shifted masks to pixel data in memory locations.
- `set_clear_bits`: Sets specific bits to 1 and clears others in multiple memory locations using fixed bit patterns, with a loop that processes additional entries.
- `clear_collision_bits`: Clears specific bits in multiple memory locations using a bitwise AND operation with a constant value, iterating through a loop of 137 iterations.
- `copy_collision_data`: Copies word values from one memory area to another in a structured pattern, processing 68 iterations of data transfers.
- `restore_collision_data`: Restores word values from a source memory area to a destination memory area in a structured pattern, processing 68 iterations of data transfers.
- `process_tile_data`: Processes tile data by rotating and extracting word values from a lookup table, then storing them in multiple memory locations with bit manipulation.
- `adjust_color_components`: Adjusts color components by applying bitwise operations and shifts to input values, then stores the results in two different memory areas.
- `modify_color_values`: Modifies color values through a series of bitwise operations and subtractions, storing the results in two different memory areas.
- `initialize_audio_channels`: Initializes audio channel settings by configuring DMA control registers, volume levels, and period values for sound playback.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_color_components`: Copies color data between memory locations using a loop that decrements a counter, then applies bitwise operations and shifts to modify color values before storing them in specific memory areas.
- `copy_graphics_data`: Copies graphics data from one memory location to another using a series of long word transfers.
- `frag_move_moveq_jsr_bmi_lea_rts`: Short code fragment that copies 8 to a fixed memory address, then copies d2 to the stack, then copies d1 to the stack, then copies a fixed memory address to the stack, then copies a0 to the stack, then loads 0 into d0, then calls another routine, then branches if the last result was negative, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_moveq_jsr_bmi_lea_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies d2 to the stack, then copies d1 to the stack, then copies a fixed memory address to the stack, then copies a0 to the stack, then loads 1 into d0, then calls another routine, then branches if the last result was negative, then loads the address of the memory at an offset from a7 into a7, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `set_bit_in_table`: Sets or clears a specific bit in a table based on the value of a register, using bitwise operations and table addressing.
- `process_tile_data_2`: Reads tile data from a table using offsets and updates global variables based on the read values.
- `update_tile_data`: Updates tile data based on a value in a register, stores the value at offset 14 of a structure, and performs bit operations on a global variable before returning.
- `update_audio_parameters_3`: Updates audio channel parameters for sound effects by reading data from memory, performing bit operations, and writing to hardware registers.
- `configure_blitter_parameters`: Sets up blitter parameters by loading data from memory locations, performing arithmetic operations including shifts and additions, then stores the results in multiple memory locations with specific offsets.
- `frag_subi_bra_3`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lsl_bra_2`: Short code fragment that copies an indexed entry from a1 to d5, then shifts d5 left by 8, then copies an indexed entry from a1 to d5, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subq_addi_bra_2`: Short code fragment that copies an indexed entry from a1 to d5, then subtracts 1 from d5, then copies d5 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `update_bit_flags`: Updates bit flags in a register based on conditions checked with bit tests, increments counters, and branches to different code sections depending on the flag states.
- `frag_bclr_bra_3`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_bclr_bra_4`: Short code fragment that clears bit d6 of d7, then jumps to another point in the code.
- `frag_subi_bra_4`: Short code fragment that subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_bra_2`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then shifts d5 left by 1, then copies d5 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subq_move_addi_bra_2`: Short code fragment that subtracts 1 from d6, then copies d6 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies d6 to the memory at an offset from a3, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_move_bra_2`: Short code fragment that masks d5 with 15, then copies d5 to the memory at an offset from a0, then copies d6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_lsl_move_sub_bra_2`: Short code fragment that masks d5 with 15, then shifts d5 left by 8, then copies d6 to d5, then subtracts d5 from the memory at an offset from a0, then jumps to another point in the code.
- `update_audio_parameters_4`: Reads audio channel parameters from memory, performs bit operations on the data, and writes the processed values to hardware registers for sound effects playback.
- `store_object_data`: Stores object data in a structured memory table by calculating an offset, then writing multiple values including pointers and clear flags.
- `frag_lea_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 255 to the memory at an offset from a1, then clears the memory at an offset from a1 (3 times in a row), then returns.
- `frag_moveq_lea_bsr_dbra_rts_2`: Short code fragment that loads 2 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loops back while counting down d0, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.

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

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
