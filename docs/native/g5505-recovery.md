# Game 5505 (Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05505). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903584 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (3 by rule, 7 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 284 of 284 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4608 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 596 of 596 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9783 |
| code | 2150 |
| data | 885961 |
| padding | 58 |
| unused | 5632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf:bootblock | 1 | 99 | 3 |
| logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 342 | 9 |
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf bytes 1024-5632 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: custom-format (non-DOS) disk, 1747 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: the boot block reads 3072 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: the boot block reads 11264 bytes from disk offset 33792 to an address (found statically); recovered as a unit
- runtime segment an address: 284 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: bytes 1024-5632 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: 3 logged loads cover 18944 bytes of the image
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: blocks 22-65 (bytes 11264-33792) outside the filesystem hold data, not code (opcode density 0.030, entropy 6.76)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: blocks 88-1737 (bytes 45056-889856) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.39)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf: blocks 1744-1759 (bytes 892928-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.20)
- 1 never-loaded region(s), 4608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf:bootblock

- `copy_bytes_and_call_supervisor`: Sets a5 to address an address, then copies 54 bytes from the buffer pointed to by a4 into that area using a post-increment loop.
- `allocate_chip_and_load_exec`: Disables DMA channels via DMACON and clears COLOR00, then attempts to allocate chipset memory at address an address with flags 65538; on failure it tries an alternative allocation at an address with flags 65540.
- `init_copper_and_dma_audio`: Patches copilot code at an absolute address, then loads two DMA audio channels via Exec DoIO with different sample and length parameters, writes to BPLCON0 and DMACON registers, checks a global flag to set blitter values at offsets 81742 and 82120, and loads a third DMA channel.

### logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][t +1 Decay].adf boot-block load

- `shift_bits_and_fetch_next_byte`: Pops a long from the stack pointed to by a0 into d0, extracts its low byte into d7, stores that word at the address in a5, sets the extend flag by shifting d0 right through carry one bit, and returns.
- `decompress_and_copy_bitpacked_data`: Loops over a bit count in d1, shifting d0 right one bit at a time and calling another routine when the shifted value reaches zero to fetch new bits, accumulating results into d2 via addx.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_bne_move_rte`: Short code fragment that tests bit 10 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address (3 times in a row), then returns from the exception.
- `frag_movem_cmpi_beq_bsr_jmp`: Short code fragment that saves registers on the stack, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (clr.w, clr.l) and then falls through into the code that follows, with no return of its own.
- `process_serial_input_message`: Processes incoming serial data by toggling between two display states with an 8-frame countdown, then reads characters from a message buffer indexed by a global counter.
- `frag_bsr`: Short code fragment that calls another routine.
- `copy_interleaved_glyph_columns`: Copies eight bytes from a source table at fixed address plus offsets spaced 80 decimal apart into a destination buffer whose base is computed from a global pointer, writing one byte per column in an interleaved pattern.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies 64 to a fixed memory address, then copies 640 to a fixed memory address, then copies 40 to a fixed memory address, then copies 33281 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7, then loops back while counting down d7, then copies the top of the stack to d7, then copies 1 to a fixed memory address, then returns.
- `decode_keyboard_serial_byte`: Rotates a keyboard byte from the serial register by one bit, inverts it, and keeps only two specific key codes, zeroing any other value.
