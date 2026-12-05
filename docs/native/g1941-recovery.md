# Game 1941 (kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01941). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902112 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (5 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 140 of 140 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 382 of 382 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 92478 |
| code | 1410 |
| data | 762410 |
| padding | 758 |
| unused | 45056 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf:bootblock | 1 | 54 | 4 |
| logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf boot-block load | 1 | 16 | 0 |
| logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf boot-block load | 1 | 88 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 215 | 9 |

## Cases handled

- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: custom-format (non-DOS) disk, 1670 non-empty blocks: matched against track-loaded segments
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: the boot block reads 20992 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: the boot block reads 73728 bytes from disk offset 811008 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: 2 logged loads cover 94720 bytes of the image
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.031, entropy 2.53)
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: blocks 153-168 (bytes 78336-86528) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.14)
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: blocks 220-1583 (bytes 112640-811008) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.99)
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][f abandon]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf: blocks 1728-1759 (bytes 884736-901120) outside the filesystem hold data, not code (opcode density 0.054, entropy 5.86)
- 1 packed track region(s), 36864 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf:bootblock

- `boot_alloc_absolute_and_io`: Boot block that calls the exec library to allocate memory at a fixed address and to run an I/O request through DoIO, and writes the colour, DMA and interrupt control registers.
- `copy_global_longwords_fixed`: Copies longwords in a counted loop from a global data area to a fixed low memory address, then calls one other routine.
- `save_registers_to_globals`: Stores the data and address register contents into fixed global memory locations, loads a fixed value into a global variable, and writes the DMA control register.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.

### logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][f Abandon].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `execute_repeated_calls`: Calls a routine through a pointer in a structure 50 times in a loop, provided the called routine returns a non-zero value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_state`: Calls a function through a global pointer, updates that pointer with a value derived from bitwise operations on a memory location, and performs multiple lookups in a table based on bits from hardware registers to determine a final value.
- `update_pointer_arithmetic`: Calculates a new pointer address based on a global variable and updates two consecutive word-sized values in memory using bitwise shifts and additions.
- `clear_keyboard_buffer`: Clears a 16-bit value and a 32-bit value in global variables, then writes specific values to CIA registers to manage keyboard input, including setting a serial data register and interrupt control registers.
- `frag_move_bsr_beq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_beq_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads 255 into d0, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `lookup_table_access`: Accesses a lookup table using a computed index and combines the result with data from another table based on status bits.
- `keyboard_input_handler`: Reads keyboard input from a hardware register, processes the input to determine bit positions, updates global state variables, and calls another routine to compute a value based on the input.
- `shift_and_combine_bits`: Extracts bits from two different global variables and performs a series of shifts and rotations to combine them into a single value using a table.
