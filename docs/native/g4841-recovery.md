# Game 4841 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04841). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (4 by rule, 6 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 17 of 17 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 371 of 371 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1890 |
| code | 1158 |
| data | 563211 |
| padding | 1037 |
| unused | 333824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf:bootblock | 1 | 19 | 1 |
| logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf boot-block load | 1 | 94 | 2 |

## Cases handled

- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: 1 logged loads cover 2560 bytes of the image
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][t +1 FLT]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf:SpaceAce

- `init_exec_dos_and_switch_chip`: Selects an initialization value based on a Kickstart version check, opens exec.library and dos.library, writes a 78-byte string to the console via dos.Write, then waits for CIAA_PRA bit 6 to clear.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `decode_compressed_data_block`: Calls the bit-buffer refill routine and the bit reader multiple times to decode a compressed block.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_bits_and_branch_on_code`: Reads 2 bits via the bit reader into d2; if the value is below 2 it branches to another routine, and if equal to 3 it falls through to read 8 more bits, copies that result to d3, loads 12 into d1, and branches onward.
- `copy_literal_run_and_store_color`: Reads 9 bits via the bit reader, adds the current output offset to get a length, then loops that many times copying bytes from the packed stream at the computed offset back to the output pointer.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][t +1 FLT].adf boot-block load

- `refill_bit_buffer_and_copy_literal`: Pops a longword from the packed stream pointed to by a0, stores its low byte through a5, sets the CCR extend flag via roxr, and returns.
- `read_bits_and_decode_literal_run`: Reads a specified number of bits from a bit source into d2 by shifting d0 right and calling a refill routine when it reaches zero, accumulating the result with rotate-left.
