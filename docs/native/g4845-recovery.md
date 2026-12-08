# Game 4845 (Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04845). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4505600 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 30 of 30 named (0 author symbols), 30 of 30 described (7 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 38 of 38 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 729 of 729 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 102993 |
| code | 2340 |
| data | 4070083 |
| padding | 968 |
| unused | 329216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf:bootblock | 1 | 8 | 1 |
| logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf boot-block load | 1 | 721 | 29 |

## Cases handled

- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: custom-format (non-DOS) disk, 1714 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers].adf: custom-format (non-DOS) disk, 1754 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers].adf: custom-format (non-DOS) disk, 1754 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers].adf: custom-format (non-DOS) disk, 1754 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: custom-format (non-DOS) disk, 1102 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: the boot block reads 107008 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 44-100 (bytes 22528-51712) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.16)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 102-999 (bytes 52224-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.92)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1001-1337 (bytes 512512-685056) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1340-1351 (bytes 686080-692224) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.29)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1353-1759 (bytes 692736-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.94)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 2-893 (bytes 1024-457728) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.85)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 897-1318 (bytes 459264-675328) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.92)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1320-1759 (bytes 675840-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.94)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 2-1580 (bytes 1024-809472) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.74)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1582-1598 (bytes 809984-818688) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.93)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1601-1734 (bytes 819712-888320) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.50)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1736-1759 (bytes 888832-901120) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.05)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 2-487 (bytes 1024-249856) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 490-1357 (bytes 250880-695296) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1359-1373 (bytes 695808-703488) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.97)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1375-1759 (bytes 704000-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.63)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: 1 logged loads cover 107008 bytes of the image
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 221-221 (bytes 113152-113664) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 223-224 (bytes 114176-115200) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 226-355 (bytes 115712-182272) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.90)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 357-640 (bytes 182784-328192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.98)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 642-1130 (bytes 328704-579072) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.78)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf: blocks 1132-1187 (bytes 579584-608256) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.55)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf:bootblock

- `frag_nop_move_jsr_jmp`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers].adf boot-block load

- `initialize_chipset_and_load_disk`: Sets up the Amiga chipset by copying COPSEG tables, configuring display registers for NTSC or PAL based on the system type detected from the expansion port, probing chip RAM sizes at addresses a fixed address, a fixed address, and a fixed address to determine available memory, then resets the floppy drive via CIAA and CIAB registers and reads disk tracks in a loop of 43 iterations using two different read routines.
- `read_and_decode_disk_tracks`: Initiates a disk read by writing to DSKLEN and DSKPTH registers, polling offset 10 of the DMA structure until the operation completes, then checks for errors by combining words at offsets 2 and 6 with a mask in d5.
- `wait_for_vertical_blank_transition`: Loops up to 60 times, reading the vertical position word from the VHPOSR hardware register each iteration, waiting until it becomes non-negative and then non-positive to detect a full vertical retrace cycle.
- `find_min_nibble_sums`: Iterates over eight consecutive 16-bit words starting at global offset 262, extracting four 4-bit nibbles from each word and accumulating two running sums: one for the low-nibble values and one for (15 minus each low-nibble value).
- `convert_linear_to_grid_coordinates`: Loops d1 times, each iteration dividing d2 by d3 to extract a quotient and remainder, multiplying the quotient by 84 to index into a table via PC-relative addressing, then calling another routine with the computed offset.
- `blit_planes_with_bitwise_masks`: Loads four plane base pointers from the table at a0, offsets each by d0, then reads words-per-row into d2 and row-count into d3 from the table at a1.
- `apply_bitwise_masks_to_planes`: Loops over rows controlled by a count in d3, processing d2 words per row from four source pointers in a2 through a5.
- `frag_and_lsr_bcc_or_bra`: Short code fragment that masks the memory at a2 (advancing a2) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_and_lsr_bcc_or_bra_2`: Short code fragment that masks the memory at a3 (advancing a3) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a4 (advancing a4), then jumps to another point in the code.
- `frag_and_lsr_bcc_or_bra_3`: Short code fragment that masks the memory at a4 (advancing a4) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a5 (advancing a5), then jumps to another point in the code.
- `frag_and_dbra_move_adda_addq_rts`: Short code fragment that masks the memory at a5 (advancing a5) with d1, then loops back while counting down d5, then copies the top of the stack to d0, then adds d0 to a2, then adds d0 to a3, then adds d0 to a4, then adds d0 to a5, then loops back while counting down d6, then adds 2 to a7, then returns.
- `decode_chunked_rle_bitmaps`: Reads a control byte from before the source pointer in a6, optionally fills a table of bitplane pointers with a 32-bit color value, copies palette data when the sign bit is set, then decodes chunked RLE-compressed bitmap rows into destination buffers using a row-offset table.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.
- `decompress_chunked_rle_data_3`: Decompresses chunked RLE-compressed data by iterating over rows indexed through a pointer table at a0 offset d6, writing decoded bytes into a destination buffer derived from that row pointer plus an offset in d7.
- `decompress_chunked_rle_data_2`: Decompresses chunked RLE data from a source buffer pointed to by a6 into a destination buffer pointed to by a1, advancing the destination by a stride value.
- `decompress_chunked_rle_data`: Decompresses chunked RLE data from a source buffer pointed to by a6 into a destination buffer pointed to by a1, advancing the destination by a stride in d4 for each byte.
- `decode_rle_chunk_header`: Reads a header byte from the source stream pointed to by a6; if bit 5 is set it reads a four-byte big-endian fill value and writes it repeatedly into each of four planar destination buffers obtained from a pointer table at offset 628, filling 652 pixels per plane across all four planes.
- `decompress_four_plane_rle_3`: Decompresses RLE-compressed data from the source pointer in a6 into four separate planar destination buffers (pointed to by pointers at offsets 0, 4, 8, and 12 of the table in a0, each offset by d7.w), writing one byte per plane per pixel.
- `decompress_four_plane_rle_2`: Decompresses RLE-compressed data into four separate planar destination buffers pointed to by a1 through a4, advancing each by a stride in d6.
- `decompress_four_plane_rle`: Decompresses RLE-compressed data into four separate planar destination buffers pointed to by a1 through a4, advancing each by a stride in d6 per row.
- `decompress_chunked_data_block_4`: Reads VPOSR and XORs it into a global variable, then interprets control bytes from the compressed stream in a6: bit 5 selects a four-byte fill value that is written repeatedly across sixteen entries of a pointer table at offset 600, and a negative control byte copies thirty-two bytes to a buffer at offset 260.
- `frag_dbra_bra_2`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.
- `decompress_chunked_data_block_3`: Decompresses a chunk of data by reading control bytes from the source buffer in a6, writing literal or repeated byte runs into destination rows indexed through a pointer table in a0 with an offset in d6 and row stride in d7.
- `decompress_chunked_data_block_2`: Decompresses data from a source buffer pointed to by a6 into a destination buffer pointed to by a1, advancing the destination by a stride in d4.
- `decompress_chunked_data_block`: Decompresses data from a source buffer pointed to by a6 into a destination buffer pointed to by a1, advancing the destination by a stride in d4 for each output byte.
- `unpack_chunked_bitplane_data`: Reads a header byte from the byte before the source pointer; if bit 5 is set, reads a 32-bit big-endian fill value and writes it repeatedly (657 times per plane) into four chunk pointers from a table at offset 628 in global memory, advancing through all four chunks.
- `unpack_interleaved_four_plane_data_3`: Decodes RLE-compressed data from the source buffer pointed to by a6 into four interleaved destination planes (a1 through a4), each separated by a stride in d6, iterating over rows controlled by d5 and columns by d7.
- `unpack_interleaved_four_plane_data_2`: Decodes RLE-compressed data from a source buffer pointed to by a6 into four interleaved destination planes (a1 through a4), each separated by a plane stride in d6.
- `unpack_interleaved_four_plane_data`: Decodes RLE-compressed data from a source buffer pointed to by a6 into four interleaved destination planes (a1 through a4), each separated by a stride in d6.
