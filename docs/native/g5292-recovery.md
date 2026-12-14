# Game 5292 (Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05292). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902192 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 9 of 9 named (0 author symbols), 9 of 9 described (2 by rule, 3 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 33 of 33 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 133 of 133 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4086 |
| code | 456 |
| data | 864369 |
| padding | 1 |
| unused | 33280 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf:bootblock | 1 | 79 | 3 |
| logged disk load from Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 6 |

## Cases handled

- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: custom-format (non-DOS) disk, 1693 non-empty blocks: matched against track-loaded segments
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: the boot block reads 4096 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- runtime segment an address: 33 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: 1 logged loads cover 4096 bytes of the image
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1493-1494 (bytes 764416-765440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1671-1671 (bytes 855552-856064) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.02)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1680-1686 (bytes 860160-863744) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.43)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1694-1694 (bytes 867328-867840) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1702-1702 (bytes 871424-871936) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1710-1710 (bytes 875520-876032) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1716-1721 (bytes 878592-881664) outside the filesystem hold data, not code (opcode density 0.017, entropy 3.80)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1726-1726 (bytes 883712-884224) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1734-1734 (bytes 887808-888320) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1742-1742 (bytes 891904-892416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1750-1750 (bytes 896000-896512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time]/Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf: blocks 1758-1758 (bytes 900096-900608) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- 2 packed track region(s), 850432 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Tearaway Thomas (1992)(Global Software)[cr FLT][h Real Time].adf:bootblock

- `decompress_boot_block_payload`: Sets up decompression parameters in the structure pointed to by a1, then decodes a packed data stream from a fixed address downward into memory starting at a fixed address and growing toward a fixed address using literal/match token pairs with bit-level Huffman decoding.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_cmpi_bne_move_rte`: Short code fragment that calls another routine, then compares d0 with 68, then branches if the last result was not zero, then calls another routine, then copies 32800 to the memory at an offset from a6, then copies 33328 to the memory at an offset from a6, then returns from the exception.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 2031 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_moveq_movea_clr_move_bne_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 39 into d1, then copies a location in the code to a0, then clears d7, then copies the memory at a2 (advancing a2) to d7, then branches if the last result was not zero, then returns.
- `deinterleave_byte_planes_into_buffer`: Reads nine bytes from a source in a0 at offsets 192, 384, 576, 768, 960, 1152, 1344, and 1536 (each spaced 192 apart) and writes them into the destination buffer in a1 at offsets 0, 40, 80, 120, 160, 200, 240, and 280.
- `read_keyboard_serial_data`: Checks bit 5 of a word at offset 30 in the structure pointed to by a6 and returns immediately if it is clear; otherwise reads the CIAA keyboard serial data register, inverts the byte, rotates it right through carry by one bit, waits for 1536 iterations, then clears bit 6 of the CIAA CRA register.
- `frag_cmpi_bne_subi_bpl_bsr_rts`: Short code fragment that compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then compares the memory at an offset from a6 with 254, then branches if the last result was not zero, then subtracts 272 from a fixed memory address, then branches if the last result was not negative, then calls another routine, then returns.
