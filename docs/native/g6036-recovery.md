# Game 6036 (archon (1986)(electronic arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06036). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 1 of 1 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 2 of 2 named (0 author symbols), 2 of 2 described (0 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 26 of 26 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 50 of 50 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 178 |
| data | 435534 |
| unused | 465408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Archon (1986)(Electronic Arts).adf:bootblock | 1 | 50 | 2 |

## Cases handled

- extended reference run ignored: it does not re-execute 62 of the 637 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 120719 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120719 PCs the canonical run never executed (not a prefix of it)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: blocks 11-518 (bytes 5632-265728) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.57)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: blocks 523-623 (bytes 267776-319488) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.70)
- 1 packed track region(s), 121856 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Archon (1986)(Electronic Arts).adf:bootblock

- `load_boot_block_into_memory`: Calls the Amiga Exec library at offset -204 from a6 to load a boot block of 9 sectors into memory, then populates fields in the structure pointed to by a1: sets type to 2 at offset 28, stores the sector count shifted left by 9 at offset 36, stores the destination address at offset 40, and stores another size value shifted left by 9 at offset 44.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
