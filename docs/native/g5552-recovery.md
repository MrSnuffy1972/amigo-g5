# Game 5552 (Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05552). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2703360 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 2 of 2 named (0 author symbols), 2 of 2 described (0 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 37888 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 197 of 197 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 198748 |
| code | 628 |
| data | 2249520 |
| unused | 254464 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf:bootblock | 1 | 44 | 2 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf boot-block load | 1 | 153 | 0 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf boot-block load | 1 | 0 | 0 |
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf bytes 591872-629760 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: custom-format (non-DOS) disk, 1755 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 2 of 3)(1)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 3)(1)[cr Angels].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: custom-format (non-DOS) disk, 1264 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: the boot block reads 56320 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: the boot block reads 176128 bytes from disk offset 629760 to an address (found statically); recovered as a unit
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: bytes 591872-629760 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: 3 logged loads cover 270336 bytes of the image
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: blocks 2-1152 (bytes 1024-590336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC SR][t +1 SR]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf: blocks 1574-1649 (bytes 805888-844800) hold ASCII text
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: blocks 990-1759 (bytes 506880-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.72)
- 1 never-loaded region(s), 37888 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 1153024 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC SR][t +1 SR].adf:bootblock

- `load_disk_and_jump_loaded_code`: Copies VHPOSR to COLOR00, then tests bit 6 of CIAA_PRA; if set it checks bit 2 of DSKBYT and loops back to itself while that bit is clear.
- `wait_vblank_poll_fire_button`: Waits until the vertical retrace bit in VHPOSR equals 20, then writes the value of a word counter to COLOR00.
