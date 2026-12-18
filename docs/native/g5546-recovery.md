# Game 5546 (Shadow of the Beast II (1990)(Psygnosis)[a][1481]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05546). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9904743 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 4 of 4 named (0 author symbols), 4 of 4 described (0 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 110 of 110 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4231105 |
| code | 412 |
| data | 5671626 |
| padding | 1600 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).adf:bootblock | 1 | 55 | 2 |
| Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).ipf#adf:bootblock | 1 | 55 | 2 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: Unformatted*)
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[a][1481]/Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).adf:bootblock

- `boot_block_load_and_launch`: Stores 4608 as the I/O request length at offset 36 of the structure in a1, calls exec.AllocMem for 4608 bytes with memory type 2, and stores the returned pointer at offset 40.
- `read_clock_and_copy_chip_memory`: Raises the interrupt priority mask to level 3, sets bit 7 of CIA B Control Register A, then reads the CIA B time-of-day low and mid registers twice (re-storing a value from d6 into offset 156 of the structure in a6 between reads) to compute a 16-bit elapsed-time difference; stores -1 in a global word if the difference is less than 287, otherwise 0.

### Shadow of the Beast II (1990)(Psygnosis)[a][1481](Disk 1 of 2).ipf#adf:bootblock

- `boot_block_load_and_launch_2`: Stores 4608 as the I/O request length at offset 36 of the structure in a1, calls exec.AllocMem for 4608 bytes with memory type 2, and stores the returned pointer at offset 40.
- `read_clock_and_copy_chip_memory_2`: Raises the interrupt priority mask to level 3, sets bit 7 of CIA B Control Register A, then reads the CIA B time-of-day low and mid registers twice (re-storing a value from d6 into offset 156 of the structure in a6 between reads) to compute a 16-bit elapsed-time difference; stores -1 in a global word if the difference is less than 287, otherwise 0.
