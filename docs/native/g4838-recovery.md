# Game 4838 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr PNA][t +1 PNA]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04838). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4517408 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (1 by rule, 7 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 437 of 437 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 540 of 540 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 22300 |
| code | 1930 |
| data | 4493175 |
| padding | 3 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf:bootblock | 1 | 7 | 1 |
| logged disk load from Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr PNA][t +1 PNA].adf boot-block load | 1 | 92 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 258 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 154 | 6 |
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
- runtime segment an address (play-deep-prp8boot): 175 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-prp8boot): 149 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-prp8boot): 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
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

- `setup_copper_list_and_dma`: Builds a copper list and a table of display values in memory, clears a block of memory and writes the custom chip registers to set up the copper, DMA and interrupt enables.
- `wait_and_program_blitter`: Swaps two stored values, waits until the blitter busy flag clears, then writes blitter registers with masks and a fixed control word for a copy operation.
- `program_blitter_row_entries`: Waits until the blitter is idle, writes mask and control values into its registers, then programs a sequence of row address entries computed from the inputs.
- `advance_cursor_copy_record`: Counts down a delay counter and, every seventh call, advances a cursor through a byte table to its next entry.
- `program_blitter_fill_setup`: Waits for the blitter to become idle, then writes zero and constant words to its registers and address values to its pointer fields, setting up a fixed blit.
- `update_wave_offsets_table`: Updates a table of positions with wrap-around steps, reversing their direction on a periodic counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_move_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `decode_bitstream_to_palette_buffer`: Copies data from a source table into a work buffer, then decodes a bitstream by reading control bits via a helper routine: for each decoded token it either copies bytes from an earlier position in the buffer (back-reference) or reads eight individual bits to form a new byte, writing results into a destination buffer.
- `read_word_and_shift_result`: Reads a longword from the address pointed to by a0 (pre-decremented), stores its low byte into a global variable via a5, sets the condition code register to 16, rotates the loaded value right through carry, and returns.
- `count_set_bits_in_word`: Counts the number of set bits in a 32-bit register by shifting right one bit at a time, calling another routine when the shifted value reaches zero to reload it, and accumulating the carry flag into a result register over a loop controlled by a counter.
- `copy_data_and_poll_joystick`: Disables interrupts, copies bytes from a source table in chip RAM to a destination buffer until a fixed end address is reached, calls two subroutines, writes a value to the COLOR00 register while incrementing it, then polls bits 6 and 7 of the CIAA port A register for joystick input and branches accordingly.
- `disable_interrupts_and_delay`: Disables interrupts by writing to the INTENA register, then busy-waits in a loop decrementing a counter from an address down to zero before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_jump_obfuscated`: Enables all interrupts and DMA channels, configures CIA port directions and interrupt control registers, clears eight sprite control words, copies 3968 bytes of data into chip RAM at address 256, then computes an indirect target by inverting a value read from that buffer, XORing it with a constant, adding the result to the buffer pointer, and jumping there.
