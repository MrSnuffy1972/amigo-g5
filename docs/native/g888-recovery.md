# Game 888 (international karate + (1988)(system 3)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00888). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 8 of 8 named (0 author symbols), 8 of 8 described (1 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 90 of 90 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 362496 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 506 of 506 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 442 |
| data | 253956 |
| padding | 1090 |
| unused | 645632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| International Karate + (1988)(System 3).adf:add21k | 2 | 26 | 1 |
| International Karate + (1988)(System 3).adf:IK | 1 | 98 | 5 |
| International Karate + (1988)(System 3).adf:bootblock | 1 | 10 | 1 |
| International Karate + (1988)(System 3).adf:IK#unpacked | 1 | 372 | 1 |

## Cases handled

- 78 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- international karate + (1988)(system 3)/International Karate + (1988)(System 3).adf:IK: crunched executable unpacked with ancient scan (BK: ByteKiller, 234948 -> 362496 bytes), 139 of 139 windows confirmed in reference RAM, loaded at an address: recovered as u3
- international karate + (1988)(system 3)/International Karate + (1988)(System 3).adf:IK: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 362496 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### International Karate + (1988)(System 3).adf:add21k

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### International Karate + (1988)(System 3).adf:IK

- `store_next_routine_address`: Loads the address of the next routine into a register and stores it into a global variable at offset 32, then falls through into the following routine.
- `install_interrupt_vector`: Disables interrupts and DMA channels, then copies a jump vector from a table into the interrupt vector table before jumping to the copied entry point.
- `init_vector_and_dispatch_bits`: Fills a memory region with longwords in a loop, then processes a jump vector by computing checksums and branching to the bit reader with different counts depending on the results.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### International Karate + (1988)(System 3).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### International Karate + (1988)(System 3).adf:IK#unpacked

- `fill_with_nops`: Fills a region of memory with no-operation instructions and ends with a jump to a fixed address.
