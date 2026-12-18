# Game 4838 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04838). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4507292 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 22 of 22 named (0 author symbols), 22 of 22 described (3 by rule, 13 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 434 of 437 (99.31%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 516 of 521 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 16354 |
| code | 1918 |
| data | 4489010 |
| padding | 10 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf:bootblock | 1 | 7 | 1 |
| logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf boot-block load | 1 | 92 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 71 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 167 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 105 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 1 |

## Cases handled

- Space Ace (1990)(ReadySoft)(1)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr PNA][t +1 PNA].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(2)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr PNA][t +1 PNA].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(3)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr PNA][t +1 PNA].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(4)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr PNA][t +1 PNA].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 798 of the 1103 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf: the boot block reads 16896 bytes from disk offset 450560 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 120989 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120989 PCs the canonical run never executed (not a prefix of it)
- 353 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 6 first-run image unit(s) in 1 version group(s); 364 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Space Ace (1990)(ReadySoft)(1)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr PNA][t +1 PNA].adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Space Ace (1990)(ReadySoft)(2)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr PNA][t +1 PNA].adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.79)
- Space Ace (1990)(ReadySoft)(3)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr PNA][t +1 PNA].adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- Space Ace (1990)(ReadySoft)(4)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr PNA][t +1 PNA].adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf: 1 logged loads cover 16896 bytes of the image
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf: blocks 2-879 (bytes 1024-450560) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.44)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf: blocks 913-1759 (bytes 467456-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.88)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf:bootblock

- `frag_movea_move_jsr_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 2 to the memory at an offset from a1, then copies 16896 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf boot-block load

- `decode_bitstream_fill_buffer`: Reads a compressed bitstream via bk_read_bits and bk_refill_bit_buffer, decoding variable-length codes into bytes that are stored backwards into a buffer at offset a fixed address in chip RAM.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_custom_state_and_fill_table`: Saves DMACONR and INTENAR from the custom registers into global variables at offsets 4368 and 4370 in the structure pointed to by a5.
- `zero_word_and_load_pointers`: Loads the address at offset 9600 from a0 into a1, stores a zero longword through a0 with post-increment, then loads an address at offset 4226 from a5 into a0.
- `wait_for_button_then_open_library`: Calls another routine, then polls CIAA port A bit 6 in a loop; while that bit is set it clears the corresponding bit (selected by d2 modulo 8) in a byte pointed to by a6.
- `frag_movea_jsr_ori`: Short code fragment that copies a0 to a1, then calls another routine, then merges 0 into d0.
- `frag_move_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a6, then copies 32800 to the memory at an offset from a6, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_program_blitter`: Swaps two stored values, waits until the blitter busy flag clears, then writes blitter registers with masks and a fixed control word for a copy operation.
- `program_blitter_row_entries`: Waits until the blitter is idle, writes mask and control values into its registers, then programs a sequence of row address entries computed from the inputs.
- `copy_sprite_data_to_chip_memory`: Calls another routine, then checks a countdown byte at offset 3862 in the structure pointed to by a5; if nonzero it decrements and returns.
- `program_blitter_fill_setup`: Waits for the blitter to become idle, then writes zero and constant words to its registers and address values to its pointer fields, setting up a fixed blit.
- `update_blitter_row_addresses`: Reads a word counter at offset 4376 in the structure pointed to by a5; if zero it decrements a word at offset 4372 and sets d7 to 23.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_move_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `decode_arithmetic_bitstream_pixels`: Decodes an arithmetic-coded bitstream from a source buffer into a pixel buffer, using two Huffman tables to select literal-copy or run-length operations per symbol.
- `read_run_header_and_fill_block`: Reads a 32-bit value from the source stream pointed to by a0, stores its low byte through the pointer in a5, sets the extend flag via CCR, and rotates right by one bit.
- `decode_variable_length_run_data`: Contains two code paths.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_boot_data_and_reset`: Disables interrupts, copies a block of data from chip RAM to low memory via a byte loop, then calls two subroutines.
- `disable_interrupts_and_delay`: Writes 16384 to INTENA to disable interrupts, then busy-waits by decrementing a counter loaded with a fixed address until it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_restore_registers`: Disables interrupts via INTENA, restores all data and address registers from a saved block at a fixed address, clears a global byte at 56608, then initializes CIA chips by writing control registers on both CIAs.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_custom_chips_and_jump`: Disables interrupts via INTENA, sets DMACON to 3199, configures CIAB port B direction register with three successive bitwise operations, masks interrupt control registers on both CIAs, clears all pending interrupts via INTREQ, writes ADKCON twice (first 32767 then 38144), and DSKSYNC to 17545.
