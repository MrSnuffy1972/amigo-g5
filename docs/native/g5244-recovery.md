# Game 5244 (Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05244). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 13 of 13 named (0 author symbols), 13 of 13 described (4 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 70 of 70 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 335 of 335 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 606 |
| code | 562 |
| data | 770949 |
| padding | 1515 |
| unused | 127488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:type | 2 | 117 | 2 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:bootblock | 1 | 10 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game#unpacked | 2 | 119 | 7 |

## Cases handled

- extended reference run ignored: it does not re-execute 16 of the 70 PCs the canonical run logged (64724 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64533 of its 64724 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game: crunched executable decrunched by XFDMaster (TetraPack 2.1 (xfd), 146252 -> 264192 bytes), 108 of 108 windows confirmed in reference RAM: recovered as a hunk executable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf: blocks 22-615 (bytes 11264-315392) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.38)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf: blocks 1100-1693 (bytes 563200-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.61)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game

- `decompress_data_to_buffer`: Reads control bytes from a packed stream via a pointer in a0, calling a bit-reader routine to extract bits that determine run lengths and literal values.
- `read_single_bit_from_stream`: Pops a longword from the stack pointed to by a0, stores its low byte into d7 and writes that value as a word to the address in a5.
- `decode_bit_packed_data_stream`: Reads a count byte from the input buffer pointed to by a1, then calls a bit-reader routine repeatedly to extract that many bits into d2.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h IDS][t +1 Band].adf:game#unpacked

- `initialize_system_and_boot`: Clears chip RAM from address a fixed address to a fixed address, opens the graphics library, sets up a custom startup copy position, loads a workbench disk via OldOpenLibrary, checks for a two-button mouse on CIAA port A, copies a code fragment into fast RAM at a fixed address in a loop, and jumps to the loaded program.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then jumps to another point in the code.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
