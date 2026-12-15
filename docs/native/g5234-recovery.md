# Game 5234 (Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05234). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902336 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 20 of 20 named (0 author symbols), 20 of 20 described (6 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 162 of 162 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 454 of 454 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 606 |
| code | 1094 |
| data | 771523 |
| padding | 1625 |
| unused | 127488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:type | 2 | 117 | 2 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 119 | 7 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game#unpacked | 2 | 119 | 7 |

## Cases handled

- extended reference run ignored: it does not re-execute 16 of the 70 PCs the canonical run logged (64724 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64533 of its 64724 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 17 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 17 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 73 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game: crunched executable decrunched by XFDMaster (TetraPack 2.1 (xfd), 146252 -> 264192 bytes), 108 of 108 windows confirmed in reference RAM: recovered as a hunk executable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf: blocks 22-615 (bytes 11264-315392) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.38)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf: blocks 1100-1693 (bytes 563200-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.61)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game

- `decompress_data_into_buffer`: Reads control words from a table via a0 (pre-decremented), calls another routine to fetch bits when each word empties, uses the carry flag and decoded values in d2 to select between literal-copy and repeat-run modes, writes decoded bytes to a destination buffer computed from a base address plus an offset read from the table, and loops with dbra until all output bytes are produced.
- `fetch_next_bit_from_stream`: Reads a longword from the address in a0 (pre-decremented), stores its low byte into d7 and writes that value as a word to the address in a5, then sets the condition code register to 16 and rotates d0 right through extend to produce the next bit for the caller.
- `decode_bit_packed_data_stream`: Reads bits from a longword in d0 by shifting right; when the register empties it calls another routine to fetch the next value, accumulating decoded bits into d2 via rotate-left through a loop controlled by d1.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_graphics_and_dispatch`: Clears chip memory, opens graphics.library, sets up display DMA and copper list, checks CIAA fire button and joystick port type, then either initializes the game or falls back to a Workbench boot screen by copying it into fast memory and jumping to it.
- `frag_move_jmp_3`: Short code fragment that copies an address to a fixed memory address (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_4`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then jumps to another point in the code.
- `wait_while_status_nonnegative_2`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library_2`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter_2`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table_2`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][t +1 Band].adf:game#unpacked

- `initialize_system_and_load_resources`: Clears chip memory from address 30000 to 38000, opens the graphics library, loads a resource file into a structure at 30000, checks the fire button in CIAA_PRA to branch on controller type, copies a code block from a table to chip memory at 7FE00 using a loop, and jumps to the loaded code at 7D0C0.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then jumps to another point in the code.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
