# Game 5010 (Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05010). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9015970 top-level bytes in 27 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 26 raw-word lines |
| Functions named and described | pass, 40 of 40 named (0 author symbols), 40 of 40 described (12 by rule, 24 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 699 of 700 (99.86%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1334 of 1387 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 44812 |
| code | 4852 |
| data | 6803926 |
| padding | 1740 |
| unused | 2160640 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf:bootblock | 1 | 27 | 1 |
| Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf:bootblock | 1 | 27 | 1 |
| logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf boot-block load | 1 | 116 | 2 |
| logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf boot-block load | 1 | 116 | 2 |
| logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf boot-block load | 1 | 116 | 2 |
| logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf boot-block load | 1 | 116 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 221 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 181 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 31 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 134 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 89 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |

## Cases handled

- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1313 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 02 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1246 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 03 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1337 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 04 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1406 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 05 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1185 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 06 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1314 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 07 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 914 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1565 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 09 of 10)[cr PSG].adf: custom-format (non-DOS) disk, 1322 non-empty blocks: matched against track-loaded segments
- rise of the robots (1994)(mirage - time warner)[1365](disk 10 of 10)/Rise of the Robots (1994)(Mirage - Time Warner)[1365](Disk 10 of 10).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf: the boot block reads 18944 bytes from disk offset 654848 to an address (found statically); recovered as a unit
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf: the boot block reads 4096 bytes from disk offset 650752 to an address (found statically); recovered as a unit
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf: the boot block reads 18944 bytes from disk offset 783872 to an address (found statically); recovered as a unit
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf: the boot block reads 4096 bytes from disk offset 779776 to an address (found statically); recovered as a unit
- 700 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 15 first-run image unit(s) in 1 version group(s); 1834 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf: 2 logged loads cover 23040 bytes of the image
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.41)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 02 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.13)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 03 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.14)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 04 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.13)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 05 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.29)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 06 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.16)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 07 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.31)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf: 2 logged loads cover 23040 bytes of the image
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.07)
- Rise of the Robots (1994)(Mirage - Time Warner)[cr PSG]/Rise of the Robots (1994)(Mirage - Time Warner)(Disk 09 of 10)[cr PSG].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.26)
- rise of the robots (1994)(mirage - time warner)[1365](disk 10 of 10)/Rise of the Robots (1994)(Mirage - Time Warner)[1365](Disk 10 of 10).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 144 bytes, added as run-time units
- 9 packed track region(s), 5889536 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf:bootblock

- `load_and_jump_chip_code`: Allocates a 61440-byte absolute memory block via AllocAbs, then loads two chip-RAM segments using DoIO: the first at offset a fixed address with length 18944 and the second at offset a fixed address with length 4096, both targeting address a fixed address.

### Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf:bootblock

- `load_and_jump_chip_code_alt`: Allocates a 61440-byte absolute memory block via AllocAbs, then loads two chip-RAM segments using DoIO: the first at offset a fixed address with length 18944 and the second at offset a fixed address with length 4096, both targeting address a fixed address.

### logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf boot-block load

- `frag_subq_bne_moveq_move_lsr_swap_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns, then shifts d6 right by 1, then returns.
- `mask_word_with_bit_table_lookup`: Copies d6 to d0, then shifts d6 right by the count in d1.

### logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 01 of 10)[cr PSG].adf boot-block load

- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `mask_word_with_bit_table_lookup_2`: Copies d6 to d0, shifts d6 right by the count in d1, decrements d7 by d1, and loops back while still positive.

### logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf boot-block load

- `select_half_or_input_word_2`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `mask_word_with_bit_table_lookup_3`: Copies d6 to d0, shifts d6 right by the count in d1, decrements d7 by d1, and loops back while still positive.

### logged disk load from Rise of the Robots (1994)(Mirage - Time Warner)(Disk 08 of 10)[cr PSG].adf boot-block load

- `select_half_or_input_word_3`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `mask_word_with_bit_table_lookup_4`: Copies d6 to d0, shifts d6 right by the count in d1, decrements d7 by d1, and loops back while still positive.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_event_by_type_code`: Calls a subroutine, then tests a global flag; if nonzero it branches away.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_blitter_interrupt_request`: Saves all registers, clears the blitter interrupt bit (bit 5) in INTREQ, calls two subroutines and a third routine.
- `handle_vertical_blank_interrupt`: Reads INTREQR and tests bit 4; if set it calls a routine through a global function pointer and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then calls the routine whose address is in a0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `compute_nibble_differences`: Copies an array of 16-bit source words (pointed to by a0) and a parallel array (pointed to by a1) into temporary buffers, then for each element extracts three 4-bit nibbles from both arrays, computes the signed difference per nibble pair, and writes either plus or minus 256 into a velocity table when the difference is nonzero.
- `mix_nibble_pairs_with_carry_table`: Loops over a count of words, comparing each 4-bit nibble of a source word against the corresponding nibble of a second word; when they differ, it adds a value from a delta table to a carry byte, stores the low 4 bits of that sum into the matching nibble of the destination word, and clears the carry byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `toggle_flag_and_check_globals`: Complements a byte at a global address, then tests bit 0 of another global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_two_signed_bytes_flags`: Saves registers d0-d3, a0-a1, a5-a6 on the stack, then loads a byte from one global variable into d0, masks it to 8 bits, and tests whether it is non-negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_bne_bra_ori_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then branches if the last result was not zero, then jumps to another point in the code, then merges 0 into d0 (2 times in a row), then loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_dosio_header_dispatch`: Stores an argument pointer into a global, calls another routine, and if that call returns zero it checks whether the data at the stored pointer begins with the four-byte identifier for a DOS driver.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_dosio_header_compute_offset`: Checks whether a global pointer contains the four-byte identifier for a DOS driver at offset 0.
- `frag_movem_addq_cmpi_beq_move_rts`: Short code fragment that restores saved registers from the stack, then adds 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 2 to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `compare_global_word_to_pointer`: Tests a global long variable; if it is zero, the routine returns immediately.
- `increment_global_by_two_conditional`: Compares two global variables; if the first is less than or equal to the second, it returns immediately with d0 unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies a0 to a fixed memory address, then returns.
- `swap_globals_write_blitter_registers`: Swaps two consecutive long globals at offsets 1876 and 1880, then writes the swapped value as eight 16-bit words to chip registers starting at 20510 through 20546 in steps of 8 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_vertical_blank_check_inputs`: Waits in a loop until bits 8 through 15 of the VHPOSR register equal 65280, then tests bits 7 and 6 of CIAA_PRA; if both are set and a global flag is zero, it calls three subroutines, checks a byte against a threshold, increments a counter, and sets a done flag when that counter matches a target value.
- `call_function_pointer_clear_flag`: Tests a global variable; if nonzero, it returns immediately.
- `increment_counter_and_dispatch`: Calls another routine, increments a global counter by one, then tests a toggle byte; if set it writes two different 16-bit constants to four word-sized globals, otherwise it indexes into a function-pointer table using a global index scaled by four and calls the selected handler.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_ciaa_port_and_dispatch`: Loops reading the CIAA PRA register, waiting until bits 6 and 7 are both set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_big_endian_word_and_store`: Reads four bytes sequentially from the buffer pointed to by a0, shifting each into d0 to assemble a 32-bit big-endian value.
- `frag_move_rts_2`: Short code fragment that copies a0 to a fixed memory address, then copies 0 to a fixed memory address, then copies 4 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_3`: Short code fragment that copies the memory at a0 (advancing a0) to a fixed memory address, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then copies d1 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_subsystem_after_load`: Checks whether a global flag at offset 302 is nonzero and exits if so.
- `frag_lea_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 255 into d0, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
