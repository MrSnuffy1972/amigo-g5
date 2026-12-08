# Game 5992 (Starglider 2 (1988)(Rainbird)[cr UA - WOW]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05992). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903664 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 32 of 32 named (0 author symbols), 32 of 32 described (10 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 463 of 463 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 52224 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 786 of 786 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 5322 |
| data | 786990 |
| padding | 760 |
| unused | 110592 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf:bootblock | 1 | 60 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 608 | 25 |
| Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf bytes 5632-11776 (code never loaded by a reference run) | 1 | 0 | 0 |
| Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf bytes 67584-98304 (code never loaded by a reference run) | 1 | 0 | 0 |
| Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf bytes 98816-114176 (code never loaded by a reference run) | 1 | 118 | 1 |

## Cases handled

- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: custom-format (non-DOS) disk, 1542 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 463 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: bytes 5632-11776 look like code no run loaded: recovered position-independently (load address unknown)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: bytes 67584-98304 look like code no run loaded: recovered position-independently (load address unknown)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: bytes 98816-114176 look like code no run loaded: recovered position-independently (load address unknown)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: 3 logged loads cover 52224 bytes of the image
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: 4 track-loaded blocks found in recovered runtime segments and classified through them
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 27-30 (bytes 13824-15872) outside the filesystem hold data, not code (opcode density 0.023, entropy 5.06)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 224-229 (bytes 114688-117760) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.45)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 231-647 (bytes 118272-331776) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.97)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 651-679 (bytes 333312-348160) outside the filesystem hold data, not code (opcode density 0.017, entropy 6.53)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 688-692 (bytes 352256-354816) outside the filesystem hold data, not code (opcode density 0.020, entropy 4.71)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 772-1197 (bytes 395264-613376) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.82)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 1199-1261 (bytes 613888-646144) outside the filesystem hold data, not code (opcode density 0.034, entropy 4.54)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 1364-1366 (bytes 698368-699904) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.35)
- Starglider 2 (1988)(Rainbird)[cr UA - WOW]/Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf: blocks 1375-1759 (bytes 704000-901120) outside the filesystem hold data, not code (opcode density 0.046, entropy 5.87)
- 3 never-loaded region(s), 52224 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 50176 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf:bootblock

- `copy_vectors_and_jump`: Saves the passed pointer into a global variable, copies a table of longword addresses to absolute address 512, then copies four more longwords from another table to absolute address 896, and finally jumps to the code at address 512.
- `frag_cmpi_beq_jmp`: Short code fragment that compares the top of the stack with 80902, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant`: Returns the constant 145 in d0 to the caller without any other effect.
- `allocate_chip_and_set_vectors`: Allocates two chip memory blocks via the graphics library (first 89600 bytes at address 56832, then an address bytes at address an address), retrying on failure.
- `frag_movea_move_subq_bne_jmp`: Short code fragment that copies an address to a0, then copies 4096 to a1, then copies an address to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then copies 3840 to the memory at an offset from a6, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_raster_and_init_display`: Waits until the vertical beam position extracted from offset 4 of the structure in a6 exceeds 243, then writes custom-chip display registers (offsets 68, 100, 98) and calls a series of subroutines in a loop until bit 10 of the flag at offset 22 clears.
- `rotate_entry_table_on_countdown`: Counts a global variable down; when it reaches zero it resets the count and shifts a table of words forward one slot, storing the saved first word in the last slot.
- `set_two_word_values`: The routine calls another routine, then writes the same constant word to two offsets of a structure pointed to by a register, and then loops calling another routine seventeen times while decrementing a counter.
- `manage_scroll_timer_bounds`: Calls another routine, sets two 16-bit fields at offsets 96 and 102 of the structure in a6 to 38 and computes a value into d6, then calls a helper with fixed parameters.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then loads 16 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 192 to a fixed memory address, then returns.
- `frag_cmpi_bne_move_rte`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was not zero, then copies 496 to d0, then returns from the exception.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_cmpi_bne`: Short code fragment that loads the address of a fixed memory address into a1, then compares the memory at a1 with 2, then branches if the last result was not zero.
- `initialize_globals`: The routine writes constant values to three global variables and sets a fourth global variable to seven.
- `pack_input_bits_value`: Combines flag bits taken from two input words and a shifted coordinate into a packed 32-bit value, and returns a 16-bit result derived from one input.
- `store_struct_from_registers`: Calls a routine, then writes shifted short values from registers and two longs from the stack into fields of a structure, duplicating one long into another field.
- `reset_object_state`: Calls a routine, clears a block of memory pointed to by a global, then stores fixed values into fields of a structure and copies a pointer into another field.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_moveq_movea_bsr_clr_adda_dbra_bra`: Short code fragment that loads 23 into d4, then copies an address to a4, then calls another routine, then clears the memory at an offset from a4 (2 times in a row), then adds 16 to a4, then loops back while counting down d4, then jumps to another point in the code.
- `initialize_object_display_entries`: Loops 24 times over a 16-byte-per-entry table at address a fixed address, decrementing a countdown field at offset 3 and calling a helper routine when it reaches zero or is less than three.
- `update_seed_and_modulo`: Advances a stored 16-bit seed with a multiply-and-add step reduced modulo 65535, writes it back to the same global, and returns it modulo the requested divisor.
- `scale_and_store_word_pair`: Calls a routine twice; stores the first result, offset by 176 and shifted left by eight, into a word, then stores the second result shifted left by eight into the next word, followed by a constant word.
- `initialize_display_list`: When a global counter is zero, copies pairs of words from a table at offset 48 into preceding word slots across 22 iterations, sets the counter to 16, and recursively calls itself twice with two different table addresses before decrementing the counter.
- `rotate_table_entries`: The routine finds the next non-zero entry in a global table using a rotating index, then checks if the derived value falls in a specific range.
- `initialize_global_table`: Writes a series of fixed addresses into global variables, clears fifteen entries of a global table to zero, and copies one global pointer into another.
- `reset_audio_volumes`: The routine writes zero to four global variables and then writes zero to the four audio channel volume registers AUD0VOL through AUD3VOL, effectively silencing all audio channels.
- `disable_dma_and_audio`: Clears a global word, sets four audio volume registers to zero, and writes a value to the DMA control register to enable specific channels.
- `update_audio_dma_channels`: Checks a global flag and increments a frame counter; when the counter reaches 6 it resets it, calls another subroutine for each of four audio channel structures whose active byte is nonzero (passing the base address of each corresponding hardware DMA register block), then writes to the DMA control register and programs each active channel's high-byte address and length registers.
- `set_audio_channel_lengths`: The routine configures the Amiga audio DMA by writing to AUD0LCH, AUD0LEN, AUD1LCH, AUD1LEN, AUD2LCH, AUD2LEN, AUD3LCH, AUD3LEN and DMACON, enabling DMA channels.
- `update_sprite_frame`: The routine reads a byte from a source structure via a pointer, extracts a nibble to index a table and updates fields in a destination structure, including copying a short from a table and writing a value to another structure.

### Starglider 2 (1988)(Rainbird)[cr UA - WOW].adf bytes 98816-114176 (code never loaded by a reference run)

- `zero_fill_jump_table`: Fills a region with 93 no-op instructions (OR immediate zero to D0) followed by 25 absolute long-word jump entries that branch to various addresses elsewhere in memory, forming a padded dispatch or hook table.
