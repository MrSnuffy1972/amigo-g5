# Game 5545 (Shadow of the Beast II (1990)(Psygnosis)[1359]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05545). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9903302 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 4 of 4 named (0 author symbols), 4 of 4 described (0 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 110 of 110 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4229670 |
| code | 412 |
| data | 5671620 |
| padding | 1600 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).adf:bootblock | 1 | 55 | 2 |
| Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).ipf#adf:bootblock | 1 | 55 | 2 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: Unformatted*)
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Shadow of the Beast II (1990)(Psygnosis)[1359]/Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).adf:bootblock

- `boot_block_load_and_launch_routine`: Sets up an IORequest structure, calls exec.AllocMem to allocate 4608 bytes with memory type 2, then issues a disk read command (command 2) via exec.DoIO.
- `read_cia_clock_and_copy_chip_memory`: Raises bit 7 of the CIA A control register, then reads the CIA time-of-day low and mid registers twice (restarting the timer each time by writing a value from d6 into offset 156 of the structure in a6) to measure elapsed ticks.

### Shadow of the Beast II (1990)(Psygnosis)[1359](Disk 1 of 2).ipf#adf:bootblock

- `boot_block_load_and_launch_routine_2`: Sets up an IORequest structure, calls exec.AllocMem to allocate 4608 bytes with memory type 2, then issues a disk read command (command 2) via exec.DoIO. It is an identical copy of boot_block_load_and_launch_routine.
- `read_cia_clock_and_copy_chip_memory_2`: Raises bit 7 of the CIA A control register, then reads the CIA time-of-day low and mid registers twice (restarting the timer each time by writing a value from d6 into offset 156 of the structure in a6) to measure elapsed ticks.
