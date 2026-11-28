# Game 1945 (kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01945). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902112 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 24 of 24 named (0 author symbols), 24 of 24 described (12 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 131 of 131 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 509 of 509 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 60150 |
| code | 1828 |
| data | 840134 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf:bootblock | 1 | 78 | 1 |
| logged disk load from Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf boot-block load | 1 | 134 | 2 |
| logged disk load from Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf boot-block load | 1 | 129 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 211 | 7 |

## Cases handled

- kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]/Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]/Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf: the boot block reads 31744 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]/Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf: the boot block reads 31744 bytes from disk offset 78848 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]/Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf: 2 logged loads cover 63488 bytes of the image
- kick off 2 - the final whistle v1.8e (1991)(anco)[f popcorn]/Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.039, entropy 3.30)
- 2 packed track region(s), 836096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf:bootblock

- `boot_alloc_absolute_and_io`: Boot block that calls the exec library to allocate memory at a fixed address and to run an I/O request through DoIO, and writes the colour, DMA and interrupt control registers.

### logged disk load from Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf boot-block load

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.
- `read_backward_bit_stream`: Loops over a count, refilling an eight-bit counter from a byte read backwards through a pointer, and stores each fetched byte in a global variable.

### logged disk load from Kick Off 2 - The Final Whistle v1.8e (1991)(Anco)[f Popcorn].adf boot-block load

- `process_data_loop`: Contains a loop that processes data in memory using indexed addressing and calls other routines.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_store_color`: Shifts bits in a register while reading bytes from a memory buffer and stores the result to a color register, repeating eight times before returning.
- `copy_and_process_data`: Calls another routine and branches if the result is zero.
- `frag_lea_bsr_bne_moveq_bra`: Short code fragment that loads the address of a location in the code into a4, then loads the address of a location in the code into a5, then calls another routine, then branches if the last result was not zero, then loads 3 into d4, then jumps to another point in the code.
- `frag_moveq_bsr_addq_cmpi_blt_bne_bra`: Short code fragment that loads 1 into d0, then calls another routine, then adds 4 to d5, then compares d5 with 6, then branches if the comparison was less, then branches if the last result was not zero, then loads 1 into d0, then calls another routine, then adds 6 to d5, then jumps to another point in the code.
- `update_and_branch`: Loads an immediate value into d0, calls another routine, adds a byte to d5, compares d5 with immediate values, and branches based on equality or inequality.
- `frag_moveq_bsr_addi_move_bra`: Short code fragment that loads 8 into d0, then calls another routine, then adds 72 to d5, then copies d5 to d4, then jumps to another point in the code.
- `compare_and_store_byte`: Loads addresses from memory into a2, then loads addresses from memory into a1 and a0.
- `frag_move_clr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then clears d1, then jumps to another point in the code.
- `frag_move_cmpi_beq_dbra_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then compares d0 with 1, then branches if the last result was zero, then copies the memory just below a0 (moving a0 down) to d1, then copies d1 to the memory just below a1 (moving a1 down), then loops back while counting down d0, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `execute_repeated_calls`: Calls a routine through a pointer in a structure 50 times in a loop, provided the called routine returns a non-zero value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `process_input_state`: Calls a function through a global pointer, updates that pointer with a value derived from bitwise operations on a memory location, and performs multiple lookups in a table based on bits from hardware registers to determine a final value.
- `frag_move_beq_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads 255 into d0, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `lookup_table_access`: Accesses a lookup table using a computed index and combines the result with data from another table based on status bits.
- `keyboard_input_handler`: Reads keyboard input from a hardware register, processes the input to determine bit positions, updates global state variables, and calls another routine to compute a value based on the input.
- `shift_and_combine_bits`: Extracts bits from two different global variables and performs a series of shifts and rotations to combine them into a single value using a table.
