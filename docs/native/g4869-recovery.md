# Game 4869 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04869). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 18 of 18 named (1 author symbols), 18 of 18 described (6 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 493 of 493 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380907 |
| code | 1610 |
| data | 407136 |
| padding | 1899 |
| unused | 109568 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:bootblock | 1 | 10 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:demo

- `__H0_org`: Opens dos.library, allocates two memory blocks (one of an address bytes and one of an address bytes), opens graphics.library, loads font data from disk files into the allocated buffers, then disables interrupts by writing to INTENA and INTREQ, configures CIAB port B registers, copies a code block of 1536 longwords from a table at address 600 (chip RAM) down to address 1024, and jumps to the copied code.
- `copy_chip_rom_and_halt`: Saves all data and address registers to a global variable at chip RAM offset a fixed address, then restores them from offset a fixed address.
- `increment_frame_counter_interrupt`: Increments a 32-bit counter at a global variable pointed to by a0, then decrements a 16-bit value at offset 4 from that pointer.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `swap_buffers_and_load_palette`: Toggles bit 4 of a 16-bit global flag at offset 1146 and swaps two pointer pairs in a table at offsets 1196 and 1200 accordingly.
- `build_copper_list_and_configure_blitter`: Constructs a COPPER instruction list in chip memory starting at offset 128 of the custom registers, writing two blocks of seven move entries each (incrementing by 2 from a base value of 224) sourced from a table at offset 1028, terminated by end-of-list markers, then stores DIWSTRT and DIWSTOP from a secondary table selected by a global flag.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `store_byte_and_set_bitfields`: Loads a word pointer from a table indexed by d2 into a2, stores a byte from an indirect address into offset 146 of that structure, and ORs immediate value 148 into a byte at offset -40 from a0 indexed by d0.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_blitter_for_chip_memory`: Waits for bit 6 of DMACONR to clear (blitter idle), then sets BLTCON0 and toggles bit 7 of a global variable to select between two chip-memory source addresses offset by 8192 bytes.
- `initialize_structure_fields_defaults`: Adds the longword at offset -4 from a3 to a1, then stores zero (from a2) into fields at offsets 84, 160, and 176 of the structure in a0.
- `decode_chunky_bitmap_planes`: Decodes chunky-compressed bitmap data from the stream pointed to by a6 into four bit-plane buffers indexed through a table at offset 74 in a0.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multisprite_compressed_data`: Decodes compressed pixel data into four planar sprite bitmaps simultaneously.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - 17-Bit Software].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
