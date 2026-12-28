# Game 1949 (kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01949). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902112 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 18 of 18 named (0 author symbols), 18 of 18 described (4 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 140 of 140 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 526 of 526 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 67568 |
| code | 1840 |
| data | 832702 |
| padding | 2 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf:bootblock | 1 | 55 | 3 |
| logged disk load from Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf boot-block load | 1 | 96 | 2 |
| logged disk load from Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 211 | 9 |

## Cases handled

- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: the boot block reads 5120 bytes from disk offset 896000 to an address (found statically); recovered as a unit
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: the boot block reads 31744 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: the boot block reads 31744 bytes from disk offset 78848 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: 3 logged loads cover 68608 bytes of the image
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.039, entropy 3.30)
- kick off 2 - the final whistle v1.9e (1991)(anco)[cr csl][f nemesis][a2]/Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf: blocks 216-1749 (bytes 110592-896000) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.19)
- 1 packed track region(s), 45568 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf:bootblock

- `boot_alloc_absolute_and_io`: Boot block that calls the exec library to allocate memory at a fixed address and to run an I/O request through DoIO, and writes the colour, DMA and interrupt control registers.
- `invoke_one_routine_and_return`: Four-instruction routine reached through an address-taken reference from one caller, which calls one other routine.
- `set_dma_control_bits`: Eight-instruction routine reached through an address-taken reference from one caller.

### logged disk load from Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Kick Off 2 - The Final Whistle v1.9e (1991)(Anco)[cr CSL][f Nemesis][a2].adf boot-block load

- `fetch_longword_and_shift`: Reads a longword from the address just below a pointer, stores a word combining the low byte of that longword with a register byte, and returns the longword shifted right by one with the top bit set.
- `shift_bits_with_refill`: Loops a counted number of times shifting a bit register right by one, and when the register empties it calls a refill routine to load the next value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `execute_repeated_calls`: Calls a routine through a pointer in a structure 50 times in a loop, provided the called routine returns a non-zero value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `process_input_state`: Calls a function through a global pointer, updates that pointer with a value derived from bitwise operations on a memory location, and performs multiple lookups in a table based on bits from hardware registers to determine a final value.
- `update_pointer_arithmetic`: Calculates a new pointer address based on a global variable and updates two consecutive word-sized values in memory using bitwise shifts and additions.
- `configure_serial_interrupts`: Reads the keyboard serial register value into a global variable, clears two other global variables, stores the routine's address in a global variable, sets the interrupt request to 8, writes 7f to the keyboard serial register, sets the interrupt enable register to 8008, and writes 88 to the keyboard serial register.
- `frag_move_beq_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then loads 255 into d0, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `lookup_table_access`: Accesses a lookup table using a computed index and combines the result with data from another table based on status bits.
- `keyboard_input_handler`: Reads keyboard input from a hardware register, processes the input to determine bit positions, updates global state variables, and calls another routine to compute a value based on the input.
- `shift_and_combine_bits`: Extracts bits from two different global variables and performs a series of shifts and rotations to combine them into a single value using a table.
