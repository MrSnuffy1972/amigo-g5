# Game 1940 (kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01940). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902112 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 15 of 15 named (0 author symbols), 15 of 15 described (3 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 131 of 131 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 276 of 276 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1142 |
| data | 855914 |
| unused | 45056 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][a].adf:bootblock | 1 | 52 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 215 | 9 |

## Cases handled

- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][a]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][a].adf: custom-format (non-DOS) disk, 1670 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][a]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][a].adf: blocks 153-168 (bytes 78336-86528) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.14)
- kick off 2 - return to europe v2.1e (1991)(anco)[cr qtx][a]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][a].adf: blocks 220-1759 (bytes 112640-901120) outside the filesystem hold data, not code (opcode density 0.012, entropy 7.04)
- 1 packed track region(s), 58368 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr QTX][a].adf:bootblock

- `boot_alloc_absolute_and_io`: Boot block that calls the exec library to allocate memory at a fixed address and to run an I/O request through DoIO, and writes the colour, DMA and interrupt control registers.
- `forward_call_to_one_routine`: Eleven-instruction boot block routine reached through an address-taken reference from one caller, which makes one call to another routine.
- `write_dma_control_register`: Five-instruction boot block routine reached through an address-taken reference from one caller, which writes the DMA control register.
- `set_structure_fields_via_library`: Six-instruction routine that makes two calls through a library base at offset minus 456 and, between them, stores three constant values into a structure at offsets 36, 40 and 44 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_word`: Tests a 16-bit word at an offset of minus 6296 from a pointer in a6 and loops until the value is zero, otherwise it returns.
- `loop_until_zero`: Repeatedly calls a routine through a pointer in a4 until it returns zero, then returns the last value from that routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_state`: Calls a function through a global pointer, updates that pointer with a value derived from bitwise operations on a memory location, and performs multiple lookups in a table based on bits from hardware registers to determine a final value.
- `update_pointer_arithmetic`: Calculates a new pointer address based on a global variable and updates two consecutive word-sized values in memory using bitwise shifts and additions.
- `reset_keyboard_interrupt_state`: Reads a byte from the keyboard serial data register into a global variable, clears two adjacent global variables, and updates the interrupt enable and request registers before calling the keyboard input handler and returning.
- `frag_move_bsr_beq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_beq_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads 255 into d0, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `lookup_table_access`: Accesses a lookup table using a computed index and combines the result with data from another table based on status bits.
- `keyboard_input_handler`: Reads keyboard input from a hardware register, processes the input to determine bit positions, updates global state variables, and calls another routine to compute a value based on the input.
- `shift_and_combine_bits`: Extracts bits from two different global variables and performs a series of shifts and rotations to combine them into a single value using a table.
