# Game 4728 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04728). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (983776 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 47 of 47 named (0 author symbols), 47 of 47 described (2 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 23194 of 23194 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 24369 of 24369 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 40806 |
| code | 81376 |
| data | 811368 |
| padding | 50 |
| unused | 50176 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf:bootblock | 1 | 25 | 1 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf boot-block load | 1 | 93 | 4 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1089 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23068 | 25 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: custom-format (non-DOS) disk, 1660 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: the boot block reads 7168 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: the boot block reads 31744 bytes from disk offset 851968 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 562 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22632 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: 3 logged loads cover 39936 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: blocks 20-350 (bytes 10240-179712) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.93)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: blocks 353-746 (bytes 180736-382464) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +4 Elevation]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf: blocks 750-1599 (bytes 384000-819200) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.05)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf:bootblock

- `setup_dma_channels`: Configures DMA control registers and bit plane modulo values for video display, then initializes system hardware through a series of memory writes and hardware register updates.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +4 Elevation].adf boot-block load

- `process_data_block`: Processes data from a buffer using bit shifting operations, performs conditional copying and arithmetic operations, and updates memory pointers based on loop conditions.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_accumulate`: Shifts a long value right by one bit in a loop, accumulates the least significant bits in another register, and handles carry propagation through memory operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_game_loop`: Processes game loop states based on a global counter, updates screen coordinates and rendering data, and handles character animation frame transitions.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_game_state`: Increments a global byte variable at offset 416f7, compares a byte from a table with another global byte, and conditionally clears the first variable.
- `update_audio_registers`: Updates audio period registers based on global state and input data, with conditional logic affecting different audio channels.
- `update_character_state`: Processes input data to update character animation and position state, then stores the resulting values into a structure pointed to by a6.
- `process_input_byte_2`: Processes a byte from input data, extracts nibble values, performs conditional operations based on their values, and updates a global variable.
- `update_input_value`: Reads a word from a structure and stores it at offset 6 of another structure, then returns.
- `update_animation_frame`: Updates an animation frame value based on input parameters and boundary checks, then sets a status flag depending on the comparison result.
- `update_position_and_check`: Updates a position value based on input parameters, checks boundary conditions, and calculates a result from a lookup table based on the current state.
- `calculate_adjustment`: Calculates a weighted adjustment based on multiple input values and stores the result in a global structure, updating related counters and flags.
- `process_input_byte`: Processes a byte from input data, extracts nibble values, performs conditional operations based on their values, and updates global variables or memory locations accordingly.
- `store_input_value`: Extracts and stores a nibble value from an input byte into a global variable, then returns immediately without further processing.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `compute_color_components`: Processes three 16-bit values through bitwise operations and arithmetic to compute color component values, then combines them into a final 16-bit result using logical OR operations before returning.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bset_rts`: Short code fragment that merges 40 into the memory at a6 (advancing a6), then merges 4 into the stack, then sets bit d7 of the memory at an offset from a1, then returns.
- `expand_bitmask_to_structure`: Reads a bitmask from a buffer in a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 at offsets 8, 9, and 10.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency`: Reads bits from a source buffer and sets corresponding bits in a destination structure based on predefined bit relationships, expanding adjacency information from one bit layout to another.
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
