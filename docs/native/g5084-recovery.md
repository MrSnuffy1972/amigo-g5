# Game 5084 (Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05084). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 41 of 41 named (0 author symbols), 41 of 41 described (23 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 70 of 70 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 53760 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 550 of 550 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 11886 |
| code | 2048 |
| data | 1719051 |
| padding | 3207 |
| unused | 66048 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf:bootblock | 1 | 27 | 1 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf boot-block load | 1 | 103 | 2 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf boot-block load | 1 | 398 | 37 |
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf bytes 11264-14848 (code never loaded by a reference run) | 1 | 0 | 0 |
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf bytes 199168-246272 (code never loaded by a reference run) | 1 | 22 | 1 |
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf bytes 254976-258048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: custom-format (non-DOS) disk, 1642 non-empty blocks: matched against track-loaded segments
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: the boot block reads 11264 bytes from disk offset 428032 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: the boot block reads 5632 bytes from disk offset 439296 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: bytes 11264-14848 look like code no run loaded: recovered position-independently (load address unknown)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: bytes 199168-246272 look like code no run loaded: recovered position-independently (load address unknown)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: bytes 254976-258048 look like code no run loaded: recovered position-independently (load address unknown)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: 5 logged loads cover 70656 bytes of the image
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 30-46 (bytes 15360-24064) outside the filesystem hold data, not code (opcode density 0.054, entropy 5.42)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 539-560 (bytes 275968-287232) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.62)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 562-616 (bytes 287744-315904) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.40)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 618-627 (bytes 316416-321536) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.19)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 629-649 (bytes 322048-332800) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.33)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 651-835 (bytes 333312-428032) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.45)
- Xenophobe (1989)(MicroStyle)[cr VF][t +1 Slipstream]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf: blocks 880-1748 (bytes 450560-895488) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.99)
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.72)
- 3 never-loaded region(s), 53760 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 1058816 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf:bootblock

- `load_chip_and_copy_to_jmp`: Saves all registers, loads the Exec base from a global pointer, and programs display and DMA registers twice to set up chip memory at two different addresses, calling DoIO between each setup.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf boot-block load

- `unpack_single_byte_from_bitstream`: Pops a longword from the bitstream pointer in a0, extracts its low byte into d7 and stores that word to the output pointer in a5, then sets the extend flag via CCR and rotates d0 right by one bit before returning.
- `read_bits_and_unpack_data`: Reads d1 bits from d0 one at a time by shifting right, calling another routine when the shifted value reaches zero to refill it, and rotating each bit into d2 via extend.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf boot-block load

- `disable_interrupts_set_stack`: Disables all interrupts by writing 32767 to both the interrupt enable and interrupt request registers, sets the user stack pointer to a fixed address and the supervisor stack pointer to a fixed address, then jumps to an initialization routine at a fixed address.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 374 to d0, then copies 92952 to d7, then calls another routine, then returns.
- `decompress_and_copy_chip_data`: Calls another routine three times with different source addresses, byte counts (22, 66, and 154), and destination addresses in chip RAM, likely performing decompression or decoding.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `step_motor_and_seek_track`: Sets bit 2 of CIA port B, calls two subroutines to read disk data and obtain a track value, then divides that value by 11.
- `set_disk_bit_and_decode_loop`: Sets bit 2 of CIA port B, swaps d3, then calls another routine followed by a data decoding routine.
- `frag_clr_eori_btst_beq_bsr_bra`: Short code fragment that clears d3, then exclusive-ors 4 into a fixed memory address, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_dma_channels`: Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decode_data_block_checksum_match`: Scans a table at chip RAM address a fixed address for two consecutive words equal to 17545, then extracts and combines bits masked with 85 from bytes at offsets 2 and 6 of the matching entry, comparing the result against d3.
- `frag_clr_cmpa_bne`: Short code fragment that clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero.
- `frag_move_jmp`: Short code fragment that copies 384 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_lea_addq_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then jumps to the address in a0.
- `frag_moveq_lea_move_add_dbra_movea_rts`: Short code fragment that loads 0 into d1, then loads the address of a location in the code into a1, then copies 357 to d0, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d0, then copies d1 to a0, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_move_rol_not_dbra_rts`: Short code fragment that tests bit d0 of d0, then copies 507 to d0, then copies the memory at a6 to d1, then rotates d1 left by 2, then inverts d1, then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `frag_move_lea_jsr_nop_bsr_jmp`: Short code fragment that copies 384 to a fixed memory address, then loads the address of a fixed memory address into a7, then calls another routine, then pauses for one no-operation step (2 times in a row), then calls another routine (4 times in a row), then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `search_string_table_match`: Searches a table of 32-byte entries starting at chip RAM address a fixed address for a null-terminated string match against the buffer pointed to by a1, using byte-by-byte comparison with cmpm.
- `frag_moveq_st_bclr_rts`: Short code fragment that loads 3 into d0, then sets a fixed memory address to all ones, then clears bit d0 of a fixed memory address, then returns.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `step_motor_and_delay`: Takes a target step count in d0, clears bit 1 of CIA port B, then compares the new value against a global variable to determine direction.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `seek_and_read_disk_track`: Sets bit 2 of CIA port B to stop the disk motor, configures DMA and disk registers (DMACON, DSKLEN, DSKPTH, INTREQ) with a sync buffer at a fixed chip RAM address, then waits for an interrupt.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk buffer.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_swap_rts`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then copies 33664 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `check_disk_and_load_boot_data`: Tests bits 7 and 6 of CIAA port A; if both are set it loops back.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 65535 to d1, then pauses for one no-operation step, then loops back while counting down d1, then returns.

### Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr VF][t +1 Slipstream].adf bytes 199168-246272 (code never loaded by a reference run)

- `fill_pointer_and_offset_tables`: Begins with nine no-op instructions, then fills a table of 200 longwords starting at address 6772 with values incrementing by 200 each time.
