# Game 5080 (Xenophobe (1989)(MicroStyle)[cr HZ]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05080). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1803376 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 9 of 9 named (0 author symbols), 9 of 9 described (3 by rule, 6 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 70 of 70 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 201 of 201 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 388 |
| code | 798 |
| data | 1393102 |
| unused | 409088 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr HZ].adf:bootblock | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 186 | 8 |

## Cases handled

- Xenophobe (1989)(MicroStyle)[cr HZ]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr HZ].adf: custom-format (non-DOS) disk, 977 non-empty blocks: matched against track-loaded segments
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 70 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Xenophobe (1989)(MicroStyle)[cr HZ]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr HZ].adf: blocks 880-1748 (bytes 450560-895488) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.99)
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.72)
- 2 packed track region(s), 945152 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr HZ].adf:bootblock

- `load_and_jump_to_code`: Disables DMA, loads a code block via the Exec library, saves all registers, jumps to the loaded code at address a fixed address, restores registers, re-enables DMA with specific blitter settings, calls the Exec library again, then jumps to address a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `update_disk_motor_delay`: Takes a 16-bit value in d0; if zero it clears a global word variable, sets bits 1 and 2 of CIA PRB, then loops calling another routine while bit 4 of CIAA PRA is set.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_track_sectors`: Clears bit 2 of CIA PRB, checks a global flag at offset 137, sets motor-on via PRB if needed, then programs DMA and disk registers (DSKPTH to a buffer at a fixed address, DSKLEN with command 39105) and polls INTREQR for the disk-data interrupt bit.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
- `install_coprocessor_and_enable_dma`: Stores a value 62494 into a global word, writes 7 to another global byte, sets COP1LCH to point at a coprocessor instruction list in chip memory at a fixed address, triggers the coprocessor jump by reading COPJMP1, enables DMA channels by writing 33664 to DMACON, then disables all DMA except bit 5 by writing 32.
