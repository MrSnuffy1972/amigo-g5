# Game 5245 (Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05245). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901148 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 15 of 15 named (0 author symbols), 15 of 15 described (4 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 231 of 231 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 535 of 535 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 798 |
| code | 1364 |
| data | 804728 |
| padding | 2098 |
| unused | 92160 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:type | 2 | 117 | 2 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:TRIO | 2 | 195 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game#unpacked | 2 | 119 | 7 |

## Cases handled

- extended reference run ignored: it does not re-execute 194 of the 251 PCs the canonical run logged (64724 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64533 of its 64724 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 5 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game: crunched executable decrunched by XFDMaster (TetraPack 2.1 (xfd), 146252 -> 264192 bytes), 108 of 108 windows confirmed in reference RAM: recovered as a hunk executable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf: blocks 22-615 (bytes 11264-315392) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.38)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf: blocks 1100-1693 (bytes 563200-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.61)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:TRIO

- `initialize_resource_table`: Verifies the presence of required libraries by checking for specific magic strings in the library headers and parses a resource table.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game

- `decompress_data_into_output_buffer`: Reads control words from a packed table accessed through a0, calls two subroutines to extract individual bits, uses those bits to select literal-copy or reference-copy operations, and writes decoded bytes into an output buffer in fast RAM pointed to by a2 using nested dbra loops.
- `extract_next_bit_from_stream`: Reads a longword from the address in a0 (pre-decremented), stores its low byte into a global word at a5, sets the condition code register to 16 so that the carry flag receives the least significant bit of d0 via roxr, and returns with that bit available for conditional branching.
- `decode_compressed_bitstream_data`: Reads bytes from a source buffer pointed to by a1, looking for a marker byte of -115; after the marker it reads a count byte and copies that many bytes verbatim into a destination buffer at a fixed address using a dbra loop, then jumps through a pointer at a fixed address when the source reaches a fixed address.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][h TBD][t +1 Band].adf:game#unpacked

- `initialize_system_and_boot`: Clears chip RAM from address a fixed address to a fixed address, opens the graphics library, sets up a custom copilot instruction stream in chip RAM, loads two additional libraries, checks for a mouse via CIAA port A, copies a startup block into fast RAM at a fixed address in a loop, and jumps to the loaded code.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then jumps to another point in the code.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
