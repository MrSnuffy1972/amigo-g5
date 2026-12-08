# Game 5920 (Amiga Encounter (1991)(Novagen)[cr SR]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05920). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901264 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 11 of 11 named (0 author symbols), 11 of 11 described (5 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 101 of 101 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 435504 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 135 of 135 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 33000 |
| code | 432 |
| data | 483623 |
| padding | 1745 |
| unused | 382464 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Amiga Encounter (1991)(Novagen)[cr SR].adf:SKIDDY | 2 | 24 | 4 |
| Amiga Encounter (1991)(Novagen)[cr SR].adf:SR_ENCOUNTER | 2 | 79 | 3 |
| Amiga Encounter (1991)(Novagen)[cr SR].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| Amiga Encounter (1991)(Novagen)[cr SR].adf:an address (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 23 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Amiga Encounter (1991)(Novagen)[cr SR]/Amiga Encounter (1991)(Novagen)[cr SR].adf:SR_ENCOUNTER: ByteKiller 2.0 (xfd) stream found by ancient scan (2184 -> 20480 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- Amiga Encounter (1991)(Novagen)[cr SR]/Amiga Encounter (1991)(Novagen)[cr SR].adf:an address: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 435504 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Amiga Encounter (1991)(Novagen)[cr SR].adf:SKIDDY

- `frag_jsr_beq_movea_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then copies 140 to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `frag_movea_lea_jsr_move_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Amiga Encounter (1991)(Novagen)[cr SR].adf:SR_ENCOUNTER

- `unpack_bit_buffer_to_chip`: Decodes a packed bitstream into chip memory starting at address a fixed address, using two helper routines: one refills the bit buffer from the previous longword of the packed stream and folds it into a running checksum, and the other collects a specified number of bits into D2.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Amiga Encounter (1991)(Novagen)[cr SR].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `disable_dma_and_trap`: Disables all DMA channels by writing 32767 to the COP1 jump register, then loads a pointer from a global variable into a0 and writes it to the blitter A pointers register, clears the blitter control register, loads another address into a0 and stores it to a global variable at offset 128, then executes a trap instruction.
- `frag_move_rte_movea_lea_moveq`: Short code fragment that copies 9984 to the top of the stack, then returns from the exception, then copies 9984 to the status register, then copies an address to a7, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads 0 into d0.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 2048 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
