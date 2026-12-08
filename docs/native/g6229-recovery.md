# Game 6229 (Frost Byte (1988)(Prism Leisure)[cr Defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06229). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 30 of 30 named (0 author symbols), 30 of 30 described (14 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 15 of 15 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 83460 bytes, 7 functions |
| Independent decoder cross-check (Ghidra against capstone) | 717 of 717 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 1632 |
| data | 89703 |
| padding | 1105 |
| unused | 808448 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Echo | 2 | 241 | 10 |
| Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte | 2 | 245 | 12 |
| Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:bootblock | 1 | 18 | 1 |
| Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte#unpacked | 1 | 213 | 7 |

## Cases handled

- Frost Byte (1988)(Prism Leisure)[cr Defjam]/Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte: crunched executable unpacked with ancient scan (AddressHead (xfd), 83652 -> 83460 bytes), 41 of 41 windows confirmed in reference RAM, loaded at an address: recovered as u3
- Frost Byte (1988)(Prism Leisure)[cr Defjam]/Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 83460 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `load_animation_frame_range`: Divides a value by 4 and stores it through a1, then calls a function pointer via a5 twice with different source pointers (offsets 424 and 448 from a structure in a4) and constant 154 as the size parameter.
- `compute_animation_frame_range`: Looks up an entry in a table indexed by a value from the structure in a1, calls two helper routines via a function pointer to retrieve frame data, then computes a clamped frame count and start/end range stored at offsets 328, 332, 336 of the structure.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_clamped_index_from_structure`: Stores 1 at offset 328 of the structure in a1, indexes into a table at a0 using the value at offset 0 of a1 shifted left by 2, and tests the long at offset 12 of that indexed entry.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `advance_index_and_call_dispatch`: Copies values among offsets 328 through 340 of the structure in a1, compares offset 328 against offset 336 and branches if greater.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `check_flag_call_dispatches`: Tests the long at offset 584 of a2 and branches to exit if zero.

### Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte

- `copy_longwords_then_jump`: Loads a PC-relative address into a0, adds 88 to it, and stores the result at offset 6 of another PC-relative base in a1.
- `copy_bytes_to_chip_and_set_color`: Loads a PC-relative table into a2, copies bytes backward from the source address to chip RAM starting at address a fixed address, writing each byte to the COLOR00 hardware register as it goes.
- `frag_not_ori_nop_bsr_bra`: Short code fragment that inverts d4, then merges 0 into d1 (2 times in a row), then pauses for one no-operation step, then calls another routine, then jumps to another point in the code.
- `open_library_init_display_and_draw`: Opens graphics.library via exec.OpenLibrary, stores the base, then copies a block of data from a PC-relative source to chip RAM at a fixed address until a sentinel value is found.
- `reconstruct_bitstream_from_packed_data`: This routine processes a stream of packed data by extracting bits through repeated right-shifting and bitwise operations.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_cmpi_beq_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then compares the memory at a2 with 178, then branches if the last result was zero, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_addq_cmpi_bne_rts`: Short code fragment that adds 1 to a2, then compares the memory at a2 with 1, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_move_addq_bra`: Short code fragment that compares the memory at a2 with 0, then branches if the last result was not zero, then copies 178 to the memory at a3 (advancing a3), then adds 1 to a2, then jumps to another point in the code.
- `frag_move_subq_bne_addq_bra`: Short code fragment that copies a2 to a fixed memory address, then copies the memory at a2 (advancing a2) to d7, then copies the memory at a2 to the memory at a3 (advancing a3), then subtracts 1 from d7, then branches if the last result was not zero, then adds 1 to a2, then jumps to another point in the code.

### Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Frost Byte (1988)(Prism Leisure)[cr Defjam].adf:FrostByte#unpacked

- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_graphics_and_load_resources`: Opens graphics.library via exec.OpenLibrary, copies a resource block from a PC-relative table to chip memory at a fixed address, clears a region from a fixed address to a fixed address, then initializes a bitmap (width 768, height 192) and a rastport at a fixed address/a fixed address.
- `decompress_run_length_encoded_data`: Reads control words from a table pointed to by a0 (offset by a fixed address) and a seed value in d0, then repeatedly calls another routine to extract bit fields that determine copy lengths and literal byte counts.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `extract_bit_field_from_value`: Reads a 32-bit value from the address below a0 into d0, decrements a counter in d1, and loops extracting that many bits via rotate-left-into-d2.
- `frag_bsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decode_byte_stream_to_buffer`: Reads bytes from a global table at address a fixed address via pointer a2 and writes them into a chip-memory buffer at a fixed address via pointer a3.
