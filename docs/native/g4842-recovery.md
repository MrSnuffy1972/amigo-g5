# Game 4842 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04842). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901744 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (5 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 100 of 100 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 341 of 341 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1224 |
| data | 563043 |
| padding | 1093 |
| unused | 336384 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][m doscopy]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf:SpaceAce

- `init_custom_hardware_boot`: Opens a library using a version-dependent identifier written to a global variable, writes a 78-byte message via dos.Write, then waits for bit 6 of CIAA_PRA to clear.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `decompress_tiles_update_display_2`: Decodes compressed tile data by reading bit-packed values via a depacker helper, writing each decoded byte into a destination buffer pointed to by an index that decrements from a high address.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_tile_bit_widths`: Reads two values via the bit-reader routine: first a 2-bit value into d2, then an 8-bit value also into d2 which is saved to d3.
- `decompress_tiles_update_display`: Decodes compressed tile data by reading bit-packed values via a depacker helper, writing each decoded byte into a destination buffer pointed to by a2 using a DBRA loop over a word counter in d3.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][m doscopy].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_jump_onward`: Disables interrupts, restores all CPU registers from a saved block in chip RAM, stops the disk motor, masks CIA interrupt requests, configures CIA timer modes, enables DMA, sets the coprocessor start address to a table in chip RAM and triggers a coprocessor jump.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_peripherals_and_copy_vectors`: Disables interrupts, enables DMA, toggles CIA port B direction bits through a sequence of ORA/ANDA operations, masks both CIA interrupt requests, resets the audio divider control, sets disk sync to a specific pattern, clears eight sprite control words in a loop, then copies 3967 longwords from a chip RAM source table to low chip RAM at address 256.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_memory_regions_then_init`: Clears three memory ranges word-by-word using post-increment pointers: from an address in fast RAM up to chip RAM base, from low chip RAM at address 4 up to a high address, and from a global variable area up to the top of the a fixed address address space.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_memory_ranges_and_jump`: Clears three memory ranges word-by-word using post-increment pointers: from the current address in a0 up to a fixed chip RAM boundary, then from low chip RAM upward to a high address, then from a local data area upward to another fixed boundary.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
