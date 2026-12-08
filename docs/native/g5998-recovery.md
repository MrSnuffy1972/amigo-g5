# Game 5998 (Quartz (1989)(Firebird)[cr FLT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05998). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (7 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 8 of 8 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 266 of 266 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 912 |
| data | 286729 |
| padding | 615 |
| unused | 612864 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Quartz (1989)(Firebird)[cr FLT].adf:quartz.flt | 2 | 212 | 16 |
| Quartz (1989)(Firebird)[cr FLT].adf:bootblock | 1 | 54 | 1 |

## Cases handled

- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address
- Quartz (1989)(Firebird)[cr FLT]/Quartz (1989)(Firebird)[cr FLT].adf:quartz.flt: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Quartz (1989)(Firebird)[cr FLT].adf:quartz.flt

- `initialize_copler_and_scan_rom`: Opens the graphics library, copies a copler program from a global variable into chip RAM via a byte loop, enables DMA, and sets the coprocessor jump register.
- `copy_copler_and_enable_dma`: Copies 145 bytes from a global variable at address 730 to chip RAM at a fixed address using a byte loop, then sets the COP1 jump high register to point to that address, triggers the COP1 jump, enables DMA channels via DMACON with bit 15 set, and enables interrupts via INTENA with bit 15 set.
- `frag_lea_clr_bsr_movem_rts`: Short code fragment that loads the address of a fixed memory address into a5, then clears d0, then loads the address of a fixed memory address into a1, then calls another routine, then copies several registers to or from memory, then returns.
- `frag_movea_move_adda_rts`: Short code fragment that copies a1 to a2, then copies the memory at a5 (advancing a5) to d0, then adds d0 to a2, then returns.
- `parse_chunk_from_descriptor`: Reads a byte from a pointer in the structure at a6 and combines it with the high byte of a base address to form a full pointer; loops calling a helper routine that advances through memory while the byte equals -1.
- `scan_rom_tags_and_copy_code`: Scans ROM at a fixed address in 2-byte steps looking for the tag value a fixed address followed by a fixed address; when found, it subtracts 32 from the pointer and stores the result into a global variable, then returns.
- `decode_data_with_vsync_read`: Loads a pointer from chip RAM at 768 plus an offset from a global variable, reads two 32-bit values from it into a2 and d0, then copies the byte at hardware register VHPOSR (a fixed address) to custom register 385.
- `extract_bits_into_output_buffer`: Calls a helper routine with d1 set to 4, adjusts d2 by adding 7 then subtracting 1, sets d1 to 7, shifts d0 right by 1 and branches if zero to another decoding section.
- `decode_bitstream_into_output_buffer`: Reads a 32-bit value from memory at a0, sets the extend flag via CCR write of 16, then loops d1 times rotating right through extend to extract bits into d3.
- `frag_moveq_bsr_addq_move_bra`: Short code fragment that loads 2 into d1, then calls another routine, then adds 7 to d2, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_lsr_bne_bsr_bcs_bra`: Short code fragment that loads 8 into d1, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then jumps to another point in the code.
- `decompress_run_length_encoded_data`: Reads a 32-bit value from memory pointed to by a0, tests bits by shifting right and branching on carry or zero to decide between literal bytes and run-length copies.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `refill_bits_backward_until_count`: Repeatedly refills a bit register from the longword before the source pointer and shifts bits out, returning when a count runs out.

### Quartz (1989)(Firebird)[cr FLT].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
