# Game 4727 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04727). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (983776 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 47 of 47 named (0 author symbols), 47 of 47 described (2 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 23194 of 23194 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 24435 of 24435 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 56033 |
| code | 81572 |
| data | 810951 |
| padding | 916 |
| unused | 34304 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf:bootblock | 1 | 23 | 1 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf boot-block load | 1 | 161 | 4 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1089 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23068 | 25 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: custom-format (non-DOS) disk, 1691 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: the boot block reads 7168 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: the boot block reads 47104 bytes from disk offset 822272 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 562 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22631 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: 3 logged loads cover 55296 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: blocks 20-350 (bytes 10240-179712) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.93)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: blocks 353-746 (bytes 180736-382464) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: blocks 750-1599 (bytes 384000-819200) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.05)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +1 Backlash]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf: blocks 1712-1712 (bytes 876544-877056) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.48)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf:bootblock

- `load_segments_and_jump_entry`: Calls the Exec library function at offset -456 from a6 three times to load segments into chip memory (first segment loaded at address an address with length an address, second at an address with length an address, third of length 1024), executing the code at each loaded segment after saving all registers.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +1 Backlash].adf boot-block load

- `decode_huffman_compressed_data`: Decodes Huffman-compressed data by reading a code length (3, 10, or 18 bits) from a lookup table via a bit-fetching subroutine, then expanding the decoded symbol into an output buffer using a byte-copy loop.
- `fetch_shifted_bit_words`: Reads a count from d1 and shifts the longword in d0 right one bit at a time, calling another routine to fetch the next longword from the buffer pointed to by a0 when d0 becomes zero.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_beq`: Short code fragment that branches if the last result was zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_stage_background_tiles`: Dispatches on a state word, decoding text into an 8-plane bitmap buffer in one state, then computing parallax scroll offsets and drawing background tiles row by row using integer square root and fixed-point scaling for depth effects.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `increment_counter_compare_threshold`: Saves all registers, increments a global byte counter by one, then compares it against a threshold byte loaded from a nearby global location; if the counter has not exceeded the threshold it restores registers and returns.
- `process_audio_channel_commands`: Processes four audio channel command structures by calling two sub-routines for each, then reads a channel index from a global variable, looks up a period value from a table indexed by that channel, scales it, adds an offset from another global word, clears a third global word, and calls the second sub-routine again for each of the four channels before branching to a continuation label.
- `process_display_layer_entry`: Processes a display layer entry pointed to by a6: if the pointer is null it allocates one via another routine, then extracts a combined type index from the high nibbles of bytes at offsets 0 and 1, looks up a 30-byte descriptor in a table indexed by that value, and populates fields in the structure including scroll position, dimensions, and a palette or tile-map reference.
- `dispatch_scroll_command_nibble`: Reads the low nibble at offset 2 of the structure in a6 as a command selector and branches to one of several handlers; when the masked word is zero it stores the scroll value from offset 16 into offset 6 of the structure in a5 and returns.
- `dispatch_scroll_command_nibble_2`: Reads a command selector from the low nibble of the byte at offset 3 of the structure in a6, branching based on a global mode variable divided by 3 to one of several handlers.
- `search_table_and_set_scroll_target`: Masks the word at offset 0 of the structure in a6 with 4095, then searches a lookup table indexed by the byte at offset 18 (stride 74 decimal) for the first entry greater than or equal to that value, stepping back one entry if bit 3 of the index byte is set and the match is not at position zero.
- `update_scroll_position_and_clamp`: Updates the scroll offset at offset 16 of the structure in a6 by adding or subtracting the byte at offset 23 depending on the sign flag at offset 22, clamps it against the value at offset 24 and clears that value when reached.
- `update_scroll_offset_from_table`: Reads a byte at offset 27 of the structure in a6, shifts it right by 2 and masks to get an index into a lookup table loaded via PC-relative addressing.
- `dispatch_command_from_structure`: Reads the low nibble at offset 2 of the structure in a6 as a command selector and branches to one of several handlers that manipulate fields within the same structure, write to CIAA_PRA for joystick fire-button control, or adjust scroll offsets.
- `store_low_nibble_to_field`: Reads the byte at offset 3 of the structure in a6, masks it with 15 to extract the low nibble, and stores that value as a byte into offset 18 of the same structure, then returns.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `transform_packed_nibble_triples`: Extracts three 4-bit nibbles from d1, subtracts corresponding nibbles from d0, multiplies each difference by a scale factor in d2, shifts right by four, masks the results into separate byte and word fields, adds back the original nibbles from d0, and combines all three via bitwise OR into d3 before returning.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bset_rts`: Short code fragment that merges 40 into the memory at a6 (advancing a6), then merges 4 into the stack, then sets bit d7 of the memory at an offset from a1, then returns.
- `expand_bitmask_to_structure`: Reads a bitmask from a buffer in a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 at offsets 8, 9, and 10.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency_bits`: Reads individual bits from a source bitmask buffer pointed to by a0, byte by byte across offsets 0 through at least 8, and for each set bit found, sets a corresponding adjacent bit in the destination structure pointed to by a1 at offsets 7 through 12.
- `expand_bitmask_to_adjacency_matrix`: Reads a multi-byte bitmask from a buffer in a0 and, for every set bit, updates a corresponding bit in a target structure pointed to by a1 at offsets 7, 8, and 9 based on a predefined mapping of bit positions.
- `propagate_bitfield_mappings`: Reads bits from a source bitfield at a byte pointer and, based on bit indices stored in registers, conditionally sets specific bits in a series of destination bytes located at increasing offsets from a base pointer.
- `expand_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 6, 7, and 8.
- `copy_bitfield_to_bytes`: The routine tests individual bits in four consecutive bytes pointed to by a pointer and sets corresponding bits in three bytes at offsets six, seven and eight from a base pointer.
- `propagate_bitmask_bytes`: The routine copies bits from three bytes pointed to by a pointer using a set of bit indices supplied in registers, and ORs the corresponding bits into three consecutive bytes pointed to by another pointer.
- `map_bits_to_bitmask`: Reads a bitstream from a buffer in a0 and, based on the value of each bit, sets specific bits in a three-byte bitmask located at offsets 5, 6, and 7 of a structure pointed to by a1.
- `propagate_bitmask_flags`: The routine reads a four-byte bitmask from a pointer and, using several input registers as bit selectors, sets corresponding bits in three bytes located at offsets five, six and seven from a base pointer.
- `copy_bitfield_to_bytes_2`: The routine copies bits selected by eight bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer offset.
- `map_bitmask_to_structure`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 4 through 7.
- `map_collision_bits`: The routine reads a source byte stream through a pointer and, based on a set of bit tests driven by several registers, sets individual bits in three consecutive bytes pointed to by another pointer.
- `propagate_bitmask_to_bytes`: The routine copies bits from four bytes pointed to by a pointer into three bytes at an offset from a pointer.
- `map_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a target structure pointed to by a1 at offsets 3 through 6.
- `expand_bitmask_to_structure_3`: Reads a bitmask from a source buffer pointed to by a0 and, based on the status of specific bits, sets corresponding bits in a destination structure pointed to by a1 at offsets 3, 4, and 5.
- `map_bits_to_bitmask_2`: Reads a sequence of bits from a source buffer pointed to by a0 and, based on the position of each set bit, sets corresponding bits in a destination buffer pointed to by a1 at various offsets.
- `copy_bits_to_output_bytes`: The routine copies bits from four input bytes pointed to by a pointer, using bit positions supplied in registers, into four output bytes pointed to by an integer pointer.
- `copy_bitfield_to_bytes_3`: The routine copies bits selected by a set of bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer pointer, setting destination bits according to the source bits.
- `map_bits_to_bitmask_3`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination buffer pointed to by a1.
- `copy_bitplane_mask`: The routine copies bits from a four-byte source pointed to by a pointer, using bit positions supplied in registers, into four consecutive bytes pointed to by an integer pointer by setting individual bits with OR operations.
- `propagate_bitmask_bytes_2`: The routine reads a source byte stream via a pointer and, using a set of bit positions supplied in registers, conditionally sets bits in three destination bytes pointed to by an offset.
- `map_bit_permutation`: Reads bits from a source buffer pointed to by a0 and, based on a bit-mapping pattern defined by registers d0 through d7, sets corresponding bits in a destination buffer pointed to by a1.
- `map_bitfield_to_bytes`: Maps bits from four input bytes pointed to by a0 into four output bytes pointed to by a1 using a fixed permutation defined by d0, d1, and d2 through d7.
