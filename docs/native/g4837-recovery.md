# Game 4837 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04837). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4506224 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (5 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 100 of 100 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 341 of 341 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1224 |
| data | 4090723 |
| padding | 1093 |
| unused | 413184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Space Ace (1990)(ReadySoft)(1)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: custom-format (non-DOS) disk, 1721 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(2)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: custom-format (non-DOS) disk, 1718 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(3)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(4)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-lgpwide): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- Space Ace (1990)(ReadySoft)(1)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 2-1085 (bytes 1024-556032) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.94)
- Space Ace (1990)(ReadySoft)(1)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1087-1469 (bytes 556544-752640) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- Space Ace (1990)(ReadySoft)(1)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1472-1725 (bytes 753664-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.80)
- Space Ace (1990)(ReadySoft)(2)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 2-115 (bytes 1024-59392) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.78)
- Space Ace (1990)(ReadySoft)(2)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 117-1015 (bytes 59904-520192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.86)
- Space Ace (1990)(ReadySoft)(2)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1019-1497 (bytes 521728-766976) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- Space Ace (1990)(ReadySoft)(2)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1500-1725 (bytes 768000-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.65)
- Space Ace (1990)(ReadySoft)(3)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: blocks 2-1725 (bytes 1024-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.72)
- Space Ace (1990)(ReadySoft)(4)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 2-553 (bytes 1024-283648) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- Space Ace (1990)(ReadySoft)(4)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 556-1542 (bytes 284672-790016) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.94)
- Space Ace (1990)(ReadySoft)(4)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1544-1559 (bytes 790528-798720) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.09)
- Space Ace (1990)(ReadySoft)(4)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1562-1725 (bytes 799744-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.64)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:SpaceAce

- `initialize_system_and_load_program`: Loads the dos.library using a name string from a local table, opens it, then calls offsets minus 60 and minus 54 on the library to obtain two additional handles stored in global variables.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `unpack_pixels_and_check_completion_2`: Reads bits from a packed bitstream using the bit reader, decoding either literal bytes (when a flag bit is clear) or back-reference copy commands (when set, reading 2 bits to select a length category then additional bits for offset and length), writing decoded pixels backward into a destination buffer.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_bits_and_set_unpack_offset`: Calls the bit reader twice: first requesting 2 bits, then if the result is greater than or equal to 3 it requests 8 more bits and then 12 bits (totaling 20), otherwise only 8 more bits.
- `unpack_pixels_and_check_completion`: Adds 9 plus a word value in d2 to d1, increments d2 by 2, then loops copying bytes from offset d2 relative to a2 down to address a2 for a count stored in d3.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_jump_forward`: Disables interrupts, restores all CPU registers from a saved block, stops the floppy DMA, configures CIAA and CIAB timer/control registers, enables all DMA channels, sets the COP to start at an address in the current segment, writes display control values for BPLCON0 and DIWSTR/DIWSTP, clears color condition registers, then jumps to another routine in the same segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_hardware_and_jump_encrypted`: Resets Amiga custom chip registers (INTENA, DMACON, ADKCON, DSKSYNC), toggles CIAB port A lines, clears CIA interrupt request flags, clears eight sprite control words, copies a block of 3968 bytes from chip ROM to low chip RAM at address 256, then computes an indirect jump target by XOR-ing the first long word at that address with a constant and jumps to it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_memory_regions_and_jump`: Clears three memory regions word-by-word using increment-and-compare loops: first from address an address up to chip RAM at an address, then from chip RAM address 4 up to an address, then from a local data table up to address an address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_regions_and_jump`: Clears three memory ranges word-by-word using pointer-compare loops: from the current address in a0 up to a fixed address, then from absolute address 4 up to a fixed address, then from a global variable up to a fixed address, and finally jumps unconditionally to the start of the runtime segment at a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
