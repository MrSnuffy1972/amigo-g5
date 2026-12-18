# Game 4847 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04847). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4506224 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (5 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 100 of 100 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 341 of 341 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1018 |
| code | 1224 |
| data | 4091298 |
| padding | 1548 |
| unused | 411136 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: custom-format (non-DOS) disk, 1721 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: custom-format (non-DOS) disk, 1718 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-lgpwide): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h FPL]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 2-1085 (bytes 1024-556032) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.94)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1087-1469 (bytes 556544-752640) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1472-1725 (bytes 753664-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.80)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 2-115 (bytes 1024-59392) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.78)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 117-1015 (bytes 59904-520192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.86)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1019-1497 (bytes 521728-766976) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1500-1725 (bytes 768000-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.65)
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: blocks 2-1725 (bytes 1024-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.72)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 2-553 (bytes 1024-283648) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 556-1542 (bytes 284672-790016) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.94)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1544-1559 (bytes 790528-798720) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.09)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1562-1725 (bytes 799744-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.64)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_system` (SpaceAce): Sets up system registers and memory locations for the Amiga hardware, including clearing specific memory areas and configuring DMA and interrupt settings. Kind: disk hardware check. Pass path: CIAB_PRB read value indicates valid disk hardware.

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf:SpaceAce

- `initialize_system`: Sets up system registers and memory locations for the Amiga hardware, including clearing specific memory areas and configuring DMA and interrupt settings.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `read_and_refill_bits`: Reads bits from a packed data stream and refills the bit buffer when necessary, handling data decompression operations through multiple bit reading calls.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `decode_bit_values`: Reads bit values from a buffer using a specific bit count, compares the result against thresholds, and branches based on those comparisons to determine further processing.
- `process_bit_data`: Processes bit-level data by reading bits from a buffer, performing arithmetic operations on counters, and writing processed bytes to memory locations.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h FPL].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_custom_chips_and_cia`: Disables interrupts, restores all CPU registers from a saved block, stops the system timer, masks CIA interrupt requests, sets up CIAA and CIAB control registers, enables DMA, loads the coprocessor with a new instruction list address and jumps it, then configures DIWSTRT, DIWSTOP, BPLCON0, and clears BPL1MOD and BPL2MOD before tail-jumping to another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_hardware_and_jump`: Disables DMA and interrupts, resets CIA and disk registers, clears eight sprite control words, copies a block of data to chip RAM at address 256, then computes an obfuscated target address via NOT and XOR with a constant and jumps to it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_memory_regions_before_boot`: Clears three consecutive memory ranges word-by-word using post-increment pointers: from chip RAM address to the start of the runtime segment, from low memory address 4 up to an AmigaOS structure boundary, and from a global data area up to chip RAM address an address, then jumps unconditionally to the beginning of the runtime segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_memory_regions_before_boot_2`: Clears three consecutive memory ranges word-by-word using post-increment pointers: from a chip RAM address up to the start of the runtime segment at an address, from low memory address 4 up to an AmigaOS structure boundary at an address, and from a local data area up to chip RAM address an address, then jumps unconditionally to the beginning of the runtime segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
