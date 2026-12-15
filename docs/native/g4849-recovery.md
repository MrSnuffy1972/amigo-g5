# Game 4849 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04849). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 12 of 12 named (0 author symbols), 12 of 12 described (4 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 17 of 17 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 268 of 268 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 852 |
| data | 562561 |
| padding | 1323 |
| unused | 336384 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h Cianciola]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf:SpaceAce

- `init_dos_and_chip_registers`: Opens dos.library, checks for Kickstart 2.0 via offset 530, sets custom chip registers at offsets 150 and 154 to 32767, clears offsets 324 and 332, toggles bits in the disk control register, copies a small table byte-by-byte to address 4, then jumps through that address.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `run_main_decompression_loop`: Calls the depacker bit reader and refill routines repeatedly to decode compressed data, using two sub-routines for different token types.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `decode_depacker_token_header`: Reads 2 bits via the depacker bit reader and compares the result: if less than 2 it branches forward, if equal to 3 it branches backward.
- `unpack_bytes_write_color`: Adds 9 plus the current offset in d2 to form a bit count in d1, increments d2 by 2, then calls a subroutine with those values.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h Cianciola].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
