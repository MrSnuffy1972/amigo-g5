# Game 995 (war zone (1991)(core design)[cr flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00995). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 147 of 147 named (0 author symbols), 147 of 147 described (92 by rule, 50 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2 of 2 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13824 bytes, 141 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2442 of 2442 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 44525 |
| code | 9164 |
| data | 613011 |
| padding | 4 |
| unused | 234496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| War Zone (1991)(Core Design)[cr FLT].adf:bootblock | 1 | 35 | 2 |
| logged disk load from War Zone (1991)(Core Design)[cr FLT].adf boot-block load | 1 | 87 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 95744-100864 (code never loaded by a reference run) | 1 | 1168 | 19 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 105984-108032 (code never loaded by a reference run) | 1 | 260 | 16 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 108544-115200 (code never loaded by a reference run) | 1 | 888 | 106 |

## Cases handled

- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: custom-format (non-DOS) disk, 1284 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: the boot block reads 45056 bytes from disk offset 675840 to an address (found statically); recovered as a unit
- prefix run f100 ignored: it logged 121380 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 121380 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: bytes 95744-100864 look like code no run loaded: recovered position-independently (load address unknown)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: bytes 105984-108032 look like code no run loaded: recovered position-independently (load address unknown)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: bytes 108544-115200 look like code no run loaded: recovered position-independently (load address unknown)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: 4 logged loads cover 58880 bytes of the image
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: blocks 122-122 (bytes 62464-62976) outside the filesystem hold data, not code (opcode density 0.008, entropy 0.57)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: blocks 126-163 (bytes 64512-83968) outside the filesystem hold data, not code (opcode density 0.039, entropy 4.98)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: blocks 168-168 (bytes 86016-86528) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.07)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: blocks 172-182 (bytes 88064-93696) outside the filesystem hold data, not code (opcode density 0.037, entropy 6.65)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: blocks 226-226 (bytes 115712-116224) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- 2 packed track region(s), 580096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### War Zone (1991)(Core Design)[cr FLT].adf:bootblock

- `load_and_jump_to_entry`: Boot-block entry that issues exec disk-read requests, calls system library routines and jumps to the pointer obtained from the first load, returning minus one if that pointer is null.
- `issue_disk_read_and_return`: Fills an exec I/O request with a destination address, length and offset, sends it with DoIO, calls one unnamed routine, and returns a fixed value.

### logged disk load from War Zone (1991)(Core Design)[cr FLT].adf boot-block load

- `unpack_bitstream_into_buffer_2`: Unpacks a packed stream using the bit-reader unnamed routines, writing literal bytes or copying earlier output backward until the destination reaches the start of the buffer.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jmp_move_bra`: Short code fragment that branches if the last result was not zero, then jumps to another point in the code, then copies 3584 to a fixed memory address, then jumps to another point in the code.

### War Zone (1991)(Core Design)[cr FLT].adf bytes 95744-100864 (code never loaded by a reference run)

- `initialize_display_pointer_tables_2`: Sets two global words to 65535 and 1, decrements two other globals by 2, then reads a PC-relative word and stores derived values into several globals with conditional adjustments.
- `initialize_display_pointer_tables`: Stores hardcoded chip-memory addresses and sizes into two global descriptor blocks, each containing a count of five entries, a base address loaded from a table via a4, and five consecutive pointer values spaced by fixed offsets.
- `wait_flag_and_set_four_display_positions`: Waits for bit 6 of the status byte at offset 2 in the structure pointed to by a6 to clear, then stores fixed values into several fields of that structure.
- `wait_flag_then_batch_fill_display_entries`: Waits for bit 6 of the status byte at offset 2 in the structure pointed to by a6 to clear, presets several fields including offsets 68, 70, 102, 100, 66, and 64 with fixed values, then loads parameters into registers d3 through d7 and a4.
- `batch_set_display_pointers`: Repeatedly reads a word from the table in a4, shifts it left by 7, adds it to d4, and stores the result at offsets 80, 84 and 88 of the structure in a6.
- `configure_blitter_copies`: Waits for the blitter busy flag (bit 6 of the custom register at offset 2) to clear before each transfer, then programs a series of blit operations through the structure in a6.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d0, then copies 271 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `copy_sprite_frames_between_buffers`: Loops over a linked list of 50-word entries pointed to by a0, skipping entries whose type field at offset 0 is negative, zero, or seven.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clamp_coordinate_with_margin`: Tests d0 for negative and exits if so, then branches on d2 against 2 to select one of two clamping paths.
- `frag_cmpi_bge_ble_move_andi_rts`: Short code fragment that compares d0 with 352, then branches if the comparison was greater or equal, then compares d7 with 352, then branches if the comparison was less or equal, then copies 336 to d0, then masks the status register with 65534, then returns.
- `frag_ori_rts`: Short code fragment that merges 1 into the status register, then returns.
- `clamp_coordinate_with_margin_2`: Adds 32 to d0 into d7 and compares against 32; if greater, falls through to further checks on d0 against 352 and 16.
- `frag_cmpi_ble_bge_subq_andi_rts`: Short code fragment that compares d0 with 320, then branches if the comparison was less or equal, then compares d0 with 352, then branches if the comparison was greater or equal, then subtracts 1 from d2, then compares d0 with 336, then branches if the comparison was less or equal, then subtracts 1 from d2, then masks the status register with 65534, then returns.
- `frag_ori_rts_2`: Short code fragment that merges 1 into the status register, then returns.
- `initialize_display_from_table`: After an initial boundary check on d1 against d3 with a margin of 20 and a threshold of 222, clears a global counter, sets fields at offsets 64 through 102 in the structure pointed to by a6, loads constants into d2, d3 and d4, then loops over a 19-by-15 grid reading word entries from a table via a4.
- `frag_cmpi_ble_subi_sub_andi_rts`: Short code fragment that compares d7 with 222, then branches if the comparison was less or equal, then subtracts 222 from d7, then subtracts d7 from d3, then branches if the comparison was less or equal, then masks the status register with 65534, then returns.
- `frag_ori_rts_3`: Short code fragment that merges 1 into the status register, then returns.
- `init_hardware_table`: Clears a global counter, sets up hardware register values at offsets 68, 70, 102, 100, and 66 of the structure in a6, then walks a 15-by-19 table of word values.

### War Zone (1991)(Core Design)[cr FLT].adf bytes 105984-108032 (code never loaded by a reference run)

- `frag_move_lea_addi_dbra_rts`: Short code fragment that copies an address to d0, then copies an address to d1, then loads the address of a location in the code into a0, then copies 255 to d7, then copies d0 to the memory at a0 (advancing a0), then copies d1 to the memory at a0 (advancing a0), then adds 32 to d0, then adds 8 to d1, then loops back while counting down d7, then returns.
- `or_four_byte_blocks`: Loops 639 times, reading four consecutive bytes from a source buffer at chip address a fixed address, combining them with bitwise OR into one byte, and storing the result sequentially into a destination buffer at chip address a fixed address.
- `deinterleave_planar_sprite_data`: The first path copies bytes from a0 into four planes at offsets 0, 672, 1344 and 2016 of a2, and a byte from a1 into offset 2688, repeating eight times with stride d7.
- `deinterleave_planar_sprite_chunks`: Reads two bytes from (a3) to compute an offset using shifts and adds, then adds it to a PC-relative base in a2; reads a third byte into d3 and branches if negative or equal to 32, otherwise substitutes 24 for d3 and falls through to a dispatch point.
- `dispatch_planar_sprite_deinterleave`: Compares d3 against 65 and branches forward if below; otherwise subtracts 40 from d3, multiplies by 8 to index a table in a4, loads two pointers into a0 and a1, saves a2 in a5, calls a subroutine via bsr, restores a2 from a5, increments it by 1, and branches back unconditionally.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `split_four_bytes_nibbles`: Reads four consecutive bytes from the source buffer in a1 and splits each into its high nibble (shifted right by 4, masked with 15) and low nibble (masked with 15), writing eight nibble-sized values sequentially to the destination buffer in a2.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a1, then copies a location in the code to d0, then copies d0 to the memory at a1, then does the same 3 steps again, then returns.
- `copy_table_blocks_when_zero`: When a global variable at offset a fixed address is zero, copies eight consecutive bytes from an offset in a source table (indexed by a word value shifted left by three) into the start of that same table.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a0 to the memory at a1, then restores saved registers from the stack, then returns.
- `copy_pair_of_globals`: Copies two consecutive longwords from a global memory location into another global memory location by loading each longword through address registers and storing them sequentially, then returns.
- `deinterleave_four_plane_chunks`: Reads two bytes from (a3) to compute an offset using shifts and adds, then adds it to the absolute address an address in a2; reads a third byte into d3 and branches if negative or equal to 32, otherwise substitutes 24 for d3 and falls through to a dispatch point.
- `dispatch_four_plane_byte_deinterleave`: Compares d3 against 65 and branches forward if below; otherwise subtracts 40 from d3, multiplies by 8 to index a table in a4, loads two pointers into a0 and a1, saves a2 in a5, calls a subroutine via bsr, restores a2 from a5, increments it by 1, and branches back unconditionally.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `deinterleave_four_plane_bytes`: Copies bytes from the buffer in a0 into four separate planar bitmaps addressed by a2 at offsets 0, 8192, 16384 and 24576, advancing a2 by d7 after each group of four.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 2047 to d7, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.

### War Zone (1991)(Core Design)[cr FLT].adf bytes 108544-115200 (code never loaded by a reference run)

- `frag_tst_beq_move_cmpi_bgt_addq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies d0 to the stack, then copies the memory at an offset from a5 to d0, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then adds 1 to d0, then copies d0 to the memory at an offset from a5, then copies the top of the stack to d0, then returns.
- `frag_move_bmi_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then branches if the last result was negative, then copies d0 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_cmpi_bgt_rts`: Short code fragment that copies 0 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then returns.
- `frag_move_rts`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts`: Short code fragment that copies 8 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 48 to the memory at an offset from a5 (2 times in a row), then returns.
- `frag_move_tst_beq_cmpi_bgt_rts_2`: Short code fragment that copies 4 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 5 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies 4 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_2`: Short code fragment that copies 12 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 52 to the memory at an offset from a5 (2 times in a row), then returns.
- `frag_move_tst_beq_cmpi_bgt_rts_3`: Short code fragment that copies 2 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 3 to the memory at an offset from a5, then returns.
- `frag_move_rts_3`: Short code fragment that copies 2 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_3`: Short code fragment that copies 10 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 50 to the memory at an offset from a5 (2 times in a row), then returns.
- `store_zero_compare_field`: Stores zero as a word at offset 74 of the structure in a5, then tests the word at offset 70; if it is zero it branches away, otherwise it compares that field against 4 and branches away if greater, finally storing 1 as a word at offset 6 before returning.
- `frag_move_rts_4`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_4`: Short code fragment that copies 9 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 49 to the memory at an offset from a5 (2 times in a row), then returns.
- `store_two_compare_field`: Stores the value 2 as a word at offset 74 of the structure in a5, then tests the word at offset 70; if zero it branches away, otherwise compares against 4 and branches away if greater, finally storing 3 as a word at offset 6 before returning.
- `frag_move_rts_5`: Short code fragment that copies 2 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_5`: Short code fragment that copies 11 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 51 to the memory at an offset from a5 (2 times in a row), then returns.
- `frag_move_tst_beq_cmpi_bgt_rts_4`: Short code fragment that copies 6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 7 to the memory at an offset from a5, then returns.
- `frag_move_rts_6`: Short code fragment that copies 6 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_6`: Short code fragment that copies 14 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 54 to the memory at an offset from a5 (2 times in a row), then returns.
- `store_zero_compare_field_alt`: Stores zero as a word at offset 74 of the structure in a5, then tests the word at offset 70; if zero it branches away, otherwise compares against 4 and branches away if greater, finally storing 1 as a word at offset 6 before returning.
- `frag_move_rts_7`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_7`: Short code fragment that copies 15 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 55 to the memory at an offset from a5 (2 times in a row), then returns.
- `store_six_compare_field`: Stores the value 6 as a word at offset 74 of the structure in a5, then tests the word at offset 70; if zero it branches away, otherwise compares against 4 and branches away if greater, finally storing 7 as a word at offset 6 before returning.
- `frag_move_rts_8`: Short code fragment that copies 6 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_rts_8`: Short code fragment that copies 13 to the memory at an offset from a5 (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then copies 53 to the memory at an offset from a5 (2 times in a row), then returns.
- `call_function_from_table`: Clears the long at offset 12 of the structure in a5, reads a short from offset 16 and multiplies it by 4; if the result is nonzero and the word at offset 70 is zero, stores that doubled value at offset 28, then loads a function pointer from a table indexed by the doubled value and calls it via jsr.
- `frag_tst_beq_bne_move_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 48 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then copies 8 to the memory at an offset from a5, then returns.
- `frag_move_rts_9`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 8 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 52 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 5 to the memory at an offset from a5, then copies 12 to the memory at an offset from a5, then returns.
- `frag_move_rts_10`: Short code fragment that copies 4 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_2`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 12 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 50 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 3 to the memory at an offset from a5, then copies 10 to the memory at an offset from a5, then returns.
- `frag_move_rts_11`: Short code fragment that copies 2 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_3`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 10 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 54 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 7 to the memory at an offset from a5, then copies 14 to the memory at an offset from a5, then returns.
- `frag_move_rts_12`: Short code fragment that copies 6 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_4`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 14 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_5`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 49 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_5`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then copies 9 to the memory at an offset from a5, then returns.
- `frag_move_rts_13`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_5`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 9 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_6`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 51 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_6`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then copies 11 to the memory at an offset from a5, then returns.
- `frag_move_rts_14`: Short code fragment that copies 3 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_6`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 11 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_7`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 55 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_7`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then copies 15 to the memory at an offset from a5, then returns.
- `frag_move_rts_15`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_7`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 15 to the memory at an offset from a5, then returns.
- `frag_tst_beq_bne_move_rts_8`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies 53 to the memory at an offset from a5, then returns.
- `frag_tst_beq_cmpi_bgt_move_rts_8`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 4, then branches if the comparison was greater, then copies 7 to the memory at an offset from a5, then copies 13 to the memory at an offset from a5, then returns.
- `frag_move_rts_16`: Short code fragment that copies 6 to the memory at an offset from a5, then returns.
- `frag_lea_bsr_move_rts_8`: Short code fragment that loads the address of a location in the code into a1, then calls compute_screen_edge_coordinates, then copies d1 to the memory at an offset from a5, then copies 13 to the memory at an offset from a5, then returns.
- `init_second_structure`: Initializes a second global structure by storing coordinates and pointers into two structures at different offsets, clearing several fields to zero, setting dimension values, and then invoking a helper routine.
- `maybe_init_structure`: Checks a global flag and, when it is clear, initializes a structure in memory by setting an active flag to one, clearing a field at offset 400, writing several dimension and color values at offsets 2 through 10, storing three long-word pointers at offsets 58, 62, and 66, and setting a mask value of minus one at offset 76, then calls a helper routine before returning.
- `maybe_init_second_structure`: Checks a global flag and, when it is clear, initializes two structures by writing width and height values, type flags, dimension pairs, three long-word pointers to data tables, and additional word constants at various offsets.
- `compute_screen_edge_coordinates`: The first path advances a1 by the swapped word at offset 12 of the structure in a5, reads a byte from that address, and if nonnegative adds 32768 to the counter at offset 12; otherwise it resets that counter to zero.
- `frag_move_movea_bra`: Short code fragment that copies 0 to the memory at an offset from a5, then copies a2 to a1, then jumps to another point in the code.
- `frag_and_movem_move_rts`: Short code fragment that masks d3 with the memory just below a2 (moving a2 down), then restores saved registers from the stack, then copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then returns.
- `frag_ori_cmpi_blt_move_rts`: Short code fragment that merges 10 into the memory just below a0 (moving a0 down), then compares d1 with 212, then branches if the comparison was less, then copies 212 to d1, then copies d1 to the memory at an offset from a5, then returns.
- `frag_tst_bmi_movea_move_add_subi_rts`: Short code fragment that tests d4, then branches if the last result was negative, then copies a location in the code to a1, then copies the memory at an offset from a1 to d7, then adds the memory at an offset from a1 to d7, then subtracts 5 from d7, then subtracts 22 from d7, then copies d7 to d1, then subtracts 1 from d1, then returns.
- `frag_movea_move_add_subi_addi_rts`: Short code fragment that copies a location in the code to a1, then copies the memory at an offset from a1 to d7, then adds the memory at an offset from a1 to d7 (2 times in a row), then subtracts 5 from d7, then adds 1 to d7, then copies d7 to d1, then returns.
- `frag_tst_bmi_movea_move_add_subi_rts_2`: Short code fragment that tests d5, then branches if the last result was negative, then copies a location in the code to a1, then copies the memory at an offset from a1 to d7, then adds the memory at an offset from a1 to d7, then subtracts 18 from d7, then subtracts 14 from d7, then subtracts 1 from d7, then copies d7 to d1, then returns.
- `frag_movea_move_add_subi_addi_rts_2`: Short code fragment that copies a location in the code to a1, then copies the memory at an offset from a1 to d7, then adds the memory at an offset from a1 to d7 (2 times in a row), then subtracts 18 from d7, then adds 1 to d7, then copies d7 to d1, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `propagate_position_across_slots`: The first path sets bit 0 of d0, shifts it left by two to produce 4, and stores that value at offset 28 of the structure in a5.
- `relocate_struct_fields`: Reads two 16-bit fields at offsets 2 and 4 of the structure pointed to by a5, then copies them into three successive sub-structures each spaced 256 bytes apart (at offsets 102/104, 362/364, and 622/624), incrementing the first field by 16 in the second and third copies.
- `frag_cmpi_beq_lea_movea_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then loads the address of a fixed memory address into a3, then copies a fixed memory address to a3, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `dispatch_input_handler_callback`: Loads a fixed address into a3 then overwrites it with the value of a global variable, computes a PC-relative pointer into a5, reads a word from offset 6 of that structure into d0, loads an address into a1, and calls another routine via bsr.
- `frag_lea_movea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies a fixed memory address to a3, then loads the address of a location in the code into a5, then copies the memory at an offset from a5 to d0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `copy_sprite_data_and_handle_input`: Decrements a counter at offset 10 of the structure in a5, then selects a source table either from a fixed address or by multiplying d0 by 512.
- `copy_sprite_data_interleaved`: Computes a source address by multiplying a word index in d0 by 512 and adding it to the base pointer in a0, then copies sixteen 32-byte blocks of sprite data from that source into the destination buffer in a1.
- `check_bit_and_update_counter`: Copies d0 to d2, reads a word from offset 40 of the structure in a5 into d1, and branches if that word is zero.
- `tiny_andi_clr_rts`: Small routine of 3 instructions that masks d0 with 15, then clears d1, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5 (2 times in a row), then clears d1, then returns.
- `frag_btst_beq_move_clr_rts`: Short code fragment that tests bit 7 of d0, then branches if the last result was zero, then copies 65535 to the memory at an offset from a5, then clears d1, then returns.
- `handle_joystick_and_interrupt_events`: Reads the CIAA data port register, extracts parity bits from bytes at offsets 10 through 13 of the structure in a6 by shifting and XORing, tests individual bits to set fire-button and direction flags in d7, and stores the result into two global bytes.
- `check_joystick_parity_and_bit_flags`: Reads the byte at offset 12 of the structure in a6 into d0, copies it to d1, shifts d0 right by 1, XORs with d1, masks with 1, and branches if zero; otherwise sets bit 0 in d7, then re-reads offset 12, tests bit 1, and conditionally sets bit 3 in d7 before branching forward.
- `read_joystick_fire_button_states`: Tests bit 1 of the byte at offset 13 of the structure in a6 to conditionally set bit 2 in d7 and store it to a global variable; reads CIAA_PRA, masks bit 6, shifts left by 1, XORs with 128 into d7; then checks odd-parity bits at offsets 11 and 10 of the structure in a6 to set bits 1 or 2 in d7 accordingly.
- `test_bits_and_set_status_flags`: Reads a byte from offset 10 of the structure in a6 into d0, copies it to d1, shifts d0 right by 1 and XORs with d1 then masks with 1 to test bit parity.
- `frag_move_btst_beq_ori_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then tests bit 1 of d0, then branches if the last result was zero, then merges 4 into d7, then copies d7 to a fixed memory address, then returns.
- `toggle_cia_keyboard_mode`: Saves d0 on the stack, writes 8 to INTREQ, and reads CIAA_ICR. If a global word at offset 95056 is zero it reads CIAA_SDR, rotates it right by 1, inverts it, stores the result to a global byte, writes 97 to CIAA_CRA, writes 255 to CIAA_SDR, sets the global word to 1, and returns via RTE. Otherwise it branches to another routine.
- `frag_move_rte`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then copies the top of the stack to d0, then returns from the exception.
- `clear_flag_and_poll_joysticks`: Clears a global word at offset 91130, calls another routine to handle joystick and interrupt events, then reads two bytes from PC-relative tables masked with 128.
- `poll_joysticks_and_clear_flag`: Saves d7 on the stack, calls another routine to handle joystick and interrupt events, then reads two bytes from PC-relative tables masked with 128 into d0 and d1.
- `frag_move_ori_rts`: Short code fragment that copies 1 to a fixed memory address, then copies the top of the stack to d7, then merges 1 into the status register, then returns.
- `frag_move_andi_rts`: Short code fragment that copies the top of the stack to d7, then masks the status register with 65534, then returns.
- `spin_wait_global_flag`: Reads the low byte of a global variable and checks whether it equals 25; if so, enters a sequence of spin-wait loops that block until the same byte reaches 153, then 25 again, then 153 once more before returning.
- `frag_cmp_movem_lea_move_add_dbra_rts`: Short code fragment that compares d4 with d0, then saves registers on the stack, then loads the address of the memory at an offset from a6 into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to d1, then adds d1 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `relocate_coordinate_tables_by_offset`: Loads 664 into d1, XORs a global word with 65535 and branches if the result is zero; otherwise stores a PC-relative long to a global variable, then adds d1 to five PC-relative longs and writes each 32-bit result as two words to consecutive chip-memory addresses in steps of 8 bytes, finally storing a constant long to another global address.
- `initialize_coordinate_tables_from_base`: Stores a PC-relative long into a global variable, then repeatedly adds the value in d1 to five different PC-relative longs and stores each result as two words (low and high halves) into consecutive pairs of chip memory addresses spaced 8 bytes apart.
- `adjust_table_entries_to_match_target`: Clears a global byte, saves registers, then extracts three masked fields (bits 10-8, bits 6-4, and bits 2-0) from a word at an indexed offset in a0.
- `frag_subi_move_andi_cmp_beq_blt_addi_br`: Short code fragment that subtracts 256 from the memory at a2, then copies the memory at a2 to d0, then masks d0 with 112, then compares d3 with d0, then branches if the last result was zero, then branches if the comparison was less, then adds 16 to the memory at a2, then jumps to another point in the code.
- `frag_subi_move_andi_cmp_beq_blt_addi_br_2`: Short code fragment that subtracts 16 from the memory at a2, then copies the memory at a2 to d0, then masks d0 with 7, then compares d4 with d0, then branches if the last result was zero, then branches if the comparison was less, then adds 1 to the memory at a2, then jumps to another point in the code.
- `frag_subi_lea_dbra_movem_rts`: Short code fragment that subtracts 1 from the memory at a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d5, then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `adjust_table_to_match_source_entries`: Clears a global byte, saves registers, then loops over 32 entries of a table at a global address comparing three masked fields (bits 10-8, bits 6-4, and bits 2-0) from the source array in a0 against each table entry.
- `frag_subi_move_andi_cmp_beq_blt_addi_br_3`: Short code fragment that subtracts 256 from the memory at a2, then copies the memory at a0 to d1, then masks d1 with 112, then copies the memory at a2 to d0, then masks d0 with 112, then compares d1 with d0, then branches if the last result was zero, then branches if the comparison was less, then adds 16 to the memory at a2, then jumps to another point in the code.
- `frag_subi_move_andi_cmp_beq_blt_addi_br_4`: Short code fragment that subtracts 16 from the memory at a2, then copies the memory at a0 to d1, then masks d1 with 7, then copies the memory at a2 to d0, then masks d0 with 7, then compares d1 with d0, then branches if the last result was zero, then branches if the comparison was less, then adds 1 to the memory at a2, then jumps to another point in the code.
- `iterate_table_entries_calling_adjuster`: Decrements the word at (a2) by 1, advances a2 and a0 each by 2, and loops with dbra d5; then pushes a0 on the stack, loads a global address into a0, calls a subroutine via jsr, pops a0, and loops again with dbra d6 before restoring registers from the stack and returning.
- `increment_counters_and_dispatch_interrupt`: Saves all registers, writes 16 to the INTREQ register at offset 156 of the custom chip base in a6, then increments three global bytes or words at offsets 95834, 95836, and 95832.
