# Game 6004 (Archer Maclean's Pool (1992)(Virgin)[cr CSL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06004). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (979296 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 31 of 31 named (0 author symbols), 31 of 31 described (1 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 22986 of 22986 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 23513 of 23513 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4983 |
| code | 78364 |
| data | 2449 |
| padding | 60 |
| unused | 893440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf:bootblock | 1 | 50 | 1 |
| logged disk load from Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf boot-block load | 1 | 94 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 305 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23064 | 24 |

## Cases handled

- Archer Maclean's Pool (1992)(Virgin)[cr CSL]/Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 282 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22704 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Archer Maclean's Pool (1992)(Virgin)[cr CSL]/Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf: 1 logged loads cover 5632 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf:bootblock

- `load_game_via_disk_io`: Issues disk read commands through DoIO to load data into chip memory at two addresses, allocating a buffer for the loaded program.

### logged disk load from Archer Maclean's Pool (1992)(Virgin)[cr CSL].adf boot-block load

- `frag_move_lea_rts`: Short code fragment that copies 16384 to a fixed memory address, then loads the address of a location in the code into a0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_text_and_tiles`: Updates a text buffer and a tile map in memory.
- `decompose_packed_bcd_digits`: Extracts three 4-bit nibbles from d0 by masking with 3840, 240, and 15, subtracting corresponding nibbles from d1, multiplying each result by d2, shifting right by 4, masking to byte boundaries, adding back the original nibbles from d0, and combining the three parts with OR into d3.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `expand_bitmask_to_structure`: Reads a bitmask from successive bytes of the buffer pointed to by a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 starting at offset 8.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency`: Reads individual bits from a source bitmask at successive byte offsets in the buffer pointed to by a0, and for each set bit OR-s a corresponding shifted bit into destination bytes at offsets 7 through 12 of the structure pointed to by a1.
- `expand_bitmask_to_adjacency_matrix`: Reads a multi-byte bitmask from a buffer pointed to by a0 and, for every set bit encountered, sets a corresponding bit in a target structure pointed to by a1 at offsets 7 through 12 using a fixed mapping of source bit positions to destination byte-offset and bit-number pairs.
- `propagate_bitfield_mappings`: Reads bits sequentially from a source bitfield at increasing byte offsets from a0, and for each set bit conditionally sets a specific destination bit in a series of destination bytes starting at offset 7 from the base pointer in a1.
- `expand_bitmask_to_structure_2`: Reads bits sequentially from a source bitmask buffer pointed to by a0 and, for each set bit encountered, sets a corresponding bit in a destination structure pointed to by a1 at offsets 6 through 12.
- `copy_bitfield_to_bytes`: The routine tests individual bits in four consecutive bytes pointed to by a pointer and sets corresponding bits in three bytes at offsets six, seven and eight from a base pointer.
- `propagate_bitmask_bytes`: The routine copies bits from three bytes pointed to by a pointer using a set of bit indices supplied in registers, and ORs the corresponding bits into three consecutive bytes pointed to by another pointer.
- `map_bits_to_bitmask`: Reads a bitstream from a buffer pointed to by a0, testing individual bits using data registers D0 through D7 as bit indices.
- `propagate_bitmask_flags`: The routine reads a four-byte bitmask from a pointer and, using several input registers as bit selectors, sets corresponding bits in three bytes located at offsets five, six and seven from a base pointer.
- `copy_bitfield_to_bytes_2`: The routine copies bits selected by eight bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer offset.
- `map_bitmask_to_structure`: Reads individual bits sequentially from a source bitmask buffer pointed to by a0 and, for each set bit encountered, sets a corresponding bit in a destination structure pointed to by a1 at offsets 4 through 11.
- `map_collision_bits`: The routine reads a source byte stream through a pointer and, based on a set of bit tests driven by several registers, sets individual bits in three consecutive bytes pointed to by another pointer.
- `propagate_bitmask_to_bytes`: The routine copies bits from four bytes pointed to by a pointer into three bytes at an offset from a pointer.
- `map_bitmask_to_structure_2`: Reads bits sequentially from a source bitmask buffer pointed to by a0, cycling through register pairs d7-d0 as bit indices, and for each set bit in the source sets the corresponding indexed bit in target bytes at offsets 3 through 10 of the structure pointed to by a1.
- `expand_bitmask_to_structure_3`: Reads a multi-byte bitmask from the source buffer pointed to by a0 (bytes 0 through at least 8) and, for each set bit tested in descending order (bit 7 down to bit 0 per byte), sets a corresponding bit in the destination structure pointed to by a1 at offsets 3 through 10.
- `map_bits_to_bitmask_2`: Reads a sequence of bits from a source buffer pointed to by a0 and, based on the position of each set bit, sets corresponding bits in a destination buffer pointed to by a1 at various offsets.
- `copy_bits_to_output_bytes`: The routine copies bits from four input bytes pointed to by a pointer, using bit positions supplied in registers, into four output bytes pointed to by an integer pointer.
- `copy_bitfield_to_bytes_3`: The routine copies bits selected by a set of bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer pointer, setting destination bits according to the source bits.
- `remap_bits_between_buffers`: Reads individual bits sequentially from a source bit array pointed to by a0 and, for each set bit, sets a corresponding bit in a destination bit array pointed to by a1 using btst/bset pairs.
- `copy_bitplane_mask`: The routine copies bits from a four-byte source pointed to by a pointer, using bit positions supplied in registers, into four consecutive bytes pointed to by an integer pointer by setting individual bits with OR operations.
- `propagate_bitmask_bytes_2`: The routine reads a source byte stream via a pointer and, using a set of bit positions supplied in registers, conditionally sets bits in three destination bytes pointed to by an offset.
- `map_bit_permutation`: Reads bits sequentially from a source bitfield pointed to by a0 and, using a fixed permutation pattern defined by registers d0 through d7 as index offsets, sets corresponding bits in a destination bitfield pointed to by a1.
- `map_bitfield_to_bytes`: Maps bits from four input bytes pointed to by a0 into four output bytes pointed to by a1 using a fixed permutation defined by d0, d1, and d2 through d7.
