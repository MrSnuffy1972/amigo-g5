# Game 5553 (Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC TWF][t +2 TWF]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05553). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2703360 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 1 of 1 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 1 of 1 named (0 author symbols), 1 of 1 described (1 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6 of 6 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 32 |
| data | 2447840 |
| unused | 255488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC TWF][t +2 TWF].adf:bootblock | 1 | 6 | 1 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC TWF][t +2 TWF]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC TWF][t +2 TWF].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 2 of 3)(1)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 3)(1)[cr Angels].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: custom-format (non-DOS) disk, 1264 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC TWF][t +2 TWF]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC TWF][t +2 TWF].adf: blocks 2-1152 (bytes 1024-590336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC TWF][t +2 TWF]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC TWF][t +2 TWF].adf: blocks 1574-1759 (bytes 805888-901120) hold ASCII text
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: blocks 990-1759 (bytes 506880-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.72)
- 4 packed track region(s), 1366016 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC TWF][t +2 TWF].adf:bootblock

- `frag_lea_pea_move_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then pushes the address of the memory at a0 onto the stack, then copies a0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then jumps to another point in the code.
