# Game 5503 (Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05503). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903584 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (6 by rule, 8 by the local model) |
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
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf:bootblock | 1 | 99 | 3 |
| logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 342 | 9 |
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf bytes 1024-5632 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: custom-format (non-DOS) disk, 1747 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: the boot block reads 3072 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: the boot block reads 11264 bytes from disk offset 33792 to an address (found statically); recovered as a unit
- runtime segment an address: 284 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: bytes 1024-5632 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: 3 logged loads cover 18944 bytes of the image
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: blocks 22-65 (bytes 11264-33792) outside the filesystem hold data, not code (opcode density 0.030, entropy 6.76)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: blocks 88-1737 (bytes 45056-889856) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.39)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf: blocks 1744-1759 (bytes 892928-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.20)
- 1 never-loaded region(s), 4608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf:bootblock

- `copy_chipset_init_data`: Branches forward into another routine, then copies 54 bytes from a source buffer pointed to by a4 to a fixed memory area at offset a fixed address using a loop of 53 iterations.
- `allocate_chipset_and_load_game`: Disables DMA, sets the background color to black, and attempts to allocate chip memory of an address bytes or fast memory of an address bytes.
- `initialize_chipset_and_load_code`: Writes chipset register values to fixed addresses, then sets up an Exec DoIO request in a1 with command two and loads a block of code into chip memory at address twenty thousand.

### logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CSL][f NTSC][t +1 Decay].adf boot-block load

- `extract_bitwise_run_tokens`: Pops a longword from the stack into d0, stores its low byte as a word at (a5), restores the CCR with carry set, and returns.
- `extract_bitwise_run_length_tokens`: Loops a given number of times (count in d1), shifting a 32-bit value in d0 right by one bit each iteration; when d0 becomes zero it calls another routine to refill it, accumulating the extracted bits into d2 via addx.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_btst_bne_move_rte`: Short code fragment that tests bit 10 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address (3 times in a row), then returns from the exception.
- `frag_movem_cmpi_beq_bsr_jmp`: Short code fragment that saves registers on the stack, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (clr.w, clr.l) and then falls through into the code that follows, with no return of its own.
- `process_serial_input_characters`: Processes serial input by toggling between two alternating 8-count phases that send characters 56 and 57, then reads a decoded character from a table indexed by a counter.
- `frag_bsr`: Short code fragment that calls another routine.
- `copy_interleaved_byte_columns`: Loads a source pointer from a fixed address and copies eight bytes at offsets zero, eighty, one hundred sixty, two hundred forty, three hundred twenty, four hundred, four hundred eighty, and five hundred sixty from that source into eight destination slots spaced forty bytes apart starting at a base computed from a global offset added to a fixed address.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies 64 to a fixed memory address, then copies 640 to a fixed memory address, then copies 40 to a fixed memory address, then copies 33281 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7, then loops back while counting down d7, then copies the top of the stack to d7, then copies 1 to a fixed memory address, then returns.
- `decode_keyboard_serial_byte`: Reads a byte from the CIAA serial data register, rotates it right by one bit, inverts it, and stores the result into a global variable only if it equals twenty-one or fifty-four; otherwise the global is zeroed.
