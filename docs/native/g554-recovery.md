# Game 554 (Plan 9 From Outer Space): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00554). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3604544 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 2 of 2 named (0 author symbols), 2 of 2 described (0 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 11 of 11 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 27 of 27 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 96 |
| data | 3598304 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| logged disk load from Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 1 of 4)[HD].adf | 1 | 11 | 1 |

## Cases handled

- plan 9 from outer space (1992)(gremlin)(m3)(disk 1 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 1 of 4)[HD].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- plan 9 from outer space (1992)(gremlin)(m3)(disk 2 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 2 of 4)[HD].adf: custom-format (non-DOS) disk, 1757 non-empty blocks: matched against track-loaded segments
- plan 9 from outer space (1992)(gremlin)(m3)(disk 3 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 3 of 4)[HD].adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- plan 9 from outer space (1992)(gremlin)(m3)(disk 4 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 4 of 4)[HD].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 4 of the 572 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 48CD) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- prefix run f150 ignored: it logged 120726 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120726 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- plan 9 from outer space (1992)(gremlin)(m3)(disk 1 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 1 of 4)[HD].adf: 10 executed PCs whose RAM was overwritten before any snapshot match its bytes 0-96: recovered as a unit run at an address
- plan 9 from outer space (1992)(gremlin)(m3)(disk 1 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 1 of 4)[HD].adf: 1 logged loads cover 96 bytes of the image
- plan 9 from outer space (1992)(gremlin)(m3)(disk 2 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 2 of 4)[HD].adf: blocks 1732-1759 (bytes 886784-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.08)
- plan 9 from outer space (1992)(gremlin)(m3)(disk 3 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 3 of 4)[HD].adf: blocks 2-1035 (bytes 1024-530432) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.19)
- plan 9 from outer space (1992)(gremlin)(m3)(disk 3 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 3 of 4)[HD].adf: blocks 1037-1044 (bytes 530944-535040) outside the filesystem hold data, not code (opcode density 0.015, entropy 1.84)
- plan 9 from outer space (1992)(gremlin)(m3)(disk 3 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 3 of 4)[HD].adf: blocks 1046-1759 (bytes 535552-901120) outside the filesystem hold data, not code (opcode density 0.038, entropy 5.77)
- plan 9 from outer space (1992)(gremlin)(m3)(disk 4 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 4 of 4)[HD].adf: blocks 2-1097 (bytes 1024-562176) outside the filesystem hold data, not code (opcode density 0.038, entropy 7.10)
- plan 9 from outer space (1992)(gremlin)(m3)(disk 4 of 4)[hd]/Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 4 of 4)[HD].adf: blocks 1100-1103 (bytes 563200-565248) outside the filesystem hold data, not code (opcode density 0.007, entropy 4.40)
- 3 packed track region(s), 2117632 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `holds_zero_data_words`: Consists of sixteen identical no-op byte-OR instructions that OR zero into data register d0, each changing nothing.

### logged disk load from Plan 9 From Outer Space (1992)(Gremlin)(M3)(Disk 1 of 4)[HD].adf

- `modify_registers_via_stack`: Pushes a 16-bit value with mask 204 onto the stack pointed to by a5, then modifies d0 and d2 using constants and values read from memory through a4 and indexed addressing through a2.
