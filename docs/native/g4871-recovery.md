# Game 4871 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04871). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 33 of 33 named (1 author symbols), 33 of 33 described (11 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1022 of 1022 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380715 |
| code | 3146 |
| data | 411506 |
| padding | 2329 |
| unused | 103424 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:cls | 2 | 20 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:wait | 2 | 392 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:bootblock | 1 | 10 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `clear_chip_memory_and_set_color`: Saves all registers to a global area, restores them, then zeroes chip RAM from address zero to address a fixed address by copying longwords in a loop of an address iterations.
- `increment_counter_and_request_interrupt`: Increments a word counter at offset 0 of a structure in chip RAM, then decrements a second word at offset 4; if the second counter becomes negative it reloads it with 5 and checks a global byte for nonzero before incrementing the first counter by an additional 1.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `toggle_flag_copy_data_and_colors`: Toggles bit 4 of a global word at offset 1146, then selects between two source tables based on whether the result is zero.
- `build_coplanar_display_list`: Constructs two COP1ins move instructions in a chip-memory buffer pointed to by a global variable and also referenced from offset 128 of the custom registers base, each followed by eight pairs of incrementing word values copied from a table at chip address 1028.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `store_byte_and_set_bitfields`: Loads a word pointer from a table indexed by d2 into a2, stores a byte from the low byte of d0 into offset 146 of that structure, and ORs immediate value 148 into a byte at offset -40 relative to a0 with index d0.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_blitter_dma_transfer`: Waits until bit 6 of the DMA control read register is clear, then sets BLTCON0 to a default value.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_chunky_graphics_packet`: Decodes chunky-format graphics data from the stream pointed to by a6 into 16 planes of 44 rows each, using a plane-pointer table indexed through a0 and a row stride of 44 bytes.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multisprite_planar_row`: Decodes one row of planar sprite data for four bitplanes simultaneously, writing decoded bytes into four separate plane buffers pointed to by a table in memory at a0.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356, tracking the maximum value found in a field indexed by each entry's count field.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_display_string_fields`: Parses digit characters from a data table into numeric fields of the structure in a1, validating each character is between 48 and 57 and accumulating digits via a helper call.
- `parse_digit_string_from_table`: Reads a word index from the structure in a1, uses it to look up a byte count and then iterates through individual bytes from a data table indexed by a0, accumulating each byte value minus 48 into a running total stored at offset 216 of the structure.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_scroll_offset_bounds`: Reads a value from offset 216 of the structure in a1, halves it, and passes it with constant 30 to a function via a5+18, storing the result at offset 212.
- `parse_display_list_coordinates`: Reads a table entry indexed by a counter (shifted left by 2) stored at offset 0 of the structure in a1, saves it to offset 220 and clears offsets 224 and 228, then calls a routine via a function pointer.
- `parse_digit_string_field`: Reads two consecutive bytes from a table indexed by a counter (shifted left by 2) plus a base address, both stored in a structure pointed to by a1.
- `decode_display_list_coordinates`: Reads pairs of BCD-encoded bytes from a table indexed by the value at offset 220 of the structure in a1, decodes them into coordinate values stored at offsets 224 and 228, and calls a library routine to convert each.
- `iterate_display_list_entries`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then enters a loop that makes several library calls through a5 with d0 set to 248 and various pointers loaded from offsets in a2.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][a hacktxt].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
