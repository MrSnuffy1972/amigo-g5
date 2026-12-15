# Game 5241 (Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05241). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901148 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 23 of 23 named (0 author symbols), 23 of 23 described (5 by rule, 6 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 164 of 164 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 567 of 567 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 606 |
| code | 1340 |
| data | 771765 |
| padding | 1997 |
| unused | 125440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:type | 2 | 117 | 2 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:led | 1 | 227 | 9 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game#unpacked | 2 | 119 | 7 |

## Cases handled

- extended reference run ignored: it does not re-execute 126 of the 183 PCs the canonical run logged (64724 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64533 of its 64724 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 17 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 17 PCs the canonical run never executed (not a prefix of it)
- 5 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game: crunched executable decrunched by XFDMaster (TetraPack 2.1 (xfd), 146252 -> 264192 bytes), 108 of 108 windows confirmed in reference RAM: recovered as a hunk executable
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf: blocks 22-615 (bytes 11264-315392) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.38)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf: blocks 1100-1693 (bytes 563200-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.61)
- Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:led

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `write_nonempty_string_to_output`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `terminate_string_at_length`: When a task field is set, saves the buffer pointer in a global slot and writes a null terminator at the position given by the length argument.
- `parse_next_argument_token`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `frag_movem_clr_move_movea_jsr_btst_rts`: Short code fragment that saves registers on the stack, then clears d0, then clears d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests bit 12 of d0, then restores saved registers from the stack, then returns.
- `wait_and_get_message`: If a stored field is zero, waits for a signal on a port, fetches a message from it through the library, and calls one unnamed routine when that message's field is nonzero.
- `reply_port_message`: Checks a global message pointer; if nonzero, calls Forbid then ReplyMsg with it, otherwise returns immediately.
- `compare_strings_case_insensitive`: Compares two byte strings character by character, converting lowercase letters to uppercase before comparison, and advances both pointers until a mismatch or a zero terminator is found.
- `process_led_command_argument`: Parses the next argument token and compares it case-insensitively against three known keywords; on a match it sets, clears, or toggles bit 1 of the CIAA PRA register at a fixed address to control an LED state.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game

- `decode_compressed_bitmapped_data`: Reads a header from a table offset by a fixed address, computes a destination pointer in chip RAM by adding a base address from a fixed address, then enters nested loops that call two subroutines to read variable-length bit runs from the compressed stream and write decoded bytes to the destination buffer using dbra-driven iteration.
- `fetch_next_bit_from_stream`: Pops a longword from the stack pointed to by a0, stores its low byte into d7 and writes that word to the address in a5, sets the CCR condition code register to 16 (restoring T bit and setting supervisor), then rotates d0 right through extend to produce the next bit in the carry flag before returning.
- `read_bit_stream_from_source`: Reads d1 bits from the value in d0 by shifting right one bit at a time; when d0 becomes zero it calls another routine to fetch the next 32-bit word, then rotates the result into d2 using roxl.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### Batman - The Caped Crusader (1988)(Ocean)[cr VF - Beyonders][m bamcopy][t +1 Band].adf:game#unpacked

- `initialize_system_startup`: Clears chip memory from address an address to an address, opens the graphics library and installs a custom copier list, then checks CIAA port A bit 6 for a disk in drive.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address (7 times in a row), then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then jumps to another point in the code.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
