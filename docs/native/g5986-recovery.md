# Game 5986 (Sentinel, The (1987)(Firebird)[cr Defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05986). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 11 of 11 named (0 author symbols), 11 of 11 described (6 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 42 of 42 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 224 of 224 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 746 |
| data | 94763 |
| padding | 747 |
| unused | 804864 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Sentinel, The (1987)(Firebird)[cr Defjam].adf:Sentinel | 1 | 206 | 10 |
| Sentinel, The (1987)(Firebird)[cr Defjam].adf:bootblock | 1 | 18 | 1 |

## Cases handled

- Sentinel, The (1987)(Firebird)[cr Defjam]/Sentinel, The (1987)(Firebird)[cr Defjam].adf:Sentinel: Il Scuro/Defjam Compacted (xfd) stream found by ancient scan (86596 -> 331776 bytes) but only 0 of 60 sampled windows are in reference RAM: not used
- Sentinel, The (1987)(Firebird)[cr Defjam]/Sentinel, The (1987)(Firebird)[cr Defjam].adf:Sentinel: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Sentinel, The (1987)(Firebird)[cr Defjam].adf:Sentinel

- `setup_and_start`: Initializes the system by calling the graphics initialization routine, setting interrupt and DMA control registers to enable interrupts and DMA channels, and preparing a jump target address.
- `reconstruct_bitstream_from_packed_data`: This routine processes a stream of packed data by extracting bits through repeated right-shifting and bitwise operations.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.
- `initialize_graphics`: Copies data from a table to memory addresses starting at a fixed address, sets up DMA control, and configures display registers.
- `frag_bsr_move_jmp`: Short code fragment that calls another routine, then copies 49184 to a fixed memory address, then copies 33056 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_cmpi_beq_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then compares the memory at a2 with 178, then branches if the last result was zero, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_addq_cmpi_bne_rts`: Short code fragment that adds 1 to a2, then compares the memory at a2 with 1, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_move_addq_bra`: Short code fragment that compares the memory at a2 with 0, then branches if the last result was not zero, then copies 178 to the memory at a3 (advancing a3), then adds 1 to a2, then jumps to another point in the code.
- `frag_move_subq_bne_addq_bra`: Short code fragment that copies a2 to a fixed memory address, then copies the memory at a2 (advancing a2) to d7, then copies the memory at a2 to the memory at a3 (advancing a3), then subtracts 1 from d7, then branches if the last result was not zero, then adds 1 to a2, then jumps to another point in the code.

### Sentinel, The (1987)(Firebird)[cr Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
