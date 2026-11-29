# Game 5886 (stunt car racer (1989)(micro style)[cr galahad][f aga]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05886). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901184 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 5 of 5 named (0 author symbols), 5 of 5 described (4 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1 of 1 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 44 of 44 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 178 |
| data | 433038 |
| unused | 467968 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf:bootblock | 1 | 38 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |

## Cases handled

- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: custom-format (non-DOS) disk, 844 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: blocks 2-47 (bytes 1024-24576) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.75)
- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: blocks 98-111 (bytes 50176-57344) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.36)
- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: blocks 213-215 (bytes 109056-110592) outside the filesystem hold data, not code (opcode density 0.042, entropy 3.58)
- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: blocks 217-217 (bytes 111104-111616) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.02)
- stunt car racer (1989)(micro style)[cr galahad][f aga]/Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf: blocks 223-907 (bytes 114176-464896) outside the filesystem hold data, not code (opcode density 0.022, entropy 5.88)
- 1 packed track region(s), 48640 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Stunt Car Racer (1989)(Micro Style)[cr Galahad][f AGA].adf:bootblock

- `initialize_boot_block`: Sets up boot block data by configuring memory addresses and control flags, then performs a final initialization step before jumping to the main program.
- `frag_movem_lea_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 157 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at a2, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_jmp`: Short code fragment that copies 59136 to a0, then copies an address to a1, then copies a1 to the user stack pointer, then copies 15744 to a7, then jumps to the address in a0.
