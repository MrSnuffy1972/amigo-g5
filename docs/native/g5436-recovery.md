# Game 5436 (Dark Seed (demo-rolling) (1992)(Cyberdreams)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05436). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 41 of 41 named (0 author symbols), 41 of 41 described (10 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 986 of 986 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1540 of 1540 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 449050 |
| code | 5026 |
| data | 232471 |
| padding | 2605 |
| unused | 211968 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:DEMO | 2 | 1522 | 40 |
| Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:bootblock | 1 | 18 | 1 |

## Cases handled

- Dark Seed (demo-rolling) (1992)(Cyberdreams)/Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:DP: high-entropy data file (7.71 bits/byte), classified as packed data
- Dark Seed (demo-rolling) (1992)(Cyberdreams)/Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:FP: high-entropy data file (7.70 bits/byte), classified as packed data
- Dark Seed (demo-rolling) (1992)(Cyberdreams)/Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:LP: high-entropy data file (7.71 bits/byte), classified as packed data
- Dark Seed (demo-rolling) (1992)(Cyberdreams)/Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:GP: high-entropy data file (7.74 bits/byte), classified as packed data
- Dark Seed (demo-rolling) (1992)(Cyberdreams)/Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:CD: high-entropy data file (7.71 bits/byte), classified as packed data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:DEMO

- `open_libraries_init_hardware`: Opens three libraries by name (dos.library, graphics.library, intuition.library), checks that the current task has memory, then allocates a pixel buffer via the first library's base function.
- `frag_tst_beq_lea_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a location in the code into a1, then loads the address of a location in the code into a0, then jumps to another point in the code, then loads the address of a location in the code into a1, then loads the address of a location in the code into a0, then returns.
- `frag_bsr_suba_moveq_jsr_rts`: Short code fragment that calls another routine, then subtracts a2 from a2, then loads 0 into d0, then loads 0 into d1, then calls another routine, then returns.
- `frag_eori_moveq_bsr_bra`: Short code fragment that exclusive-ors 1 into a fixed memory address, then loads 2 into d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_tst_bne_cmp_bhi_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then compares d0 with a fixed memory address, then branches if the comparison was higher (unsigned), then returns.
- `frag_bsr_movea_rts`: Short code fragment that calls another routine, then copies the memory at a2 to a0, then returns.
- `frag_bsr_bset_rts`: Short code fragment that calls another routine, then sets bit 0 of the memory at an offset from a0, then returns.
- `clear_bit_zero_of_byte_offset_five`: Calls another routine, then clears bit 0 of the byte at offset 5 from the address returned in a0 by masking it with 254, and returns.
- `frag_bsr_movea_lea_move_rts`: Short code fragment that calls another routine, then copies a1 to a2, then loads the address of a location in the code into a3, then copies 1308 to d1, then calls another routine, then returns.
- `parse_text_string_characters`: Initializes two display structures by storing starting coordinates into each, then loops through a null-terminated string pointed to by a5, parsing each character.
- `check_ciaa_and_set_cop1`: Checks a global flag, selects one of two chip-memory addresses based on VPOSR bit 15 and another global word, writes it to COP1JITL, then reads the CIAA serial data register; if the value equals 117 decimal it sets a global byte to 1 and increments a global counter.
- `frag_moveq_lea_move_addq_dbra_rts`: Short code fragment that loads 31 into d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `swap_nibbles_by_comparison`: Copies sixteen words from a global table into a local buffer, then for each of sixteen rows compares corresponding nibble pairs from the buffer and a source array in a1, incrementing or decrementing the buffer nibble when it is smaller or larger than the source nibble, rotates the result through d2, writes modified words back to the global table, and calls another routine after each row.
- `allocate_pixel_buffer_rows`: Calls another routine to compute pixel buffer dimensions, loading a row count from offset 5 of the structure in a2 and a width value from offset 0.
- `free_stored_pointers_loop`: Saves registers, calls a setup routine, then loops over pointers at (a2), clearing each non-null entry and calling the library function at offset -210 on it, until d2 runs out or a null pointer is found, then restores registers and returns.
- `compute_pixel_buffer_dimensions`: Loads the ExecBase pointer into a6, reads a byte from offset 5 of a2 into d2 and a word from offset 0 into d3, multiplies d3 by the word at offset 2 to compute a total size, then advances a2 by 8 bytes.
- `close_file_and_free_buffer`: Frees a memory buffer of 80000 bytes pointed to by offset 10 in the structure at a3 via exec.FreeMem, then calls another routine through a library pointer loaded from a table.
- `load_and_decompress_mcp_audio`: Opens a file using the Dos library, allocates a 75648-byte memory buffer via Exec, and validates an MCP header to extract audio parameters.
- `allocate_audio_buffer_and_init`: Calls an OS function at offset -42 in the library base to allocate 75648 bytes; if allocation fails, stores zero as the write pointer and returns.
- `copy_words_into_ring_buffer`: Computes the byte distance between a1 and the buffer base at offset 10 of a3, halves it for word count, then copies words from the source into the write pointer at offset 26.
- `advance_buffer_index_pointer`: Increments a byte counter at offset 9 of the structure in a3 and compares it against the limit at offset 8; if within bounds, stores the new count, looks up a pointer from a table indexed by that count via a2, writes it to offset 26, and copies the value at offset 18 into offset 0.
- `frag_tst_bne_move_bsr_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies the memory at an offset from a3 to the memory at an offset from a2 (3 times in a row), then calls another routine, then returns.
- `load_and_validate_mda_file`: Opens a file via dos.Open, allocates 80000 bytes with exec.AllocMem, reads up to 8 bytes into the buffer, and validates that the first long word matches the MDA IFF chunk type.
- `read_and_decode_image_chunks`: Reads chunks sequentially from a file into an 80000-byte memory buffer using dos.Read, then decodes RLE-compressed image data from the buffer into a planar bitmap.
- `load_and_dispatch_scene_chunk`: Calls a routine with argument 1308, reads a type byte from the stream pointer in a4, then calls another routine to process the chunk data.
- `search_table_by_byte_key`: Searches a table of up to twelve pointers for an entry whose byte at offset 55 matches the value in d0; returns zero on match, minus one if the table pointer is null or all entries are exhausted, or minus two if d0 is not positive.
- `allocate_and_initialize_sprite_entry`: Calls another routine to obtain a count; if positive, allocates memory (sized 256, 336, or 376 bytes depending on flags in d5) via AllocMem and stores the pointer through a2.
- `allocate_and_init_pixel_buffer_entry`: Calls a table-search routine and returns minus one if no match is found, otherwise checks that the slot count at offset 7 of the structure in a2 is below 50.
- `blit_with_masked_width`: Computes a blitter first-word mask from the low nibble of d0, programs BLTCON0 for half-word fetch with no modulo, sets BLTAFTW and BLTBWM to full width, then loops calling WaitBlit while writing source, destination, and size registers for each iteration count read from byte offset 3 of the descriptor in a2.
- `process_display_list_entries`: Saves all registers, loads a hardware base address into a3, then iterates over up to 12 entries in a global table.
- `blit_to_destination_only`: Programs the blitter with BLTCON0 set to one-sixteenth fetch mode, clears BLTCMOD and BLTDMOD, then loops calling WaitBlit while loading BLTDPTH from descriptor pointers in a1 and BLTSIZE from computed dimensions, repeating for the iteration count at byte offset 3.
- `blit_with_vertical_clipping`: Clamps a vertical extent to a maximum of 399 pixels, computes blitter modulo and mask values from descriptor fields, optionally sets BLTAMOD when a2 is nonzero, then loops calling WaitBlit while writing source, destination, and size registers adjusted by a vertical offset d7 for each iteration.
- `blit_with_bit_shift_mask`: Derives first-word and last-word masks by shifting based on the low nibble of d0, computes blitter modulo values from descriptor widths, programs BLTCON0 with a global control word ORed into it, then loops calling WaitBlit while setting source, destination, and size registers for each iteration.
- `clamp_vertical_extent_to_max`: Tests whether d4 is non-negative; if so it adds d7 to d4 and compares the sum against 399, clamping d7 downward so the combined extent does not exceed that maximum.
- `setup_horizontal_strip_entries`: Reads descriptor fields from a0 and a1, computes horizontal pixel offsets by multiplying a width value with d4 and adding a shifted accumulator, then loops over entries reading from the byte count at offset 3 of a1.
- `setup_vertical_strip_entries`: Similar to the horizontal variant but reads descriptor fields from a0 and a1 in swapped roles: it stores a source pointer directly from a0 at offset 80 of a3, computes a destination pointer by adding d4 to a value read from a1 and stores it at offset 84, and writes a computed vertical position at offset 88.
- `free_and_reinitialize_entries`: Walks a table of pointers, clears each entry, then for two sub-entries copies data from a1 and calls another routine; afterwards iterates up to forty-nine sub-pointers calling FreeMem with size 40 on each, and conditionally frees the parent structure with a computed size based on flag bits at offset 5.
- `allocate_and_init_sprite_slot`: Calls an allocator routine and returns minus one on failure.
- `setup_and_run_two_display_passes`: Reads seven words from the descriptor in a0 into registers d0, d2 through d6 with d4 fixed to 4, calls an allocation routine, then branches to another routine that iterates over a grid of entries.
- `iterate_grid_calling_entry_routine`: Reads four word values from negative offsets of the structure in a0 (two dimensions, two starting coordinates) and enters a nested loop: the inner loop calls another routine once per column count stored at offset 0 of the descriptor, advancing an x-coordinate by a step each iteration, while the outer loop repeats until a row count at offset 2 is reached, advancing a y-coordinate by its step.

### Dark Seed (demo-rolling) (1992)(Cyberdreams).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
