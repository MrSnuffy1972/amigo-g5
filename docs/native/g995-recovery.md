# Game 995 (war zone (1991)(core design)[cr flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00995). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (4 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2 of 2 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13824 bytes, 13 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2356 of 2356 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 44525 |
| code | 8888 |
| data | 613287 |
| padding | 4 |
| unused | 234496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| War Zone (1991)(Core Design)[cr FLT].adf:bootblock | 1 | 35 | 2 |
| logged disk load from War Zone (1991)(Core Design)[cr FLT].adf boot-block load | 1 | 87 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 95744-100864 (code never loaded by a reference run) | 1 | 1162 | 3 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 105984-108032 (code never loaded by a reference run) | 1 | 218 | 2 |
| War Zone (1991)(Core Design)[cr FLT].adf bytes 108544-115200 (code never loaded by a reference run) | 1 | 850 | 8 |

## Cases handled

- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: custom-format (non-DOS) disk, 1284 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- war zone (1991)(core design)[cr flt]/War Zone (1991)(Core Design)[cr FLT].adf: the boot block reads 45056 bytes from disk offset 675840 to an address (found statically); recovered as a unit
- prefix run f100 ignored: it logged 121380 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 121380 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `batch_set_display_pointers`: Repeatedly reads a word from the table in a4, shifts it left by 7, adds it to d4, and stores the result at offsets 80, 84 and 88 of the structure in a6.
- `clamp_coordinate_with_margin`: Tests d0 for negative and exits if so, then branches on d2 against 2 to select one of two clamping paths.
- `initialize_display_from_table`: After an initial boundary check on d1 against d3 with a margin of 20 and a threshold of 222, clears a global counter, sets fields at offsets 64 through 102 in the structure pointed to by a6, loads constants into d2, d3 and d4, then loops over a 19-by-15 grid reading word entries from a table via a4.

### War Zone (1991)(Core Design)[cr FLT].adf bytes 105984-108032 (code never loaded by a reference run)

- `deinterleave_planar_sprite_data`: The first path copies bytes from a0 into four planes at offsets 0, 672, 1344 and 2016 of a2, and a byte from a1 into offset 2688, repeating eight times with stride d7.
- `deinterleave_four_plane_bytes`: Copies bytes from the buffer in a0 into four separate planar bitmaps addressed by a2 at offsets 0, 8192, 16384 and 24576, advancing a2 by d7 after each group of four.

### War Zone (1991)(Core Design)[cr FLT].adf bytes 108544-115200 (code never loaded by a reference run)

- `compute_screen_edge_coordinates`: The first path advances a1 by the swapped word at offset 12 of the structure in a5, reads a byte from that address, and if nonnegative adds 32768 to the counter at offset 12; otherwise it resets that counter to zero.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `propagate_position_across_slots`: The first path sets bit 0 of d0, shifts it left by two to produce 4, and stores that value at offset 28 of the structure in a5.
- `frag_cmpi_beq_lea_movea_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then loads the address of a fixed memory address into a3, then copies a fixed memory address to a3, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `dispatch_input_handler_callback`: Loads a fixed address into a3 then overwrites it with the value of a global variable, computes a PC-relative pointer into a5, reads a word from offset 6 of that structure into d0, loads an address into a1, and calls another routine via bsr.
- `frag_lea_movea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies a fixed memory address to a3, then loads the address of a location in the code into a5, then copies the memory at an offset from a5 to d0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `copy_sprite_data_and_handle_input`: Decrements a counter at offset 10 of the structure in a5, then selects a source table either from a fixed address or by multiplying d0 by 512.
- `handle_joystick_and_interrupt_events`: Reads the CIAA data port register, extracts parity bits from bytes at offsets 10 through 13 of the structure in a6 by shifting and XORing, tests individual bits to set fire-button and direction flags in d7, and stores the result into two global bytes.
