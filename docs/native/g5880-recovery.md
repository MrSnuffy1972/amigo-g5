# Game 5880 (Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05880). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (8 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 14 of 14 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 471 of 471 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1299 |
| code | 2054 |
| data | 1634019 |
| padding | 4 |
| unused | 164864 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf:bootblock | 1 | 8 | 1 |
| Altered Beast (1989)(Activision)(Disk 2 of 2).adf:bootblock | 1 | 107 | 3 |
| logged disk load from Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf boot-block load | 1 | 356 | 15 |

## Cases handled

- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: custom-format (non-DOS) disk, 1614 non-empty blocks: matched against track-loaded segments
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1580 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 840 of the 1404 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E73) A7=an address (A7)=an address, slid to exec.library -an address): 1379 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: the boot block reads 8192 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 120730 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120730 PCs the canonical run never executed (not a prefix of it)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: 1 logged loads cover 8192 bytes of the image
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 18-654 (bytes 9216-335360) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.51)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 663-663 (bytes 339456-339968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 666-976 (bytes 340992-500224) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.20)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 978-1123 (bytes 500736-575488) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.42)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 1126-1174 (bytes 576512-601600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.54)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 1177-1448 (bytes 602624-741888) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.58)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 1451-1529 (bytes 742912-783360) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.85)
- Altered Beast (1989)(Activision)[cr QTX][h SGT][t +1 Avenger]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf: blocks 1654-1656 (bytes 846848-848384) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.16)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 22-379 (bytes 11264-194560) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.71)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 381-426 (bytes 195072-218624) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.67)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 430-449 (bytes 220160-230400) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.51)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 452-466 (bytes 231424-239104) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.56)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 500-654 (bytes 256000-335360) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.55)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 663-663 (bytes 339456-339968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 666-1006 (bytes 340992-515584) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.93)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1009-1447 (bytes 516608-741376) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.78)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1450-1607 (bytes 742400-823296) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.62)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1609-1625 (bytes 823808-832512) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.09)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1627-1656 (bytes 833024-848384) outside the filesystem hold data, not code (opcode density 0.020, entropy 4.65)
- 1 packed track region(s), 51200 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf:bootblock

- `frag_movem_move_jsr_jmp`: Short code fragment that saves registers on the stack, then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies 8192 to the memory at an offset from a1, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.

### Altered Beast (1989)(Activision)(Disk 2 of 2).adf:bootblock

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `serial_port_command_dispatch_loop`: In an infinite loop, reads a command byte via serial transfer from CIA port A (data direction register set to 194) and dispatches on it: for the read command it receives bytes into a buffer, for the write command it sends bytes out through port B after toggling the control line handshake, for the fourth known command it transfers four bytes, and for the default command it reads a function pointer and jumps to it.
- `transfer_data_via_serial_port`: Reads and writes bytes through a data port register, toggling control lines to synchronize.

### logged disk load from Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h SGT][t +1 Avenger].adf boot-block load

- `frag_cmpi_beq_move_trap`: Short code fragment that compares a fixed memory address with 4883, then branches if the last result was zero, then copies 4883 to a fixed memory address, then copies 16384 to a fixed memory address, then copies an address to a fixed memory address, then raises software trap 13.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_disk_and_copy_table`: Fills an IORequest structure in a1 with command values and issues a disk read via DoIO, retrying while the error byte at offset 31 is nonzero.
- `frag_lea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `read_mouse_port_and_countdown`: Saves all registers, reads JOY0DAT, masks and shifts right by 4 to extract mouse movement data, stores it in a global word, compares it against 1900, clears the POTGO register at offset 54 of CIAA, and if a countdown variable is nonzero decrements it before branching onward.
- `frag_cmpi_blt_clr_beq_addq_jsr_movem_jm`: Short code fragment that compares a fixed memory address with 180, then branches if the comparison was less, then clears a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `init_sprite_slot_table`: Clears fifty-seven 12-byte entries starting at a fixed base, writing zero at each entry's first word and 3264 at offset ten.
- `poll_buttons_and_dispatch_input`: Checks a global state value; if not 1 it clears a flag word, tests bit 6 of CIAA_PRA for a fire button and bit 10 of POTGOR for another button, setting corresponding bits in the flag.
- `update_display_counter_digits`: Checks a global state value; when it equals 3 it toggles a bit in a flag structure, increments or decrements a counter variable clamped between 0 and 6, converts the counter to two ASCII digit characters (space-padded for single digits), and calls two library functions through a pointer table to write text to screen.
- `fill_coordinate_pair_table`: Writes pairs of 16-bit values into a table starting at a global address, using two loops of 15 iterations each.
- `load_text_rows_and_cycle_state`: Calls two library functions through a pointer table six times, each time copying 50 bytes from a source table into a temporary buffer and then writing 20 bytes to screen.
- `clear_and_copy_word_blocks`: Clears 136 words at 12-byte intervals starting from an offset in a global pointer.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 7 to d0, then copies a1 to the memory at a0 (advancing a0), then adds 4 to a1, then loops back while counting down d0, then returns.
- `count_runs_in_byte_buffer`: Scans a byte buffer starting at a global address, counting consecutive non-terminator bytes.
