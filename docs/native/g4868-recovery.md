# Game 4868 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04868). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901216 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 36 of 36 named (1 author symbols), 36 of 36 described (12 by rule, 14 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 229 of 229 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1226 of 1226 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 381097 |
| code | 3962 |
| data | 433690 |
| padding | 2595 |
| unused | 79872 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:spacepic | 2 | 195 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:cls | 2 | 20 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:wait | 2 | 392 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `clear_chip_memory_and_halt`: Saves all data and address registers to a global area, then zeroes chip memory from address zero to the end of the range by copying longwords from a null source pointer.
- `update_counter_and_interrupt`: Increments a counter at a specific memory location, decrements another counter, and if the second counter becomes negative it sets it to 5 and checks a global variable condition before updating the interrupt request register.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Updates a global word value by toggling its high bit, then copies data between memory locations based on the updated value, and finally transfers color values from a table to a hardware register.
- `build_coplot_display_list_in_chip_memory`: Writes two move instructions into a COPPER list buffer in chip RAM starting at address a fixed address (offset 128), each containing a load with mask pattern and seven pairs of coordinates copied from a table at chip address 1028, terminated by end-of-list markers.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `read_blitter_status_flags`: Loads a pointer from a table indexed by a word in d2 into a2, stores a byte through that pointer at offset 146, and modifies a byte at offset negative 40 from a0 with an OR of 148.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_blit_dma_transfer`: Waits for the blitter busy bit (bit 6 of DMACON) to clear, then sets BLTCON0 to 2496.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_demo_frame_data`: Decodes compressed demo frame data from the stream pointed to by a6 into 16 plane bitmaps referenced through a pointer table.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_planar_bitplane_data`: Decodes compressed pixel data from the stream in a6 into four planar bitplanes addressed via pointers in a0, using a row stride of 44 bytes.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:spacepic

- `initialize_resource_table`: Verifies the presence of required libraries by checking for specific magic strings in the library headers and parses a resource table.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at a field indexed by each entry's count.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_fragment_digit_timings_2`: Parses digit characters from a table into timing values stored in a structure.
- `parse_digit_characters_from_table`: Reads a base index from the structure in a1, looks up entries in a byte table indexed through a0, and loops over consecutive bytes converting each ASCII digit character (values 48 to 57) into a numeric value by calling library routines through a5.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_fragment_timing_boundaries`: Halves the value at offset 216 of the structure in a1, stores it at offset 212, copies the original value to offset 220, then calls two routines via function pointers in a5 (with constants 30 and 60) to compute a remainder stored at offset 208 as the difference between offset 220 and the result of the second call.
- `parse_fragment_digit_timings`: Reads a base index from a table using the structure's current counter, then iterates through subsequent bytes in that table, subtracting 48 to convert ASCII digits into timing values stored at offsets 224 and 228 of the structure.
- `check_digit_pair_advance`: Reads two consecutive bytes from a table at offset 236 of the structure in a1, indexed by the counter at offset 220 multiplied by four, and checks whether each byte is an ASCII digit (between 48 and 57).
- `parse_fragment_timings_and_iterate`: Reads bytes from a table in a0 indexed by the counter at offset 220 of the structure in a1 multiplied by four, subtracting 48 to produce timing values stored at offsets 236 and 224 (first pair) and offsets 236 and 228 (second pair), calling through a5+16 with each value.
- `iterate_display_list_entries_with_delay`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then enters a loop that makes several calls through a5 with different arguments loaded from offsets in a2 (including offsets 188, 148, 292, and 8) and an address computed from offset 848 of a register.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - Pilgrims].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.
