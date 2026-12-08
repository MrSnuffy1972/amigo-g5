# Game 6396 (pipe dream (1989)(lucasfilm games)[cr trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06396). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906928 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 39 of 39 named (0 author symbols), 39 of 39 described (15 by rule, 18 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 257 of 257 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 490 of 490 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 364 |
| code | 1734 |
| data | 190466 |
| padding | 636 |
| unused | 713728 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf:pidream.exe | 2 | 139 | 12 |
| Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 266 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 3 |
| logged disk load from Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf | 1 | 17 | 2 |

## Cases handled

- runtime segment an address (play-lgpwide): 208 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- pipe dream (1989)(lucasfilm games)[cr trilogy]/Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf: 6 executed PCs whose RAM was overwritten before any snapshot match its bytes 452672-452784: recovered as a unit run at an address
- pipe dream (1989)(lucasfilm games)[cr trilogy]/Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf: 1 logged loads cover 0 bytes of the image
- pipe dream (1989)(lucasfilm games)[cr trilogy]/Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf:pidream.exe: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf:pidream.exe

- `enable_dma_interrupts_copy_table`: Enables all DMA channels and interrupts by writing 32767 to the custom DMACON and INTENA registers, then copies a small table of 38 bytes from a PC-relative source to a fixed low-memory destination.
- `frag_lea_move_addi_sub_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then copies a0 to d0, then adds an address to d0, then subtracts a0 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 1 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `decompress_pipe_dream_data`: Reads VPOSR and writes its low 12 bits to COLOR00, then decodes Huffman-coded symbols from a bitstream using a table loaded via PC-relative addressing offset by a fixed address.
- `decode_huffman_bitstream_chunk`: Calls another routine four times to read Huffman-coded symbols from a bitstream, accumulating seven bits per iteration into a 32-bit register via rotate-left through carry, then stores the resulting byte at the address pointed to by a2 with a pre-decrement and loops over an outer counter in d2.
- `decode_huffman_bitstream`: Reads bits one at a time from a bitstream pointed to by a0, decoding Huffman-coded symbols using a tree-walking loop that shifts a 32-bit register and combines bits into an accumulator in d3, storing decoded bytes through a2.
- `frag_moveq_bsr_addq_move_bra`: Short code fragment that loads 2 into d1, then calls another routine, then adds 7 to d2, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_lsr_bne_bsr_bcs_bra`: Short code fragment that loads 8 into d1, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then jumps to another point in the code.
- `compress_bitstream_to_buffer`: Reads bits one at a time from a 32-bit value in d0, refilling it by calling a helper routine that shifts a pointer backward through a source table and reads a new long word when the current value is exhausted.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `refill_bits_backward_until_count`: Repeatedly refills a bit register from the longword before the source pointer and shifts bits out, returning when a count runs out.

### Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_input_states`: Updates input state variables based on joystick and mouse data from CIAA_PRA, modifying bit flags in multiple global variables.
- `search_string_table_entry`: Scans a global string table starting at an absolute address, comparing each null-terminated entry against the byte in d0.
- `frag_move_clr_sf_rts`: Short code fragment that copies 15 to the memory at an offset from a6, then copies 1920 to the memory at an offset from a6, then copies 19806 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 64 to the memory at an offset from a6 (4 times in a row), then returns.
- `frag_movem_lea_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then loads the address of a fixed memory address into a1, then loads 1 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_moveq_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads 2 into d0, then calls another routine, then loads the address of a fixed memory address into a1, then loads 3 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `update_bit_field`: Computes a bitmask from the bit position in d0, stores the shifted value into two word-sized fields of the structure pointed to by a6 (offsets 154 and 150), writes a byte constant to the address in a1, then copies a pointer and a word from the buffer in a0 into a slot at offset 160 plus an index derived from d0.
- `process_data_elements`: Reads two words from the structure in a6, masks them with 1920, and stores the result at offset 156.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_bset_rts`: Short code fragment that copies 32768 to d2, then sets bit d1 of d2, then copies d2 to the memory at an offset from a6, then returns.
- `frag_cmp_bge_lea_move_lsl_rts`: Short code fragment that compares d1 with 2, then branches if the comparison was greater or equal, then loads the address of the memory at an offset from a6 into a0, then copies d1 to d2, then shifts d2 left by 4, then copies 20210 to an indexed entry from a0, then returns.
- `frag_addq_rts`: Short code fragment that adds 4 to an indexed entry from a0, then returns.
- `frag_moveq_bset_move_lsl_rts_tst_bne`: Short code fragment that loads 0 into d2, then sets bit d1 of d2, then copies d2 to the memory at an offset from a6, then shifts d2 left by 7, then copies d2 to the memory at an offset from a6, then returns, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_display_structure`: Checks a global flag and returns if already set; otherwise sets the flag, writes initial values to several word fields in the structure at a6 (offsets 154, 150, 168, 184, 200, 216), runs a 500-iteration delay loop, then loads four pointer-and-word pairs from global data tables into consecutive slots starting at offset 160 of the structure.
- `move_and_shift_data`: Masks a word at offset 30 of the structure in a6 with 1920 and stores it at offset 156.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `raise_priority_and_trap`: Loads the address of a global variable at offset 38 into a0, stores that pointer into a global variable at offset 128, then executes a trap instruction to invoke the supervisor handler.
- `reset_dma_and_jump`: Raises the processor interrupt priority, zeroes all eight data registers, writes 32767 to the DMA control register and clears eight consecutive audio channel registers via a movem store, then computes an address by adding 36136 to a local routine's address and jumps to it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_cmpa_blt_jmp`: Short code fragment that loads the address of a fixed memory address into a2, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a0 with a1, then branches if the comparison was less, then jumps to another point in the code.
- `copy_bytes_to_chip_ram`: Copies bytes from the buffer in a0 to address 256 (chip RAM) in a loop controlled by a counter derived from the difference between a constant and a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `boot_chip_ram_loader`: Disables DMA and interrupts by writing 32767 to DMACON and INTENA, then copies 38 bytes from a local code table to chip RAM at address 32512.
- `copy_bytes_with_bit_strobe`: Copies bytes from the source in a0 to chip RAM address 256 for a count derived by subtracting a0 from a constant, incrementing the custom hardware register at offset 181 (bit-strobe) after each byte.
- `frag_lea_adda_movea_tst`: Short code fragment that loads the address of a location in the code into a0, then adds a location in the code to a0, then copies an address to a1, then copies the memory just below a0 (moving a0 down) to a2, then adds a1 to a2, then tests the memory just below a0 (moving a0 down).

### logged disk load from Pipe Dream (1989)(LucasFilm Games)[cr Trilogy].adf

- `boot_chip_ram_loader_alt`: Sets the stack pointer to a fixed address and copies 38 bytes from a local code table to chip RAM at address 32512.
- `copy_bytes_with_bit_strobe_alt`: Copies bytes from the source in a0 to chip RAM address 256 for a count derived by subtracting a0 from a constant, incrementing the custom hardware register at offset 181 after each byte transfer.
