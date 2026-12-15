# Game 4870 (Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04870). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 23 of 23 named (1 author symbols), 23 of 23 described (8 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 623 of 624 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380945 |
| code | 1954 |
| data | 515068 |
| padding | 2129 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:DEMO | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:MEGAMIX2 | 2 | 119 | 3 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:bootblock | 1 | 22 | 3 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2]/Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:MEGAMIX2: Mega Cruncher 1.0 (xfd) stream found by ancient scan (101724 -> 249696 bytes) but only 0 of 66 sampled windows are in reference RAM: not used
- Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2]/Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2]/Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:MEGAMIX2: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:DEMO

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_chip_memory_and_set_palette`: Saves all data and address registers to a global area, then copies an address longwords from chip RAM at address zero to chip RAM starting at offset an address.
- `update_counter_and_request_interrupt`: Increments a longword counter at offset 736 in chip RAM, then decrements a word at offset 740; if that word becomes negative it reloads it with 5 and checks a global byte condition before incrementing the counter again.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `swap_color_tables_and_update_display`: Toggles bit 4 of a global word at offset 1146, then selects between two source tables at offsets 1028 and 1060 based on the result.
- `build_copper_and_init_hardware`: Writes two COP1 instruction lists into chip memory, each containing a DIWSTRT/DIWSTOP pair followed by seven move-word instructions with incrementing values starting at 224, terminated by end-of-list markers.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `load_pointer_and_test_bitfield`: Loads a word pointer from a computed address using an index in d2, stores a byte into offset 146 of the pointed structure, then ORs immediate value 148 into a byte at a computed offset from a0.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_blitter_dma_transfer`: Polls DMACONR until bit 6 is clear, then sets BLTCON0 to configure the blitter.
- `initialize_structure_fields`: Adds a longword from offset -4 of a3 to a1, then initializes multiple fields of the structure pointed to by a0: stores a2 at offsets 84, 160, and 176; writes constant an address at offset 114; sets offset 68 to -1; clears word fields at offsets 66, 100, and 102; stores the computed a1 value at offset 80; and writes constants 4096, 128, and 32771 at offsets 88, 156, and 150 respectively.
- `unpack_tilemap_and_sprites`: Reads a flag byte from one before the data pointer in a6; if bit 5 is set, reads a four-byte big-endian color value and fills sixteen palette entries (each pointed to by a word from a table at offset 742 in a global variable) with that color repeated four times.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multicolor_sprite_planes`: Decodes compressed sprite data into four separate bitplane buffers (44 bytes wide each) using a table of 44 two-byte offsets indexed by control byte values.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:MEGAMIX2

- `decode_rle_bitstream_to_buffer`: Reads a bit-packed stream from a table pointed to by a header structure, decoding it into a destination buffer that grows downward in memory.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h Neutron][v Lamer Exterminator 2].adf:bootblock

- `open_graphics_library_check`: Calls another routine with 203 in d0, then invokes a function at offset negative 96 from the base register to open a library.
- `frag_movem_jsr_lea_move_add_eor_dbra`: Short code fragment that saves registers on the stack, then calls another routine, then loads the address of a location in the code into a0, then copies a location in the code to d1, then copies 850 to d2, then adds d1 to the memory at a0, then exclusive-ors d0 into the memory at a0 (advancing a0), then loops back while counting down d2.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
