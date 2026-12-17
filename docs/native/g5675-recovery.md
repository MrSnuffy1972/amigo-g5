# Game 5675 (Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05675). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2703438 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 2 of 2 named (0 author symbols), 2 of 2 described (1 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4 of 4 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 57344 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 20 of 20 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 78 |
| data | 2353657 |
| padding | 7 |
| unused | 349696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf bytes 1024-52736 (code never loaded by a reference run) | 1 | 0 | 0 |
| Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf bytes 61952-67584 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: custom-format (non-DOS) disk, 1646 non-empty blocks: matched against track-loaded segments
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 2 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 3 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: custom-format (non-DOS) disk, 1197 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 10 of the 14 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 0)
- prefix run f150 ignored: it logged 121290 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121290 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 8 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: bytes 1024-52736 look like code no run loaded: recovered position-independently (load address unknown)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: bytes 61952-67584 look like code no run loaded: recovered position-independently (load address unknown)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: 2 logged loads cover 57344 bytes of the image
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 104-104 (bytes 53248-53760) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.03)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 136-153 (bytes 69632-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.32)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 189-232 (bytes 96768-119296) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.49)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 252-315 (bytes 129024-161792) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.42)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 318-369 (bytes 162816-189440) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.35)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 402-412 (bytes 205824-211456) outside the filesystem hold data, not code (opcode density 0.059, entropy 5.23)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 1 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 416-1759 (bytes 212992-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.63)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 2 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 1443-1576 (bytes 738816-807424) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.89)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 2 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 1582-1759 (bytes 809984-901120) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.14)
- Lemmings CD32 (1994)(Psygnosis)[t +20 ATX][CD32 rip, Quarterback 6.0 archive]/Lemmings CD32 (1994)(Psygnosis)(Disk 3 of 3)[t +20 ATX][CD32 rip, Quarterback 6.0 archive].adf: blocks 1199-1209 (bytes 613888-619520) outside the filesystem hold data, not code (opcode density 0.007, entropy 4.65)
- 2 never-loaded region(s), 57344 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 1342464 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_table_region`: Contains sixteen no-op ori.b instructions that zero the low byte of each data register d0 through d7 twice, but these are actually raw data words misinterpreted as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_ori_bcc`: Short code fragment that masks the top of the stack with 204, then merges 0 into d0 (2 times in a row), then branches if the carry flag is clear.
