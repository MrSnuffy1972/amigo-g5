# Game 6316 (lethal weapon (1992)(ocean)[cr ministry]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06316). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902010 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (6 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 254 of 256 (99.22%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 393 of 393 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1400 |
| data | 865786 |
| padding | 8 |
| unused | 34816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lethal Weapon (1992)(Ocean)[cr Ministry].adf:bootblock | 1 | 73 | 4 |
| logged disk load from Lethal Weapon (1992)(Ocean)[cr Ministry].adf | 1 | 99 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 122 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 4 |

## Cases handled

- lethal weapon (1992)(ocean)[cr ministry]/Lethal Weapon (1992)(Ocean)[cr Ministry].adf: custom-format (non-DOS) disk, 1690 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 140 of the 259 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121175 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121175 PCs the canonical run never executed (not a prefix of it)
- lethal weapon (1992)(ocean)[cr ministry]/Lethal Weapon (1992)(Ocean)[cr Ministry].adf: 96 executed PCs whose RAM was overwritten before any snapshot match its bytes 5632-5952: recovered as a unit run at an address
- 152 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 308 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- lethal weapon (1992)(ocean)[cr ministry]/Lethal Weapon (1992)(Ocean)[cr Ministry].adf: 1 logged loads cover 320 bytes of the image
- lethal weapon (1992)(ocean)[cr ministry]/Lethal Weapon (1992)(Ocean)[cr Ministry].adf: blocks 2-6 (bytes 1024-3584) outside the filesystem hold data, not code (opcode density 0.015, entropy 5.36)
- 1 packed track region(s), 862208 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lethal Weapon (1992)(Ocean)[cr Ministry].adf:bootblock

- `boot_block_load_and_launch`: Clears all 32 color registers by writing zero to each starting at the COLOR00 hardware register.
- `frag_movem_move_lea`: Short code fragment that saves registers on the stack, then copies a fixed memory address to the stack, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 8 to d0.
- `frag_addq_rte`: Short code fragment that adds 4 to the memory at an offset from a7, then returns from the exception.
- `copy_bytes_then_load_disk`: Copies d0 bytes from the source in a6 to the destination in a4 one byte at a time using a loop, then jumps to the copied code via a4.

### logged disk load from Lethal Weapon (1992)(Ocean)[cr Ministry].adf

- `decode_bitpacked_sprite_data`: Decodes bit-packed sprite data from a compressed stream into a destination buffer.
- `read_next_packed_byte`: Pops a long from the stack pointed to by a0 into d0, stores its low byte into d7 and also as a word through the pointer in a5.
- `extract_bit_packed_values`: Takes a count in d1 and a packed value in d0, then loops extracting bits: it shifts d0 right by one, calls another routine when d0 reaches zero to refill it, rotates the extracted bit into d2 via the extend flag, and decrements the counter with dbra.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_registers_and_trap`: Pushes all data and address registers onto the stack, loads a PC-relative address into a6, stores that address into a global vector at offset 496 of the structure pointed to by absolute address 128, then updates the absolute pointer to a6.
- `initialize_custom_hardware_and_wait`: Saves the condition-code register as a byte into a global variable, reads DMACONR, INTENAR, and ADKCONR into globals, then disables interrupts, DMA, and audio by writing them with bit 15 clear.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads the address of a location in the code into a3, then loads 45 into d0, then copies the memory at a1 to the memory at a0 (advancing a0), then copies a3 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_btst_beq_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then tests bit 0 of d0, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_flag_and_return`: Loads a word from offset 30 of the structure in a5 into d1, tests bit 3, and branches to the end if that bit is clear.
- `frag_movea_lea_moveq_jsr`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine.
- `frag_lea_move_jsr`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a1 to the memory at an offset from a0 (2 times in a row), then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_data_buffer`: Toggles a byte at offset 1104 of the structure in a6 and returns immediately if the result is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_display_buffer_rows`: Stores the address of offset 5022 in the structure in a6 into a global pointer at offset 2366, then loops 20 times (d5), each time calling a subroutine 51 times with a byte loaded from a data table and d0 as argument.
- `frag_subi_beq_asl_lea_adda_movea_bsr_mo`: Short code fragment that subtracts 32 from d0, then branches if the last result was zero, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a1, then adds d0 to a1, then copies the memory at an offset from a6 to a0, then calls another routine, then copies a0 to the memory at an offset from a6, then returns.
- `scatter_memory_values`: Copies eight bytes from consecutive source locations to destination bytes at offsets 0, 80, 160, 240, 320, 400, 480 and 560, then increments the destination pointer and returns.
- `frag_lea_move_swap_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to d0, then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.
