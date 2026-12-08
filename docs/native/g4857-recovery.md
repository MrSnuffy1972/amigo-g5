# Game 4857 (Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04857). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4618240 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 30 of 30 named (0 author symbols), 30 of 30 described (6 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 38 of 38 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 729 of 729 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 102993 |
| code | 2340 |
| data | 4182723 |
| padding | 968 |
| unused | 329216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf:bootblock | 1 | 8 | 1 |
| logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf boot-block load | 1 | 721 | 29 |

## Cases handled

- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: custom-format (non-DOS) disk, 1798 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: custom-format (non-DOS) disk, 1798 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: custom-format (non-DOS) disk, 1798 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: custom-format (non-DOS) disk, 1146 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: the boot block reads 107008 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 44-100 (bytes 22528-51712) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.16)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 102-999 (bytes 52224-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.92)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1001-1337 (bytes 512512-685056) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1340-1351 (bytes 686080-692224) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.29)
- Space Ace (1990)(ReadySoft)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1353-1803 (bytes 692736-923648) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.04)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 2-893 (bytes 1024-457728) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.85)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 897-1318 (bytes 459264-675328) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.92)
- Space Ace (1990)(ReadySoft)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1320-1803 (bytes 675840-923648) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.03)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 2-1580 (bytes 1024-809472) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.74)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1582-1598 (bytes 809984-818688) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.93)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1601-1734 (bytes 819712-888320) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.50)
- Space Ace (1990)(ReadySoft)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1736-1803 (bytes 888832-923648) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.69)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 2-487 (bytes 1024-249856) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 490-1357 (bytes 250880-695296) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1359-1373 (bytes 695808-703488) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.97)
- Space Ace (1990)(ReadySoft)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1375-1803 (bytes 704000-923648) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.79)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: 1 logged loads cover 107008 bytes of the image
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 221-221 (bytes 113152-113664) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 223-224 (bytes 114176-115200) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 226-355 (bytes 115712-182272) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.90)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 357-640 (bytes 182784-328192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.98)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 642-1130 (bytes 328704-579072) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.78)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1132-1187 (bytes 579584-608256) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.55)
- Space Ace (1990)(ReadySoft)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf: blocks 1760-1803 (bytes 901120-923648) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.11)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf:bootblock

- `frag_nop_move_jsr_jmp`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot)[cr Bencor Brothers][t +1 Bencor Brothers][o].adf boot-block load

- `init_chipset_and_load_disk`: Sets up the user stack pointer, copies COP and color palettes into chip memory, configures display registers (DIWSTRT/DIWSTOP, DDFSTRT/DDFSTOP, BPLCON0) with a NTSC/PAL check via the Exec VBlankFrequency field, probes for fast RAM at three addresses, then waits for both disk drive motors to spin up by toggling CIAB_PRB bits and calling a track-loading subroutine 43 times.
- `load_and_decode_disk_track`: Initiates a disk read by writing to DSKLEN and setting DSKPTH to the DMA buffer in a1, then polls offset 10 of that buffer for completion.
- `wait_for_vblank_pair`: Loops up to 60 times, each iteration waiting for the vertical beam position in the VHPOSR register to become non-negative and then negative again, producing a double-vblank synchronization.
- `find_min_nibble_sums`: Iterates over eight consecutive 16-bit words starting at global offset 262, extracting four 4-bit nibbles from each word and accumulating two running sums: one for the low-nibble values and one for (15 minus each low-nibble value).
- `convert_linear_to_grid_coordinates`: Loops d1 times, each iteration dividing d2 by d3 to extract a quotient and remainder, multiplying the quotient by 84 to index into a table via PC-relative addressing, then calling another routine with the computed offset.
- `setup_and_call_bitmap_blend`: Loads four destination bitmap pointers from the table at a0, adjusts each by adding d0 as a byte offset, then reads two 16-bit parameters (width and height) from a1 into d2 and d3.
- `blend_four_bitmaps_by_mask`: Processes a two-dimensional block of 16-bit pixels using four destination bitmaps pointed to by registers a2 through a5.
- `frag_and_lsr_bcc_or_bra`: Short code fragment that masks the memory at a2 (advancing a2) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_and_lsr_bcc_or_bra_2`: Short code fragment that masks the memory at a3 (advancing a3) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a4 (advancing a4), then jumps to another point in the code.
- `frag_and_lsr_bcc_or_bra_3`: Short code fragment that masks the memory at a4 (advancing a4) with d1, then shifts d7 right by 1, then branches if the carry flag is clear, then merges d0 into the memory at a5 (advancing a5), then jumps to another point in the code.
- `frag_and_dbra_move_adda_addq_rts`: Short code fragment that masks the memory at a5 (advancing a5) with d1, then loops back while counting down d5, then copies the top of the stack to d0, then adds d0 to a2, then adds d0 to a3, then adds d0 to a4, then adds d0 to a5, then loops back while counting down d6, then adds 2 to a7, then returns.
- `decompress_chunked_byte_stream_2_4`: Reads a control byte from the byte before the source pointer in a6, optionally fills four 16-entry planar tables via a global pointer table with a 32-bit value read from the stream, and copies 31 bytes to a global buffer at offset 260 when bit 7 of the control byte is set.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.
- `decompress_chunked_byte_stream_4`: Decompresses a chunked byte stream by iterating over an outer loop count, reading tokens from a source pointer in a6 where a zero byte signals a run-length encoded block (count and value bytes) and a negative byte signals a literal copy of that many bytes with stride d4, while a non-negative byte indexes into a jump table at a5 to advance the destination.
- `decompress_chunked_byte_stream_3`: Decompresses a chunked byte stream: for each of an outer loop count (d7) it scans tokens from the source pointer in a6, where a zero byte signals the end of a run and a negative byte encodes a literal copy count while other values select a destination offset from a jump table indexed by a 16-bit counter in d6 against a limit stored at (a7).
- `decompress_chunked_byte_stream`: Decompresses a chunked byte stream: for each of an outer loop count (d7) it scans tokens from the source pointer in a6, where a zero byte skips two bytes, a negative byte copies one byte to the destination at a1 (stepped by d4), and a positive byte sets a row counter (d5) after which repeated runs copy bytes from a table indexed via a5 into the destination.
- `parse_chunk_header_and_dispatch`: Reads a flag byte from one before the stream pointer; if bit 5 is set, reads a four-byte big-endian color value and fills four planar buffers (each of 656 rows) with that value repeated as longwords.
- `decompress_four_plane_rle_block`: Decompresses RLE-compressed data into four separate planar destination buffers pointed to by a1 through a4, advancing each by a stride in d6.
- `decompress_four_plane_rle_2`: Decompresses RLE-compressed data into four separate planar destination buffers pointed to by a1 through a4, advancing each by a stride in d6.
- `decompress_four_plane_rle`: Decompresses RLE-compressed data into four separate planar destination buffers pointed to by a1 through a4, advancing each by a stride in d6 per row.
- `decode_chunked_compressed_stream`: Reads VPOSR and XORs it into a global variable, then reads a control byte from one position before the source buffer in a6: if bit 5 is set it reads a four-byte big-endian value and fills 16 entries of a pointer table (from a global at offset 628) with that value repeated across 656 words each, and if the control byte is negative it copies 32 bytes from the source buffer into a workspace at offset 260.
- `frag_dbra_bra_2`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.
- `decompress_chunked_byte_stream_2_3`: Decompresses d7 chunks of data into a destination table indexed by d6, using a command-byte stream read from the source buffer in a6.
- `decompress_chunked_byte_stream_2_2`: Decodes a chunked compressed byte stream: for each of a number of chunks (counted by d7), it reads command bytes from the source buffer in a6 and dispatches on them — literal runs copy bytes to the destination at a1 with stride d4, back-references resolve through a jump table indexed by a5 into a6, and zero-terminated commands advance past a two-byte fill count.
- `decompress_chunked_byte_stream_2`: Decodes a chunked compressed byte stream: for each of a number of chunks (counted by d7), it reads command bytes from the source buffer in a6 and copies runs of bytes to the destination via a1 with stride d4, advancing the source pointer one byte per copy.
- `decompress_chunk_header_and_rows`: Reads a control byte from one before the source pointer in a6; if bit 5 is set, reads a four-byte big-endian longword and fills each of 16 planar destination buffers (pointers loaded from a table at global offset 384) with that value repeated 656 times.
- `decompress_four_plane_chunk`: Decompresses one chunk of four-planar bitmap data by iterating over rows (counter d7) and per-row pixel groups (counter d5 decremented by 2).
- `decompress_chunk_with_wrap`: Decompresses one chunk of data by reading control bytes from the source buffer in a6: negative control bytes trigger a literal copy of four planar bytes to destinations a1 through a4, zero terminates the inner loop, and other values set up a run-length repeat from offsets stored in a table at a0.
- `decompress_four_plane_literal_tail`: Copies four bytes from the source buffer in a6 into four separate planar destination buffers pointed to by a1 through a4, advancing each destination by the stride in d6 per byte.
